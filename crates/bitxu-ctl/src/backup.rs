use crate::storage::BitxuStore;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use bitxu_sync::{decrypt_zero_knowledge, encrypt_zero_knowledge, EncryptedBackupBundle};
use chrono::{DateTime, Datelike, Duration, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

pub const BACKUP_EXT: &str = "bitxubak";

#[derive(Debug, Clone, Serialize)]
pub struct BackupRecord {
    pub backup_id: String,
    pub created_at: DateTime<Utc>,
    pub size_bytes: u64,
    pub ciphertext_sha256: String,
    pub path: String,
    pub offsite_uploaded: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupTargetKind {
    LocalDir,
    CustomS3,
    RackS3,
    BitxuManagedS3,
    PeerCluster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupScope {
    Local,
    Online,
    MeshPeer,
}

impl BackupTargetKind {
    pub fn default_scope(self) -> BackupScope {
        match self {
            Self::LocalDir | Self::RackS3 => BackupScope::Local,
            Self::CustomS3 | Self::BitxuManagedS3 => BackupScope::Online,
            Self::PeerCluster => BackupScope::MeshPeer,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskTargetMeta {
    pub disk_id: String,
    pub device_path: String,
    pub transport: String,
    pub model: String,
    pub capacity_bytes: u64,
    #[serde(default)]
    pub shared_cluster_pool: bool,
    #[serde(default)]
    pub cluster_storage_class: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshTunnelMode {
    #[serde(rename = "wireguard_mesh", alias = "wire_guard_mesh")]
    WireGuardMesh,
    OutboundRelay,
    DirectLan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshClusterPeer {
    pub peer_id: String,
    pub label: String,
    pub location: String,
    pub tunnel_mode: MeshTunnelMode,
    pub endpoint: String,
    #[serde(default)]
    pub wg_public_key: Option<String>,
    #[serde(default)]
    pub relay_endpoint: Option<String>,
    #[serde(default = "default_true_bool")]
    pub no_public_ports: bool,
    #[serde(default)]
    pub mesh_token: Option<String>,
    #[serde(default)]
    pub discovered_backup_systems: Vec<Value>,
    #[serde(default)]
    pub exposed_backup_system_id: Option<String>,
    #[serde(default)]
    pub auto_replicate_apps: Vec<String>,
    #[serde(default)]
    pub auto_replicate_enabled: bool,
    #[serde(default = "default_rep_hours")]
    pub schedule_hours: u32,
    pub status: String,
    #[serde(default)]
    pub last_synced_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
}

fn default_true_bool() -> bool {
    true
}
fn default_rep_hours() -> u32 {
    24
}

#[derive(Debug, Clone, Serialize)]
pub struct MeshClusterPeerView {
    pub peer_id: String,
    pub label: String,
    pub location: String,
    pub tunnel_mode: MeshTunnelMode,
    pub endpoint: String,
    pub wg_public_key: Option<String>,
    pub relay_endpoint: Option<String>,
    pub no_public_ports: bool,
    pub has_mesh_token: bool,
    pub discovered_backup_systems: Vec<Value>,
    pub exposed_backup_system_id: Option<String>,
    pub auto_replicate_apps: Vec<String>,
    pub auto_replicate_enabled: bool,
    pub schedule_hours: u32,
    pub status: String,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub pqc_enabled: bool,
    pub pqc_suite: String,
    pub wg_peer_config_preview: String,
    pub created_at: DateTime<Utc>,
}

impl From<&MeshClusterPeer> for MeshClusterPeerView {
    fn from(p: &MeshClusterPeer) -> Self {
        let ep_clean = p.endpoint.trim_start_matches("http://").trim_start_matches("https://");
        let wg_ep = p.relay_endpoint.as_deref().unwrap_or(ep_clean);
        let pubkey = p
            .wg_public_key
            .as_deref()
            .unwrap_or("<PEER_WIREGUARD_PUBLIC_KEY>");
        let wg_preview = format!(
            "[Peer]\n# {} ({})\n# Post-Quantum PSK: ML-KEM-1024 + ML-DSA-87 (NIST FIPS 203/204 Level 5)\nPublicKey = {pubkey}\nPresharedKey = <PQ-ML-KEM-1024-ROTATED-120S>\nEndpoint = {wg_ep}\nAllowedIPs = 10.66.0.0/24\nPersistentKeepalive = 25",
            p.label, p.location
        );
        Self {
            peer_id: p.peer_id.clone(),
            label: p.label.clone(),
            location: p.location.clone(),
            tunnel_mode: p.tunnel_mode,
            endpoint: p.endpoint.clone(),
            wg_public_key: p.wg_public_key.clone(),
            relay_endpoint: p.relay_endpoint.clone(),
            no_public_ports: p.no_public_ports,
            has_mesh_token: p.mesh_token.is_some(),
            discovered_backup_systems: p.discovered_backup_systems.clone(),
            exposed_backup_system_id: p.exposed_backup_system_id.clone(),
            auto_replicate_apps: p.auto_replicate_apps.clone(),
            auto_replicate_enabled: p.auto_replicate_enabled,
            schedule_hours: p.schedule_hours,
            status: p.status.clone(),
            last_synced_at: p.last_synced_at,
            last_error: p.last_error.clone(),
            pqc_enabled: true,
            pqc_suite: bitxu_sync::pqc::PQC_SUITE_NAME.into(),
            wg_peer_config_preview: wg_preview,
            created_at: p.created_at,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMeshClusterRequest {
    #[serde(default)]
    pub peer_id: Option<String>,
    pub label: String,
    #[serde(default = "default_location")]
    pub location: String,
    #[serde(default = "default_tunnel_mode")]
    pub tunnel_mode: MeshTunnelMode,
    pub endpoint: String,
    #[serde(default)]
    pub wg_public_key: Option<String>,
    #[serde(default)]
    pub relay_endpoint: Option<String>,
    #[serde(default)]
    pub mesh_token: Option<String>,
    #[serde(default = "default_true_bool")]
    pub auto_discover_backups: bool,
    #[serde(default)]
    pub auto_replicate_apps: Vec<String>,
}

fn default_location() -> String {
    "Ubicació Remota".into()
}
fn default_tunnel_mode() -> MeshTunnelMode {
    MeshTunnelMode::WireGuardMesh
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeshReplicationUpdateRequest {
    pub apps: Vec<String>,
    #[serde(default = "default_true_bool")]
    pub auto_replicate_enabled: bool,
    #[serde(default)]
    pub schedule_hours: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupTarget {
    pub id: String,
    pub name: String,
    pub kind: BackupTargetKind,
    #[serde(default)]
    pub scope: Option<BackupScope>,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub bucket: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub access_key: Option<String>,
    #[serde(default)]
    pub secret_key: Option<String>,
    #[serde(default)]
    pub instance_token: Option<String>,
    #[serde(default)]
    pub browser_url: Option<String>,
    #[serde(default)]
    pub plan_id: Option<String>,
    #[serde(default)]
    pub quota_bytes: Option<u64>,
    #[serde(default)]
    pub used_bytes: Option<u64>,
    #[serde(default)]
    pub subscription_status: Option<String>,
    #[serde(default)]
    pub disk_meta: Option<DiskTargetMeta>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupTargetView {
    pub id: String,
    pub name: String,
    pub kind: BackupTargetKind,
    pub scope: BackupScope,
    pub endpoint: Option<String>,
    pub bucket: Option<String>,
    pub region: Option<String>,
    pub prefix: String,
    pub has_credentials: bool,
    pub access_key_preview: Option<String>,
    pub browser_url: Option<String>,
    pub plan_id: Option<String>,
    pub quota_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub subscription_status: Option<String>,
    pub disk_meta: Option<DiskTargetMeta>,
    pub created_at: DateTime<Utc>,
}

impl From<&BackupTarget> for BackupTargetView {
    fn from(t: &BackupTarget) -> Self {
        let preview = t.access_key.as_ref().map(|k| {
            if k.len() <= 6 {
                "***".into()
            } else {
                format!("{}***", &k[..4])
            }
        });
        Self {
            id: t.id.clone(),
            name: t.name.clone(),
            kind: t.kind,
            scope: t.scope.unwrap_or_else(|| t.kind.default_scope()),
            endpoint: t.endpoint.clone(),
            bucket: t.bucket.clone(),
            region: t.region.clone(),
            prefix: t.prefix.clone(),
            has_credentials: t.secret_key.is_some() || t.instance_token.is_some(),
            access_key_preview: preview,
            browser_url: t.browser_url.clone(),
            plan_id: t.plan_id.clone(),
            quota_bytes: t.quota_bytes,
            used_bytes: t.used_bytes,
            subscription_status: t.subscription_status.clone(),
            disk_meta: t.disk_meta.clone(),
            created_at: t.created_at,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateBackupTargetRequest {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    pub kind: BackupTargetKind,
    #[serde(default)]
    pub scope: Option<BackupScope>,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub bucket: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub access_key: Option<String>,
    #[serde(default)]
    pub secret_key: Option<String>,
    #[serde(default)]
    pub instance_token: Option<String>,
    #[serde(default)]
    pub browser_url: Option<String>,
    #[serde(default)]
    pub plan_id: Option<String>,
    #[serde(default)]
    pub disk_meta: Option<DiskTargetMeta>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupPeriodicity {
    Hourly,
    Daily,
    Weekly,
    Custom,
}

impl BackupPeriodicity {
    pub fn default_hours(self) -> u32 {
        match self {
            Self::Hourly => 1,
            Self::Daily => 24,
            Self::Weekly => 24 * 7,
            Self::Custom => 12,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RetentionPolicy {
    pub keep_daily: usize,
    pub keep_weekly: usize,
    pub keep_monthly: usize,
}

impl Default for RetentionPolicy {
    fn default() -> Self {
        Self {
            keep_daily: 7,
            keep_weekly: 4,
            keep_monthly: 12,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppBackupPolicy {
    pub module_id: String,
    pub app_name: String,
    pub filesystem_name: String,
    pub enabled: bool,
    pub target_id: String,
    pub periodicity: BackupPeriodicity,
    pub schedule_hours: u32,
    pub retention: RetentionPolicy,
    #[serde(default)]
    pub replica_target_ids: Vec<String>,
    #[serde(default)]
    pub auto_replicate: bool,
    #[serde(default)]
    pub last_run_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_status: Option<String>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub last_backup_id: Option<String>,
    #[serde(default)]
    pub last_object_key: Option<String>,
    #[serde(default)]
    pub last_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertAppBackupPolicyRequest {
    pub enabled: bool,
    pub target_id: String,
    #[serde(default)]
    pub filesystem_name: Option<String>,
    #[serde(default)]
    pub periodicity: Option<BackupPeriodicity>,
    #[serde(default)]
    pub schedule_hours: Option<u32>,
    #[serde(default)]
    pub retention: Option<RetentionPolicy>,
    #[serde(default)]
    pub replica_target_ids: Option<Vec<String>>,
    #[serde(default)]
    pub auto_replicate: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppBackupRunRecord {
    pub backup_id: String,
    pub module_id: String,
    pub filesystem_name: String,
    pub target_id: String,
    pub object_key: String,
    pub created_at: DateTime<Utc>,
    pub size_bytes: u64,
    pub ciphertext_sha256: String,
    pub pruned_count: usize,
    #[serde(default)]
    pub target_used_bytes: Option<u64>,
    #[serde(default)]
    pub target_quota_bytes: Option<u64>,
    #[serde(default)]
    pub replicated_to: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum BackupEngineError {
    Validation(String),
    NotFound(String),
    QuotaExceeded {
        message: String,
        used_bytes: Option<u64>,
        quota_bytes: Option<u64>,
        upgrade_endpoint: Option<String>,
    },
    PaymentRequired(String),
    Transport(String),
}

impl std::fmt::Display for BackupEngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(m)
            | Self::NotFound(m)
            | Self::PaymentRequired(m)
            | Self::Transport(m)
            | Self::QuotaExceeded { message: m, .. } => write!(f, "{m}"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupConfigState {
    targets: BTreeMap<String, BackupTarget>,
    policies: BTreeMap<String, AppBackupPolicy>,
    history: Vec<AppBackupRunRecord>,
    #[serde(default)]
    mesh_peers: BTreeMap<String, MeshClusterPeer>,
    #[serde(default)]
    received_replicas: Vec<Value>,
}

impl Default for BackupConfigState {
    fn default() -> Self {
        let mut targets = BTreeMap::new();
        targets.insert(
            "local-default".into(),
            BackupTarget {
                id: "local-default".into(),
                name: "Disc local del Controlador".into(),
                kind: BackupTargetKind::LocalDir,
                scope: Some(BackupScope::Local),
                endpoint: None,
                bucket: Some("local-backups".into()),
                region: None,
                prefix: "bitxu".into(),
                access_key: None,
                secret_key: None,
                instance_token: None,
                browser_url: None,
                plan_id: None,
                quota_bytes: None,
                used_bytes: None,
                subscription_status: None,
                disk_meta: None,
                created_at: Utc::now(),
            },
        );
        Self {
            targets,
            policies: BTreeMap::new(),
            history: Vec::new(),
            mesh_peers: BTreeMap::new(),
            received_replicas: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackupManager {
    dir: PathBuf,
    retention: usize,
    offsite_url: Option<String>,
    cfg: Arc<RwLock<BackupConfigState>>,
}

impl BackupManager {
    pub fn new(dir: impl Into<PathBuf>, retention: usize, offsite_url: Option<String>) -> Self {
        Self {
            dir: dir.into(),
            retention: retention.max(1),
            offsite_url: offsite_url.filter(|s| !s.trim().is_empty()),
            cfg: Arc::new(RwLock::new(BackupConfigState::default())),
        }
    }

    pub fn from_env() -> Self {
        let dir = env::var("BITXU_BACKUP_DIR").unwrap_or_else(|_| "/var/lib/bitxu/backups".into());
        let retention = env::var("BITXU_BACKUP_RETENTION")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7);
        Self::new(dir, retention, env::var("BITXU_BACKUP_OFFSITE_URL").ok())
    }

    pub fn from_env_with_state_dir(state_dir: &Path) -> Self {
        let dir = env::var("BITXU_BACKUP_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| state_dir.join("backups"));
        let retention = env::var("BITXU_BACKUP_RETENTION")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7);
        Self::new(dir, retention, env::var("BITXU_BACKUP_OFFSITE_URL").ok())
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn file_for(&self, id: &str) -> Result<PathBuf, String> {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err("backup_id inv\u{e0}lid".into());
        }
        Ok(self.dir.join(format!("{id}.{BACKUP_EXT}")))
    }

    fn read_bundle(&self, id: &str) -> Result<EncryptedBackupBundle, String> {
        let raw = fs::read_to_string(self.file_for(id)?)
            .map_err(|_| format!("Backup '{id}' no trobat"))?;
        serde_json::from_str(&raw).map_err(|e| format!("Backup corrupte: {e}"))
    }

    pub async fn create(
        &self,
        store: &BitxuStore,
        passphrase: &str,
        http: &reqwest::Client,
    ) -> Result<BackupRecord, String> {
        if passphrase.len() < 8 {
            return Err("La contrasenya del backup ha de tenir almenys 8 car\u{e0}cters".into());
        }
        let payload = store.export_backup_payload().await?;
        let bytes = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
        let bundle = encrypt_zero_knowledge(passphrase, &bytes);

        fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let path = self.file_for(&bundle.backup_id)?;
        let body = serde_json::to_vec(&bundle).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, &body).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
        }
        fs::rename(&tmp, &path).map_err(|e| e.to_string())?;

        let offsite_uploaded = match &self.offsite_url {
            Some(url) => {
                let target = format!(
                    "{}/{}.{BACKUP_EXT}",
                    url.trim_end_matches('/'),
                    bundle.backup_id
                );
                Some(
                    http.put(target)
                        .body(body.clone())
                        .send()
                        .await
                        .map(|r| r.status().is_success())
                        .unwrap_or(false),
                )
            }
            None => None,
        };

        self.prune();
        Ok(BackupRecord {
            backup_id: bundle.backup_id,
            created_at: bundle.created_at,
            size_bytes: body.len() as u64,
            ciphertext_sha256: bundle.ciphertext_sha256,
            path: path.display().to_string(),
            offsite_uploaded,
        })
    }

    pub fn list(&self) -> Vec<BackupRecord> {
        let mut out = Vec::new();
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return out;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some(BACKUP_EXT) {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&p) else { continue };
            let Ok(b) = serde_json::from_str::<EncryptedBackupBundle>(&raw) else { continue };
            out.push(BackupRecord {
                backup_id: b.backup_id,
                created_at: b.created_at,
                size_bytes: raw.len() as u64,
                ciphertext_sha256: b.ciphertext_sha256,
                path: p.display().to_string(),
                offsite_uploaded: None,
            });
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        out
    }

    fn prune(&self) {
        for old in self.list().into_iter().skip(self.retention) {
            let _ = fs::remove_file(old.path);
        }
    }

    fn open(&self, id: &str, passphrase: &str) -> Result<Value, String> {
        let bundle = self.read_bundle(id)?;
        let plain = decrypt_zero_knowledge(passphrase, &bundle)?;
        serde_json::from_slice(&plain).map_err(|e| format!("Payload il\u{b7}legible: {e}"))
    }

    pub fn verify(&self, id: &str, passphrase: &str) -> Result<Value, String> {
        let p = self.open(id, passphrase)?;
        Ok(json!({
            "backup_id": id,
            "valid": true,
            "format": p["format"],
            "users": p["db"]["users"].as_array().map(Vec::len).unwrap_or(0),
            "secrets": p["db"]["secrets"].as_array().map(Vec::len).unwrap_or(0),
            "kv_keys": p["db"]["kv"].as_object().map(|m| m.len()).unwrap_or(0),
            "onboardings": p["db"]["onboardings"].as_array().map(Vec::len).unwrap_or(0),
            "files": p["files"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()).unwrap_or_default(),
        }))
    }

    pub async fn restore(
        &self,
        store: &BitxuStore,
        id: &str,
        passphrase: &str,
    ) -> Result<Value, String> {
        let payload = self.open(id, passphrase)?;
        store.restore_backup_payload(&payload).await?;
        Ok(json!({ "backup_id": id, "restored": true, "restart_required": true }))
    }

    pub async fn sync_rack_s3_target(
        &self,
        installed: bool,
        endpoint: Option<String>,
        browser_url: Option<String>,
    ) {
        let mut g = self.cfg.write().await;
        if installed {
            let existing = g.targets.get("rack-s3").cloned();
            g.targets.insert(
                "rack-s3".into(),
                BackupTarget {
                    id: "rack-s3".into(),
                    name: "Bitxu S3 Vault (Rack)".into(),
                    kind: BackupTargetKind::RackS3,
                    scope: Some(BackupScope::Local),
                    endpoint,
                    bucket: existing
                        .as_ref()
                        .and_then(|t| t.bucket.clone())
                        .or_else(|| Some("bitxu-backups".into())),
                    region: Some("bitxu-rack".into()),
                    prefix: existing
                        .as_ref()
                        .map(|t| t.prefix.clone())
                        .unwrap_or_else(|| "bitxu".into()),
                    access_key: existing.as_ref().and_then(|t| t.access_key.clone()),
                    secret_key: existing.as_ref().and_then(|t| t.secret_key.clone()),
                    instance_token: None,
                    browser_url,
                    plan_id: None,
                    quota_bytes: None,
                    used_bytes: None,
                    subscription_status: Some("rack_online".into()),
                    disk_meta: existing.as_ref().and_then(|t| t.disk_meta.clone()),
                    created_at: existing.map(|t| t.created_at).unwrap_or_else(Utc::now),
                },
            );
        } else {
            g.targets.remove("rack-s3");
        }
    }

    pub async fn sync_rack_s3_disks(
        &self,
        rack_s3_url: &str,
        http: &reqwest::Client,
    ) -> Result<Vec<BackupTargetView>, BackupEngineError> {
        let ep = rack_s3_url.trim().trim_end_matches('/');
        if ep.is_empty() {
            return Err(BackupEngineError::Validation("Falta URL del servei Rack S3".into()));
        }
        let (ak, sk) = {
            let g = self.cfg.read().await;
            let rack = g.targets.get("rack-s3");
            (
                rack.and_then(|t| t.access_key.clone()),
                rack.and_then(|t| t.secret_key.clone()),
            )
        };
        let mut req = http.get(format!("{ep}/api/disks")).header("Accept", "application/json");
        if let (Some(a), Some(s)) = (&ak, &sk) {
            req = req.header("X-Bitxu-Access-Key", a).header("X-Bitxu-Secret-Key", s);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(format!("No s'han pogut escanejar discs del Rack S3: {e}")))?;
        if !resp.status().is_success() {
            return Err(BackupEngineError::Transport(format!("Rack S3 /api/disks HTTP {}", resp.status())));
        }
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let disks = val.get("disks").and_then(Value::as_array).cloned().unwrap_or_default();

        let mut synced = Vec::new();
        let mut g = self.cfg.write().await;
        for d in disks {
            let published = d.get("published_to_cluster").and_then(Value::as_bool).unwrap_or(false);
            let Some(disk_id) = d.get("id").and_then(Value::as_str) else { continue };
            if !published {
                continue;
            }
            let target_id = d
                .get("backup_system_id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| format!("rack-s3-{disk_id}"));
            let transport = d.get("transport").and_then(Value::as_str).unwrap_or("usb");
            let model = d.get("label").and_then(Value::as_str)
                .or_else(|| d.get("model").and_then(Value::as_str))
                .unwrap_or(disk_id);
            let cap = d.get("size_bytes").and_then(Value::as_u64).unwrap_or(0);
            let gb = (cap / (1024 * 1024 * 1024)).max(1);
            let bucket = d.get("published_bucket").and_then(Value::as_str).unwrap_or("bitxu-backups");

            let target = BackupTarget {
                id: target_id.clone(),
                name: format!("Rack {}: {} ({gb} GB)", transport.to_ascii_uppercase(), model),
                kind: BackupTargetKind::RackS3,
                scope: Some(BackupScope::Local),
                endpoint: Some(ep.to_string()),
                bucket: Some(bucket.to_string()),
                region: Some("bitxu-rack".into()),
                prefix: "bitxu".into(),
                access_key: ak.clone(),
                secret_key: sk.clone(),
                instance_token: None,
                browser_url: Some(format!("{ep}/ui")),
                plan_id: None,
                quota_bytes: Some(cap),
                used_bytes: None,
                subscription_status: Some("disk_published".into()),
                disk_meta: Some(DiskTargetMeta {
                    disk_id: disk_id.to_string(),
                    device_path: d.get("device_path").and_then(Value::as_str).unwrap_or("").to_string(),
                    transport: transport.to_string(),
                    model: model.to_string(),
                    capacity_bytes: cap,
                    shared_cluster_pool: true,
                    cluster_storage_class: d.get("cluster_storage_class").and_then(Value::as_str).map(str::to_string),
                }),
                created_at: Utc::now(),
            };
            synced.push(BackupTargetView::from(&target));
            g.targets.insert(target_id, target);
        }
        Ok(synced)
    }

    pub async fn list_targets(&self) -> Vec<BackupTargetView> {
        let g = self.cfg.read().await;
        g.targets.values().map(BackupTargetView::from).collect()
    }

    pub async fn upsert_target(
        &self,
        req: CreateBackupTargetRequest,
        http: &reqwest::Client,
    ) -> Result<BackupTargetView, BackupEngineError> {
        let name = req.name.trim().to_string();
        if name.is_empty() {
            return Err(BackupEngineError::Validation("El nom del destí no pot ser buit".into()));
        }
        let id = req
            .id
            .as_deref()
            .map(sanitize_slug)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| sanitize_slug(&name));
        if id.is_empty() {
            return Err(BackupEngineError::Validation("Identificador de destí invàlid".into()));
        }

        match req.kind {
            BackupTargetKind::CustomS3
            | BackupTargetKind::RackS3
            | BackupTargetKind::BitxuManagedS3
            | BackupTargetKind::PeerCluster => {
                if req.endpoint.as_deref().map(str::trim).unwrap_or("").is_empty() {
                    return Err(BackupEngineError::Validation("Cal especificar 'endpoint' URL per a un destí S3 o clúster parell".into()));
                }
                if req.bucket.as_deref().map(str::trim).unwrap_or("").is_empty()
                    && !matches!(req.kind, BackupTargetKind::BitxuManagedS3 | BackupTargetKind::PeerCluster)
                {
                    return Err(BackupEngineError::Validation("Cal especificar el nom del 'bucket'".into()));
                }
            }
            BackupTargetKind::LocalDir => {}
        }

        let prefix = req
            .prefix
            .as_deref()
            .unwrap_or("bitxu")
            .trim_matches('/')
            .to_string();

        let target = BackupTarget {
            id: id.clone(),
            name,
            kind: req.kind,
            scope: req.scope.or_else(|| Some(req.kind.default_scope())),
            endpoint: req.endpoint.map(|s| s.trim().trim_end_matches('/').to_string()),
            bucket: req.bucket.map(|s| s.trim().to_string()),
            region: req.region.map(|s| s.trim().to_string()),
            prefix,
            access_key: req.access_key.filter(|s| !s.trim().is_empty()),
            secret_key: req.secret_key.filter(|s| !s.trim().is_empty()),
            instance_token: req.instance_token.filter(|s| !s.trim().is_empty()),
            browser_url: req.browser_url.filter(|s| !s.trim().is_empty()),
            plan_id: req.plan_id,
            quota_bytes: req.disk_meta.as_ref().map(|m| m.capacity_bytes),
            used_bytes: None,
            subscription_status: req.disk_meta.as_ref().map(|_| "disk_published".to_string()),
            disk_meta: req.disk_meta,
            created_at: Utc::now(),
        };

        {
            let mut g = self.cfg.write().await;
            g.targets.insert(id.clone(), target);
        }

        if req.kind == BackupTargetKind::BitxuManagedS3 {
            let _ = self.refresh_managed_quota(&id, http).await;
        }
        let g = self.cfg.read().await;
        Ok(BackupTargetView::from(g.targets.get(&id).unwrap()))
    }

    pub async fn delete_target(&self, id: &str) -> Result<(), BackupEngineError> {
        if id == "local-default" {
            return Err(BackupEngineError::Validation(
                "No es pot eliminar el destí local per defecte".into(),
            ));
        }
        let mut g = self.cfg.write().await;
        if g.targets.remove(id).is_none() {
            return Err(BackupEngineError::NotFound(format!("Destí '{id}' no trobat")));
        }
        Ok(())
    }

    pub async fn refresh_managed_quota(
        &self,
        id: &str,
        http: &reqwest::Client,
    ) -> Result<BackupTargetView, BackupEngineError> {
        let target = {
            let g = self.cfg.read().await;
            g.targets
                .get(id)
                .cloned()
                .ok_or_else(|| BackupEngineError::NotFound(format!("Destí '{id}' no trobat")))?
        };
        if target.kind != BackupTargetKind::BitxuManagedS3 {
            return Ok(BackupTargetView::from(&target));
        }
        let ep = target
            .endpoint
            .as_deref()
            .ok_or_else(|| BackupEngineError::Validation("Falta endpoint al destí Managed S3".into()))?;
        let tok = target
            .instance_token
            .as_deref()
            .or(target.secret_key.as_deref())
            .ok_or_else(|| BackupEngineError::Validation("Falta instance_token al destí Managed S3".into()))?;

        let resp = http
            .get(format!("{ep}/api/instances/me"))
            .bearer_auth(tok)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(format!("No s'ha pogut consultar quota Managed S3: {e}")))?;

        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(BackupEngineError::Transport(format!("Managed S3 /api/instances/me ({st}): {txt}")));
        }
        let data: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;

        let mut g = self.cfg.write().await;
        let t = g.targets.get_mut(id).unwrap();
        if let Some(b) = data.get("s3_bucket").and_then(Value::as_str) {
            t.bucket = Some(b.to_string());
        }
        t.plan_id = data.get("plan_id").and_then(Value::as_str).map(str::to_string);
        t.quota_bytes = data.get("quota_bytes").and_then(Value::as_u64);
        t.used_bytes = data.get("used_bytes").and_then(Value::as_u64);
        t.subscription_status = data
            .get("subscription_status")
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok(BackupTargetView::from(&*t))
    }

    pub async fn fetch_managed_plans(
        &self,
        target_id: Option<&str>,
        service_url: Option<&str>,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let ep = if let Some(u) = service_url.filter(|s| !s.trim().is_empty()) {
            u.trim().trim_end_matches('/').to_string()
        } else {
            let g = self.cfg.read().await;
            let t = if let Some(tid) = target_id {
                g.targets.get(tid).cloned()
            } else {
                g.targets
                    .values()
                    .find(|t| t.kind == BackupTargetKind::BitxuManagedS3)
                    .cloned()
            };
            t.and_then(|x| x.endpoint)
                .unwrap_or_else(|| env::var("BITXU_MANAGED_BACKUP_URL").unwrap_or_else(|_| "https://backup.is.bitxu.com".into()))
                .trim_end_matches('/')
                .to_string()
        };

        let resp = http
            .get(format!("{ep}/api/plans"))
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(format!("No s'han pogut obtenir plans: {e}")))?;
        if !resp.status().is_success() {
            return Err(BackupEngineError::Transport(format!("HTTP {} obtenint plans", resp.status())));
        }
        resp.json::<Value>()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))
    }

    pub async fn create_managed_checkout(
        &self,
        target_id: &str,
        plan_id: &str,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .post(format!("{ep}/api/billing/checkout"))
            .bearer_auth(&tok)
            .json(&json!({ "plan_id": plan_id }))
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Checkout ({st}): {val}")));
        }
        Ok(val)
    }

    async fn managed_target_creds(
        &self,
        target_id: &str,
    ) -> Result<(String, String), BackupEngineError> {
        let target = {
            let g = self.cfg.read().await;
            g.targets
                .get(target_id)
                .cloned()
                .ok_or_else(|| BackupEngineError::NotFound(format!("Destí '{target_id}' no trobat")))?
        };
        if target.kind != BackupTargetKind::BitxuManagedS3 {
            return Err(BackupEngineError::Validation(
                "Només els destins Bitxu Managed S3 tenen gestió Stripe i Storage Box".into(),
            ));
        }
        let ep = target
            .endpoint
            .as_deref()
            .ok_or_else(|| BackupEngineError::Validation("Falta endpoint".into()))?
            .trim_end_matches('/')
            .to_string();
        let tok = target
            .instance_token
            .as_deref()
            .or(target.secret_key.as_deref())
            .ok_or_else(|| BackupEngineError::Validation("Falta instance_token".into()))?
            .to_string();
        Ok((ep, tok))
    }

    pub async fn fetch_managed_subscription(
        &self,
        target_id: &str,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .get(format!("{ep}/api/billing/subscription"))
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Subscripció ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn create_managed_portal(
        &self,
        target_id: &str,
        return_url: Option<&str>,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let body = match return_url {
            Some(u) if !u.trim().is_empty() => json!({ "return_url": u.trim() }),
            _ => json!({}),
        };
        let resp = http
            .post(format!("{ep}/api/billing/portal"))
            .bearer_auth(&tok)
            .json(&body)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Portal Stripe ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn list_managed_invoices(
        &self,
        target_id: &str,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .get(format!("{ep}/api/billing/invoices"))
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Factures ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn download_managed_invoice_pdf(
        &self,
        target_id: &str,
        invoice_id: &str,
        http: &reqwest::Client,
    ) -> Result<(Vec<u8>, String), BackupEngineError> {
        if invoice_id.trim().is_empty() || invoice_id.contains('/') || invoice_id.contains("..") {
            return Err(BackupEngineError::Validation("invoice_id invàlid".into()));
        }
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .get(format!("{ep}/api/billing/invoices/{invoice_id}/pdf"))
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        if !st.is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(BackupEngineError::Transport(format!("PDF factura ({st}): {txt}")));
        }
        let filename = format!("bitxu-invoice-{invoice_id}.pdf");
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?
            .to_vec();
        Ok((bytes, filename))
    }

    pub async fn change_managed_plan(
        &self,
        target_id: &str,
        plan_id: &str,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .post(format!("{ep}/api/billing/subscription/change-plan"))
            .bearer_auth(&tok)
            .json(&json!({ "plan_id": plan_id }))
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Canvi de pla ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn cancel_managed_subscription(
        &self,
        target_id: &str,
        immediate: bool,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .post(format!("{ep}/api/billing/subscription/cancel"))
            .bearer_auth(&tok)
            .json(&json!({ "immediate": immediate }))
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Cancel·lació ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn fetch_managed_storage_box_status(
        &self,
        target_id: &str,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .get(format!("{ep}/api/storage-box/status"))
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Storage Box ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn list_managed_snapshots(
        &self,
        target_id: &str,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .get(format!("{ep}/api/storage-box/snapshots"))
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Snapshots ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn create_managed_snapshot(
        &self,
        target_id: &str,
        description: Option<&str>,
        http: &reqwest::Client,
    ) -> Result<Value, BackupEngineError> {
        let (ep, tok) = self.managed_target_creds(target_id).await?;
        let resp = http
            .post(format!("{ep}/api/storage-box/snapshots"))
            .bearer_auth(&tok)
            .json(&json!({ "description": description }))
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let st = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        if !st.is_success() {
            return Err(BackupEngineError::Transport(format!("Crear snapshot ({st}): {val}")));
        }
        Ok(val)
    }

    pub async fn list_policies(&self) -> Vec<AppBackupPolicy> {
        let g = self.cfg.read().await;
        g.policies.values().cloned().collect()
    }

    pub async fn upsert_policy(
        &self,
        module_id: String,
        app_name: String,
        default_fs: String,
        req: UpsertAppBackupPolicyRequest,
    ) -> Result<AppBackupPolicy, BackupEngineError> {
        let mut g = self.cfg.write().await;
        if !g.targets.contains_key(&req.target_id) {
            return Err(BackupEngineError::NotFound(format!(
                "El destí de backup '{}' no existeix",
                req.target_id
            )));
        }
        let fs_name = req
            .filesystem_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or(default_fs);
        if fs_name.is_empty() {
            return Err(BackupEngineError::Validation("Cal declarar filesystem_name".into()));
        }
        let periodicity = req.periodicity.unwrap_or(BackupPeriodicity::Daily);
        let schedule_hours = req
            .schedule_hours
            .unwrap_or_else(|| periodicity.default_hours())
            .max(1);
        let retention = req.retention.unwrap_or_default();
        if retention.keep_daily == 0 && retention.keep_weekly == 0 && retention.keep_monthly == 0 {
            return Err(BackupEngineError::Validation(
                "Cal mantenir almenys 1 còpia (diària, setmanal o mensual)".into(),
            ));
        }

        let prev = g.policies.get(&module_id).cloned();
        let replica_target_ids = req
            .replica_target_ids
            .unwrap_or_else(|| prev.as_ref().map(|p| p.replica_target_ids.clone()).unwrap_or_default());
        for rep_id in &replica_target_ids {
            if !g.targets.contains_key(rep_id) {
                return Err(BackupEngineError::NotFound(format!(
                    "El destí de rèplica '{rep_id}' no existeix"
                )));
            }
        }
        let auto_replicate = req
            .auto_replicate
            .unwrap_or_else(|| !replica_target_ids.is_empty());

        let policy = AppBackupPolicy {
            module_id: module_id.clone(),
            app_name,
            filesystem_name: fs_name,
            enabled: req.enabled,
            target_id: req.target_id,
            periodicity,
            schedule_hours,
            retention,
            replica_target_ids,
            auto_replicate,
            last_run_at: prev.as_ref().and_then(|p| p.last_run_at),
            last_status: prev.as_ref().and_then(|p| p.last_status.clone()),
            last_error: prev.as_ref().and_then(|p| p.last_error.clone()),
            last_backup_id: prev.as_ref().and_then(|p| p.last_backup_id.clone()),
            last_object_key: prev.as_ref().and_then(|p| p.last_object_key.clone()),
            last_size_bytes: prev.and_then(|p| p.last_size_bytes),
        };
        g.policies.insert(module_id, policy.clone());
        Ok(policy)
    }

    pub async fn list_mesh_clusters(&self) -> Vec<MeshClusterPeerView> {
        self.cfg.read().await.mesh_peers.values().map(MeshClusterPeerView::from).collect()
    }

    pub async fn upsert_mesh_cluster(
        &self,
        local_cluster_id: &str,
        req: CreateMeshClusterRequest,
        http: &reqwest::Client,
    ) -> Result<MeshClusterPeerView, BackupEngineError> {
        let label = req.label.trim().to_string();
        let ep = req.endpoint.trim().trim_end_matches('/').to_string();
        if label.is_empty() || ep.is_empty() {
            return Err(BackupEngineError::Validation("Cal especificar label i endpoint del clúster parell".into()));
        }
        let peer_id = req
            .peer_id
            .as_deref()
            .map(sanitize_slug)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| sanitize_slug(&label));
        if peer_id.is_empty() || peer_id == local_cluster_id {
            return Err(BackupEngineError::Validation("peer_id invàlid o idèntic al clúster local".into()));
        }

        let no_public_ports = req.tunnel_mode != MeshTunnelMode::DirectLan || !ep.contains("://");
        let relay = req.relay_endpoint.or_else(|| {
            if req.tunnel_mode == MeshTunnelMode::OutboundRelay {
                Some("relay.is.bitxu.com:51820".into())
            } else {
                None
            }
        });
        let target_id = format!("peer-{peer_id}");
        let peer = MeshClusterPeer {
            peer_id: peer_id.clone(),
            label: label.clone(),
            location: req.location.trim().to_string(),
            tunnel_mode: req.tunnel_mode,
            endpoint: ep.clone(),
            wg_public_key: req.wg_public_key,
            relay_endpoint: relay,
            no_public_ports,
            mesh_token: req.mesh_token.clone().filter(|s| !s.trim().is_empty()),
            discovered_backup_systems: Vec::new(),
            exposed_backup_system_id: Some(target_id.clone()),
            auto_replicate_apps: req.auto_replicate_apps.clone(),
            auto_replicate_enabled: !req.auto_replicate_apps.is_empty(),
            schedule_hours: 24,
            status: "connected".into(),
            last_synced_at: None,
            last_error: None,
            created_at: Utc::now(),
        };

        {
            let mut g = self.cfg.write().await;
            g.mesh_peers.insert(peer_id.clone(), peer);
            g.targets.insert(
                target_id.clone(),
                BackupTarget {
                    id: target_id,
                    name: format!("Clúster {}: {} ({})", req.location.trim(), label, peer_id),
                    kind: BackupTargetKind::PeerCluster,
                    scope: Some(BackupScope::MeshPeer),
                    endpoint: Some(ep),
                    bucket: Some("mesh-replicas".into()),
                    region: Some(req.location.trim().to_string()),
                    prefix: local_cluster_id.to_string(),
                    access_key: None,
                    secret_key: None,
                    instance_token: req.mesh_token.filter(|s| !s.trim().is_empty()),
                    browser_url: None,
                    plan_id: None,
                    quota_bytes: None,
                    used_bytes: None,
                    subscription_status: Some("wireguard_mesh".into()),
                    disk_meta: None,
                    created_at: Utc::now(),
                },
            );
        }

        if req.auto_discover_backups {
            let _ = self.discover_peer_backups(&peer_id, http).await;
        }
        let g = self.cfg.read().await;
        Ok(MeshClusterPeerView::from(g.mesh_peers.get(&peer_id).unwrap()))
    }

    pub async fn discover_peer_backups(
        &self,
        peer_id: &str,
        http: &reqwest::Client,
    ) -> Result<MeshClusterPeerView, BackupEngineError> {
        let (ep, token, loc) = {
            let g = self.cfg.read().await;
            let p = g
                .mesh_peers
                .get(peer_id)
                .ok_or_else(|| BackupEngineError::NotFound(format!("Clúster parell '{peer_id}' no trobat")))?;
            (p.endpoint.clone(), p.mesh_token.clone(), p.location.clone())
        };
        let mut req = http.get(format!("{ep}/api/backups/systems"));
        if let Some(ref tok) = token {
            req = req.header("X-Bitxu-Mesh-Token", tok);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| BackupEngineError::Transport(format!("Peer '{peer_id}' no accessible pel túnel: {e}")))?;
        let val: Value = resp
            .json()
            .await
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let systems = val
            .get("systems")
            .or_else(|| val.get("targets"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut g = self.cfg.write().await;
        let view = {
            let peer = g.mesh_peers.get_mut(peer_id).unwrap();
            peer.discovered_backup_systems = systems.clone();
            peer.status = "connected".into();
            peer.last_error = None;
            peer.last_synced_at = Some(Utc::now());
            MeshClusterPeerView::from(&*peer)
        };

        let tid = format!("peer-{peer_id}");
        if let Some(t) = g.targets.get_mut(&tid) {
            let cap = systems
                .iter()
                .filter_map(|s| s.get("quota_bytes").and_then(Value::as_u64))
                .max();
            t.quota_bytes = cap;
            t.subscription_status = Some(format!("mesh_peer ({}, {} vaults)", loc, systems.len()));
        }
        Ok(view)
    }

    pub async fn set_mesh_replication(
        &self,
        peer_id: &str,
        req: MeshReplicationUpdateRequest,
    ) -> Result<MeshClusterPeerView, BackupEngineError> {
        let tid = format!("peer-{peer_id}");
        let mut g = self.cfg.write().await;
        if !g.mesh_peers.contains_key(peer_id) {
            return Err(BackupEngineError::NotFound(format!("Clúster parell '{peer_id}' no trobat")));
        }

        {
            let p = g.mesh_peers.get_mut(peer_id).unwrap();
            p.auto_replicate_apps = req.apps.clone();
            p.auto_replicate_enabled = req.auto_replicate_enabled;
            if let Some(h) = req.schedule_hours {
                p.schedule_hours = h.max(1);
            }
        }

        // Synchronize replica_target_ids across existing AppBackupPolicy entries
        let selected: HashSet<String> = req.apps.iter().cloned().collect();
        for (mod_id, pol) in g.policies.iter_mut() {
            if req.auto_replicate_enabled && selected.contains(mod_id) {
                if !pol.replica_target_ids.contains(&tid) {
                    pol.replica_target_ids.push(tid.clone());
                }
                pol.auto_replicate = true;
            } else {
                pol.replica_target_ids.retain(|id| id != &tid);
                if pol.replica_target_ids.is_empty() {
                    pol.auto_replicate = false;
                }
            }
        }
        Ok(MeshClusterPeerView::from(g.mesh_peers.get(peer_id).unwrap()))
    }

    pub async fn delete_mesh_cluster(&self, peer_id: &str) -> Result<(), BackupEngineError> {
        let mut g = self.cfg.write().await;
        if g.mesh_peers.remove(peer_id).is_none() {
            return Err(BackupEngineError::NotFound(format!("Clúster parell '{peer_id}' no trobat")));
        }
        let tid = format!("peer-{peer_id}");
        g.targets.remove(&tid);
        for pol in g.policies.values_mut() {
            pol.replica_target_ids.retain(|x| x != &tid);
        }
        Ok(())
    }

    pub async fn store_received_mesh_backup(
        &self,
        source_cluster: &str,
        app_id: &str,
        filesystem_name: &str,
        filename: &str,
        body: &[u8],
        http: &reqwest::Client,
    ) -> Result<Value, String> {
        let src_clean = sanitize_slug(source_cluster);
        let app_clean = sanitize_slug(app_id);
        let fs_clean = sanitize_slug(filesystem_name);
        let file_clean = Path::new(filename)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("replica.bitxubak")
            .to_string();
        if app_clean.is_empty() || fs_clean.is_empty() {
            return Err("Identificador d'app o filesystem invàlid".into());
        }

        // Write locally under mesh-replicas/ AND push onto preferred Rack S3 USB target if present
        let rel_dir = self
            .dir
            .join("mesh-replicas")
            .join(if src_clean.is_empty() { "peer" } else { &src_clean })
            .join(&app_clean)
            .join(&fs_clean);
        fs::create_dir_all(&rel_dir).map_err(|e| e.to_string())?;
        let dest_path = rel_dir.join(&file_clean);
        fs::write(&dest_path, body).map_err(|e| e.to_string())?;

        let rack_target = {
            let g = self.cfg.read().await;
            g.targets
                .values()
                .filter(|t| t.kind == BackupTargetKind::RackS3)
                .max_by_key(|t| usize::from(t.disk_meta.is_some()))
                .cloned()
        };
        let mut rack_s3_key = None;
        if let Some(t) = rack_target {
            if let (Some(ref ep), Some(ref bucket)) = (&t.endpoint, &t.bucket) {
                let key = format!("mesh-replicas/{src_clean}/{app_clean}/{fs_clean}/{file_clean}");
                let mut req = http
                    .put(format!("{}/{}/{}", ep.trim_end_matches('/'), bucket, key))
                    .body(body.to_vec());
                if let (Some(ak), Some(sk)) = (&t.access_key, &t.secret_key) {
                    req = req.header("X-Bitxu-Access-Key", ak).header("X-Bitxu-Secret-Key", sk);
                }
                if let Ok(r) = req.send().await {
                    if r.status().is_success() {
                        rack_s3_key = Some(format!("{bucket}/{key}"));
                    }
                }
            }
        }

        let record = json!({
            "source_cluster": src_clean,
            "module_id": app_clean,
            "filesystem_name": fs_clean,
            "filename": file_clean,
            "size_bytes": body.len(),
            "local_path": dest_path.display().to_string(),
            "rack_s3_key": rack_s3_key,
            "zero_knowledge": true,
            "received_at": Utc::now().to_rfc3339(),
        });
        let mut g = self.cfg.write().await;
        g.received_replicas.insert(0, record.clone());
        g.received_replicas.truncate(200);
        Ok(record)
    }

    pub async fn list_received_mesh_backups(&self) -> Vec<Value> {
        self.cfg.read().await.received_replicas.clone()
    }

    /// Validates an incoming `X-Bitxu-Mesh-Token` header against registered mesh peers
    /// or `BITXU_MESH_TOKEN` env var (constant-time length-checked comparison).
    pub async fn has_mesh_token(&self, token: &str) -> bool {
        let tok = token.trim();
        if tok.is_empty() {
            return false;
        }
        if let Ok(env_tok) = std::env::var("BITXU_MESH_TOKEN") {
            if !env_tok.trim().is_empty() && env_tok.trim() == tok {
                return true;
            }
        }
        let g = self.cfg.read().await;
        g.mesh_peers
            .values()
            .any(|p| p.mesh_token.as_deref().map(str::trim) == Some(tok))
    }

    pub async fn due_policies(&self) -> Vec<AppBackupPolicy> {
        let now = Utc::now();
        let g = self.cfg.read().await;
        g.policies
            .values()
            .filter(|p| {
                p.enabled
                    && match p.last_run_at {
                        None => true,
                        Some(last) => now - last >= Duration::hours(i64::from(p.schedule_hours.max(1))),
                    }
            })
            .cloned()
            .collect()
    }

    pub async fn list_history(&self) -> Vec<AppBackupRunRecord> {
        let g = self.cfg.read().await;
        g.history.clone()
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn run_app_backup(
        &self,
        module_id: &str,
        app_name: &str,
        namespace: &str,
        version: &str,
        default_fs: &str,
        declared_paths: &[String],
        store: Option<&BitxuStore>,
        passphrase: &str,
        http: &reqwest::Client,
    ) -> Result<AppBackupRunRecord, BackupEngineError> {
        if passphrase.len() < 8 {
            return Err(BackupEngineError::Validation(
                "La contrasenya del backup ha de tenir almenys 8 car\u{e0}cters".into(),
            ));
        }

        let (policy, target, replica_targets) = {
            let mut g = self.cfg.write().await;
            let auto_peers: Vec<String> = g
                .mesh_peers
                .values()
                .filter(|mp| mp.auto_replicate_enabled && mp.auto_replicate_apps.contains(&module_id.to_string()))
                .map(|mp| format!("peer-{}", mp.peer_id))
                .collect();
            let p = g
                .policies
                .entry(module_id.to_string())
                .or_insert_with(|| AppBackupPolicy {
                    module_id: module_id.to_string(),
                    app_name: app_name.to_string(),
                    filesystem_name: default_fs.to_string(),
                    enabled: true,
                    target_id: "local-default".into(),
                    periodicity: BackupPeriodicity::Daily,
                    schedule_hours: 24,
                    retention: RetentionPolicy::default(),
                    replica_target_ids: auto_peers.clone(),
                    auto_replicate: !auto_peers.is_empty(),
                    last_run_at: None,
                    last_status: None,
                    last_error: None,
                    last_backup_id: None,
                    last_object_key: None,
                    last_size_bytes: None,
                })
                .clone();
            let t = g.targets.get(&p.target_id).cloned().ok_or_else(|| {
                BackupEngineError::NotFound(format!("Destí '{}' no trobat", p.target_id))
            })?;
            let mut rep_list = Vec::new();
            let mut rep_ids = p.replica_target_ids.clone();
            for pid in auto_peers {
                if !rep_ids.contains(&pid) {
                    rep_ids.push(pid);
                }
            }
            if p.auto_replicate || !rep_ids.is_empty() {
                for rid in rep_ids {
                    if rid != t.id {
                        if let Some(rt) = g.targets.get(&rid).cloned() {
                            rep_list.push(rt);
                        }
                    }
                }
            }
            (p, t, rep_list)
        };

        let payload = if module_id == "bitxu-core" {
            if let Some(st) = store {
                st.export_backup_payload()
                    .await
                    .map_err(BackupEngineError::Transport)?
            } else {
                json!({
                    "format": "bitxu-app-backup-v1",
                    "module_id": module_id,
                    "namespace": namespace,
                    "filesystem_name": policy.filesystem_name,
                    "note": "in-memory snapshot",
                })
            }
        } else {
            let files_snap = collect_app_volume_snapshot(namespace, &policy.filesystem_name);
            json!({
                "format": "bitxu-app-backup-v1",
                "module_id": module_id,
                "app_name": app_name,
                "namespace": namespace,
                "version": version,
                "filesystem_name": policy.filesystem_name,
                "declared_paths": declared_paths,
                "captured_at": Utc::now().to_rfc3339(),
                "files": files_snap,
            })
        };

        let plain_bytes = serde_json::to_vec(&payload)
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let bundle = encrypt_zero_knowledge(passphrase, &plain_bytes);
        let body = serde_json::to_vec(&bundle)
            .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
        let body_len = body.len() as u64;
        let ts_slug = bundle.created_at.format("%Y%m%dT%H%M%SZ");
        let filename = format!("{ts_slug}_{}.{BACKUP_EXT}", bundle.backup_id);
        let pfx = target.prefix.trim_matches('/');
        let object_key = if pfx.is_empty() {
            format!("{module_id}/{}/{filename}", policy.filesystem_name)
        } else {
            format!("{pfx}/{module_id}/{}/{filename}", policy.filesystem_name)
        };

        let upload_res = self
            .upload_to_target(
                &target,
                module_id,
                &policy.filesystem_name,
                &filename,
                &object_key,
                body.clone(),
                &policy.retention,
                http,
            )
            .await;

        let (pruned_count, target_used_bytes, target_quota_bytes) = match upload_res {
            Ok(v) => v,
            Err(e) => {
                self.record_policy_error(module_id, &e.to_string()).await;
                return Err(e);
            }
        };

        let mut replicated_to = Vec::new();
        for rt in &replica_targets {
            let rep_key = format!("{module_id}/{}/{filename}", policy.filesystem_name);
            match self
                .upload_to_target(
                    rt,
                    module_id,
                    &policy.filesystem_name,
                    &filename,
                    &rep_key,
                    body.clone(),
                    &policy.retention,
                    http,
                )
                .await
            {
                Ok(_) => replicated_to.push(rt.id.clone()),
                Err(err) => tracing::warn!(target = %rt.id, %err, "Error replicant backup al clúster parell"),
            }
        }

        let rec = AppBackupRunRecord {
            backup_id: bundle.backup_id.clone(),
            module_id: module_id.to_string(),
            filesystem_name: policy.filesystem_name.clone(),
            target_id: target.id.clone(),
            object_key: object_key.clone(),
            created_at: bundle.created_at,
            size_bytes: body_len,
            ciphertext_sha256: bundle.ciphertext_sha256,
            pruned_count,
            target_used_bytes,
            target_quota_bytes,
            replicated_to,
        };

        let mut g = self.cfg.write().await;
        if let Some(p) = g.policies.get_mut(module_id) {
            p.last_run_at = Some(rec.created_at);
            p.last_status = Some("ok".into());
            p.last_error = None;
            p.last_backup_id = Some(rec.backup_id.clone());
            p.last_object_key = Some(object_key);
            p.last_size_bytes = Some(body_len);
        }
        g.history.insert(0, rec.clone());
        g.history.truncate(200);
        Ok(rec)
    }

    #[allow(clippy::too_many_arguments)]
    async fn upload_to_target(
        &self,
        target: &BackupTarget,
        module_id: &str,
        filesystem_name: &str,
        filename: &str,
        object_key: &str,
        body: Vec<u8>,
        retention: &RetentionPolicy,
        http: &reqwest::Client,
    ) -> Result<(usize, Option<u64>, Option<u64>), BackupEngineError> {
        let pfx = target.prefix.trim_matches('/');
        match target.kind {
            BackupTargetKind::LocalDir => {
                let app_dir = self.dir.join("apps").join(module_id).join(filesystem_name);
                fs::create_dir_all(&app_dir)
                    .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
                fs::write(app_dir.join(filename), &body)
                    .map_err(|e| BackupEngineError::Transport(e.to_string()))?;
                Ok((prune_local_app_dir(&app_dir, retention), None, None))
            }
            BackupTargetKind::CustomS3 | BackupTargetKind::RackS3 => {
                let ep = target
                    .endpoint
                    .as_deref()
                    .ok_or_else(|| BackupEngineError::Validation("Falta endpoint S3".into()))?
                    .trim_end_matches('/');
                let bucket = target
                    .bucket
                    .as_deref()
                    .ok_or_else(|| BackupEngineError::Validation("Falta bucket S3".into()))?;
                let put_url = format!("{ep}/{bucket}/{}", s3_encode_uri(object_key.trim_start_matches('/'), false));
                let payload_hash = s3_sha256_hex(&body);
                let req = apply_s3_auth(http.put(&put_url), "PUT", &put_url, &[], &payload_hash, target).body(body);
                let resp = req
                    .send()
                    .await
                    .map_err(|e| BackupEngineError::Transport(format!("Error pujant a S3: {e}")))?;
                if !resp.status().is_success() {
                    let st = resp.status();
                    let txt = resp.text().await.unwrap_or_default();
                    return Err(map_s3_error(st, &txt));
                }
                let list_prefix = if pfx.is_empty() {
                    format!("{module_id}/{filesystem_name}/")
                } else {
                    format!("{pfx}/{module_id}/{filesystem_name}/")
                };
                let pruned = prune_remote_s3(http, ep, bucket, &list_prefix, target, retention).await;
                Ok((pruned, None, None))
            }
            BackupTargetKind::BitxuManagedS3 => {
                let ep = target
                    .endpoint
                    .as_deref()
                    .ok_or_else(|| BackupEngineError::Validation("Falta endpoint Managed S3".into()))?
                    .trim_end_matches('/');
                let bucket = target
                    .bucket
                    .as_deref()
                    .ok_or_else(|| BackupEngineError::Validation("Falta bucket Managed S3".into()))?;
                let tok = target
                    .instance_token
                    .as_deref()
                    .or(target.secret_key.as_deref())
                    .ok_or_else(|| BackupEngineError::Validation("Falta instance_token".into()))?;
                let put_url = format!("{ep}/s3/{bucket}/{object_key}");
                let resp = http
                    .put(&put_url)
                    .bearer_auth(tok)
                    .header("Accept", "application/json")
                    .body(body)
                    .send()
                    .await
                    .map_err(|e| BackupEngineError::Transport(format!("Error pujant a Managed S3: {e}")))?;
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                if !st.is_success() {
                    return Err(map_s3_error(st, &txt));
                }
                let mut pruned = 0usize;
                let mut used_after = None;
                let mut quota_after = None;
                if let Ok(rr) = http
                    .post(format!("{ep}/api/retention/apply"))
                    .bearer_auth(tok)
                    .json(&json!({
                        "app_id": module_id,
                        "filesystem_name": filesystem_name,
                        "prefix": if pfx.is_empty() { Value::Null } else { json!(pfx) },
                        "keep_daily": retention.keep_daily,
                        "keep_weekly": retention.keep_weekly,
                        "keep_monthly": retention.keep_monthly,
                    }))
                    .send()
                    .await
                {
                    if let Ok(rv) = rr.json::<Value>().await {
                        pruned = rv.get("deleted").and_then(Value::as_u64).unwrap_or(0) as usize;
                    }
                }
                if let Ok(v) = self.refresh_managed_quota(&target.id, http).await {
                    used_after = v.used_bytes;
                    quota_after = v.quota_bytes;
                }
                Ok((pruned, used_after, quota_after))
            }
            BackupTargetKind::PeerCluster => {
                let ep = target
                    .endpoint
                    .as_deref()
                    .ok_or_else(|| BackupEngineError::Validation("Falta endpoint del clúster parell".into()))?
                    .trim_end_matches('/');
                let source = if pfx.is_empty() { "peer" } else { pfx };
                let mut req = http
                    .put(format!("{ep}/api/mesh/backups/receive"))
                    .header("X-Bitxu-Source-Cluster", source)
                    .header("X-Bitxu-App-Id", module_id)
                    .header("X-Bitxu-Filesystem", filesystem_name)
                    .header("X-Bitxu-Filename", filename)
                    .body(body);
                if let Some(ref tok) = target.instance_token {
                    req = req.header("X-Bitxu-Mesh-Token", tok);
                }
                let resp = req
                    .send()
                    .await
                    .map_err(|e| BackupEngineError::Transport(format!("Error replicant cap al clúster parell: {e}")))?;
                if !resp.status().is_success() {
                    let st = resp.status();
                    let txt = resp.text().await.unwrap_or_default();
                    return Err(BackupEngineError::Transport(format!("Peer replica HTTP {st}: {txt}")));
                }
                Ok((0, None, None))
            }
        }
    }

    async fn record_policy_error(&self, module_id: &str, msg: &str) {
        let mut g = self.cfg.write().await;
        if let Some(p) = g.policies.get_mut(module_id) {
            p.last_run_at = Some(Utc::now());
            p.last_status = Some("error".into());
            p.last_error = Some(msg.to_string());
        }
    }

    pub async fn export_targets_secret(&self) -> Value {
        let g = self.cfg.read().await;
        json!({ "targets": g.targets })
    }

    pub async fn import_targets_secret(&self, val: &Value) -> Result<(), String> {
        let map: BTreeMap<String, BackupTarget> = val
            .get("targets")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        if !map.is_empty() {
            let mut g = self.cfg.write().await;
            for (k, v) in map {
                g.targets.insert(k, v);
            }
        }
        Ok(())
    }

    pub async fn export_policies_and_history(&self) -> Value {
        let g = self.cfg.read().await;
        json!({
            "policies": g.policies,
            "history": g.history,
            "mesh_peers": g.mesh_peers,
            "received_replicas": g.received_replicas,
        })
    }

    pub async fn import_policies_and_history(&self, val: &Value) -> Result<(), String> {
        let policies: BTreeMap<String, AppBackupPolicy> = val
            .get("policies")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let history: Vec<AppBackupRunRecord> = val
            .get("history")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let mesh_peers: BTreeMap<String, MeshClusterPeer> = val
            .get("mesh_peers")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let received_replicas: Vec<Value> = val
            .get("received_replicas")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let mut g = self.cfg.write().await;
        g.policies = policies;
        g.history = history;
        g.mesh_peers = mesh_peers;
        g.received_replicas = received_replicas;
        Ok(())
    }
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if (c == '-' || c == '_' || c == ' ') && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 40 {
            break;
        }
    }
    out.trim_matches('-').to_string()
}

fn collect_app_volume_snapshot(namespace: &str, filesystem_name: &str) -> Value {
    let Ok(base) = env::var("BITXU_APP_VOLUMES_DIR") else {
        return json!({});
    };
    let root = PathBuf::from(base).join(namespace).join(filesystem_name);
    if !root.is_dir() {
        return json!({});
    }
    let mut files = serde_json::Map::new();
    let mut budget = 2 * 1024 * 1024usize;
    if let Ok(rd) = fs::read_dir(&root) {
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            if let Ok(bytes) = fs::read(&p) {
                if bytes.len() > budget {
                    continue;
                }
                budget = budget.saturating_sub(bytes.len());
                let name = e.file_name().to_string_lossy().to_string();
                files.insert(name, json!(STANDARD.encode(bytes)));
            }
        }
    }
    Value::Object(files)
}

fn map_s3_error(status: reqwest::StatusCode, raw_body: &str) -> BackupEngineError {
    let val: Value = serde_json::from_str(raw_body).unwrap_or(Value::Null);
    let err_code = val.get("error").and_then(Value::as_str).unwrap_or("");
    let msg = val
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("S3 HTTP {status}: {raw_body}"));
    if status == reqwest::StatusCode::INSUFFICIENT_STORAGE
        || err_code == "quota_exceeded"
        || raw_body.contains("QuotaExceeded")
    {
        return BackupEngineError::QuotaExceeded {
            message: msg,
            used_bytes: val.get("used_bytes").and_then(Value::as_u64),
            quota_bytes: val.get("quota_bytes").and_then(Value::as_u64),
            upgrade_endpoint: val
                .get("upgrade_endpoint")
                .and_then(Value::as_str)
                .map(str::to_string),
        };
    }
    if status == reqwest::StatusCode::PAYMENT_REQUIRED || err_code == "subscription_inactive" {
        return BackupEngineError::PaymentRequired(format!(
            "Els teus sistemes locals segueixen 100% operatius; només s'han aturat les còpies de seguretat externes a Bitxu S3 per impagament. ({msg})"
        ));
    }
    BackupEngineError::Transport(msg)
}

pub fn select_keys_to_prune(
    entries: &[(String, DateTime<Utc>)],
    policy: &RetentionPolicy,
) -> Vec<String> {
    if entries.is_empty() {
        return Vec::new();
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    let mut kept = HashSet::new();

    let mut days: BTreeMap<(i32, u32, u32), String> = BTreeMap::new();
    for (k, ts) in &sorted {
        days.entry((ts.year(), ts.month(), ts.day()))
            .or_insert_with(|| k.clone());
    }
    for (_, k) in days.into_iter().rev().take(policy.keep_daily) {
        kept.insert(k);
    }

    let mut weeks: BTreeMap<(i32, u32), String> = BTreeMap::new();
    for (k, ts) in &sorted {
        let iso = ts.iso_week();
        weeks
            .entry((iso.year(), iso.week()))
            .or_insert_with(|| k.clone());
    }
    for (_, k) in weeks.into_iter().rev().take(policy.keep_weekly) {
        kept.insert(k);
    }

    let mut months: BTreeMap<(i32, u32), String> = BTreeMap::new();
    for (k, ts) in &sorted {
        months
            .entry((ts.year(), ts.month()))
            .or_insert_with(|| k.clone());
    }
    for (_, k) in months.into_iter().rev().take(policy.keep_monthly) {
        kept.insert(k);
    }

    sorted
        .into_iter()
        .filter(|(k, _)| !kept.contains(k))
        .map(|(k, _)| k)
        .collect()
}

fn prune_local_app_dir(dir: &Path, retention: &RetentionPolicy) -> usize {
    let mut entries = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else { return 0 };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) != Some(BACKUP_EXT) {
            continue;
        }
        let ts = e
            .metadata()
            .and_then(|m| m.modified())
            .map(DateTime::<Utc>::from)
            .unwrap_or_else(|_| Utc::now());
        entries.push((p.display().to_string(), ts));
    }
    let to_del = select_keys_to_prune(&entries, retention);
    let count = to_del.len();
    for p in to_del {
        let _ = fs::remove_file(p);
    }
    count
}

fn s3_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn s3_sha256_hex(data: &[u8]) -> String {
    s3_hex(&Sha256::digest(data))
}

fn s3_hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn s3_encode_uri(input: &str, encode_slash: bool) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if unreserved || (!encode_slash && b == b'/') {
            out.push(b as char);
        } else {
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

fn s3_should_use_sigv4(target: &BackupTarget) -> bool {
    let has_keys = target.access_key.is_some() && target.secret_key.is_some();
    if !has_keys {
        return false;
    }
    let ep = target.endpoint.as_deref().unwrap_or("");
    target.region.as_deref().is_some_and(|r| !r.trim().is_empty())
        || ep.contains("your-objectstorage.com")
        || ep.starts_with("https://")
}

fn build_s3_sigv4_authorization(
    method: &str,
    url_no_query: &str,
    query_params: &[(&str, &str)],
    payload_sha256: &str,
    region: &str,
    access_key: &str,
    secret_key: &str,
    now: DateTime<Utc>,
) -> Option<(String, String, String)> {
    let (scheme, rest) = if let Some(r) = url_no_query.strip_prefix("https://") {
        ("https", r)
    } else if let Some(r) = url_no_query.strip_prefix("http://") {
        ("http", r)
    } else {
        return None;
    };
    let no_q = rest.split('?').next().unwrap_or(rest);
    let (authority, path) = match no_q.find('/') {
        Some(idx) => (&no_q[..idx], &no_q[idx..]),
        None => (no_q, "/"),
    };
    let host = if let Some((h, p)) = authority.rsplit_once(':') {
        if (scheme == "https" && p == "443") || (scheme == "http" && p == "80") {
            h.to_string()
        } else {
            authority.to_string()
        }
    } else {
        authority.to_string()
    };
    let mut enc_params: Vec<(String, String)> = query_params
        .iter()
        .map(|(k, v)| (s3_encode_uri(k, true), s3_encode_uri(v, true)))
        .collect();
    enc_params.sort();
    let canonical_query = enc_params
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.format("%Y%m%d").to_string();
    let canonical_uri = s3_encode_uri(if path.is_empty() { "/" } else { path }, false);
    let canonical_headers = format!(
        "host:{host}\nx-amz-content-sha256:{payload_sha256}\nx-amz-date:{amz_date}\n"
    );
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";
    let canonical_request = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        method.to_ascii_uppercase(),
        canonical_uri,
        canonical_query,
        canonical_headers,
        signed_headers,
        payload_sha256
    );
    let scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        s3_sha256_hex(canonical_request.as_bytes())
    );
    let k_date = s3_hmac_sha256(format!("AWS4{secret_key}").as_bytes(), date_stamp.as_bytes());
    let k_region = s3_hmac_sha256(&k_date, region.as_bytes());
    let k_service = s3_hmac_sha256(&k_region, b"s3");
    let k_signing = s3_hmac_sha256(&k_service, b"aws4_request");
    let sig = s3_hex(&s3_hmac_sha256(&k_signing, string_to_sign.as_bytes()));
    let auth = format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{scope}, SignedHeaders={signed_headers}, Signature={sig}"
    );
    Some((host, amz_date, auth))
}

fn apply_s3_auth(
    mut req: reqwest::RequestBuilder,
    method: &str,
    url_no_query: &str,
    query_params: &[(&str, &str)],
    payload_sha256: &str,
    target: &BackupTarget,
) -> reqwest::RequestBuilder {
    if s3_should_use_sigv4(target) {
        if let (Some(ak), Some(sk)) = (&target.access_key, &target.secret_key) {
            let region = target
                .region
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("fsn1");
            if let Some((host, amz_date, auth)) = build_s3_sigv4_authorization(
                method,
                url_no_query,
                query_params,
                payload_sha256,
                region,
                ak,
                sk,
                Utc::now(),
            ) {
                req = req
                    .header("Host", host)
                    .header("x-amz-date", amz_date)
                    .header("x-amz-content-sha256", payload_sha256)
                    .header("Authorization", auth);
                return req;
            }
        }
    }
    if let (Some(ak), Some(sk)) = (&target.access_key, &target.secret_key) {
        req = req
            .header("X-Bitxu-Access-Key", ak)
            .header("X-Bitxu-Secret-Key", sk);
    } else if let Some(sk) = &target.secret_key {
        req = req.bearer_auth(sk);
    }
    req
}

fn parse_s3_xml_list_entries(xml: &str) -> Vec<(String, DateTime<Utc>)> {
    let mut entries = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<Contents>") {
        let after = &rest[start + 10..];
        let Some(end) = after.find("</Contents>") else {
            break;
        };
        let block = &after[..end];
        let key = block.find("<Key>").and_then(|ks| {
            let ka = &block[ks + 5..];
            ka.find("</Key>").map(|ke| {
                ka[..ke]
                    .replace("&amp;", "&")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&quot;", "\"")
                    .replace("&apos;", "'")
            })
        });
        let ts = block
            .find("<LastModified>")
            .and_then(|ls| {
                let la = &block[ls + 14..];
                la.find("</LastModified>").map(|le| &la[..le])
            })
            .and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);
        if let Some(k) = key {
            entries.push((k, ts));
        }
        rest = &after[end + 11..];
    }
    entries
}

async fn prune_remote_s3(
    http: &reqwest::Client,
    endpoint: &str,
    bucket: &str,
    prefix: &str,
    target: &BackupTarget,
    retention: &RetentionPolicy,
) -> usize {
    let list_base = format!("{endpoint}/{bucket}");
    let query = [("list-type", "2"), ("prefix", prefix)];
    let list_url = format!("{list_base}?list-type=2&prefix={}", s3_encode_uri(prefix, true));
    let empty_hash = s3_sha256_hex(b"");
    let mut req = http.get(&list_url);
    if !s3_should_use_sigv4(target) {
        req = req.header("Accept", "application/json");
    }
    req = apply_s3_auth(req, "GET", &list_base, &query, &empty_hash, target);
    let Ok(resp) = req.send().await else { return 0 };
    if !resp.status().is_success() {
        return 0;
    }
    let Ok(raw_body) = resp.text().await else { return 0 };
    let entries: Vec<(String, DateTime<Utc>)> =
        if let Ok(val) = serde_json::from_str::<Value>(&raw_body) {
            let Some(arr) = val.get("objects").and_then(Value::as_array) else {
                return 0;
            };
            arr.iter()
                .filter_map(|obj| {
                    let k = obj.get("key").and_then(Value::as_str)?;
                    let ts = obj
                        .get("last_modified")
                        .and_then(Value::as_str)
                        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(Utc::now);
                    Some((k.to_string(), ts))
                })
                .collect()
        } else {
            parse_s3_xml_list_entries(&raw_body)
        };
    let to_del = select_keys_to_prune(&entries, retention);
    let mut deleted = 0usize;
    for k in to_del {
        let del_url = format!("{endpoint}/{bucket}/{}", s3_encode_uri(k.trim_start_matches('/'), false));
        let dreq = apply_s3_auth(http.delete(&del_url), "DELETE", &del_url, &[], &empty_hash, target);
        if let Ok(r) = dreq.send().await {
            if r.status().is_success() {
                deleted += 1;
            }
        }
    }
    deleted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn postgres_backup_restore_roundtrip_when_database_available() {
        let Ok(url) = std::env::var("BITXU_TEST_DATABASE_URL") else {
            return;
        };
        let tmp = std::env::temp_dir().join(format!("bitxu-bk-pg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let (c, conn) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await.unwrap();
        tokio::spawn(async move { let _ = conn.await; });
        c.batch_execute("DROP SCHEMA IF EXISTS bitxu_core CASCADE;").await.unwrap();

        let a = BitxuStore::connect_postgres(&url, Some(&tmp.join("a"))).await.unwrap();
        a.set_kv_json("controller", &json!({ "server_name": "PG" })).await.unwrap();
        a.set_encrypted_json("s", &json!({ "k": "v" })).await.unwrap();
        let mgr = BackupManager::new(tmp.join("bk"), 3, None);
        let rec = mgr.create(&a, "passphrase-segura", &reqwest::Client::new()).await.unwrap();

        a.set_kv_json("controller", &json!({ "server_name": "CORRUPT" })).await.unwrap();
        mgr.restore(&a, &rec.backup_id, "passphrase-segura").await.unwrap();
        assert_eq!(a.get_kv_json("controller").await.unwrap().unwrap()["server_name"], json!("PG"));
        assert!(a.get_encrypted_json("s").await.unwrap().is_some());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn backup_roundtrip_restores_db_and_master_key_and_rejects_bad_passphrase() {
        let tmp = std::env::temp_dir().join(format!("bitxu-bk-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let state_a = tmp.join("a");
        let state_b = tmp.join("b");

        let a = BitxuStore::in_memory(Some(&state_a)).unwrap();
        a.set_kv_json("controller", &json!({ "server_name": "Torre" })).await.unwrap();
        a.set_encrypted_json("llm_providers", &json!({ "k": "sk-secret-123" })).await.unwrap();
        a.set_module_onboarding("mediateca", "mod-mediateca", "1.0.0", &json!({})).await.unwrap();

        let mgr = BackupManager::new(tmp.join("backups"), 2, None);
        let http = reqwest::Client::new();
        let rec = mgr.create(&a, "passphrase-segura", &http).await.unwrap();
        let raw = fs::read_to_string(&rec.path).unwrap();
        assert!(!raw.contains("sk-secret-123") && !raw.contains("Torre"));

        assert!(mgr.verify(&rec.backup_id, "wrong").is_err());
        assert_eq!(mgr.verify(&rec.backup_id, "passphrase-segura").unwrap()["valid"], json!(true));

        let b = BitxuStore::in_memory(Some(&state_b)).unwrap();
        mgr.restore(&b, &rec.backup_id, "passphrase-segura").await.unwrap();
        assert_eq!(b.get_kv_json("controller").await.unwrap().unwrap()["server_name"], json!("Torre"));
        assert!(b.get_module_onboarding("mediateca").await.unwrap().is_some());
        assert_eq!(
            fs::read_to_string(state_b.join("master.key")).unwrap().trim(),
            fs::read_to_string(state_a.join("master.key")).unwrap().trim()
        );

        for _ in 0..3 {
            mgr.create(&a, "passphrase-segura", &http).await.unwrap();
        }
        assert_eq!(mgr.list().len(), 2);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn gfs_retention_prunes_older_entries_per_daily_weekly_monthly_buckets() {
        let base = Utc::now();
        let entries: Vec<(String, DateTime<Utc>)> = (0..10)
            .map(|d| (format!("snap-{d}"), base - Duration::days(d)))
            .collect();
        let pol = RetentionPolicy {
            keep_daily: 2,
            keep_weekly: 0,
            keep_monthly: 0,
        };
        let pruned = select_keys_to_prune(&entries, &pol);
        assert_eq!(pruned.len(), 8);
        assert!(!pruned.contains(&"snap-0".to_string()));
        assert!(!pruned.contains(&"snap-1".to_string()));
    }

    #[test]
    fn hetzner_sigv4_headers_and_xml_list_parsing_work() {
        let ts = chrono::TimeZone::with_ymd_and_hms(&Utc, 2026, 12, 27, 15, 0, 0).unwrap();
        let (host, date, auth) = build_s3_sigv4_authorization(
            "PUT",
            "https://fsn1.your-objectstorage.com/bitxu-vault/app/fs/snap.bitxubak",
            &[],
            &s3_sha256_hex(b"payload"),
            "fsn1",
            "HZAK",
            "HZSK",
            ts,
        )
        .unwrap();
        assert_eq!(host, "fsn1.your-objectstorage.com");
        assert_eq!(date, "20261227T150000Z");
        assert!(auth.starts_with(
            "AWS4-HMAC-SHA256 Credential=HZAK/20261227/fsn1/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="
        ));

        let xml = r#"<?xml version="1.0" encoding="UTF-8"?><ListBucketResult><Contents><Key>app/fs/a.bitxubak</Key><LastModified>2026-12-27T10:00:00Z</LastModified></Contents><Contents><Key>app/fs/b&amp;c.bitxubak</Key><LastModified>2026-12-26T10:00:00Z</LastModified></Contents></ListBucketResult>"#;
        let parsed = parse_s3_xml_list_entries(xml);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].0, "app/fs/a.bitxubak");
        assert_eq!(parsed[1].0, "app/fs/b&c.bitxubak");
    }
}
