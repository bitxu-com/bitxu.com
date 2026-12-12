use crate::identity::{BitxuUser, CreateUserRequest, IdentityDirectory, IdentityError};
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{DateTime, Utc};
use rand::rngs::OsRng;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

pub struct BitxuStore {
    conn: Mutex<Connection>,
    master_key: [u8; 32],
}

impl BitxuStore {
    pub fn open(db_path: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("No s'ha pogut crear directori '{}': {e}", parent.display()))?;
            }
        }
        let master_key = load_or_create_master_key(Some(db_path))?;
        let conn = Connection::open(db_path)
            .map_err(|e| format!("No s'ha pogut obrir SQLite '{}': {e}", db_path.display()))?;
        let store = Self {
            conn: Mutex::new(conn),
            master_key,
        };
        store.init_schema()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let master_key = load_or_create_master_key(None)?;
        let conn = Connection::open_in_memory()
            .map_err(|e| format!("No s'ha pogut obrir SQLite en memòria: {e}"))?;
        let store = Self {
            conn: Mutex::new(conn),
            master_key,
        };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS kv_state (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS encrypted_secrets (
                key TEXT PRIMARY KEY,
                ciphertext_b64 TEXT NOT NULL,
                nonce_b64 TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS local_users (
                id TEXT PRIMARY KEY,
                username TEXT UNIQUE NOT NULL,
                email TEXT UNIQUE NOT NULL,
                display_name TEXT NOT NULL,
                role TEXT NOT NULL,
                password_hash TEXT NOT NULL,
                modules_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| format!("Error inicialitzant esquema SQLite: {e}"))?;
        Ok(())
    }

    pub fn set_kv_json(&self, key: &str, value: &Value) -> Result<(), String> {
        let json_str = serde_json::to_string(value).map_err(|e| e.to_string())?;
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO kv_state (key, value_json, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![key, json_str, now],
        )
        .map_err(|e| format!("Error desant kv_state '{key}': {e}"))?;
        Ok(())
    }

    pub fn get_kv_json(&self, key: &str) -> Result<Option<Value>, String> {
        let conn = self.conn.lock().unwrap();
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM kv_state WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| format!("Error llegint kv_state '{key}': {e}"))?;
        raw.map(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            .transpose()
    }

    pub fn set_encrypted_json(&self, key: &str, value: &Value) -> Result<(), String> {
        let plain = serde_json::to_vec(value).map_err(|e| e.to_string())?;
        let cipher = Aes256Gcm::new_from_slice(&self.master_key)
            .map_err(|e| format!("Clau mestra invàlida: {e}"))?;
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plain.as_slice())
            .map_err(|e| format!("Error xifrant secret '{key}': {e}"))?;

        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO encrypted_secrets (key, ciphertext_b64, nonce_b64, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(key) DO UPDATE SET ciphertext_b64 = excluded.ciphertext_b64, nonce_b64 = excluded.nonce_b64, updated_at = excluded.updated_at",
            params![
                key,
                STANDARD.encode(&ciphertext),
                STANDARD.encode(nonce_bytes),
                now
            ],
        )
        .map_err(|e| format!("Error desant secret xifrat '{key}': {e}"))?;
        Ok(())
    }

    pub fn get_encrypted_json(&self, key: &str) -> Result<Option<Value>, String> {
        let conn = self.conn.lock().unwrap();
        let row: Option<(String, String)> = conn
            .query_row(
                "SELECT ciphertext_b64, nonce_b64 FROM encrypted_secrets WHERE key = ?1",
                params![key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| format!("Error llegint secret '{key}': {e}"))?;
        drop(conn);

        let Some((ct_b64, nonce_b64)) = row else {
            return Ok(None);
        };
        let ct = STANDARD
            .decode(ct_b64.as_bytes())
            .map_err(|e| format!("Ciphertext base64 invàlid: {e}"))?;
        let nonce_bytes = STANDARD
            .decode(nonce_b64.as_bytes())
            .map_err(|e| format!("Nonce base64 invàlid: {e}"))?;
        if nonce_bytes.len() != 12 {
            return Err("Longitud de nonce AES-GCM invàlida".into());
        }
        let cipher = Aes256Gcm::new_from_slice(&self.master_key)
            .map_err(|e| format!("Clau mestra invàlida: {e}"))?;
        let plain = cipher
            .decrypt(Nonce::from_slice(&nonce_bytes), ct.as_slice())
            .map_err(|_| format!("Error desxifrant secret '{key}': clau incorrecta o dades corruptes"))?;
        let val = serde_json::from_slice(&plain).map_err(|e| e.to_string())?;
        Ok(Some(val))
    }

    pub fn get_or_create_jwt_secret(&self) -> Result<Vec<u8>, String> {
        if let Ok(env_secret) = env::var("BITXU_JWT_SECRET") {
            let trimmed = env_secret.trim();
            if !trimmed.is_empty() {
                return Ok(Sha256::digest(trimmed.as_bytes()).to_vec());
            }
        }
        if let Some(val) = self.get_encrypted_json("jwt_secret")? {
            if let Some(b64) = val.get("secret_b64").and_then(Value::as_str) {
                return STANDARD
                    .decode(b64.as_bytes())
                    .map_err(|e| format!("JWT secret corrupte: {e}"));
            }
        }
        let mut raw = [0u8; 32];
        OsRng.fill_bytes(&mut raw);
        let b64 = STANDARD.encode(raw);
        self.set_encrypted_json("jwt_secret", &serde_json::json!({ "secret_b64": b64 }))?;
        Ok(raw.to_vec())
    }
}

fn load_or_create_master_key(db_path: Option<&Path>) -> Result<[u8; 32], String> {
    if let Ok(env_key) = env::var("BITXU_MASTER_KEY") {
        let trimmed = env_key.trim();
        if !trimmed.is_empty() {
            let digest = Sha256::digest(trimmed.as_bytes());
            let mut key = [0u8; 32];
            key.copy_from_slice(&digest);
            return Ok(key);
        }
    }

    if let Some(path) = db_path {
        let key_path = path.with_extension("master.key");
        if key_path.exists() {
            let b64 = fs::read_to_string(&key_path)
                .map_err(|e| format!("Error llegint '{}': {e}", key_path.display()))?;
            let bytes = STANDARD
                .decode(b64.trim().as_bytes())
                .map_err(|e| format!("master.key base64 invàlid: {e}"))?;
            if bytes.len() != 32 {
                return Err("master.key no té 32 bytes".into());
            }
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            return Ok(key);
        }
        let mut key = [0u8; 32];
        OsRng.fill_bytes(&mut key);
        let encoded = STANDARD.encode(key);
        fs::write(&key_path, encoded)
            .map_err(|e| format!("Error escrivint '{}': {e}", key_path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
        }
        return Ok(key);
    }

    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    Ok(key)
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

pub fn hash_password_salted(password: &str) -> String {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    let mut acc = Sha256::new();
    acc.update(salt);
    acc.update(password.as_bytes());
    let mut digest = acc.finalize().to_vec();
    for _ in 0..2000 {
        let mut h = Sha256::new();
        h.update(salt);
        h.update(&digest);
        digest = h.finalize().to_vec();
    }
    format!("{}${}", STANDARD.encode(salt), hex_encode(&digest))
}

pub fn verify_password_salted(password: &str, stored: &str) -> bool {
    let Some((salt_b64, expected_hex)) = stored.split_once('$') else {
        return false;
    };
    let Ok(salt) = STANDARD.decode(salt_b64.as_bytes()) else {
        return false;
    };
    let mut acc = Sha256::new();
    acc.update(&salt);
    acc.update(password.as_bytes());
    let mut digest = acc.finalize().to_vec();
    for _ in 0..2000 {
        let mut h = Sha256::new();
        h.update(&salt);
        h.update(&digest);
        digest = h.finalize().to_vec();
    }
    let actual_hex = hex_encode(&digest);
    if actual_hex.len() != expected_hex.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in actual_hex.bytes().zip(expected_hex.bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}

pub struct SqliteIdentityDirectory {
    store: Arc<BitxuStore>,
}

impl SqliteIdentityDirectory {
    pub fn new(store: Arc<BitxuStore>) -> Result<Self, String> {
        let dir = Self { store };
        dir.ensure_default_admin()?;
        Ok(dir)
    }

    fn ensure_default_admin(&self) -> Result<(), String> {
        let conn = self.store.conn.lock().unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM local_users", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count == 0 {
            let now = Utc::now().to_rfc3339();
            let pwd = env::var("BITXU_ADMIN_INITIAL_PASSWORD")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "bitxu-dev-admin".into());
            let hash = hash_password_salted(&pwd);
            conn.execute(
                "INSERT INTO local_users (id, username, email, display_name, role, password_hash, modules_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    "admin",
                    "admin",
                    "admin@bitxu.home",
                    "Administrador Bitxu",
                    "admin",
                    hash,
                    "[\"*\"]",
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[async_trait]
impl IdentityDirectory for SqliteIdentityDirectory {
    fn backend_name(&self) -> &'static str {
        "sqlite"
    }

    async fn list_users(&self) -> Result<Vec<BitxuUser>, IdentityError> {
        let conn = self.store.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, username, email, display_name, role, modules_json, created_at
                 FROM local_users ORDER BY created_at ASC",
            )
            .map_err(|e| IdentityError::Backend(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| {
                let modules_str: String = r.get(5)?;
                let created_str: String = r.get(6)?;
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    modules_str,
                    created_str,
                ))
            })
            .map_err(|e| IdentityError::Backend(e.to_string()))?;

        let mut users = Vec::new();
        for row in rows {
            let (id, username, email, display_name, role, modules_str, created_str) =
                row.map_err(|e| IdentityError::Backend(e.to_string()))?;
            let modules: Vec<String> =
                serde_json::from_str(&modules_str).unwrap_or_else(|_| vec!["*".into()]);
            let created_at = DateTime::parse_from_rfc3339(&created_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            users.push(BitxuUser {
                id,
                username,
                email,
                display_name,
                role,
                modules,
                created_at,
            });
        }
        Ok(users)
    }

    async fn create_user(&self, req: CreateUserRequest) -> Result<BitxuUser, IdentityError> {
        let username = req.username.trim().to_lowercase();
        let email = req.email.trim().to_lowercase();
        let display_name = req.display_name.trim().to_string();
        if username.is_empty()
            || !username
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return Err(IdentityError::InvalidInput(
                "username ha de ser un identificador vàlid en minúscules".into(),
            ));
        }
        if !email.contains('@') {
            return Err(IdentityError::InvalidInput(
                "cal indicar un correu electrònic vàlid".into(),
            ));
        }
        if display_name.is_empty() {
            return Err(IdentityError::InvalidInput(
                "display_name no pot ser buit".into(),
            ));
        }
        if req.role != "admin" && req.role != "member" {
            return Err(IdentityError::InvalidInput(
                "role ha de ser 'admin' o 'member'".into(),
            ));
        }

        let modules = if req.modules.is_empty() {
            vec!["*".into()]
        } else {
            req.modules
        };
        let modules_json = serde_json::to_string(&modules).unwrap();
        let created_at = Utc::now();
        let pwd = req
            .password
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "bitxu-member-temp".into());
        let password_hash = hash_password_salted(&pwd);

        let conn = self.store.conn.lock().unwrap();
        let exists: Option<String> = conn
            .query_row(
                "SELECT id FROM local_users WHERE username = ?1 OR email = ?2",
                params![username, email],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| IdentityError::Backend(e.to_string()))?;
        if exists.is_some() {
            return Err(IdentityError::Conflict(format!(
                "Ja existeix un usuari amb username '{username}' o correu '{email}'"
            )));
        }

        conn.execute(
            "INSERT INTO local_users (id, username, email, display_name, role, password_hash, modules_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                username,
                username,
                email,
                display_name,
                req.role,
                password_hash,
                modules_json,
                created_at.to_rfc3339()
            ],
        )
        .map_err(|e| IdentityError::Backend(e.to_string()))?;

        Ok(BitxuUser {
            id: username.clone(),
            username,
            email,
            display_name,
            role: req.role,
            modules,
            created_at,
        })
    }

    async fn delete_user(&self, id: &str) -> Result<(), IdentityError> {
        if id == "admin" {
            return Err(IdentityError::Conflict(
                "No es pot eliminar el compte administrador principal".into(),
            ));
        }
        let conn = self.store.conn.lock().unwrap();
        let changed = conn
            .execute("DELETE FROM local_users WHERE id = ?1", params![id])
            .map_err(|e| IdentityError::Backend(e.to_string()))?;
        if changed == 0 {
            return Err(IdentityError::NotFound(id.into()));
        }
        Ok(())
    }

    async fn set_user_password(
        &self,
        username: &str,
        password: &str,
    ) -> Result<(), IdentityError> {
        let key = username.trim().to_lowercase();
        let hash = hash_password_salted(password);
        let conn = self.store.conn.lock().unwrap();
        let changed = conn
            .execute(
                "UPDATE local_users SET password_hash = ?1 WHERE username = ?2",
                params![hash, key],
            )
            .map_err(|e| IdentityError::Backend(e.to_string()))?;
        if changed == 0 {
            return Err(IdentityError::NotFound(key));
        }
        Ok(())
    }

    async fn verify_credentials(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Option<BitxuUser>, IdentityError> {
        let key = username.trim().to_lowercase();
        let conn = self.store.conn.lock().unwrap();
        let row: Option<(String, String, String, String, String, String, String, String)> = conn
            .query_row(
                "SELECT id, username, email, display_name, role, password_hash, modules_json, created_at
                 FROM local_users WHERE username = ?1",
                params![key],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| IdentityError::Backend(e.to_string()))?;
        let Some((id, uname, email, display_name, role, hash, modules_str, created_str)) = row
        else {
            return Ok(None);
        };
        if !verify_password_salted(password, &hash) {
            return Ok(None);
        }
        let modules: Vec<String> =
            serde_json::from_str(&modules_str).unwrap_or_else(|_| vec!["*".into()]);
        let created_at = DateTime::parse_from_rfc3339(&created_str)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());
        Ok(Some(BitxuUser {
            id,
            username: uname,
            email,
            display_name,
            role,
            modules,
            created_at,
        }))
    }
}
