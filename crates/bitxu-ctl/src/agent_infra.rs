use crate::agent_orchestrator;
use crate::ControllerAppState;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use base64::{engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}, Engine as _};
use bitxu_core::module::BitxuModuleManifest;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub const VALID_ZONES: [&str; 3] = ["inbox", "scratch", "shared"];
const MAX_APPROVAL_TTL_HOURS: i64 = 72;
const MAX_EVENTS_STORED: usize = 200;
const MAX_SESSION_MESSAGES: usize = 80;
const MAX_MEMORY_ENTRIES: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentApprovalRecord {
    pub id: String,
    pub status: ApprovalStatus,
    pub server_id: String,
    pub tool_name: String,
    pub risk_level: String,
    pub arguments: Value,
    pub reason: String,
    pub source_channel: String,
    pub scope: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    #[serde(default)]
    pub decided_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub decision_note: Option<String>,
    #[serde(default)]
    pub execution_result: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelSenderEntry {
    pub channel: String,
    pub sender_id: String,
    pub user_id: String,
    pub scope: String,
    #[serde(default)]
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSessionMessage {
    pub role: String,
    pub content: String,
    pub channel: String,
    pub sender_id: String,
    pub trust_level: String,
    #[serde(default)]
    pub attachments: Vec<AgentAttachmentRef>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAttachmentRef {
    pub filename: String,
    pub scope: String,
    pub zone: String,
    pub path: String,
    pub mime_type: String,
    pub size_bytes: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSessionRecord {
    pub session_id: String,
    pub user_id: String,
    pub scope: String,
    pub channels: Vec<String>,
    pub messages: Vec<AgentSessionMessage>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMemoryEntry {
    pub id: String,
    pub scope: String,
    pub kind: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source_ref: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTriggerRule {
    pub id: String,
    pub name: String,
    pub kind: String, // "schedule" | "event"
    #[serde(default)]
    pub event_type: Option<String>,
    #[serde(default)]
    pub interval_secs: Option<u64>,
    pub scope: String,
    pub instruction: String,
    #[serde(default = "default_max_steps")]
    pub max_steps: usize,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: usize,
    #[serde(default = "default_cooldown_secs")]
    pub cooldown_secs: u64,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub last_fired_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub fire_count: u64,
}

fn default_max_steps() -> usize {
    4
}
fn default_max_tokens() -> usize {
    1024
}
fn default_cooldown_secs() -> u64 {
    60
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentEventRecord {
    pub id: String,
    pub event_type: String,
    pub scope: String,
    pub source: String,
    pub payload: Value,
    #[serde(default)]
    pub triggered_rule_ids: Vec<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentFileEntry {
    pub scope: String,
    pub zone: String,
    pub path: String,
    pub key: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub mime_type: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalIndexDoc {
    pub id: String,
    #[serde(default = "crate::rag::default_index_string")]
    pub index: String,
    pub title: String,
    pub content: String,
    pub module_id: String,
    pub kind: String,
    pub scope: String,
    #[serde(default)]
    pub zone: String,
    #[serde(default)]
    pub path: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct AgentInfraInner {
    approvals: Vec<AgentApprovalRecord>,
    allowlist: BTreeMap<String, ChannelSenderEntry>,
    sessions: BTreeMap<String, AgentSessionRecord>,
    memory: Vec<AgentMemoryEntry>,
    triggers: BTreeMap<String, AgentTriggerRule>,
    events: Vec<AgentEventRecord>,
    #[serde(default)]
    pub(crate) global_index: BTreeMap<String, GlobalIndexDoc>,
    #[serde(default)]
    pub(crate) rag_chunks: BTreeMap<String, crate::rag::RagChunkRecord>,
    #[serde(default = "crate::rag::default_index_catalog")]
    pub(crate) index_catalog: BTreeMap<String, crate::rag::IndexCatalogEntry>,
    #[serde(default)]
    pub(crate) storage_bindings: BTreeMap<String, crate::storage_resolver::ResolvedModuleStorage>,
}

#[derive(Clone)]
pub struct AgentInfraState {
    pub(crate) inner: Arc<RwLock<AgentInfraInner>>,
    files_root: Arc<RwLock<PathBuf>>,
    share_secret: Arc<Vec<u8>>,
}

impl Default for AgentInfraState {
    fn default() -> Self {
        let root = std::env::var("BITXU_AGENT_FILES_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join(format!("bitxu-agent-files-{}", Uuid::new_v4().simple())));
        let secret = std::env::var("BITXU_FILE_SHARE_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|s| Sha256::digest(s.as_bytes()).to_vec())
            .unwrap_or_else(|| Sha256::digest(Uuid::new_v4().as_bytes()).to_vec());
        let mut inner = AgentInfraInner::default();
        inner.index_catalog = crate::rag::default_index_catalog();
        Self {
            inner: Arc::new(RwLock::new(inner)),
            files_root: Arc::new(RwLock::new(root)),
            share_secret: Arc::new(secret),
        }
    }
}

impl AgentInfraState {
    pub async fn set_state_dir(&self, state_dir: &std::path::Path) {
        if std::env::var("BITXU_AGENT_FILES_DIR")
            .ok()
            .is_some_and(|s| !s.trim().is_empty())
        {
            return;
        }
        let dir = state_dir.join("agent-files");
        let _ = fs::create_dir_all(&dir);
        *self.files_root.write().await = dir;
    }

    pub async fn export_snapshot(&self) -> Value {
        let g = self.inner.read().await;
        serde_json::to_value(&*g).unwrap_or_else(|_| json!({}))
    }

    pub async fn import_snapshot(&self, val: &Value) -> Result<(), String> {
        let mut parsed: AgentInfraInner = serde_json::from_value(val.clone()).map_err(|e| e.to_string())?;
        if !parsed.index_catalog.contains_key(crate::rag::DEFAULT_SEARCH_INDEX) {
            for (k, v) in crate::rag::default_index_catalog() {
                parsed.index_catalog.entry(k).or_insert(v);
            }
        }
        *self.inner.write().await = parsed;
        Ok(())
    }

    pub async fn enqueue_approval(
        &self,
        server_id: String,
        tool_name: String,
        risk_level: String,
        arguments: Value,
        reason: String,
        source_channel: String,
        scope: String,
    ) -> AgentApprovalRecord {
        let now = Utc::now();
        let rec = AgentApprovalRecord {
            id: format!("apr-{}", Uuid::new_v4().simple()),
            status: ApprovalStatus::Pending,
            server_id,
            tool_name,
            risk_level,
            arguments,
            reason,
            source_channel,
            scope: sanitize_scope(&scope),
            created_at: now,
            expires_at: now + Duration::hours(MAX_APPROVAL_TTL_HOURS),
            decided_at: None,
            decision_note: None,
            execution_result: None,
        };
        let mut g = self.inner.write().await;
        expire_stale_locked(&mut g, now);
        g.approvals.insert(0, rec.clone());
        if g.approvals.len() > 200 {
            g.approvals.truncate(200);
        }
        rec
    }

    pub async fn list_approvals(&self, status_filter: Option<&str>) -> Vec<AgentApprovalRecord> {
        let mut g = self.inner.write().await;
        expire_stale_locked(&mut g, Utc::now());
        g.approvals
            .iter()
            .filter(|a| match status_filter.map(|s| s.trim().to_ascii_lowercase()) {
                Some(ref f) if !f.is_empty() && f != "all" => {
                    let st = serde_json::to_string(&a.status)
                        .unwrap_or_default()
                        .trim_matches('"')
                        .to_string();
                    st == *f
                }
                _ => true,
            })
            .cloned()
            .collect()
    }

    pub async fn get_approval(&self, id: &str) -> Option<AgentApprovalRecord> {
        let mut g = self.inner.write().await;
        expire_stale_locked(&mut g, Utc::now());
        g.approvals.iter().find(|a| a.id == id).cloned()
    }

    pub async fn finalize_approval(
        &self,
        id: &str,
        approved: bool,
        note: Option<String>,
        execution_result: Option<Value>,
    ) -> Result<AgentApprovalRecord, (StatusCode, String)> {
        let mut g = self.inner.write().await;
        let now = Utc::now();
        expire_stale_locked(&mut g, now);
        let Some(rec) = g.approvals.iter_mut().find(|a| a.id == id) else {
            return Err((StatusCode::NOT_FOUND, format!("Aprovació '{id}' no trobada")));
        };
        if rec.status != ApprovalStatus::Pending {
            return Err((
                StatusCode::CONFLICT,
                format!("L'aprovació '{id}' ja no està pendent (estat actual: {:?})", rec.status),
            ));
        }
        rec.status = if approved {
            ApprovalStatus::Approved
        } else {
            ApprovalStatus::Rejected
        };
        rec.decided_at = Some(now);
        rec.decision_note = note;
        rec.execution_result = execution_result;
        Ok(rec.clone())
    }

    pub async fn upsert_storage_binding(
        &self,
        binding: crate::storage_resolver::ResolvedModuleStorage,
    ) {
        self.inner
            .write()
            .await
            .storage_bindings
            .insert(binding.module_id.clone(), binding);
    }

    pub async fn remove_storage_binding(&self, module_id: &str) {
        self.inner.write().await.storage_bindings.remove(module_id);
    }

    pub async fn list_storage_bindings(
        &self,
    ) -> Vec<crate::storage_resolver::ResolvedModuleStorage> {
        self.inner
            .read()
            .await
            .storage_bindings
            .values()
            .cloned()
            .collect()
    }

    pub async fn get_storage_binding(
        &self,
        module_id: &str,
    ) -> Option<crate::storage_resolver::ResolvedModuleStorage> {
        self.inner
            .read()
            .await
            .storage_bindings
            .get(module_id)
            .cloned()
    }

    pub async fn add_memory(
        &self,
        scope: &str,
        kind: &str,
        title: &str,
        content: &str,
        tags: Vec<String>,
        source_ref: Option<String>,
    ) -> AgentMemoryEntry {
        let entry = AgentMemoryEntry {
            id: format!("mem-{}", Uuid::new_v4().simple()),
            scope: sanitize_scope(scope),
            kind: kind.trim().to_string(),
            title: title.trim().chars().take(160).collect(),
            content: content.trim().chars().take(4000).collect(),
            tags,
            source_ref,
            created_at: Utc::now(),
        };
        let mut g = self.inner.write().await;
        g.memory.insert(0, entry.clone());
        if g.memory.len() > MAX_MEMORY_ENTRIES {
            g.memory.truncate(MAX_MEMORY_ENTRIES);
        }
        entry
    }

    pub async fn search_memory(&self, query: &str, scope: Option<&str>, limit: usize) -> Vec<AgentMemoryEntry> {
        let terms: Vec<String> = query
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| t.len() >= 2)
            .map(str::to_string)
            .collect();
        let g = self.inner.read().await;
        let scope_norm = scope.filter(|s| !s.trim().is_empty()).map(sanitize_scope);
        let mut scored: Vec<(usize, &AgentMemoryEntry)> = g
            .memory
            .iter()
            .filter(|m| scope_norm.as_deref().is_none_or(|sc| m.scope == sc))
            .filter_map(|m| {
                if terms.is_empty() {
                    return Some((1, m));
                }
                let hay = format!(
                    "{} {} {}",
                    m.title.to_lowercase(),
                    m.content.to_lowercase(),
                    m.tags.join(" ").to_lowercase()
                );
                let hits = terms.iter().filter(|t| hay.contains(t.as_str())).count();
                if hits > 0 { Some((hits, m)) } else { None }
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.created_at.cmp(&a.1.created_at)));
        scored.into_iter().take(limit.clamp(1, 50)).map(|(_, m)| m.clone()).collect()
    }

    pub async fn list_memory(&self, scope: Option<&str>) -> Vec<AgentMemoryEntry> {
        let scope_norm = scope.filter(|s| !s.trim().is_empty()).map(sanitize_scope);
        self.inner
            .read()
            .await
            .memory
            .iter()
            .filter(|m| scope_norm.as_deref().is_none_or(|sc| m.scope == sc))
            .cloned()
            .collect()
    }

    pub async fn list_triggers(&self) -> Vec<AgentTriggerRule> {
        self.inner.read().await.triggers.values().cloned().collect()
    }

    pub async fn due_schedule_triggers(&self) -> Vec<AgentTriggerRule> {
        let now = Utc::now();
        self.inner
            .read()
            .await
            .triggers
            .values()
            .filter(|r| {
                if !r.enabled || r.kind != "schedule" {
                    return false;
                }
                let interval = r.interval_secs.unwrap_or(3600).max(10) as i64;
                match r.last_fired_at {
                    None => true,
                    Some(prev) => (now - prev).num_seconds() >= interval,
                }
            })
            .cloned()
            .collect()
    }

    pub async fn sign_share_token(
        &self,
        scope: &str,
        zone: &str,
        path: &str,
        ttl_secs: u64,
    ) -> (String, DateTime<Utc>) {
        let exp_dt = Utc::now() + Duration::seconds(ttl_secs.clamp(60, 7 * 86_400) as i64);
        let payload = json!({
            "scope": sanitize_scope(scope),
            "zone": zone,
            "path": path,
            "exp": exp_dt.timestamp(),
        });
        let raw = serde_json::to_vec(&payload).unwrap_or_default();
        let b64 = URL_SAFE_NO_PAD.encode(&raw);
        let mut mac = HmacSha256::new_from_slice(&self.share_secret).expect("HMAC key");
        mac.update(b64.as_bytes());
        let sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        (format!("{b64}.{sig}"), exp_dt)
    }

    pub async fn verify_share_token(&self, token: &str) -> Result<(String, String, String), String> {
        let (b64, sig_b64) = token
            .split_once('.')
            .ok_or_else(|| "Token de compartició invàlid".to_string())?;
        let mut mac = HmacSha256::new_from_slice(&self.share_secret).expect("HMAC key");
        mac.update(b64.as_bytes());
        let provided = URL_SAFE_NO_PAD
            .decode(sig_b64)
            .map_err(|_| "Signatura invàlida".to_string())?;
        mac.verify_slice(&provided)
            .map_err(|_| "Signatura no vàlida".to_string())?;
        let bytes = URL_SAFE_NO_PAD
            .decode(b64)
            .map_err(|_| "Payload invàlid".to_string())?;
        let val: Value = serde_json::from_slice(&bytes).map_err(|_| "JSON invàlid".to_string())?;
        let exp = val.get("exp").and_then(Value::as_i64).unwrap_or(0);
        if Utc::now().timestamp() > exp {
            return Err("L'enllaç temporal ha caducat".into());
        }
        let scope = val.get("scope").and_then(Value::as_str).unwrap_or("personal").to_string();
        let zone = val.get("zone").and_then(Value::as_str).unwrap_or("shared").to_string();
        let path = val.get("path").and_then(Value::as_str).unwrap_or("").to_string();
        Ok((scope, zone, path))
    }

    pub async fn files_root(&self) -> PathBuf {
        let root = self.files_root.read().await.clone();
        let _ = fs::create_dir_all(&root);
        root
    }
}

fn expire_stale_locked(g: &mut AgentInfraInner, now: DateTime<Utc>) {
    for a in &mut g.approvals {
        if a.status == ApprovalStatus::Pending && a.expires_at < now {
            a.status = ApprovalStatus::Expired;
            a.decided_at = Some(now);
        }
    }
}

pub fn sanitize_scope(raw: &str) -> String {
    let clean: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let trimmed = clean.trim_matches('-');
    if trimmed.is_empty() { "personal".into() } else { trimmed.chars().take(48).collect() }
}

pub fn sanitize_zone(raw: &str) -> Result<&'static str, String> {
    let z = raw.trim().trim_matches('/').to_ascii_lowercase();
    match z.as_str() {
        "inbox" => Ok("inbox"),
        "scratch" => Ok("scratch"),
        "shared" => Ok("shared"),
        _ => Err(format!("Zona invàlida '{raw}'. Zones permeses: inbox, scratch, shared")),
    }
}

pub fn sanitize_rel_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim().trim_start_matches('/');
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("Ruta de fitxer buida o invàlida".into());
    }
    let mut out = PathBuf::new();
    for comp in std::path::Path::new(trimmed).components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s == ".s3-config.json" || s.ends_with(".part") || s.starts_with('.') {
                    return Err("Segment de fitxer reservat".into());
                }
                out.push(seg);
            }
            _ => return Err("Ruta relativa no permesa (prohibit '..' o rutes absolutes)".into()),
        }
    }
    if out.as_os_str().is_empty() {
        return Err("Ruta de fitxer buida".into());
    }
    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(64);
    for b in Sha256::digest(bytes) {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn guess_mime(path: &str) -> &'static str {
    let low = path.to_ascii_lowercase();
    if low.ends_with(".md") { "text/markdown; charset=utf-8" }
    else if low.ends_with(".txt") || low.ends_with(".log") { "text/plain; charset=utf-8" }
    else if low.ends_with(".json") { "application/json" }
    else if low.ends_with(".csv") { "text/csv; charset=utf-8" }
    else if low.ends_with(".pdf") { "application/pdf" }
    else if low.ends_with(".png") { "image/png" }
    else if low.ends_with(".jpg") || low.ends_with(".jpeg") { "image/jpeg" }
    else { "application/octet-stream" }
}

fn trust_level_for_channel(channel: &str) -> &'static str {
    match channel.trim().to_ascii_lowercase().as_str() {
        "email" | "mail" | "web" | "web_search" | "rss" => "untrusted",
        "telegram" | "whatsapp" | "matrix" | "signal" | "webhook" => "paired_external",
        _ => "trusted",
    }
}

fn is_external_chat_channel(channel: &str) -> bool {
    matches!(
        channel.trim().to_ascii_lowercase().as_str(),
        "telegram" | "whatsapp" | "matrix" | "signal"
    )
}

async fn resolve_s3_files_endpoint(state: &ControllerAppState) -> Option<String> {
    if let Ok(env_ep) = std::env::var("BITXU_S3_AGENT_URL") {
        let trimmed = env_ep.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    let guard = state.inner.read().await;
    guard
        .modules
        .get("s3")
        .and_then(|m| m.manifest.dns_routes.first())
        .map(|r| {
            let scheme = if r.tls { "https" } else { "http" };
            format!("{scheme}://{}.{}", r.subdomain, state.dns_domain)
        })
}

fn collect_local_files(
    zone_dir: &std::path::Path,
    scope: &str,
    zone: &str,
    prefix: &str,
    out: &mut Vec<AgentFileEntry>,
) {
    let Ok(rd) = fs::read_dir(zone_dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if p.is_dir() {
            collect_local_files(&p, scope, zone, &rel, out);
        } else if let Ok(meta) = fs::metadata(&p) {
            let bytes = fs::read(&p).unwrap_or_default();
            let modified_at = meta
                .modified()
                .map(|m| DateTime::<Utc>::from(m).to_rfc3339())
                .unwrap_or_else(|_| Utc::now().to_rfc3339());
            out.push(AgentFileEntry {
                scope: scope.into(),
                zone: zone.into(),
                key: format!("{scope}/{zone}/{rel}"),
                mime_type: guess_mime(&rel).into(),
                path: rel,
                size_bytes: meta.len(),
                sha256: sha256_hex(&bytes),
                modified_at,
            });
        }
    }
}

pub async fn fs_list_files_internal(
    state: &ControllerAppState,
    scope: Option<&str>,
    zone: Option<&str>,
    query: Option<&str>,
) -> Result<(String, Vec<AgentFileEntry>), String> {
    let scope_clean = sanitize_scope(scope.unwrap_or("personal"));
    let zones: Vec<&'static str> = match zone.filter(|z| !z.trim().is_empty() && z.trim() != "all") {
        Some(z) => vec![sanitize_zone(z)?],
        None => VALID_ZONES.to_vec(),
    };
    let q_low = query.map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();

    if let Some(s3_url) = resolve_s3_files_endpoint(state).await {
        let zone_param = zone.unwrap_or("all");
        let req = state
            .http_client
            .get(format!("{s3_url}/api/files"))
            .query(&[
                ("scope", scope_clean.as_str()),
                ("zone", zone_param),
                ("q", q_low.as_str()),
            ]);
        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<Value>().await {
                    let files: Vec<AgentFileEntry> = val
                        .get("files")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok())
                        .unwrap_or_default();
                    return Ok(("rack_s3".into(), files));
                }
            }
        }
    }

    let root = state.agent_infra.files_root().await;
    let mut files = Vec::new();
    for z in zones {
        let dir = root.join(&scope_clean).join(z);
        collect_local_files(&dir, &scope_clean, z, "", &mut files);
    }
    if !q_low.is_empty() {
        let mut filtered = Vec::new();
        for f in files {
            if f.path.to_ascii_lowercase().contains(&q_low) {
                filtered.push(f);
                continue;
            }
            if f.mime_type.starts_with("text/") || f.mime_type == "application/json" {
                let p = root.join(&f.scope).join(&f.zone).join(&f.path);
                if let Ok(txt) = fs::read_to_string(p) {
                    if txt.to_ascii_lowercase().contains(&q_low) {
                        filtered.push(f);
                    }
                }
            }
        }
        files = filtered;
    }
    files.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(("local_sovereign".into(), files))
}

pub async fn fs_write_file_internal(
    state: &ControllerAppState,
    scope: &str,
    zone: &str,
    path: &str,
    content_bytes: &[u8],
    source: &str,
    emit_event: bool,
) -> Result<(String, AgentFileEntry), String> {
    let scope_clean = sanitize_scope(scope);
    let zone_clean = sanitize_zone(zone)?;
    let rel = sanitize_rel_path(path)?;
    let rel_str = rel.to_string_lossy().replace('\\', "/");
    let sha = sha256_hex(content_bytes);
    let mime = guess_mime(&rel_str).to_string();

    let mut backend = "local_sovereign".to_string();
    let mut wrote_remote = false;
    if let Some(s3_url) = resolve_s3_files_endpoint(state).await {
        let payload = json!({
            "scope": scope_clean,
            "zone": zone_clean,
            "path": rel_str,
            "content_base64": STANDARD.encode(content_bytes),
        });
        if let Ok(resp) = state
            .http_client
            .post(format!("{s3_url}/api/files/write"))
            .json(&payload)
            .send()
            .await
        {
            if resp.status().is_success() {
                backend = "rack_s3".into();
                wrote_remote = true;
            }
        }
    }

    if !wrote_remote {
        let root = state.agent_infra.files_root().await;
        let target = root.join(&scope_clean).join(zone_clean).join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = target.with_extension("part");
        fs::write(&tmp, content_bytes).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    }

    let entry = AgentFileEntry {
        scope: scope_clean.clone(),
        zone: zone_clean.into(),
        path: rel_str.clone(),
        key: format!("{scope_clean}/{zone_clean}/{rel_str}"),
        size_bytes: content_bytes.len() as u64,
        sha256: sha,
        mime_type: mime.clone(),
        modified_at: Utc::now().to_rfc3339(),
    };

    if zone_clean == "inbox" {
        if let Ok(txt) = std::str::from_utf8(content_bytes) {
            if !txt.trim().is_empty() {
                state
                    .agent_infra
                    .add_memory(
                        &scope_clean,
                        "file_index",
                        &format!("Fitxer /inbox/{rel_str}"),
                        txt,
                        vec!["inbox".into(), "file".into()],
                        Some(entry.key.clone()),
                    )
                    .await;
            }
        }
        if emit_event {
            let _ = emit_agent_event_internal(
                state,
                "file.ingested",
                &scope_clean,
                source,
                json!({
                    "key": entry.key,
                    "zone": zone_clean,
                    "path": rel_str,
                    "mime_type": mime,
                    "size_bytes": entry.size_bytes,
                }),
            )
            .await;
        }
    }

    // Auto-push ALL zones (/inbox, /scratch, /shared) to the server's general Llull index (bitxu-global)
    let index_content = std::str::from_utf8(content_bytes)
        .map(|s| s.chars().take(8000).collect::<String>())
        .unwrap_or_else(|_| format!("Fitxer binari {} ({} B)", mime, entry.size_bytes));
    let _ = index_global_doc_internal(
        state,
        GlobalIndexDoc {
            id: format!("file:{}", entry.key),
            index: crate::rag::sanitize_index_name(None),
            title: rel_str.clone(),
            content: index_content,
            module_id: "s3".into(),
            kind: "file".into(),
            scope: scope_clean.clone(),
            zone: zone_clean.into(),
            path: rel_str.clone(),
            updated_at: Utc::now(),
        },
    )
    .await;

    Ok((backend, entry))
}

pub async fn fs_read_file_internal(
    state: &ControllerAppState,
    scope: &str,
    zone: &str,
    path: &str,
) -> Result<(String, AgentFileEntry, Vec<u8>), String> {
    let scope_clean = sanitize_scope(scope);
    let zone_clean = sanitize_zone(zone)?;
    let rel = sanitize_rel_path(path)?;
    let rel_str = rel.to_string_lossy().replace('\\', "/");

    if let Some(s3_url) = resolve_s3_files_endpoint(state).await {
        if let Ok(resp) = state
            .http_client
            .get(format!("{s3_url}/api/files/read"))
            .query(&[
                ("scope", scope_clean.as_str()),
                ("zone", zone_clean),
                ("path", rel_str.as_str()),
            ])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    let bytes = if let Some(b64) = v.get("content_base64").and_then(Value::as_str) {
                        STANDARD.decode(b64).unwrap_or_default()
                    } else {
                        v.get("content_text")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .as_bytes()
                            .to_vec()
                    };
                    let entry = AgentFileEntry {
                        scope: scope_clean.clone(),
                        zone: zone_clean.into(),
                        path: rel_str.clone(),
                        key: format!("{scope_clean}/{zone_clean}/{rel_str}"),
                        size_bytes: bytes.len() as u64,
                        sha256: sha256_hex(&bytes),
                        mime_type: guess_mime(&rel_str).into(),
                        modified_at: v
                            .get("modified_at")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    };
                    return Ok(("rack_s3".into(), entry, bytes));
                }
            }
        }
    }

    let root = state.agent_infra.files_root().await;
    let target = root.join(&scope_clean).join(zone_clean).join(&rel);
    let bytes = fs::read(&target).map_err(|_| format!("Fitxer no trobat: {scope_clean}/{zone_clean}/{rel_str}"))?;
    let meta = fs::metadata(&target).map_err(|e| e.to_string())?;
    let modified_at = meta
        .modified()
        .map(|m| DateTime::<Utc>::from(m).to_rfc3339())
        .unwrap_or_else(|_| Utc::now().to_rfc3339());
    let entry = AgentFileEntry {
        scope: scope_clean.clone(),
        zone: zone_clean.into(),
        path: rel_str.clone(),
        key: format!("{scope_clean}/{zone_clean}/{rel_str}"),
        size_bytes: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
        mime_type: guess_mime(&rel_str).into(),
        modified_at,
    };
    Ok(("local_sovereign".into(), entry, bytes))
}

pub async fn fs_move_file_internal(
    state: &ControllerAppState,
    scope: &str,
    from_zone: &str,
    from_path: &str,
    to_zone: &str,
    to_path: &str,
) -> Result<(String, AgentFileEntry), String> {
    let (_, _, bytes) = fs_read_file_internal(state, scope, from_zone, from_path).await?;
    let (backend, created) = fs_write_file_internal(state, scope, to_zone, to_path, &bytes, "fs_move", false).await?;
    let _ = fs_delete_file_internal(state, scope, from_zone, from_path).await;
    Ok((backend, created))
}

pub async fn fs_delete_file_internal(
    state: &ControllerAppState,
    scope: &str,
    zone: &str,
    path: &str,
) -> Result<String, String> {
    let scope_clean = sanitize_scope(scope);
    let zone_clean = sanitize_zone(zone)?;
    let rel = sanitize_rel_path(path)?;
    let rel_str = rel.to_string_lossy().replace('\\', "/");

    if let Some(s3_url) = resolve_s3_files_endpoint(state).await {
        if let Ok(resp) = state
            .http_client
            .delete(format!("{s3_url}/api/files"))
            .query(&[
                ("scope", scope_clean.as_str()),
                ("zone", zone_clean),
                ("path", rel_str.as_str()),
            ])
            .send()
            .await
        {
            if resp.status().is_success() {
                let _ = delete_global_doc_internal(state, None, &format!("file:{scope_clean}/{zone_clean}/{rel_str}")).await;
                return Ok("rack_s3".into());
            }
        }
    }

    let root = state.agent_infra.files_root().await;
    let target = root.join(&scope_clean).join(zone_clean).join(&rel);
    if !target.is_file() {
        return Err(format!("Fitxer no trobat: {scope_clean}/{zone_clean}/{rel_str}"));
    }
    fs::remove_file(target).map_err(|e| e.to_string())?;
    let _ = delete_global_doc_internal(state, None, &format!("file:{scope_clean}/{zone_clean}/{rel_str}")).await;
    Ok("local_sovereign".into())
}

// ---------- HTTP Handlers: Human Approvals ----------

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ApprovalsQuery {
    #[serde(default)]
    status: Option<String>,
}

pub(crate) async fn handle_list_approvals(
    State(state): State<ControllerAppState>,
    Query(q): Query<ApprovalsQuery>,
) -> Json<Value> {
    let approvals = state.agent_infra.list_approvals(q.status.as_deref()).await;
    let pending_count = approvals
        .iter()
        .filter(|a| a.status == ApprovalStatus::Pending)
        .count();
    Json(json!({
        "approvals": approvals,
        "pending_count": pending_count,
    }))
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ApprovalDecisionBody {
    #[serde(default)]
    note: Option<String>,
}

pub(crate) async fn handle_approve_action(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    body: Option<Json<ApprovalDecisionBody>>,
) -> Response {
    let note = body.and_then(|b| b.0.note);
    let Some(rec) = state.agent_infra.get_approval(&id).await else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Aprovació '{id}' no trobada") })),
        )
            .into_response();
    };
    if rec.status != ApprovalStatus::Pending {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "L'aprovació ja no està pendent", "approval": rec })),
        )
            .into_response();
    }

    let exec_res = agent_orchestrator::invoke_registered_mcp_tool(
        &state,
        &rec.server_id,
        &rec.tool_name,
        rec.arguments.clone(),
    )
    .await;
    let result_val = match exec_res {
        Ok(v) => json!({ "ok": true, "output": v }),
        Err(e) => json!({ "ok": false, "error": e }),
    };

    match state
        .agent_infra
        .finalize_approval(&id, true, note, Some(result_val))
        .await
    {
        Ok(updated) => {
            state
                .logs
                .log_system(
                    "bitxu-system",
                    "bitxu-agent-0",
                    "approval",
                    &state.instance_id,
                    "INFO",
                    format!(
                        "Aprovació Humana CONCEDIDA per {}.{} (id={}, canal={})",
                        updated.server_id, updated.tool_name, updated.id, updated.source_channel
                    ),
                )
                .await;
            (StatusCode::OK, Json(json!({ "approval": updated }))).into_response()
        }
        Err((sc, msg)) => (sc, Json(json!({ "error": msg }))).into_response(),
    }
}

pub(crate) async fn handle_reject_action(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    body: Option<Json<ApprovalDecisionBody>>,
) -> Response {
    let note = body.and_then(|b| b.0.note);
    match state
        .agent_infra
        .finalize_approval(&id, false, note, None)
        .await
    {
        Ok(updated) => {
            state
                .logs
                .log_system(
                    "bitxu-system",
                    "bitxu-agent-0",
                    "approval",
                    &state.instance_id,
                    "INFO",
                    format!(
                        "Aprovació Humana REBUTJADA per {}.{} (id={})",
                        updated.server_id, updated.tool_name, updated.id
                    ),
                )
                .await;
            (StatusCode::OK, Json(json!({ "approval": updated }))).into_response()
        }
        Err((sc, msg)) => (sc, Json(json!({ "error": msg }))).into_response(),
    }
}

// ---------- HTTP Handlers: Agentic Files ----------

#[derive(Debug, Default, Deserialize)]
pub(crate) struct FilesListQuery {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    zone: Option<String>,
    #[serde(default)]
    q: Option<String>,
}

pub(crate) async fn handle_list_agent_files(
    State(state): State<ControllerAppState>,
    Query(q): Query<FilesListQuery>,
) -> Response {
    match fs_list_files_internal(&state, q.scope.as_deref(), q.zone.as_deref(), q.q.as_deref()).await {
        Ok((backend, files)) => (
            StatusCode::OK,
            Json(json!({
                "backend": backend,
                "scope": sanitize_scope(q.scope.as_deref().unwrap_or("personal")),
                "zones": VALID_ZONES,
                "files": files,
            })),
        )
            .into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct FileReadQuery {
    #[serde(default)]
    scope: Option<String>,
    zone: String,
    path: String,
}

pub(crate) async fn handle_read_agent_file(
    State(state): State<ControllerAppState>,
    Query(q): Query<FileReadQuery>,
) -> Response {
    let scope = q.scope.as_deref().unwrap_or("personal");
    match fs_read_file_internal(&state, scope, &q.zone, &q.path).await {
        Ok((backend, meta, bytes)) => {
            let content_text = std::str::from_utf8(&bytes).ok().map(str::to_string);
            let content_base64 = if content_text.is_none() {
                Some(STANDARD.encode(&bytes))
            } else {
                None
            };
            (
                StatusCode::OK,
                Json(json!({
                    "backend": backend,
                    "file": meta,
                    "content_text": content_text,
                    "content_base64": content_base64,
                })),
            )
                .into_response()
        }
        Err(e) => {
            let sc = if e.contains("no trobat") { StatusCode::NOT_FOUND } else { StatusCode::BAD_REQUEST };
            (sc, Json(json!({ "error": e }))).into_response()
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct FileWriteBody {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default = "default_inbox_zone")]
    zone: String,
    path: String,
    #[serde(default)]
    content_text: Option<String>,
    #[serde(default)]
    content_base64: Option<String>,
    #[serde(default)]
    source: Option<String>,
}

fn default_inbox_zone() -> String {
    "inbox".into()
}

pub(crate) async fn handle_write_agent_file(
    State(state): State<ControllerAppState>,
    Json(body): Json<FileWriteBody>,
) -> Response {
    let bytes = if let Some(b64) = body.content_base64.as_deref() {
        match STANDARD.decode(b64) {
            Ok(b) => b,
            Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": format!("Base64 invàlid: {e}") }))).into_response(),
        }
    } else {
        body.content_text.unwrap_or_default().into_bytes()
    };
    let scope = body.scope.as_deref().unwrap_or("personal");
    let source = body.source.as_deref().unwrap_or("api");
    match fs_write_file_internal(&state, scope, &body.zone, &body.path, &bytes, source, true).await {
        Ok((backend, file)) => (
            StatusCode::CREATED,
            Json(json!({
                "backend": backend,
                "file": file,
                "ingested_event": file.zone == "inbox",
            })),
        )
            .into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct FileMoveBody {
    #[serde(default)]
    scope: Option<String>,
    from_zone: String,
    from_path: String,
    to_zone: String,
    to_path: String,
}

pub(crate) async fn handle_move_agent_file(
    State(state): State<ControllerAppState>,
    Json(body): Json<FileMoveBody>,
) -> Response {
    let scope = body.scope.as_deref().unwrap_or("personal");
    match fs_move_file_internal(
        &state,
        scope,
        &body.from_zone,
        &body.from_path,
        &body.to_zone,
        &body.to_path,
    )
    .await
    {
        Ok((backend, file)) => (StatusCode::OK, Json(json!({ "backend": backend, "file": file }))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
    }
}

pub(crate) async fn handle_delete_agent_file(
    State(state): State<ControllerAppState>,
    Query(q): Query<FileReadQuery>,
) -> Response {
    let scope = q.scope.as_deref().unwrap_or("personal");
    match fs_delete_file_internal(&state, scope, &q.zone, &q.path).await {
        Ok(backend) => (StatusCode::OK, Json(json!({ "deleted": true, "backend": backend }))).into_response(),
        Err(e) => {
            let sc = if e.contains("no trobat") { StatusCode::NOT_FOUND } else { StatusCode::BAD_REQUEST };
            (sc, Json(json!({ "error": e }))).into_response()
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct FileShareLinkBody {
    #[serde(default)]
    scope: Option<String>,
    zone: String,
    path: String,
    #[serde(default = "default_share_ttl")]
    ttl_secs: u64,
}

fn default_share_ttl() -> u64 {
    3600
}

pub(crate) async fn handle_create_share_link(
    State(state): State<ControllerAppState>,
    Json(body): Json<FileShareLinkBody>,
) -> Response {
    let scope = body.scope.as_deref().unwrap_or("personal");
    let zone = match sanitize_zone(&body.zone) {
        Ok(z) => z,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
    };
    let rel = match sanitize_rel_path(&body.path) {
        Ok(r) => r.to_string_lossy().replace('\\', "/"),
        Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
    };
    if fs_read_file_internal(&state, scope, zone, &rel).await.is_err() {
        return (StatusCode::NOT_FOUND, Json(json!({ "error": "Fitxer no trobat" }))).into_response();
    }
    let (token, expires_at) = state
        .agent_infra
        .sign_share_token(scope, zone, &rel, body.ttl_secs)
        .await;
    (
        StatusCode::CREATED,
        Json(json!({
            "token": token,
            "url": format!("/api/agent/files/share/{token}"),
            "expires_at": expires_at,
        })),
    )
        .into_response()
}

pub(crate) async fn handle_download_shared_file(
    State(state): State<ControllerAppState>,
    Path(token): Path<String>,
) -> Response {
    let (scope, zone, path) = match state.agent_infra.verify_share_token(&token).await {
        Ok(v) => v,
        Err(e) => return (StatusCode::FORBIDDEN, Json(json!({ "error": e }))).into_response(),
    };
    match fs_read_file_internal(&state, &scope, &zone, &path).await {
        Ok((_, meta, bytes)) => {
            let mut resp = (StatusCode::OK, bytes).into_response();
            if let Ok(hv) = HeaderValue::from_str(&meta.mime_type) {
                resp.headers_mut().insert(header::CONTENT_TYPE, hv);
            }
            resp
        }
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({ "error": e }))).into_response(),
    }
}

// ---------- HTTP Handlers: Unified Inbound Gateway, Sessions, Allowlist & Memory ----------

#[derive(Debug, Deserialize)]
pub(crate) struct InboundAttachmentInput {
    pub filename: String,
    #[serde(default)]
    pub content_base64: Option<String>,
    #[serde(default)]
    pub content_text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct InboundMessageBody {
    pub channel: String,
    pub sender_id: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub auto_approve_writes: Option<bool>,
    #[serde(default)]
    pub attachments: Vec<InboundAttachmentInput>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub simulate: Option<bool>,
}

pub(crate) async fn handle_agent_inbound(
    State(state): State<ControllerAppState>,
    Json(body): Json<InboundMessageBody>,
) -> Response {
    let channel = body.channel.trim().to_ascii_lowercase();
    let sender_id = body.sender_id.trim().to_string();
    if channel.is_empty() || sender_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal especificar channel i sender_id" })),
        )
            .into_response();
    }

    let trust_level = trust_level_for_channel(&channel);
    let (user_id, resolved_scope) = if is_external_chat_channel(&channel) {
        let key = format!("{channel}:{sender_id}");
        let g = state.agent_infra.inner.read().await;
        match g.allowlist.get(&key) {
            Some(entry) => (
                entry.user_id.clone(),
                body.scope
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(sanitize_scope)
                    .unwrap_or_else(|| entry.scope.clone()),
            ),
            None => {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({
                        "error": "sender_not_allowlisted",
                        "message": format!("El remitent '{sender_id}' al canal '{channel}' no està autoritzat a la llista blanca.")
                    })),
                )
                    .into_response();
            }
        }
    } else {
        (
            sender_id.clone(),
            sanitize_scope(body.scope.as_deref().unwrap_or("personal")),
        )
    };

    // Ingest attachments into /inbox by reference (never embed raw binaries in prompts)
    let mut att_refs = Vec::new();
    for att in &body.attachments {
        let bytes = if let Some(b64) = att.content_base64.as_deref() {
            match STANDARD.decode(b64) {
                Ok(b) => b,
                Err(_) => continue,
            }
        } else {
            att.content_text.clone().unwrap_or_default().into_bytes()
        };
        let safe_name = att.filename.trim().replace('/', "_");
        let dest_path = format!("{}-{safe_name}", Utc::now().format("%Y%m%d%H%M%S"));
        if let Ok((_, file)) =
            fs_write_file_internal(&state, &resolved_scope, "inbox", &dest_path, &bytes, &channel, true)
                .await
        {
            att_refs.push(AgentAttachmentRef {
                filename: att.filename.clone(),
                scope: file.scope,
                zone: file.zone,
                path: file.path,
                mime_type: file.mime_type,
                size_bytes: file.size_bytes as usize,
                sha256: file.sha256,
            });
        }
    }

    // Unified session key per (user_id, scope) across ALL channels
    let session_id = format!("sess-{}-{}", sanitize_scope(&user_id), resolved_scope);
    let now = Utc::now();
    {
        let mut g = state.agent_infra.inner.write().await;
        let sess = g.sessions.entry(session_id.clone()).or_insert_with(|| AgentSessionRecord {
            session_id: session_id.clone(),
            user_id: user_id.clone(),
            scope: resolved_scope.clone(),
            channels: Vec::new(),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
        });
        if !sess.channels.contains(&channel) {
            sess.channels.push(channel.clone());
        }
        sess.messages.push(AgentSessionMessage {
            role: "user".into(),
            content: body.message.clone(),
            channel: channel.clone(),
            sender_id: sender_id.clone(),
            trust_level: trust_level.into(),
            attachments: att_refs.clone(),
            timestamp: now,
        });
        if sess.messages.len() > MAX_SESSION_MESSAGES {
            let drain = sess.messages.len() - MAX_SESSION_MESSAGES;
            sess.messages.drain(0..drain);
        }
        sess.updated_at = now;
    }

    // Security invariant (ADR-0012): untrusted channels can NEVER auto-approve writes!
    let effective_auto_approve = if trust_level == "trusted" {
        body.auto_approve_writes.unwrap_or(false)
    } else {
        false
    };

    let mut instruction = body.message.trim().to_string();
    if !att_refs.is_empty() {
        let refs_summary: Vec<String> = att_refs
            .iter()
            .map(|r| format!("/{}/{} ({}, {} B)", r.zone, r.path, r.mime_type, r.size_bytes))
            .collect();
        instruction = format!("{instruction} [Adjunts a inbox: {}]", refs_summary.join(", "));
    }
    if instruction.is_empty() {
        instruction = "S'han rebut nous fitxers a /inbox".into();
    }

    if channel == "email" {
        let _ = emit_agent_event_internal(
            &state,
            "mail.received",
            &resolved_scope,
            &sender_id,
            json!({ "subject_or_text": body.message, "attachments_count": att_refs.len() }),
        )
        .await;
    }

    let agent_out = agent_orchestrator::run_agent_instruction_internal(
        &state,
        &instruction,
        body.model.as_deref(),
        None,
        effective_auto_approve,
        body.simulate.unwrap_or(false),
        &channel,
        &resolved_scope,
    )
    .await;

    let reply_text = agent_out
        .get("reply")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    {
        let mut g = state.agent_infra.inner.write().await;
        if let Some(sess) = g.sessions.get_mut(&session_id) {
            sess.messages.push(AgentSessionMessage {
                role: "assistant".into(),
                content: reply_text.clone(),
                channel: channel.clone(),
                sender_id: "bitxu-agent".into(),
                trust_level: "trusted".into(),
                attachments: Vec::new(),
                timestamp: Utc::now(),
            });
            sess.updated_at = Utc::now();
        }
    }

    (
        StatusCode::OK,
        Json(json!({
            "session_id": session_id,
            "user_id": user_id,
            "scope": resolved_scope,
            "channel": channel,
            "trust_level": trust_level,
            "auto_approve_effective": effective_auto_approve,
            "attachments_ingested": att_refs,
            "agent": agent_out,
        })),
    )
        .into_response()
}

pub(crate) async fn handle_list_sessions(State(state): State<ControllerAppState>) -> Json<Value> {
    let sessions: Vec<AgentSessionRecord> = state
        .agent_infra
        .inner
        .read()
        .await
        .sessions
        .values()
        .cloned()
        .collect();
    Json(json!({ "sessions": sessions }))
}

pub(crate) async fn handle_get_session(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.agent_infra.inner.read().await.sessions.get(&id).cloned() {
        Some(sess) => (StatusCode::OK, Json(json!({ "session": sess }))).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({ "error": "Sessió no trobada" }))).into_response(),
    }
}

pub(crate) async fn handle_list_allowlist(State(state): State<ControllerAppState>) -> Json<Value> {
    let entries: Vec<ChannelSenderEntry> = state
        .agent_infra
        .inner
        .read()
        .await
        .allowlist
        .values()
        .cloned()
        .collect();
    Json(json!({ "allowlist": entries }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct AllowlistUpsertBody {
    channel: String,
    sender_id: String,
    #[serde(default = "default_admin_user")]
    user_id: String,
    #[serde(default = "default_personal_scope")]
    scope: String,
    #[serde(default)]
    display_name: Option<String>,
}

fn default_admin_user() -> String {
    "admin".into()
}
fn default_personal_scope() -> String {
    "personal".into()
}

pub(crate) async fn handle_upsert_allowlist(
    State(state): State<ControllerAppState>,
    Json(body): Json<AllowlistUpsertBody>,
) -> Response {
    let ch = body.channel.trim().to_ascii_lowercase();
    let sid = body.sender_id.trim().to_string();
    if ch.is_empty() || sid.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "Cal channel i sender_id" }))).into_response();
    }
    let entry = ChannelSenderEntry {
        channel: ch.clone(),
        sender_id: sid.clone(),
        user_id: body.user_id.trim().to_string(),
        scope: sanitize_scope(&body.scope),
        display_name: body.display_name,
        created_at: Utc::now(),
    };
    state
        .agent_infra
        .inner
        .write()
        .await
        .allowlist
        .insert(format!("{ch}:{sid}"), entry.clone());
    (StatusCode::CREATED, Json(json!({ "entry": entry }))).into_response()
}

pub(crate) async fn handle_delete_allowlist(
    State(state): State<ControllerAppState>,
    Path((channel, sender_id)): Path<(String, String)>,
) -> Response {
    let key = format!("{}:{sender_id}", channel.trim().to_ascii_lowercase());
    let removed = state.agent_infra.inner.write().await.allowlist.remove(&key).is_some();
    if removed {
        (StatusCode::OK, Json(json!({ "deleted": true }))).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json(json!({ "error": "Entrada no trobada" }))).into_response()
    }
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct MemoryQuery {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

pub(crate) async fn handle_list_memory(
    State(state): State<ControllerAppState>,
    Query(q): Query<MemoryQuery>,
) -> Json<Value> {
    let items = if let Some(ref query) = q.q.filter(|s| !s.trim().is_empty()) {
        state
            .agent_infra
            .search_memory(query, q.scope.as_deref(), q.limit.unwrap_or(20))
            .await
    } else {
        state.agent_infra.list_memory(q.scope.as_deref()).await
    };
    Json(json!({ "memory": items }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct MemoryCreateBody {
    #[serde(default = "default_personal_scope")]
    scope: String,
    #[serde(default = "default_mem_kind")]
    kind: String,
    title: String,
    content: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    source_ref: Option<String>,
}

fn default_mem_kind() -> String {
    "note".into()
}

pub(crate) async fn handle_create_memory(
    State(state): State<ControllerAppState>,
    Json(body): Json<MemoryCreateBody>,
) -> Response {
    if body.title.trim().is_empty() && body.content.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "Cal indicar title o content" }))).into_response();
    }
    let entry = state
        .agent_infra
        .add_memory(
            &body.scope,
            &body.kind,
            &body.title,
            &body.content,
            body.tags,
            body.source_ref,
        )
        .await;
    let _ = index_global_doc_internal(
        &state,
        GlobalIndexDoc {
            id: format!("mem:{}", entry.id),
            index: crate::rag::sanitize_index_name(None),
            title: entry.title.clone(),
            content: entry.content.clone(),
            module_id: "memory".into(),
            kind: entry.kind.clone(),
            scope: entry.scope.clone(),
            zone: String::new(),
            path: entry.source_ref.clone().unwrap_or_default(),
            updated_at: Utc::now(),
        },
    )
    .await;
    (StatusCode::CREATED, Json(json!({ "entry": entry }))).into_response()
}

// ---------- HTTP Handlers: Scheduler & Event Bus ----------

pub(crate) async fn handle_list_triggers(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(json!({ "triggers": state.agent_infra.list_triggers().await }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct CreateTriggerBody {
    name: String,
    kind: String,
    #[serde(default)]
    event_type: Option<String>,
    #[serde(default)]
    interval_secs: Option<u64>,
    #[serde(default = "default_personal_scope")]
    scope: String,
    instruction: String,
    #[serde(default)]
    max_steps: Option<usize>,
    #[serde(default)]
    max_tokens: Option<usize>,
    #[serde(default)]
    cooldown_secs: Option<u64>,
    #[serde(default = "default_true")]
    enabled: bool,
}

pub(crate) async fn handle_create_trigger(
    State(state): State<ControllerAppState>,
    Json(body): Json<CreateTriggerBody>,
) -> Response {
    let kind = body.kind.trim().to_ascii_lowercase();
    if kind != "schedule" && kind != "event" {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "kind ha de ser 'schedule' o 'event'" })),
        )
            .into_response();
    }
    let rule = AgentTriggerRule {
        id: format!("trg-{}", Uuid::new_v4().simple()),
        name: body.name.trim().to_string(),
        kind,
        event_type: body.event_type.map(|s| s.trim().to_ascii_lowercase()),
        interval_secs: body.interval_secs.map(|s| s.max(10)),
        scope: sanitize_scope(&body.scope),
        instruction: body.instruction.trim().to_string(),
        max_steps: body.max_steps.unwrap_or(4).clamp(1, 12),
        max_tokens: body.max_tokens.unwrap_or(1024).clamp(64, 16_384),
        cooldown_secs: body.cooldown_secs.unwrap_or(60),
        enabled: body.enabled,
        created_at: Utc::now(),
        last_fired_at: None,
        fire_count: 0,
    };
    state
        .agent_infra
        .inner
        .write()
        .await
        .triggers
        .insert(rule.id.clone(), rule.clone());
    (StatusCode::CREATED, Json(json!({ "trigger": rule }))).into_response()
}

pub(crate) async fn handle_delete_trigger(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    let deleted = state.agent_infra.inner.write().await.triggers.remove(&id).is_some();
    if deleted {
        (StatusCode::OK, Json(json!({ "deleted": true }))).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json(json!({ "error": "Trigger no trobat" }))).into_response()
    }
}

pub async fn fire_trigger_internal(
    state: &ControllerAppState,
    rule_id: &str,
    source_label: &str,
) -> Result<Value, String> {
    let rule = {
        let mut g = state.agent_infra.inner.write().await;
        let Some(r) = g.triggers.get_mut(rule_id) else {
            return Err(format!("Trigger '{rule_id}' no trobat"));
        };
        r.last_fired_at = Some(Utc::now());
        r.fire_count += 1;
        r.clone()
    };
    // Autonomous triggers ALWAYS execute with auto_approve_writes=false
    let out = Box::pin(agent_orchestrator::run_agent_instruction_internal(
        state,
        &rule.instruction,
        None,
        Some(rule.max_steps),
        false,
        false,
        source_label,
        &rule.scope,
    ))
    .await;
    Ok(out)
}

pub(crate) async fn handle_run_trigger(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match fire_trigger_internal(&state, &id, &format!("trigger:{id}")).await {
        Ok(result) => (StatusCode::OK, Json(json!({ "trigger_id": id, "result": result }))).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({ "error": e }))).into_response(),
    }
}

pub(crate) async fn emit_agent_event_internal(
    state: &ControllerAppState,
    event_type: &str,
    scope: &str,
    source: &str,
    payload: Value,
) -> AgentEventRecord {
    let et = event_type.trim().to_ascii_lowercase();
    let sc = sanitize_scope(scope);
    let now = Utc::now();

    let matching_ids: Vec<String> = {
        let g = state.agent_infra.inner.read().await;
        g.triggers
            .values()
            .filter(|r| {
                if !r.enabled || r.kind != "event" {
                    return false;
                }
                if r.event_type.as_deref() != Some(et.as_str()) {
                    return false;
                }
                if r.scope != "all" && r.scope != sc {
                    return false;
                }
                if let Some(prev) = r.last_fired_at {
                    if (now - prev).num_seconds() < r.cooldown_secs as i64 {
                        return false;
                    }
                }
                true
            })
            .map(|r| r.id.clone())
            .collect()
    };

    for rid in &matching_ids {
        let _ = fire_trigger_internal(state, rid, &format!("event:{et}")).await;
    }

    let ev = AgentEventRecord {
        id: format!("evt-{}", Uuid::new_v4().simple()),
        event_type: et,
        scope: sc,
        source: source.into(),
        payload,
        triggered_rule_ids: matching_ids,
        timestamp: now,
    };
    let mut g = state.agent_infra.inner.write().await;
    g.events.insert(0, ev.clone());
    if g.events.len() > MAX_EVENTS_STORED {
        g.events.truncate(MAX_EVENTS_STORED);
    }
    ev
}

pub(crate) async fn handle_list_events(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(json!({ "events": state.agent_infra.inner.read().await.events.clone() }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct EmitEventBody {
    event_type: String,
    #[serde(default = "default_personal_scope")]
    scope: String,
    #[serde(default = "default_api_source")]
    source: String,
    #[serde(default)]
    payload: Value,
}

fn default_api_source() -> String {
    "api".into()
}

pub(crate) async fn handle_emit_event(
    State(state): State<ControllerAppState>,
    Json(body): Json<EmitEventBody>,
) -> Json<Value> {
    let ev = emit_agent_event_internal(&state, &body.event_type, &body.scope, &body.source, body.payload).await;
    Json(json!({ "event": ev }))
}

#[allow(dead_code)]
pub fn is_mail_module(m: &BitxuModuleManifest) -> bool {
    m.id == "stalwart-mail"
}

// ---------- Global Server Llull Search Index (`bitxu-global`) ----------

pub async fn resolve_llull_target(
    state: &ControllerAppState,
) -> Option<(String, String, Option<String>)> {
    let default_index = std::env::var("BITXU_LLULL_INDEX")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "bitxu-global".into());
    let env_token = std::env::var("BITXU_LLULL_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if let Ok(env_url) = std::env::var("BITXU_LLULL_URL") {
        let trimmed = env_url.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return Some((trimmed.to_string(), default_index, env_token));
        }
    }

    let conns = state.ai.agent.export_connectors().await;
    conns
        .into_iter()
        .find(|c| c.id == "llull_search" && (c.status == "paired" || c.status == "active"))
        .map(|c| {
            let base = c.endpoint.trim().trim_end_matches('/').to_string();
            let tok = env_token.or(c.auth_token);
            (base, default_index, tok)
        })
}

fn url_encode_param(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

pub async fn index_global_doc_internal(state: &ControllerAppState, mut doc: GlobalIndexDoc) -> Value {
    doc.index = crate::rag::sanitize_index_name(Some(&doc.index));
    let doc_id = doc.id.clone();
    let idx = doc.index.clone();
    {
        let mut g = state.agent_infra.inner.write().await;
        g.global_index
            .insert(crate::rag::composite_doc_key(&idx, &doc_id), doc.clone());
    }
    let mut pushed_to_llull = false;
    let mut llull_error: Option<String> = None;

    if let Some((base, _default_idx, tok)) = resolve_llull_target(state).await {
        let url = format!("{base}/v1/{idx}/index");
        let payload = json!({
            "id": doc.id,
            "action": "INDEX",
            "fields": {
                "title": doc.title,
                "content": doc.content,
                "module_id": doc.module_id,
                "kind": doc.kind,
                "scope": doc.scope,
                "zone": doc.zone,
                "path": doc.path,
                "index": idx,
            }
        });
        let mut req = state.http_client.post(&url).json(&payload);
        if let Some(t) = tok {
            req = req.bearer_auth(t);
        }
        match req.send().await {
            Ok(resp) if resp.status().is_success() => pushed_to_llull = true,
            Ok(resp) => llull_error = Some(format!("HTTP {}", resp.status())),
            Err(e) => llull_error = Some(e.to_string()),
        }
    }

    let (chunks, model, backend) = crate::rag::upsert_document_rag(state, &doc).await;

    json!({
        "ok": true,
        "id": doc_id,
        "action": "INDEX",
        "index": idx,
        "pushed_to_llull": pushed_to_llull,
        "llull_error": llull_error,
        "rag_chunks_indexed": chunks,
        "rag_embed_model": model,
        "rag_embed_backend": backend,
        "bolt_only": true,
    })
}

pub async fn delete_global_doc_internal(
    state: &ControllerAppState,
    index: Option<&str>,
    doc_id: &str,
) -> Value {
    let idx = crate::rag::sanitize_index_name(index);
    {
        let mut g = state.agent_infra.inner.write().await;
        g.global_index
            .remove(&crate::rag::composite_doc_key(&idx, doc_id));
    }
    let mut pushed_to_llull = false;
    if let Some((base, _default_idx, tok)) = resolve_llull_target(state).await {
        let url = format!("{base}/v1/{idx}/index");
        let mut req = state
            .http_client
            .post(&url)
            .json(&json!({ "id": doc_id, "action": "DELETE" }));
        if let Some(t) = tok {
            req = req.bearer_auth(t);
        }
        if let Ok(resp) = req.send().await {
            pushed_to_llull = resp.status().is_success();
        }
    }
    let rag_deleted = crate::rag::delete_document_rag(state, &idx, doc_id).await;
    json!({
        "ok": true,
        "id": doc_id,
        "action": "DELETE",
        "index": idx,
        "pushed_to_llull": pushed_to_llull,
        "rag_chunks_deleted": rag_deleted,
    })
}

async fn lexical_search_index(
    state: &ControllerAppState,
    idx: &str,
    query: &str,
    scope: Option<&str>,
    module_id: Option<&str>,
    limit: usize,
) -> Value {
    let q_trim = query.trim();
    let max_hits = limit.clamp(1, 50);
    let scope_norm = scope.filter(|s| !s.trim().is_empty()).map(sanitize_scope);
    let mod_norm = module_id.filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_ascii_lowercase());

    if let Some((base, _default_idx, tok)) = resolve_llull_target(state).await {
        let url = format!(
            "{base}/v1/{idx}/search?q={}&fuzzy=true&hits_per_page={max_hits}",
            url_encode_param(q_trim)
        );
        let mut req = state.http_client.get(&url);
        if let Some(t) = tok {
            req = req.bearer_auth(t);
        }
        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<Value>().await {
                    let hits: Vec<Value> = val
                        .get("hits")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|h| {
                            let ok_scope = scope_norm.as_deref().is_none_or(|sc| {
                                h.pointer("/fields/scope").and_then(Value::as_str) == Some(sc)
                            });
                            let ok_mod = mod_norm.as_deref().is_none_or(|md| {
                                h.pointer("/fields/module_id")
                                    .and_then(Value::as_str)
                                    .is_some_and(|m| m.eq_ignore_ascii_case(md))
                            });
                            ok_scope && ok_mod
                        })
                        .take(max_hits)
                        .collect();
                    return json!({
                        "engine": "llull",
                        "index": idx,
                        "query": q_trim,
                        "total_hits": hits.len(),
                        "hits": hits,
                    });
                }
            }
        }
    }

    // Fallback: lexical search over the local mirror (strictly the same index)
    let terms: Vec<String> = q_trim
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 2)
        .map(str::to_string)
        .collect();
    let g = state.agent_infra.inner.read().await;
    let mut scored: Vec<(usize, &GlobalIndexDoc)> = g
        .global_index
        .values()
        .filter(|d| d.index == idx)
        .filter(|d| scope_norm.as_deref().is_none_or(|sc| d.scope == sc))
        .filter(|d| {
            mod_norm
                .as_deref()
                .is_none_or(|md| d.module_id.eq_ignore_ascii_case(md))
        })
        .filter_map(|d| {
            if terms.is_empty() {
                return Some((1, d));
            }
            let hay = format!("{} {} {}", d.title, d.content, d.path).to_lowercase();
            let hits = terms.iter().filter(|t| hay.contains(t.as_str())).count();
            if hits > 0 { Some((hits, d)) } else { None }
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.updated_at.cmp(&a.1.updated_at)));
    let hits: Vec<Value> = scored
        .into_iter()
        .take(max_hits)
        .map(|(sc, d)| {
            json!({
                "id": d.id,
                "score": (sc as f64 / terms.len().max(1) as f64),
                "fields": {
                    "title": d.title,
                    "content": d.content.chars().take(400).collect::<String>(),
                    "module_id": d.module_id,
                    "kind": d.kind,
                    "scope": d.scope,
                    "zone": d.zone,
                    "path": d.path,
                }
            })
        })
        .collect();
    json!({
        "engine": "local_fallback",
        "index": idx,
        "query": q_trim,
        "total_hits": hits.len(),
        "hits": hits,
    })
}

pub async fn search_unified_internal(
    state: &ControllerAppState,
    query: &str,
    index: Option<&str>,
    mode: Option<&str>,
    scope: Option<&str>,
    module_id: Option<&str>,
    limit: usize,
) -> Value {
    let idx = crate::rag::sanitize_index_name(index);
    let m = match mode.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("lexical") => "lexical",
        Some("semantic") => "semantic",
        _ => "hybrid",
    };
    let max_hits = limit.clamp(1, 50);
    let q_trim = query.trim();

    let mut lexical_engine = "local_fallback".to_string();
    let mut lex_hits: Vec<Value> = Vec::new();
    if m != "semantic" {
        let lex = lexical_search_index(state, &idx, q_trim, scope, module_id, max_hits).await;
        lexical_engine = lex["engine"].as_str().unwrap_or("local_fallback").to_string();
        lex_hits = lex["hits"].as_array().cloned().unwrap_or_default();
    }
    let mut sem_hits: Vec<Value> = Vec::new();
    if m != "lexical" {
        let sem = crate::rag::semantic_search_index(state, &idx, q_trim, scope, module_id, max_hits).await;
        sem_hits = sem["hits"].as_array().cloned().unwrap_or_default();
    }
    let (lex_n, sem_n) = (lex_hits.len(), sem_hits.len());

    match m {
        "lexical" => json!({
            "engine": lexical_engine,
            "mode": "lexical",
            "index": idx,
            "query": q_trim,
            "total_hits": lex_n,
            "hits": lex_hits,
        }),
        "semantic" => json!({
            "engine": "bolt_rag",
            "mode": "semantic",
            "bolt_only": true,
            "index": idx,
            "query": q_trim,
            "total_hits": sem_n,
            "hits": sem_hits,
        }),
        _ => {
            let fused = crate::rag::fuse_hybrid_rrf(&idx, lex_hits, sem_hits, max_hits);
            json!({
                "engine": lexical_engine,
                "rag_engine": "bolt_rag",
                "mode": "hybrid",
                "bolt_only": true,
                "index": idx,
                "query": q_trim,
                "lexical_hits_count": lex_n,
                "semantic_hits_count": sem_n,
                "total_hits": fused.len(),
                "hits": fused,
            })
        }
    }
}

pub async fn search_global_index_internal(
    state: &ControllerAppState,
    query: &str,
    scope: Option<&str>,
    module_id: Option<&str>,
    limit: usize,
) -> Value {
    search_unified_internal(state, query, None, Some("hybrid"), scope, module_id, limit).await
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct GlobalSearchQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    index: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    module_id: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

pub(crate) async fn handle_global_search(
    State(state): State<ControllerAppState>,
    Query(q): Query<GlobalSearchQuery>,
) -> Json<Value> {
    Json(
        search_unified_internal(
            &state,
            &q.q,
            q.index.as_deref(),
            q.mode.as_deref(),
            q.scope.as_deref(),
            q.module_id.as_deref(),
            q.limit.unwrap_or(20),
        )
        .await,
    )
}

#[derive(Debug, Deserialize)]
pub(crate) struct GlobalIndexPushBody {
    id: String,
    #[serde(default)]
    index: Option<String>,
    #[serde(default = "default_index_action")]
    action: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    content: String,
    #[serde(default = "default_module_id")]
    module_id: String,
    #[serde(default = "default_doc_kind")]
    kind: String,
    #[serde(default = "default_personal_scope")]
    scope: String,
    #[serde(default)]
    zone: String,
    #[serde(default)]
    path: String,
}

fn default_index_action() -> String {
    "INDEX".into()
}
fn default_module_id() -> String {
    "external".into()
}
fn default_doc_kind() -> String {
    "document".into()
}

pub(crate) async fn handle_global_index_push(
    State(state): State<ControllerAppState>,
    Json(body): Json<GlobalIndexPushBody>,
) -> Response {
    let id = body.id.trim();
    if id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar 'id' del document" })),
        )
            .into_response();
    }
    let action = body.action.trim().to_ascii_uppercase();
    let res = if action == "DELETE" {
        delete_global_doc_internal(&state, body.index.as_deref(), id).await
    } else {
        index_global_doc_internal(
            &state,
            GlobalIndexDoc {
                id: id.to_string(),
                index: crate::rag::sanitize_index_name(body.index.as_deref()),
                title: body.title,
                content: body.content,
                module_id: body.module_id,
                kind: body.kind,
                scope: sanitize_scope(&body.scope),
                zone: body.zone,
                path: body.path,
                updated_at: Utc::now(),
            },
        )
        .await
    };
    (StatusCode::OK, Json(res)).into_response()
}
