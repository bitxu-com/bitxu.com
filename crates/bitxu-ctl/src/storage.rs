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
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio_postgres::{Client, NoTls};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalUserRow {
    pub id: String,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
    pub password_hash: String,
    pub modules: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleOnboardingRecord {
    pub module_id: String,
    pub namespace: String,
    pub version: String,
    pub config_summary: Value,
    pub completed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerBootstrapSentinel {
    pub controller_id: String,
    pub server_name: String,
    pub local_domain: String,
    pub wifi_ssid: Option<String>,
    pub admin_username: String,
    pub completed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleOnboardingSentinel {
    pub module_id: String,
    pub namespace: String,
    pub version: String,
    pub completed_at: DateTime<Utc>,
    pub onboarding_pod_stopped: bool,
    pub config_summary: Value,
}

fn atomic_write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "No s'ha pogut crear directori '{}': {e}",
                    parent.display()
                )
            })?;
        }
    }
    let tmp = path.with_extension("json.tmp");
    let raw = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(&tmp, raw)
        .map_err(|e| format!("Error escrivint fitxer temporal '{}': {e}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp, path)
        .map_err(|e| format!("Error renombrant '{}' -> '{}': {e}", tmp.display(), path.display()))
}

pub fn server_bootstrap_sentinel_path(state_dir: &Path) -> PathBuf {
    state_dir.join("server-bootstrap.done.json")
}

pub fn module_onboarding_sentinel_path(state_dir: &Path, namespace: &str) -> PathBuf {
    state_dir
        .join("onboarding")
        .join(format!("{namespace}.done.json"))
}

pub fn write_server_bootstrap_sentinel(
    state_dir: &Path,
    sentinel: &ServerBootstrapSentinel,
) -> Result<PathBuf, String> {
    let path = server_bootstrap_sentinel_path(state_dir);
    atomic_write_json(&path, sentinel)?;
    Ok(path)
}

pub fn read_server_bootstrap_sentinel(state_dir: &Path) -> Option<ServerBootstrapSentinel> {
    let path = server_bootstrap_sentinel_path(state_dir);
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn has_server_bootstrap_sentinel(state_dir: &Path) -> bool {
    server_bootstrap_sentinel_path(state_dir).is_file()
}

pub fn write_module_onboarding_sentinel(
    state_dir: &Path,
    sentinel: &ModuleOnboardingSentinel,
) -> Result<PathBuf, String> {
    let path = module_onboarding_sentinel_path(state_dir, &sentinel.namespace);
    atomic_write_json(&path, sentinel)?;
    Ok(path)
}

pub fn read_module_onboarding_sentinel(
    state_dir: &Path,
    namespace: &str,
) -> Option<ModuleOnboardingSentinel> {
    let path = module_onboarding_sentinel_path(state_dir, namespace);
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn has_module_onboarding_sentinel(state_dir: &Path, namespace: &str) -> bool {
    module_onboarding_sentinel_path(state_dir, namespace).is_file()
}

#[async_trait]
pub trait StateStoreBackend: Send + Sync {
    fn backend_name(&self) -> &'static str;
    async fn set_kv_json(&self, key: &str, value: &Value) -> Result<(), String>;
    async fn get_kv_json(&self, key: &str) -> Result<Option<Value>, String>;
    async fn set_encrypted_raw(
        &self,
        key: &str,
        ciphertext_b64: &str,
        nonce_b64: &str,
    ) -> Result<(), String>;
    async fn get_encrypted_raw(&self, key: &str) -> Result<Option<(String, String)>, String>;
    async fn set_module_onboarding(
        &self,
        record: &ModuleOnboardingRecord,
    ) -> Result<(), String>;
    async fn get_module_onboarding(
        &self,
        module_id: &str,
    ) -> Result<Option<ModuleOnboardingRecord>, String>;
    async fn list_module_onboardings(&self) -> Result<Vec<ModuleOnboardingRecord>, String>;
    async fn count_users(&self) -> Result<usize, String>;
    async fn list_users(&self) -> Result<Vec<LocalUserRow>, String>;
    async fn find_user_by_username_or_email(
        &self,
        username: &str,
        email: &str,
    ) -> Result<Option<LocalUserRow>, String>;
    async fn find_user_by_username(&self, username: &str) -> Result<Option<LocalUserRow>, String>;
    async fn insert_user(&self, user: &LocalUserRow) -> Result<(), String>;
    async fn delete_user(&self, id: &str) -> Result<bool, String>;
    async fn update_user_password(
        &self,
        username: &str,
        password_hash: &str,
    ) -> Result<bool, String>;
    async fn list_kv(&self) -> Result<Vec<(String, Value)>, String>;
    async fn list_secrets_raw(&self) -> Result<Vec<(String, String, String)>, String>;
    async fn clear_all(&self) -> Result<(), String>;

    async fn dump_all(&self) -> Result<Value, String> {
        let kv: BTreeMap<String, Value> = self.list_kv().await?.into_iter().collect();
        let secrets: Vec<Value> = self
            .list_secrets_raw()
            .await?
            .into_iter()
            .map(|(k, c, n)| serde_json::json!({ "key": k, "ciphertext_b64": c, "nonce_b64": n }))
            .collect();
        Ok(serde_json::json!({
            "kv": kv,
            "secrets": secrets,
            "users": self.list_users().await?,
            "onboardings": self.list_module_onboardings().await?,
        }))
    }

    async fn restore_all(&self, dump: &Value) -> Result<(), String> {
        let kv: BTreeMap<String, Value> =
            serde_json::from_value(dump.get("kv").cloned().unwrap_or(Value::Null))
                .map_err(|e| format!("kv invàlid al backup: {e}"))?;
        let secrets: Vec<Value> =
            serde_json::from_value(dump.get("secrets").cloned().unwrap_or(Value::Null))
                .map_err(|e| format!("secrets invàlids al backup: {e}"))?;
        let users: Vec<LocalUserRow> =
            serde_json::from_value(dump.get("users").cloned().unwrap_or(Value::Null))
                .map_err(|e| format!("users invàlids al backup: {e}"))?;
        let onboardings: Vec<ModuleOnboardingRecord> =
            serde_json::from_value(dump.get("onboardings").cloned().unwrap_or(Value::Null))
                .map_err(|e| format!("onboardings invàlids al backup: {e}"))?;
        // Tot validat abans d'esborrar res.
        self.clear_all().await?;
        for (k, v) in &kv {
            self.set_kv_json(k, v).await?;
        }
        for s in &secrets {
            let k = s["key"].as_str().unwrap_or_default();
            let c = s["ciphertext_b64"].as_str().unwrap_or_default();
            let n = s["nonce_b64"].as_str().unwrap_or_default();
            self.set_encrypted_raw(k, c, n).await?;
        }
        for u in &users {
            self.insert_user(u).await?;
        }
        for o in &onboardings {
            self.set_module_onboarding(o).await?;
        }
        Ok(())
    }
}

pub struct PostgresBackend {
    client: Client,
}

impl PostgresBackend {
    pub async fn connect(database_url: &str) -> Result<Self, String> {
        let mut last_err = String::new();
        for attempt in 0..15 {
            match tokio_postgres::connect(database_url, NoTls).await {
                Ok((client, connection)) => {
                    tokio::spawn(async move {
                        if let Err(err) = connection.await {
                            tracing::error!(%err, "Error en la connexió PostgreSQL central");
                        }
                    });
                    let backend = Self { client };
                    backend.init_schema().await?;
                    return Ok(backend);
                }
                Err(err) => {
                    last_err = err.to_string();
                    if attempt + 1 < 15 {
                        tokio::time::sleep(Duration::from_millis(400)).await;
                    }
                }
            }
        }
        Err(format!(
            "No s'ha pogut connectar a PostgreSQL després de 15 intents: {last_err}"
        ))
    }

    async fn init_schema(&self) -> Result<(), String> {
        // pgvector (best-effort: la imatge pgvector/pgvector:pg16 ja l'inclou)
        let _ = self
            .client
            .batch_execute("CREATE EXTENSION IF NOT EXISTS vector;")
            .await;
        self.client
            .batch_execute(
                "
                CREATE SCHEMA IF NOT EXISTS bitxu_core;

                CREATE TABLE IF NOT EXISTS bitxu_core.kv_state (
                    key TEXT PRIMARY KEY,
                    value_json JSONB NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS bitxu_core.encrypted_secrets (
                    key TEXT PRIMARY KEY,
                    ciphertext_b64 TEXT NOT NULL,
                    nonce_b64 TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS bitxu_core.local_users (
                    id TEXT PRIMARY KEY,
                    username TEXT UNIQUE NOT NULL,
                    email TEXT UNIQUE NOT NULL,
                    display_name TEXT NOT NULL,
                    role TEXT NOT NULL,
                    password_hash TEXT NOT NULL,
                    modules_json JSONB NOT NULL,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS bitxu_core.module_onboardings (
                    module_id TEXT PRIMARY KEY,
                    namespace TEXT NOT NULL,
                    version TEXT NOT NULL,
                    config_summary JSONB NOT NULL,
                    completed_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS bitxu_core.rag_chunks (
                    chunk_id TEXT PRIMARY KEY,
                    index_name TEXT NOT NULL,
                    doc_id TEXT NOT NULL,
                    chunk_index INT NOT NULL,
                    title TEXT NOT NULL,
                    content TEXT NOT NULL,
                    module_id TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    scope TEXT NOT NULL,
                    zone TEXT NOT NULL,
                    path TEXT NOT NULL,
                    embedding_json JSONB NOT NULL,
                    embed_model TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS rag_chunks_index_doc ON bitxu_core.rag_chunks (index_name, doc_id);
                CREATE INDEX IF NOT EXISTS rag_chunks_index_scope ON bitxu_core.rag_chunks (index_name, scope, module_id);

                CREATE TABLE IF NOT EXISTS bitxu_core.index_catalog (
                    index_name TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL,
                    component_kind TEXT NOT NULL,
                    component_id TEXT NOT NULL,
                    module_id TEXT,
                    node_id TEXT,
                    scope TEXT NOT NULL,
                    pipeline TEXT NOT NULL,
                    auto_managed BOOLEAN NOT NULL DEFAULT TRUE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );
                ",
            )
            .await
            .map_err(|e| format!("Error inicialitzant esquema PostgreSQL bitxu_core: {e}"))?;
        Ok(())
    }
}

fn parse_user_row(row: &tokio_postgres::Row) -> Result<LocalUserRow, String> {
    let modules_val: Value = row.get(6);
    let modules: Vec<String> =
        serde_json::from_value(modules_val).unwrap_or_else(|_| vec!["*".into()]);
    let created_str: String = row.get(7);
    let created_at = DateTime::parse_from_rfc3339(&created_str)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now());
    Ok(LocalUserRow {
        id: row.get(0),
        username: row.get(1),
        email: row.get(2),
        display_name: row.get(3),
        role: row.get(4),
        password_hash: row.get(5),
        modules,
        created_at,
    })
}

#[async_trait]
impl StateStoreBackend for PostgresBackend {
    fn backend_name(&self) -> &'static str {
        "postgresql"
    }

    async fn set_kv_json(&self, key: &str, value: &Value) -> Result<(), String> {
        let now = Utc::now().to_rfc3339();
        self.client
            .execute(
                "INSERT INTO bitxu_core.kv_state (key, value_json, updated_at)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (key) DO UPDATE
                 SET value_json = EXCLUDED.value_json, updated_at = EXCLUDED.updated_at",
                &[&key, value, &now],
            )
            .await
            .map_err(|e| format!("Error desant kv_state '{key}' a PostgreSQL: {e}"))?;
        Ok(())
    }

    async fn get_kv_json(&self, key: &str) -> Result<Option<Value>, String> {
        let row = self
            .client
            .query_opt(
                "SELECT value_json FROM bitxu_core.kv_state WHERE key = $1",
                &[&key],
            )
            .await
            .map_err(|e| format!("Error llegint kv_state '{key}' de PostgreSQL: {e}"))?;
        Ok(row.map(|r| r.get(0)))
    }

    async fn set_encrypted_raw(
        &self,
        key: &str,
        ciphertext_b64: &str,
        nonce_b64: &str,
    ) -> Result<(), String> {
        let now = Utc::now().to_rfc3339();
        self.client
            .execute(
                "INSERT INTO bitxu_core.encrypted_secrets (key, ciphertext_b64, nonce_b64, updated_at)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (key) DO UPDATE
                 SET ciphertext_b64 = EXCLUDED.ciphertext_b64,
                     nonce_b64 = EXCLUDED.nonce_b64,
                     updated_at = EXCLUDED.updated_at",
                &[&key, &ciphertext_b64, &nonce_b64, &now],
            )
            .await
            .map_err(|e| format!("Error desant secret '{key}' a PostgreSQL: {e}"))?;
        Ok(())
    }

    async fn get_encrypted_raw(&self, key: &str) -> Result<Option<(String, String)>, String> {
        let row = self
            .client
            .query_opt(
                "SELECT ciphertext_b64, nonce_b64 FROM bitxu_core.encrypted_secrets WHERE key = $1",
                &[&key],
            )
            .await
            .map_err(|e| format!("Error llegint secret '{key}' de PostgreSQL: {e}"))?;
        Ok(row.map(|r| (r.get(0), r.get(1))))
    }

    async fn set_module_onboarding(
        &self,
        record: &ModuleOnboardingRecord,
    ) -> Result<(), String> {
        let completed_str = record.completed_at.to_rfc3339();
        self.client
            .execute(
                "INSERT INTO bitxu_core.module_onboardings (module_id, namespace, version, config_summary, completed_at)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (module_id) DO UPDATE
                 SET namespace = EXCLUDED.namespace,
                     version = EXCLUDED.version,
                     config_summary = EXCLUDED.config_summary,
                     completed_at = EXCLUDED.completed_at",
                &[
                    &record.module_id,
                    &record.namespace,
                    &record.version,
                    &record.config_summary,
                    &completed_str,
                ],
            )
            .await
            .map_err(|e| {
                format!(
                    "Error desant onboarding '{}' a PostgreSQL: {e}",
                    record.module_id
                )
            })?;
        Ok(())
    }

    async fn get_module_onboarding(
        &self,
        module_id: &str,
    ) -> Result<Option<ModuleOnboardingRecord>, String> {
        let row = self
            .client
            .query_opt(
                "SELECT module_id, namespace, version, config_summary, completed_at
                 FROM bitxu_core.module_onboardings WHERE module_id = $1",
                &[&module_id],
            )
            .await
            .map_err(|e| format!("Error llegint onboarding '{module_id}': {e}"))?;
        Ok(row.map(|r| {
            let completed_str: String = r.get(4);
            let completed_at = DateTime::parse_from_rfc3339(&completed_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            ModuleOnboardingRecord {
                module_id: r.get(0),
                namespace: r.get(1),
                version: r.get(2),
                config_summary: r.get(3),
                completed_at,
            }
        }))
    }

    async fn list_module_onboardings(&self) -> Result<Vec<ModuleOnboardingRecord>, String> {
        let rows = self
            .client
            .query(
                "SELECT module_id, namespace, version, config_summary, completed_at
                 FROM bitxu_core.module_onboardings ORDER BY completed_at ASC",
                &[],
            )
            .await
            .map_err(|e| format!("Error llistant onboardings de PostgreSQL: {e}"))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let completed_str: String = r.get(4);
                let completed_at = DateTime::parse_from_rfc3339(&completed_str)
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now());
                ModuleOnboardingRecord {
                    module_id: r.get(0),
                    namespace: r.get(1),
                    version: r.get(2),
                    config_summary: r.get(3),
                    completed_at,
                }
            })
            .collect())
    }

    async fn count_users(&self) -> Result<usize, String> {
        let row = self
            .client
            .query_one("SELECT COUNT(*) FROM bitxu_core.local_users", &[])
            .await
            .map_err(|e| e.to_string())?;
        let count: i64 = row.get(0);
        Ok(count.max(0) as usize)
    }

    async fn list_users(&self) -> Result<Vec<LocalUserRow>, String> {
        let rows = self
            .client
            .query(
                "SELECT id, username, email, display_name, role, password_hash, modules_json, created_at
                 FROM bitxu_core.local_users ORDER BY created_at ASC",
                &[],
            )
            .await
            .map_err(|e| e.to_string())?;
        rows.iter().map(parse_user_row).collect()
    }

    async fn find_user_by_username_or_email(
        &self,
        username: &str,
        email: &str,
    ) -> Result<Option<LocalUserRow>, String> {
        let row = self
            .client
            .query_opt(
                "SELECT id, username, email, display_name, role, password_hash, modules_json, created_at
                 FROM bitxu_core.local_users WHERE username = $1 OR email = $2",
                &[&username, &email],
            )
            .await
            .map_err(|e| e.to_string())?;
        row.as_ref().map(parse_user_row).transpose()
    }

    async fn find_user_by_username(&self, username: &str) -> Result<Option<LocalUserRow>, String> {
        let row = self
            .client
            .query_opt(
                "SELECT id, username, email, display_name, role, password_hash, modules_json, created_at
                 FROM bitxu_core.local_users WHERE username = $1",
                &[&username],
            )
            .await
            .map_err(|e| e.to_string())?;
        row.as_ref().map(parse_user_row).transpose()
    }

    async fn insert_user(&self, user: &LocalUserRow) -> Result<(), String> {
        let modules_json = serde_json::to_value(&user.modules).map_err(|e| e.to_string())?;
        let created_str = user.created_at.to_rfc3339();
        self.client
            .execute(
                "INSERT INTO bitxu_core.local_users
                 (id, username, email, display_name, role, password_hash, modules_json, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                &[
                    &user.id,
                    &user.username,
                    &user.email,
                    &user.display_name,
                    &user.role,
                    &user.password_hash,
                    &modules_json,
                    &created_str,
                ],
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn delete_user(&self, id: &str) -> Result<bool, String> {
        let changed = self
            .client
            .execute("DELETE FROM bitxu_core.local_users WHERE id = $1", &[&id])
            .await
            .map_err(|e| e.to_string())?;
        Ok(changed > 0)
    }

    async fn update_user_password(
        &self,
        username: &str,
        password_hash: &str,
    ) -> Result<bool, String> {
        let changed = self
            .client
            .execute(
                "UPDATE bitxu_core.local_users SET password_hash = $1 WHERE username = $2",
                &[&password_hash, &username],
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(changed > 0)
    }

    async fn list_kv(&self) -> Result<Vec<(String, Value)>, String> {
        let rows = self
            .client
            .query("SELECT key, value_json FROM bitxu_core.kv_state ORDER BY key", &[])
            .await
            .map_err(|e| e.to_string())?;
        Ok(rows.iter().map(|r| (r.get(0), r.get(1))).collect())
    }

    async fn list_secrets_raw(&self) -> Result<Vec<(String, String, String)>, String> {
        let rows = self
            .client
            .query(
                "SELECT key, ciphertext_b64, nonce_b64 FROM bitxu_core.encrypted_secrets ORDER BY key",
                &[],
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(rows.iter().map(|r| (r.get(0), r.get(1), r.get(2))).collect())
    }

    async fn clear_all(&self) -> Result<(), String> {
        self.client
            .batch_execute(
                "DELETE FROM bitxu_core.kv_state;
                 DELETE FROM bitxu_core.encrypted_secrets;
                 DELETE FROM bitxu_core.local_users;
                 DELETE FROM bitxu_core.module_onboardings;",
            )
            .await
            .map_err(|e| e.to_string())
    }
}

#[derive(Default)]
struct InMemoryData {
    kv: BTreeMap<String, Value>,
    secrets: BTreeMap<String, (String, String)>,
    users: BTreeMap<String, LocalUserRow>,
    onboardings: BTreeMap<String, ModuleOnboardingRecord>,
}

#[derive(Default)]
pub struct InMemoryBackend {
    data: RwLock<InMemoryData>,
}

#[async_trait]
impl StateStoreBackend for InMemoryBackend {
    fn backend_name(&self) -> &'static str {
        "memory"
    }

    async fn set_kv_json(&self, key: &str, value: &Value) -> Result<(), String> {
        self.data
            .write()
            .await
            .kv
            .insert(key.into(), value.clone());
        Ok(())
    }

    async fn get_kv_json(&self, key: &str) -> Result<Option<Value>, String> {
        Ok(self.data.read().await.kv.get(key).cloned())
    }

    async fn set_encrypted_raw(
        &self,
        key: &str,
        ciphertext_b64: &str,
        nonce_b64: &str,
    ) -> Result<(), String> {
        self.data.write().await.secrets.insert(
            key.into(),
            (ciphertext_b64.into(), nonce_b64.into()),
        );
        Ok(())
    }

    async fn get_encrypted_raw(&self, key: &str) -> Result<Option<(String, String)>, String> {
        Ok(self.data.read().await.secrets.get(key).cloned())
    }

    async fn set_module_onboarding(
        &self,
        record: &ModuleOnboardingRecord,
    ) -> Result<(), String> {
        self.data
            .write()
            .await
            .onboardings
            .insert(record.module_id.clone(), record.clone());
        Ok(())
    }

    async fn get_module_onboarding(
        &self,
        module_id: &str,
    ) -> Result<Option<ModuleOnboardingRecord>, String> {
        Ok(self.data.read().await.onboardings.get(module_id).cloned())
    }

    async fn list_module_onboardings(&self) -> Result<Vec<ModuleOnboardingRecord>, String> {
        Ok(self
            .data
            .read()
            .await
            .onboardings
            .values()
            .cloned()
            .collect())
    }

    async fn count_users(&self) -> Result<usize, String> {
        Ok(self.data.read().await.users.len())
    }

    async fn list_users(&self) -> Result<Vec<LocalUserRow>, String> {
        let mut users: Vec<LocalUserRow> = self.data.read().await.users.values().cloned().collect();
        users.sort_by_key(|u| u.created_at);
        Ok(users)
    }

    async fn find_user_by_username_or_email(
        &self,
        username: &str,
        email: &str,
    ) -> Result<Option<LocalUserRow>, String> {
        Ok(self
            .data
            .read()
            .await
            .users
            .values()
            .find(|u| u.username == username || u.email == email)
            .cloned())
    }

    async fn find_user_by_username(&self, username: &str) -> Result<Option<LocalUserRow>, String> {
        Ok(self.data.read().await.users.get(username).cloned())
    }

    async fn insert_user(&self, user: &LocalUserRow) -> Result<(), String> {
        self.data
            .write()
            .await
            .users
            .insert(user.username.clone(), user.clone());
        Ok(())
    }

    async fn delete_user(&self, id: &str) -> Result<bool, String> {
        let mut g = self.data.write().await;
        let existed = g.users.values().any(|u| u.id == id);
        g.users.retain(|_, u| u.id != id);
        Ok(existed)
    }

    async fn update_user_password(
        &self,
        username: &str,
        password_hash: &str,
    ) -> Result<bool, String> {
        let mut g = self.data.write().await;
        if let Some(u) = g.users.get_mut(username) {
            u.password_hash = password_hash.into();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn list_kv(&self) -> Result<Vec<(String, Value)>, String> {
        Ok(self
            .data
            .read()
            .await
            .kv
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect())
    }

    async fn list_secrets_raw(&self) -> Result<Vec<(String, String, String)>, String> {
        Ok(self
            .data
            .read()
            .await
            .secrets
            .iter()
            .map(|(k, (c, n))| (k.clone(), c.clone(), n.clone()))
            .collect())
    }

    async fn clear_all(&self) -> Result<(), String> {
        *self.data.write().await = InMemoryData::default();
        Ok(())
    }
}

pub struct BitxuStore {
    backend: Arc<dyn StateStoreBackend>,
    master_key: [u8; 32],
    state_dir: Option<PathBuf>,
}

impl BitxuStore {
    pub async fn connect_postgres(
        database_url: &str,
        state_dir: Option<&Path>,
    ) -> Result<Self, String> {
        if let Some(dir) = state_dir {
            fs::create_dir_all(dir)
                .map_err(|e| format!("No s'ha pogut crear state_dir '{}': {e}", dir.display()))?;
        }
        let master_key = load_or_create_master_key(state_dir)?;
        let backend = Arc::new(PostgresBackend::connect(database_url).await?);
        Ok(Self {
            backend,
            master_key,
            state_dir: state_dir.map(ToOwned::to_owned),
        })
    }

    pub fn in_memory(state_dir: Option<&Path>) -> Result<Self, String> {
        if let Some(dir) = state_dir {
            fs::create_dir_all(dir)
                .map_err(|e| format!("No s'ha pogut crear state_dir '{}': {e}", dir.display()))?;
        }
        let master_key = load_or_create_master_key(state_dir)?;
        Ok(Self {
            backend: Arc::new(InMemoryBackend::default()),
            master_key,
            state_dir: state_dir.map(ToOwned::to_owned),
        })
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend.backend_name()
    }

    pub fn state_dir(&self) -> Option<&Path> {
        self.state_dir.as_deref()
    }

    pub async fn set_kv_json(&self, key: &str, value: &Value) -> Result<(), String> {
        self.backend.set_kv_json(key, value).await
    }

    pub async fn get_kv_json(&self, key: &str) -> Result<Option<Value>, String> {
        self.backend.get_kv_json(key).await
    }

    pub async fn set_module_onboarding(
        &self,
        module_id: &str,
        namespace: &str,
        version: &str,
        config_summary: &Value,
    ) -> Result<(), String> {
        let rec = ModuleOnboardingRecord {
            module_id: module_id.into(),
            namespace: namespace.into(),
            version: version.into(),
            config_summary: config_summary.clone(),
            completed_at: Utc::now(),
        };
        self.backend.set_module_onboarding(&rec).await
    }

    pub async fn get_module_onboarding(
        &self,
        module_id: &str,
    ) -> Result<Option<ModuleOnboardingRecord>, String> {
        self.backend.get_module_onboarding(module_id).await
    }

    pub async fn list_module_onboardings(&self) -> Result<Vec<ModuleOnboardingRecord>, String> {
        self.backend.list_module_onboardings().await
    }

    /// Payload complet per a backup: BD (tot xifrat/hashejat tal com viu) + `master.key` + sentinelles.
    pub async fn export_backup_payload(&self) -> Result<Value, String> {
        let mut files = serde_json::Map::new();
        files.insert("master.key".into(), Value::String(STANDARD.encode(self.master_key)));
        if let Some(dir) = &self.state_dir {
            if let Ok(raw) = fs::read_to_string(server_bootstrap_sentinel_path(dir)) {
                files.insert("server-bootstrap.done.json".into(), Value::String(raw));
            }
            if let Ok(rd) = fs::read_dir(dir.join("onboarding")) {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.ends_with(".done.json") {
                        if let Ok(raw) = fs::read_to_string(e.path()) {
                            files.insert(format!("onboarding/{name}"), Value::String(raw));
                        }
                    }
                }
            }
        }
        Ok(serde_json::json!({
            "format": "bitxu-cluster-backup/1",
            "created_at": Utc::now(),
            "backend": self.backend_name(),
            "db": self.backend.dump_all().await?,
            "files": files,
        }))
    }

    /// Restaura BD i fitxers. Cal reiniciar `bitxu-ctl` perquè carregui la `master.key` restaurada.
    pub async fn restore_backup_payload(&self, payload: &Value) -> Result<(), String> {
        if payload["format"] != "bitxu-cluster-backup/1" {
            return Err("Format de backup desconegut".into());
        }
        let db = payload.get("db").ok_or("Backup sense secció 'db'")?;
        self.backend.restore_all(db).await?;
        if let (Some(dir), Some(files)) = (&self.state_dir, payload["files"].as_object()) {
            fs::create_dir_all(dir.join("onboarding")).map_err(|e| e.to_string())?;
            for (name, val) in files {
                let Some(s) = val.as_str() else { continue };
                if name.contains("..") {
                    return Err(format!("Nom de fitxer sospitó al backup: {name}"));
                }
                let path = dir.join(name);
                let data = s.to_string();
                fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
                }
            }
        }
        Ok(())
    }

    pub async fn set_encrypted_json(&self, key: &str, value: &Value) -> Result<(), String> {
        let plain = serde_json::to_vec(value).map_err(|e| e.to_string())?;
        let cipher = Aes256Gcm::new_from_slice(&self.master_key)
            .map_err(|e| format!("Clau mestra invàlida: {e}"))?;
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plain.as_slice())
            .map_err(|e| format!("Error xifrant secret '{key}': {e}"))?;

        self.backend
            .set_encrypted_raw(key, &STANDARD.encode(&ciphertext), &STANDARD.encode(nonce_bytes))
            .await
    }

    pub async fn get_encrypted_json(&self, key: &str) -> Result<Option<Value>, String> {
        let Some((ct_b64, nonce_b64)) = self.backend.get_encrypted_raw(key).await? else {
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
            .map_err(|_| {
                format!("Error desxifrant secret '{key}': clau incorrecta o dades corruptes")
            })?;
        let val = serde_json::from_slice(&plain).map_err(|e| e.to_string())?;
        Ok(Some(val))
    }

    pub async fn get_or_create_jwt_secret(&self) -> Result<Vec<u8>, String> {
        if let Ok(env_secret) = env::var("BITXU_JWT_SECRET") {
            let trimmed = env_secret.trim();
            if !trimmed.is_empty() {
                return Ok(Sha256::digest(trimmed.as_bytes()).to_vec());
            }
        }
        if let Some(val) = self.get_encrypted_json("jwt_secret").await? {
            if let Some(b64) = val.get("secret_b64").and_then(Value::as_str) {
                return STANDARD
                    .decode(b64.as_bytes())
                    .map_err(|e| format!("JWT secret corrupte: {e}"));
            }
        }
        let mut raw = [0u8; 32];
        OsRng.fill_bytes(&mut raw);
        let b64 = STANDARD.encode(raw);
        self.set_encrypted_json("jwt_secret", &serde_json::json!({ "secret_b64": b64 }))
            .await?;
        Ok(raw.to_vec())
    }
}

fn load_or_create_master_key(state_dir: Option<&Path>) -> Result<[u8; 32], String> {
    if let Ok(env_key) = env::var("BITXU_MASTER_KEY") {
        let trimmed = env_key.trim();
        if !trimmed.is_empty() {
            let digest = Sha256::digest(trimmed.as_bytes());
            let mut key = [0u8; 32];
            key.copy_from_slice(&digest);
            return Ok(key);
        }
    }

    if let Some(dir) = state_dir {
        let key_path = dir.join("master.key");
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

pub struct PostgresIdentityDirectory {
    store: Arc<BitxuStore>,
}

impl PostgresIdentityDirectory {
    pub async fn new(store: Arc<BitxuStore>) -> Result<Self, String> {
        let dir = Self { store };
        dir.ensure_default_admin().await?;
        Ok(dir)
    }

    async fn ensure_default_admin(&self) -> Result<(), String> {
        if self.store.backend.count_users().await? == 0 {
            let pwd = env::var("BITXU_ADMIN_INITIAL_PASSWORD")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "bitxu-dev-admin".into());
            let admin = LocalUserRow {
                id: "admin".into(),
                username: "admin".into(),
                email: "admin@bitxu.home".into(),
                display_name: "Administrador Bitxu".into(),
                role: "admin".into(),
                password_hash: hash_password_salted(&pwd),
                modules: vec!["*".into()],
                created_at: Utc::now(),
            };
            self.store.backend.insert_user(&admin).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl IdentityDirectory for PostgresIdentityDirectory {
    fn backend_name(&self) -> &'static str {
        self.store.backend_name()
    }

    async fn list_users(&self) -> Result<Vec<BitxuUser>, IdentityError> {
        let rows = self
            .store
            .backend
            .list_users()
            .await
            .map_err(IdentityError::Backend)?;
        Ok(rows
            .into_iter()
            .map(|r| BitxuUser {
                id: r.id,
                username: r.username,
                email: r.email,
                display_name: r.display_name,
                role: r.role,
                modules: r.modules,
                created_at: r.created_at,
            })
            .collect())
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

        if self
            .store
            .backend
            .find_user_by_username_or_email(&username, &email)
            .await
            .map_err(IdentityError::Backend)?
            .is_some()
        {
            return Err(IdentityError::Conflict(format!(
                "Ja existeix un usuari amb username '{username}' o correu '{email}'"
            )));
        }

        let modules = if req.modules.is_empty() {
            vec!["*".into()]
        } else {
            req.modules
        };
        let created_at = Utc::now();
        let pwd = req
            .password
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "bitxu-member-temp".into());
        let row = LocalUserRow {
            id: username.clone(),
            username: username.clone(),
            email: email.clone(),
            display_name: display_name.clone(),
            role: req.role.clone(),
            password_hash: hash_password_salted(&pwd),
            modules: modules.clone(),
            created_at,
        };
        self.store
            .backend
            .insert_user(&row)
            .await
            .map_err(IdentityError::Backend)?;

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
        let changed = self
            .store
            .backend
            .delete_user(id)
            .await
            .map_err(IdentityError::Backend)?;
        if !changed {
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
        let changed = self
            .store
            .backend
            .update_user_password(&key, &hash)
            .await
            .map_err(IdentityError::Backend)?;
        if !changed {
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
        let Some(row) = self
            .store
            .backend
            .find_user_by_username(&key)
            .await
            .map_err(IdentityError::Backend)?
        else {
            return Ok(None);
        };
        if !verify_password_salted(password, &row.password_hash) {
            return Ok(None);
        }
        Ok(Some(BitxuUser {
            id: row.id,
            username: row.username,
            email: row.email,
            display_name: row.display_name,
            role: row.role,
            modules: row.modules,
            created_at: row.created_at,
        }))
    }
}
