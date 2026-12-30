use crate::identity::BitxuUser;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use tokio::sync::RwLock;

pub const MAX_AVATAR_BYTES: usize = 2 * 1024 * 1024; // 2 MB

const DEFAULT_ACCENTS: &[&str] = &[
    "#F0A830", "#38BDF8", "#34D399", "#F472B6", "#A78BFA", "#FB7185",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub accent_color: String,
    pub has_avatar: bool,
    pub avatar_url: Option<String>,
    pub avatar_content_type: Option<String>,
    #[serde(default)]
    pub preferences: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProfileRequest {
    pub username: String,
    pub display_name: String,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub avatar_base64: Option<String>,
    #[serde(default)]
    pub avatar_content_type: Option<String>,
    #[serde(default)]
    pub preferences: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub preferences: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetActiveProfileRequest {
    pub profile_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadAvatarJson {
    #[serde(default)]
    pub data_url: Option<String>,
    #[serde(default)]
    pub base64: Option<String>,
    #[serde(default)]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilesSnapshot {
    pub active_profile_id: Option<String>,
    pub profiles: BTreeMap<String, UserProfile>,
    #[serde(default)]
    pub deleted_identity_ids: BTreeSet<String>,
}

#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("Dades de perfil invàlides: {0}")]
    InvalidInput(String),
    #[error("Conflicte de perfil: {0}")]
    Conflict(String),
    #[error("Perfil '{0}' no trobat")]
    NotFound(String),
    #[error("Error desant perfil: {0}")]
    Io(String),
}

struct ProfilesState {
    active_profile_id: Option<String>,
    profiles: BTreeMap<String, UserProfile>,
    avatars: HashMap<String, (String, Vec<u8>)>,
    deleted_identity_ids: BTreeSet<String>,
    state_dir: Option<PathBuf>,
}

pub struct ProfileManager {
    inner: RwLock<ProfilesState>,
}

fn normalize_username(raw: &str) -> Result<String, ProfileError> {
    let s = raw.trim().to_lowercase();
    if s.is_empty()
        || s.len() > 40
        || !s
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err(ProfileError::InvalidInput(
            "username ha de ser alfanumèric en minúscules (a-z, 0-9, _, -)".into(),
        ));
    }
    Ok(s)
}

fn pick_accent(raw: Option<&str>, seed: &str) -> String {
    if let Some(c) = raw.map(str::trim) {
        if c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|h| h.is_ascii_hexdigit()) {
            return c.to_ascii_uppercase();
        }
    }
    let idx = seed.bytes().fold(0usize, |acc, b| acc.wrapping_add(b as usize)) % DEFAULT_ACCENTS.len();
    DEFAULT_ACCENTS[idx].to_string()
}

pub fn detect_image_content_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some("image/png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("image/jpeg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    None
}

pub fn decode_avatar_payload(raw_b64_or_data_url: &str) -> Result<Vec<u8>, ProfileError> {
    let trimmed = raw_b64_or_data_url.trim();
    let b64 = if let Some(after) = trimmed.strip_prefix("data:") {
        after
            .split_once(";base64,")
            .map(|(_, rest)| rest.trim())
            .ok_or_else(|| ProfileError::InvalidInput("data_url sense ';base64,'".into()))?
    } else {
        trimmed
    };
    let bytes = STANDARD
        .decode(b64.as_bytes())
        .map_err(|e| ProfileError::InvalidInput(format!("base64 invàlid: {e}")))?;
    if bytes.is_empty() {
        return Err(ProfileError::InvalidInput("imatge buida".into()));
    }
    if bytes.len() > MAX_AVATAR_BYTES {
        return Err(ProfileError::InvalidInput(format!(
            "imatge massa gran (màxim {} MB)",
            MAX_AVATAR_BYTES / (1024 * 1024)
        )));
    }
    Ok(bytes)
}

fn profiles_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("profiles")
}

fn persist_snapshot_to_disk(state_dir: &Path, snap: &ProfilesSnapshot) -> Result<(), String> {
    let dir = profiles_dir(state_dir);
    fs::create_dir_all(dir.join("avatars")).map_err(|e| e.to_string())?;
    let path = dir.join("profiles.json");
    let tmp = dir.join("profiles.json.tmp");
    let raw = serde_json::to_string_pretty(snap).map_err(|e| e.to_string())?;
    fs::write(&tmp, raw).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

fn load_from_disk(state_dir: &Path) -> Option<(ProfilesSnapshot, HashMap<String, (String, Vec<u8>)>)> {
    let dir = profiles_dir(state_dir);
    let raw = fs::read_to_string(dir.join("profiles.json")).ok()?;
    let snap: ProfilesSnapshot = serde_json::from_str(&raw).ok()?;
    let mut avatars = HashMap::new();
    for id in snap.profiles.keys() {
        let bin_path = dir.join("avatars").join(format!("{id}.bin"));
        let mime_path = dir.join("avatars").join(format!("{id}.mime"));
        if let Ok(bytes) = fs::read(&bin_path) {
            if let Some(mime) = fs::read_to_string(&mime_path)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| detect_image_content_type(&bytes).map(str::to_string))
            {
                avatars.insert(id.clone(), (mime, bytes));
            }
        }
    }
    Some((snap, avatars))
}

impl Default for ProfileManager {
    fn default() -> Self {
        Self::new_in_memory()
    }
}

impl ProfileManager {
    pub fn new_in_memory() -> Self {
        let now = Utc::now();
        let mut profiles = BTreeMap::new();
        profiles.insert(
            "admin".into(),
            UserProfile {
                id: "admin".into(),
                username: "admin".into(),
                display_name: "Administrador".into(),
                accent_color: "#F0A830".into(),
                has_avatar: false,
                avatar_url: None,
                avatar_content_type: None,
                preferences: json!({}),
                created_at: now,
                updated_at: now,
            },
        );
        Self {
            inner: RwLock::new(ProfilesState {
                active_profile_id: Some("admin".into()),
                profiles,
                avatars: HashMap::new(),
                deleted_identity_ids: BTreeSet::new(),
                state_dir: None,
            }),
        }
    }

    pub fn from_env() -> Self {
        let mgr = Self::new_in_memory();
        if let Ok(dir_str) = env::var("BITXU_STATE_DIR") {
            let trimmed = dir_str.trim();
            if !trimmed.is_empty() {
                let dir = PathBuf::from(trimmed);
                if let Ok(mut g) = mgr.inner.try_write() {
                    g.state_dir = Some(dir.clone());
                    if let Some((snap, avatars)) = load_from_disk(&dir) {
                        if !snap.profiles.is_empty() {
                            g.profiles = snap.profiles;
                            g.active_profile_id = snap.active_profile_id;
                            g.deleted_identity_ids = snap.deleted_identity_ids;
                            g.avatars = avatars;
                        }
                    }
                }
            }
        }
        mgr
    }

    pub async fn set_state_dir(&self, state_dir: &Path) {
        let mut g = self.inner.write().await;
        g.state_dir = Some(state_dir.to_path_buf());
        if let Some((snap, avatars)) = load_from_disk(state_dir) {
            if !snap.profiles.is_empty() {
                g.profiles = snap.profiles;
                g.active_profile_id = snap.active_profile_id;
                g.deleted_identity_ids = snap.deleted_identity_ids;
                g.avatars = avatars;
            }
        }
    }

    pub async fn sync_from_identity_users(&self, users: &[BitxuUser]) {
        let mut g = self.inner.write().await;
        let mut changed = false;
        let now = Utc::now();
        for u in users {
            if g.deleted_identity_ids.contains(&u.id) {
                continue;
            }
            if !g.profiles.contains_key(&u.id) {
                let accent = pick_accent(None, &u.username);
                g.profiles.insert(
                    u.id.clone(),
                    UserProfile {
                        id: u.id.clone(),
                        username: u.username.clone(),
                        display_name: u.display_name.clone(),
                        accent_color: accent,
                        has_avatar: false,
                        avatar_url: None,
                        avatar_content_type: None,
                        preferences: json!({}),
                        created_at: u.created_at,
                        updated_at: now,
                    },
                );
                changed = true;
            }
        }
        let valid_active = g
            .active_profile_id
            .as_deref()
            .map(|id| g.profiles.contains_key(id))
            .unwrap_or(false);
        if !valid_active {
            g.active_profile_id = if g.profiles.contains_key("admin") {
                Some("admin".into())
            } else {
                g.profiles.keys().next().cloned()
            };
            changed = true;
        }
        if changed {
            Self::persist_locked(&g);
        }
    }

    fn persist_locked(g: &ProfilesState) {
        if let Some(ref dir) = g.state_dir {
            let snap = ProfilesSnapshot {
                active_profile_id: g.active_profile_id.clone(),
                profiles: g.profiles.clone(),
                deleted_identity_ids: g.deleted_identity_ids.clone(),
            };
            let _ = persist_snapshot_to_disk(dir, &snap);
        }
    }

    pub async fn list_profiles(&self) -> (Option<String>, Vec<UserProfile>) {
        let g = self.inner.read().await;
        let mut list: Vec<UserProfile> = g.profiles.values().cloned().collect();
        list.sort_by(|a, b| a.created_at.cmp(&b.created_at).then_with(|| a.username.cmp(&b.username)));
        (g.active_profile_id.clone(), list)
    }

    pub async fn get_profile(&self, id: &str) -> Option<UserProfile> {
        self.inner.read().await.profiles.get(id).cloned()
    }

    pub async fn get_active_profile(&self) -> Option<UserProfile> {
        let g = self.inner.read().await;
        let id = g.active_profile_id.as_deref()?;
        g.profiles.get(id).cloned()
    }

    pub async fn set_active_profile(&self, profile_id: &str) -> Result<UserProfile, ProfileError> {
        let mut g = self.inner.write().await;
        let p = g
            .profiles
            .get(profile_id)
            .cloned()
            .ok_or_else(|| ProfileError::NotFound(profile_id.into()))?;
        g.active_profile_id = Some(profile_id.to_string());
        Self::persist_locked(&g);
        Ok(p)
    }

    pub async fn create_profile(&self, req: CreateProfileRequest) -> Result<UserProfile, ProfileError> {
        let username = normalize_username(&req.username)?;
        let display_name = req.display_name.trim().to_string();
        if display_name.is_empty() {
            return Err(ProfileError::InvalidInput(
                "display_name no pot ser buit".into(),
            ));
        }

        let avatar_bytes = match req.avatar_base64.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(b64) => {
                let bytes = decode_avatar_payload(b64)?;
                let mime = detect_image_content_type(&bytes)
                    .ok_or_else(|| ProfileError::InvalidInput("Format d'imatge no suportat (PNG, JPEG o WebP)".into()))?;
                Some((mime.to_string(), bytes))
            }
            None => None,
        };

        let mut g = self.inner.write().await;
        if g.profiles.contains_key(&username) {
            return Err(ProfileError::Conflict(format!(
                "Ja existeix un perfil amb username '{username}'"
            )));
        }

        let now = Utc::now();
        let accent_color = pick_accent(req.accent_color.as_deref(), &username);
        let has_avatar = avatar_bytes.is_some();
        let avatar_url = if has_avatar {
            Some(format!("/api/profiles/{username}/avatar?v={}", now.timestamp_millis()))
        } else {
            None
        };
        let avatar_content_type = avatar_bytes.as_ref().map(|(m, _)| m.clone());
        let profile = UserProfile {
            id: username.clone(),
            username: username.clone(),
            display_name,
            accent_color,
            has_avatar,
            avatar_url,
            avatar_content_type,
            preferences: req.preferences.unwrap_or_else(|| json!({})),
            created_at: now,
            updated_at: now,
        };

        if let Some((mime, bytes)) = avatar_bytes {
            if let Some(ref dir) = g.state_dir {
                let av_dir = profiles_dir(dir).join("avatars");
                fs::create_dir_all(&av_dir).map_err(|e| ProfileError::Io(e.to_string()))?;
                fs::write(av_dir.join(format!("{username}.bin")), &bytes)
                    .map_err(|e| ProfileError::Io(e.to_string()))?;
                fs::write(av_dir.join(format!("{username}.mime")), &mime)
                    .map_err(|e| ProfileError::Io(e.to_string()))?;
            }
            g.avatars.insert(username.clone(), (mime, bytes));
        }
        g.deleted_identity_ids.remove(&username);
        g.profiles.insert(username.clone(), profile.clone());
        if g.active_profile_id.is_none() {
            g.active_profile_id = Some(username);
        }
        Self::persist_locked(&g);
        Ok(profile)
    }

    pub async fn update_profile(
        &self,
        id: &str,
        req: UpdateProfileRequest,
    ) -> Result<UserProfile, ProfileError> {
        let mut g = self.inner.write().await;
        let p = g
            .profiles
            .get_mut(id)
            .ok_or_else(|| ProfileError::NotFound(id.into()))?;
        if let Some(dn) = req.display_name {
            let trimmed = dn.trim();
            if trimmed.is_empty() {
                return Err(ProfileError::InvalidInput("display_name no pot ser buit".into()));
            }
            p.display_name = trimmed.to_string();
        }
        if let Some(un) = req.username {
            p.username = normalize_username(&un)?;
        }
        if let Some(acc) = req.accent_color {
            p.accent_color = pick_accent(Some(&acc), &p.id);
        }
        if let Some(prefs) = req.preferences {
            p.preferences = prefs;
        }
        p.updated_at = Utc::now();
        let out = p.clone();
        Self::persist_locked(&g);
        Ok(out)
    }

    pub async fn delete_profile(&self, id: &str) -> Result<(), ProfileError> {
        let mut g = self.inner.write().await;
        if g.profiles.len() <= 1 {
            return Err(ProfileError::Conflict(
                "No es pot eliminar l'últim perfil existent".into(),
            ));
        }
        if g.profiles.remove(id).is_none() {
            return Err(ProfileError::NotFound(id.into()));
        }
        g.deleted_identity_ids.insert(id.to_string());
        g.avatars.remove(id);
        if let Some(ref dir) = g.state_dir {
            let av_dir = profiles_dir(dir).join("avatars");
            let _ = fs::remove_file(av_dir.join(format!("{id}.bin")));
            let _ = fs::remove_file(av_dir.join(format!("{id}.mime")));
        }
        if g.active_profile_id.as_deref() == Some(id) {
            g.active_profile_id = if g.profiles.contains_key("admin") {
                Some("admin".into())
            } else {
                g.profiles.keys().next().cloned()
            };
        }
        Self::persist_locked(&g);
        Ok(())
    }

    pub async fn set_avatar(&self, id: &str, bytes: Vec<u8>) -> Result<UserProfile, ProfileError> {
        if bytes.is_empty() {
            return Err(ProfileError::InvalidInput("imatge buida".into()));
        }
        if bytes.len() > MAX_AVATAR_BYTES {
            return Err(ProfileError::InvalidInput(format!(
                "imatge massa gran (màxim {} MB)",
                MAX_AVATAR_BYTES / (1024 * 1024)
            )));
        }
        let mime = detect_image_content_type(&bytes)
            .ok_or_else(|| ProfileError::InvalidInput("Format d'imatge no suportat (PNG, JPEG o WebP)".into()))?
            .to_string();

        let mut g = self.inner.write().await;
        if !g.profiles.contains_key(id) {
            return Err(ProfileError::NotFound(id.into()));
        }
        if let Some(ref dir) = g.state_dir {
            let av_dir = profiles_dir(dir).join("avatars");
            fs::create_dir_all(&av_dir).map_err(|e| ProfileError::Io(e.to_string()))?;
            fs::write(av_dir.join(format!("{id}.bin")), &bytes)
                .map_err(|e| ProfileError::Io(e.to_string()))?;
            fs::write(av_dir.join(format!("{id}.mime")), &mime)
                .map_err(|e| ProfileError::Io(e.to_string()))?;
        }
        g.avatars.insert(id.to_string(), (mime.clone(), bytes));
        let now = Utc::now();
        let p = g.profiles.get_mut(id).unwrap();
        p.has_avatar = true;
        p.avatar_url = Some(format!("/api/profiles/{id}/avatar?v={}", now.timestamp_millis()));
        p.avatar_content_type = Some(mime);
        p.updated_at = now;
        let out = p.clone();
        Self::persist_locked(&g);
        Ok(out)
    }

    pub async fn get_avatar(&self, id: &str) -> Option<(String, Vec<u8>)> {
        let g = self.inner.read().await;
        if let Some(found) = g.avatars.get(id) {
            return Some(found.clone());
        }
        if let Some(ref dir) = g.state_dir {
            let av_dir = profiles_dir(dir).join("avatars");
            let bytes = fs::read(av_dir.join(format!("{id}.bin"))).ok()?;
            let mime = fs::read_to_string(av_dir.join(format!("{id}.mime")))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| detect_image_content_type(&bytes).map(str::to_string))?;
            return Some((mime, bytes));
        }
        None
    }

    pub async fn delete_avatar(&self, id: &str) -> Result<UserProfile, ProfileError> {
        let mut g = self.inner.write().await;
        let p = g
            .profiles
            .get_mut(id)
            .ok_or_else(|| ProfileError::NotFound(id.into()))?;
        p.has_avatar = false;
        p.avatar_url = None;
        p.avatar_content_type = None;
        p.updated_at = Utc::now();
        let out = p.clone();
        g.deleted_identity_ids.insert(id.to_string());
        g.avatars.remove(id);
        if let Some(ref dir) = g.state_dir {
            let av_dir = profiles_dir(dir).join("avatars");
            let _ = fs::remove_file(av_dir.join(format!("{id}.bin")));
            let _ = fs::remove_file(av_dir.join(format!("{id}.mime")));
        }
        Self::persist_locked(&g);
        Ok(out)
    }

    pub async fn export_snapshot(&self) -> Value {
        let g = self.inner.read().await;
        let snap = ProfilesSnapshot {
            active_profile_id: g.active_profile_id.clone(),
            profiles: g.profiles.clone(),
            deleted_identity_ids: g.deleted_identity_ids.clone(),
        };
        serde_json::to_value(snap).unwrap_or_else(|_| json!({}))
    }

    pub async fn import_snapshot(&self, val: &Value) {
        if let Ok(snap) = serde_json::from_value::<ProfilesSnapshot>(val.clone()) {
            if !snap.profiles.is_empty() {
                let mut g = self.inner.write().await;
                g.profiles = snap.profiles;
                g.active_profile_id = snap.active_profile_id;
                g.deleted_identity_ids = snap.deleted_identity_ids;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY_PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52,
    ];

    #[tokio::test]
    async fn profile_crud_avatar_and_active_switch() {
        let mgr = ProfileManager::new_in_memory();
        let created = mgr
            .create_profile(CreateProfileRequest {
                username: "eric".into(),
                display_name: "Eric".into(),
                accent_color: Some("#38BDF8".into()),
                avatar_base64: Some(format!("data:image/png;base64,{}", STANDARD.encode(TINY_PNG))),
                avatar_content_type: None,
                preferences: None,
            })
            .await
            .unwrap();
        assert_eq!(created.id, "eric");
        assert!(created.has_avatar);
        assert_eq!(created.avatar_content_type.as_deref(), Some("image/png"));

        let active = mgr.set_active_profile("eric").await.unwrap();
        assert_eq!(active.id, "eric");
        assert_eq!(mgr.get_active_profile().await.unwrap().display_name, "Eric");

        let (mime, bytes) = mgr.get_avatar("eric").await.unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, TINY_PNG);

        // Reject invalid magic bytes
        assert!(mgr.set_avatar("eric", b"not-an-image".to_vec()).await.is_err());

        // Deleting admin succeeds since eric exists; deleting last remaining profile fails
        mgr.delete_profile("admin").await.unwrap();
        assert!(mgr.delete_profile("eric").await.is_err());

        let snap = mgr.export_snapshot().await;
        let mgr2 = ProfileManager::new_in_memory();
        mgr2.import_snapshot(&snap).await;
        assert_eq!(mgr2.get_active_profile().await.unwrap().id, "eric");
    }

    #[tokio::test]
    async fn deleted_profile_does_not_resurrect_on_identity_sync() {
        let mgr = ProfileManager::new_in_memory();
        mgr.create_profile(CreateProfileRequest {
            username: "maria".into(),
            display_name: "Maria".into(),
            accent_color: None,
            avatar_base64: None,
            avatar_content_type: None,
            preferences: None,
        })
        .await
        .unwrap();
        mgr.delete_profile("maria").await.unwrap();
        assert!(mgr.get_profile("maria").await.is_none());

        let ghost = BitxuUser {
            id: "maria".into(),
            username: "maria".into(),
            email: "maria@bitxu.home".into(),
            display_name: "Maria".into(),
            role: "member".into(),
            modules: vec!["*".into()],
            created_at: Utc::now(),
        };
        mgr.sync_from_identity_users(&[ghost]).await;
        assert!(mgr.get_profile("maria").await.is_none());

        // Recreating the same username clears the tombstone and succeeds.
        mgr.create_profile(CreateProfileRequest {
            username: "maria".into(),
            display_name: "Maria Nova".into(),
            accent_color: None,
            avatar_base64: None,
            avatar_content_type: None,
            preferences: None,
        })
        .await
        .unwrap();
        assert_eq!(mgr.get_profile("maria").await.unwrap().display_name, "Maria Nova");
    }
}
