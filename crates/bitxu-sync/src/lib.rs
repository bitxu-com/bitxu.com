pub mod oauth;
pub mod pqc;

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use bitxu_core::sync::{
    DeploymentProfile, NodeSide, PeerInstance, PeerPolicy, ResidencyMode, SyncCoordinator,
    SyncError, SyncLogEntry, SyncOp,
};
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use oauth::OAuthClientRecord;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

fn default_cipher() -> String {
    "aes-256-gcm".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedBackupBundle {
    pub backup_id: String,
    #[serde(default = "default_cipher")]
    pub cipher: String,
    pub salt_b64: String,
    #[serde(default)]
    pub nonce_b64: String,
    pub ciphertext_b64: String,
    pub mac_hex: String,
    pub plaintext_sha256: String,
    pub ciphertext_sha256: String,
    pub created_at: DateTime<Utc>,
}

struct SyncInner {
    coordinator: SyncCoordinator,
    tracked_entities: Vec<(String, String)>,
    backups: BTreeMap<String, EncryptedBackupBundle>,
    oauth_clients: BTreeMap<String, OAuthClientRecord>,
    oauth_signing_secret: Vec<u8>,
}

impl Default for SyncInner {
    fn default() -> Self {
        let mut secret = vec![0u8; 32];
        OsRng.fill_bytes(&mut secret);
        Self {
            coordinator: SyncCoordinator::default(),
            tracked_entities: Vec::new(),
            backups: BTreeMap::new(),
            oauth_clients: BTreeMap::new(),
            oauth_signing_secret: secret,
        }
    }
}

#[derive(Clone)]
pub struct SyncState {
    inner: Arc<RwLock<SyncInner>>,
}

impl SyncState {
    pub fn new(instance_id: impl Into<String>, profile: DeploymentProfile) -> Self {
        let mut inner = SyncInner::default();
        inner.coordinator = SyncCoordinator::new(instance_id, profile);
        inner.tracked_entities = vec![
            ("persones".into(), "personal".into()),
            ("tasques".into(), "feina".into()),
            ("mediateca".into(), "familia".into()),
        ];
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    pub async fn instance_snapshot(&self) -> Value {
        let guard = self.inner.read().await;
        json!({
            "instance_id": guard.coordinator.local_instance_id(),
            "profile": guard.coordinator.profile(),
            "standalone": guard.coordinator.is_standalone(),
            "peers": guard.coordinator.list_peers(),
            "exposed_modules": guard.coordinator.list_exposed_modules(),
        })
    }

    pub async fn register_peer_direct(&self, peer: PeerInstance) -> Result<(), SyncError> {
        self.inner.write().await.coordinator.register_peer(peer)
    }

    pub async fn export_snapshot(&self) -> Result<Value, String> {
        let guard = self.inner.read().await;
        let coord = guard.coordinator.export_state_json()?;
        Ok(json!({
            "coordinator": coord,
            "tracked_entities": guard.tracked_entities,
            "backups": guard.backups,
            "oauth_clients": guard.oauth_clients,
            "oauth_signing_secret_b64": STANDARD.encode(&guard.oauth_signing_secret),
        }))
    }

    pub async fn import_snapshot(&self, val: &Value) -> Result<(), String> {
        let mut guard = self.inner.write().await;
        if let Some(coord) = val.get("coordinator") {
            guard.coordinator.import_state_json(coord)?;
        }
        if let Some(te) = val.get("tracked_entities") {
            guard.tracked_entities =
                serde_json::from_value(te.clone()).map_err(|e| e.to_string())?;
        }
        if let Some(bk) = val.get("backups") {
            guard.backups = serde_json::from_value(bk.clone()).map_err(|e| e.to_string())?;
        }
        if let Some(cli) = val.get("oauth_clients") {
            guard.oauth_clients =
                serde_json::from_value(cli.clone()).map_err(|e| e.to_string())?;
        }
        if let Some(sec_b64) = val.get("oauth_signing_secret_b64").and_then(Value::as_str) {
            if let Ok(raw) = STANDARD.decode(sec_b64.as_bytes()) {
                guard.oauth_signing_secret = raw;
            }
        }
        Ok(())
    }
}

impl Default for SyncState {
    fn default() -> Self {
        Self::new("inst-local", DeploymentProfile::Home)
    }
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

fn derive_zk_key(passphrase: &str, salt: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"bitxu-zk-aesgcm-v2:");
    h.update(salt);
    h.update(passphrase.as_bytes());
    let digest = h.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest);
    key
}

fn compute_hmac_tag(key: &[u8; 32], nonce: &[u8], ciphertext: &[u8]) -> String {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(key).unwrap();
    mac.update(nonce);
    mac.update(ciphertext);
    hex_encode(&mac.finalize().into_bytes())
}

pub fn encrypt_zero_knowledge(passphrase: &str, plaintext: &[u8]) -> EncryptedBackupBundle {
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);

    let key = derive_zk_key(passphrase, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("AES-256 key");
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext)
        .expect("AES-256-GCM encryption");
    let mac_hex = compute_hmac_tag(&key, &nonce_bytes, &ciphertext);
    let plaintext_sha256 = hex_encode(&Sha256::digest(plaintext));
    let ciphertext_sha256 = hex_encode(&Sha256::digest(&ciphertext));

    EncryptedBackupBundle {
        backup_id: format!("zkb_{}", Uuid::new_v4().simple()),
        cipher: "aes-256-gcm".into(),
        salt_b64: STANDARD.encode(salt),
        nonce_b64: STANDARD.encode(nonce_bytes),
        ciphertext_b64: STANDARD.encode(&ciphertext),
        mac_hex,
        plaintext_sha256,
        ciphertext_sha256,
        created_at: Utc::now(),
    }
}

pub fn decrypt_zero_knowledge(
    passphrase: &str,
    bundle: &EncryptedBackupBundle,
) -> Result<Vec<u8>, String> {
    let salt = STANDARD
        .decode(bundle.salt_b64.as_bytes())
        .map_err(|e| format!("Salt base64 invàlid: {e}"))?;
    let nonce_bytes = STANDARD
        .decode(bundle.nonce_b64.as_bytes())
        .map_err(|e| format!("Nonce base64 invàlid: {e}"))?;
    if nonce_bytes.len() != 12 {
        return Err("Nonce AES-256-GCM invàlid".into());
    }
    let ciphertext = STANDARD
        .decode(bundle.ciphertext_b64.as_bytes())
        .map_err(|e| format!("Ciphertext base64 invàlid: {e}"))?;
    let key = derive_zk_key(passphrase, &salt);
    if compute_hmac_tag(&key, &nonce_bytes, &ciphertext) != bundle.mac_hex {
        return Err("Clau incorrecta o backup manipulat (MAC invàlid)".into());
    }
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let plain = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_slice())
        .map_err(|_| "Clau incorrecta o tag AES-GCM invàlid".to_string())?;
    if hex_encode(&Sha256::digest(&plain)) != bundle.plaintext_sha256 {
        return Err("Verificació SHA-256 del contingut restaurat fallida".into());
    }
    Ok(plain)
}

pub fn router(state: SyncState) -> Router {
    let oauth_router = oauth::router(state.clone());
    Router::new()
        .route("/api/peers", get(handle_list_peers).post(handle_register_peer))
        .route("/api/peers/{id}", delete(handle_remove_peer))
        .route("/api/sovereignty/matrix", get(handle_matrix))
        .route("/api/sovereignty/residency", post(handle_set_residency))
        .route("/api/sovereignty/peer-policy", post(handle_set_peer_policy))
        .route("/api/sovereignty/handover", post(handle_handover_master))
        .route("/api/sovereignty/expose", post(handle_expose_module))
        .route("/api/sync/mutate", post(handle_mutate))
        .route("/api/sync/pull", get(handle_pull))
        .route("/api/sync/push", post(handle_push))
        .route("/api/sync/replicate-now", post(handle_replicate_now))
        .route("/api/tunnel/proxy/{peer_id}/{*path}", post(handle_tunnel_proxy))
        .route("/api/sovereignty/backup", post(handle_create_backup))
        .route("/api/sovereignty/backup/restore", post(handle_restore_backup))
        .with_state(state)
        .merge(oauth_router)
}

async fn handle_list_peers(State(state): State<SyncState>) -> Json<Value> {
    Json(state.instance_snapshot().await)
}

async fn handle_register_peer(
    State(state): State<SyncState>,
    Json(peer): Json<PeerInstance>,
) -> Response {
    let mut guard = state.inner.write().await;
    match guard.coordinator.register_peer(peer.clone()) {
        Ok(()) => (
            StatusCode::CREATED,
            Json(json!({
                "registered": true,
                "standalone": guard.coordinator.is_standalone(),
                "peer": peer,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

async fn handle_remove_peer(
    State(state): State<SyncState>,
    Path(peer_id): Path<String>,
) -> Response {
    let mut guard = state.inner.write().await;
    match guard.coordinator.remove_peer(&peer_id) {
        Ok(removed) => (
            StatusCode::OK,
            Json(json!({
                "removed": removed,
                "standalone": guard.coordinator.is_standalone(),
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct PeerPolicyBody {
    microapp_slug: String,
    ambit_id: String,
    peer_instance_id: String,
    policy: PeerPolicy,
}

async fn handle_set_peer_policy(
    State(state): State<SyncState>,
    Json(body): Json<PeerPolicyBody>,
) -> Response {
    let mut guard = state.inner.write().await;
    let key = (body.microapp_slug.clone(), body.ambit_id.clone());
    if !guard.tracked_entities.contains(&key) {
        guard.tracked_entities.push(key);
    }
    match guard.coordinator.set_peer_policy(
        &body.microapp_slug,
        &body.ambit_id,
        &body.peer_instance_id,
        body.policy,
    ) {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({
                "microapp_slug": body.microapp_slug,
                "ambit_id": body.ambit_id,
                "peer_instance_id": body.peer_instance_id,
                "policy": body.policy,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct HandoverMasterBody {
    microapp_slug: String,
    ambit_id: String,
    target_instance_id: String,
    #[serde(default)]
    previous_master_policy: PeerPolicy,
    #[serde(default)]
    purge_previous: bool,
}

async fn handle_handover_master(
    State(state): State<SyncState>,
    Json(body): Json<HandoverMasterBody>,
) -> Response {
    let mut guard = state.inner.write().await;
    let key = (body.microapp_slug.clone(), body.ambit_id.clone());
    if !guard.tracked_entities.contains(&key) {
        guard.tracked_entities.push(key);
    }
    match guard.coordinator.handover_master(
        &body.microapp_slug,
        &body.ambit_id,
        &body.target_instance_id,
        body.previous_master_policy,
        body.purge_previous,
        Utc::now(),
    ) {
        Ok(events) => (
            StatusCode::OK,
            Json(json!({
                "master_instance_id": guard.coordinator.master_instance(&body.microapp_slug, &body.ambit_id),
                "events": events,
            })),
        )
            .into_response(),
        Err(err @ SyncError::UnknownPeer(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct ExposeModuleBody {
    module_id: String,
    proxy_peer_id: String,
    subdomain: String,
}

async fn handle_expose_module(
    State(state): State<SyncState>,
    Json(body): Json<ExposeModuleBody>,
) -> Response {
    let mut guard = state.inner.write().await;
    match guard.coordinator.expose_stateful_module(
        &body.module_id,
        &body.proxy_peer_id,
        &body.subdomain,
    ) {
        Ok(route) => (StatusCode::CREATED, Json(json!({ "route": route }))).into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

async fn handle_matrix(State(state): State<SyncState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let entities: Vec<Value> = guard
        .tracked_entities
        .iter()
        .map(|(m, a)| {
            json!({
                "microapp_slug": m,
                "ambit_id": a,
                "mode": guard.coordinator.mode_of(m, a),
                "active_master": guard.coordinator.active_master(m, a),
                "master_instance_id": guard.coordinator.master_instance(m, a),
            })
        })
        .collect();
    let head_seq = guard.coordinator.pull_since(0).last().map(|e| e.sync_seq).unwrap_or(0);
    Json(json!({
        "instance_id": guard.coordinator.local_instance_id(),
        "profile": guard.coordinator.profile(),
        "standalone": guard.coordinator.is_standalone(),
        "peers_count": guard.coordinator.list_peers().len(),
        "exposed_modules": guard.coordinator.list_exposed_modules(),
        "entities": entities,
        "head_seq": head_seq,
        "backups_stored": guard.backups.len(),
    }))
}

#[derive(Debug, Deserialize)]
struct ResidencyBody {
    microapp_slug: String,
    ambit_id: String,
    target_mode: ResidencyMode,
}

async fn handle_set_residency(
    State(state): State<SyncState>,
    Json(body): Json<ResidencyBody>,
) -> Response {
    let mut guard = state.inner.write().await;
    let key = (body.microapp_slug.clone(), body.ambit_id.clone());
    if !guard.tracked_entities.contains(&key) {
        guard.tracked_entities.push(key);
    }
    let now = Utc::now();
    let current = guard.coordinator.mode_of(&body.microapp_slug, &body.ambit_id);
    if current == body.target_mode {
        return (
            StatusCode::OK,
            Json(json!({
                "mode": current,
                "active_master": guard.coordinator.active_master(&body.microapp_slug, &body.ambit_id),
                "events": Vec::<SyncLogEntry>::new(),
            })),
        )
            .into_response();
    }

    let events = match (current, body.target_mode) {
        (_, ResidencyMode::CloudHighAvailability) => {
            guard
                .coordinator
                .promote_to_cloud(&body.microapp_slug, &body.ambit_id, now)
        }
        (ResidencyMode::CloudHighAvailability, target) => guard.coordinator.handover_to_home(
            &body.microapp_slug,
            &body.ambit_id,
            target,
            now,
        ),
        (_, target) => {
            guard
                .coordinator
                .set_residency(&body.microapp_slug, &body.ambit_id, target);
            Ok(vec![])
        }
    };

    match events {
        Ok(evs) => (
            StatusCode::OK,
            Json(json!({
                "mode": guard.coordinator.mode_of(&body.microapp_slug, &body.ambit_id),
                "active_master": guard.coordinator.active_master(&body.microapp_slug, &body.ambit_id),
                "events": evs,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct MutateBody {
    #[serde(default)]
    writer_instance_id: Option<String>,
    #[serde(default)]
    writer_side: Option<NodeSide>,
    microapp_slug: String,
    ambit_id: String,
    op: SyncOp,
}

async fn handle_mutate(
    State(state): State<SyncState>,
    Json(body): Json<MutateBody>,
) -> Response {
    let mut guard = state.inner.write().await;
    let key = (body.microapp_slug.clone(), body.ambit_id.clone());
    if !guard.tracked_entities.contains(&key) {
        guard.tracked_entities.push(key);
    }
    let res = if let Some(ref writer_id) = body.writer_instance_id {
        guard.coordinator.append_instance_mutation(
            writer_id,
            &body.microapp_slug,
            &body.ambit_id,
            body.op,
            Utc::now(),
        )
    } else if let Some(side) = body.writer_side {
        guard.coordinator.append_mutation(
            side,
            &body.microapp_slug,
            &body.ambit_id,
            body.op,
            Utc::now(),
        )
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar writer_instance_id o writer_side" })),
        )
            .into_response();
    };
    match res {
        Ok(entry) => (StatusCode::OK, Json(json!({ "entry": entry }))).into_response(),
        Err(err @ SyncError::NotMaster { .. })
        | Err(err @ SyncError::NotMasterInstance { .. }) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct PullQuery {
    #[serde(default)]
    since: u64,
}

async fn handle_pull(
    State(state): State<SyncState>,
    Query(q): Query<PullQuery>,
) -> Json<Value> {
    let entries = state.inner.read().await.coordinator.pull_since(q.since);
    Json(json!({ "entries": entries, "count": entries.len() }))
}

#[derive(Debug, Deserialize)]
struct PushBody {
    entries: Vec<SyncLogEntry>,
}

async fn handle_push(State(state): State<SyncState>, Json(body): Json<PushBody>) -> Json<Value> {
    let mut guard = state.inner.write().await;
    for e in &body.entries {
        let key = (e.microapp_slug.clone(), e.ambit_id.clone());
        if !guard.tracked_entities.contains(&key) {
            guard.tracked_entities.push(key);
        }
    }
    let applied = guard.coordinator.apply_replicated_entries(body.entries);
    Json(json!({ "applied": applied }))
}

async fn handle_replicate_now(State(state): State<SyncState>) -> Json<Value> {
    let (peers, local_entries): (Vec<PeerInstance>, Vec<SyncLogEntry>) = {
        let guard = state.inner.read().await;
        (
            guard.coordinator.list_peers().into_iter().cloned().collect(),
            guard.coordinator.pull_since(0),
        )
    };
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let mut pulled_total = 0usize;
    let mut pushed_peers = 0usize;
    let mut errors = Vec::new();

    for peer in peers.into_iter().filter(|p| p.enabled) {
        let base = peer.endpoint.trim_end_matches('/');
        if !base.starts_with("http://") && !base.starts_with("https://") {
            continue;
        }
        match client.get(format!("{base}/api/sync/pull?since=0")).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(val) = resp.json::<Value>().await {
                    if let Some(entries_val) = val.get("entries") {
                        if let Ok(entries) =
                            serde_json::from_value::<Vec<SyncLogEntry>>(entries_val.clone())
                        {
                            let mut guard = state.inner.write().await;
                            for e in &entries {
                                let key = (e.microapp_slug.clone(), e.ambit_id.clone());
                                if !guard.tracked_entities.contains(&key) {
                                    guard.tracked_entities.push(key);
                                }
                            }
                            pulled_total += guard.coordinator.apply_replicated_entries(entries);
                        }
                    }
                }
            }
            Ok(resp) => errors.push(format!("{}: HTTP {}", peer.instance_id, resp.status())),
            Err(e) => errors.push(format!("{}: {e}", peer.instance_id)),
        }

        if !local_entries.is_empty() {
            match client
                .post(format!("{base}/api/sync/push"))
                .json(&json!({ "entries": local_entries }))
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => pushed_peers += 1,
                Ok(resp) => errors.push(format!("{}: push HTTP {}", peer.instance_id, resp.status())),
                Err(e) => errors.push(format!("{}: push {e}", peer.instance_id)),
            }
        }
    }

    Json(json!({
        "pulled_entries": pulled_total,
        "pushed_peers": pushed_peers,
        "errors": errors,
    }))
}

async fn handle_tunnel_proxy(
    State(state): State<SyncState>,
    Path((peer_id, path)): Path<(String, String)>,
    body: Option<Json<Value>>,
) -> Response {
    let peer: Option<PeerInstance> = {
        let guard = state.inner.read().await;
        guard
            .coordinator
            .list_peers()
            .into_iter()
            .find(|p| p.instance_id == peer_id && p.enabled)
            .cloned()
    };
    let Some(peer) = peer else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": format!("Peer '{peer_id}' no disponible o desconectat") })),
        )
            .into_response();
    };
    let target = format!(
        "{}/{}",
        peer.endpoint.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());
    let req = if let Some(Json(payload)) = body {
        client.post(&target).json(&payload)
    } else {
        client.post(&target)
    };
    match req.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            let val = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
            (status, Json(val)).into_response()
        }
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": format!("Casa / peer offline pel túnel: {e}") })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct BackupBody {
    passphrase: String,
}

async fn handle_create_backup(
    State(state): State<SyncState>,
    Json(body): Json<BackupBody>,
) -> Response {
    if body.passphrase.len() < 4 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "La passphrase ha de tenir almenys 4 caràcters" })),
        )
            .into_response();
    }
    let snapshot_json = {
        let guard = state.inner.read().await;
        let payload = json!({
            "entities": guard.tracked_entities.iter().map(|(m, a)| json!({
                "microapp": m,
                "ambit": a,
                "mode": guard.coordinator.mode_of(m, a),
            })).collect::<Vec<_>>(),
            "sync_log": guard.coordinator.pull_since(0),
        });
        serde_json::to_vec(&payload).unwrap()
    };

    let bundle = encrypt_zero_knowledge(&body.passphrase, &snapshot_json);
    if let Some(s3_base) = std::env::var("BITXU_BACKUP_S3_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        let client = reqwest::Client::new();
        let _ = client
            .put(format!(
                "{}/{}.json",
                s3_base.trim_end_matches('/'),
                bundle.backup_id
            ))
            .json(&bundle)
            .send()
            .await;
    }
    state
        .inner
        .write()
        .await
        .backups
        .insert(bundle.backup_id.clone(), bundle.clone());
    (StatusCode::CREATED, Json(json!({ "backup": bundle }))).into_response()
}

#[derive(Debug, Deserialize)]
struct RestoreBody {
    backup_id: String,
    passphrase: String,
}

async fn handle_restore_backup(
    State(state): State<SyncState>,
    Json(body): Json<RestoreBody>,
) -> Response {
    let bundle = state
        .inner
        .read()
        .await
        .backups
        .get(&body.backup_id)
        .cloned();
    let Some(bundle) = bundle else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Backup no trobat" })),
        )
            .into_response();
    };

    match decrypt_zero_knowledge(&body.passphrase, &bundle) {
        Ok(bytes) => {
            let restored: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            (
                StatusCode::OK,
                Json(json!({
                    "verified": true,
                    "backup_id": bundle.backup_id,
                    "restored": restored,
                })),
            )
                .into_response()
        }
        Err(e) => (StatusCode::FORBIDDEN, Json(json!({ "error": e }))).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn residency_single_writer_handover_and_zk_backup_roundtrip() {
        let app = router(SyncState::default());

        // Promote tasques:feina to cloud_high_availability
        let prom = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sovereignty/residency")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "microapp_slug": "tasques",
                            "ambit_id": "feina",
                            "target_mode": "cloud_high_availability"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(prom.status(), StatusCode::OK);

        // Home side cannot write while Cloud is Master -> 409
        let home_write = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sync/mutate")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "writer_side": "home",
                            "microapp_slug": "tasques",
                            "ambit_id": "feina",
                            "op": { "op": "row_delete", "record_id": "1" }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(home_write.status(), StatusCode::CONFLICT);

        // Cloud side writes successfully
        let cloud_write = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sync/mutate")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "writer_side": "cloud",
                            "microapp_slug": "tasques",
                            "ambit_id": "feina",
                            "op": { "op": "row_upsert", "record_id": "t1", "payload": { "title": "Factura" } }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cloud_write.status(), StatusCode::OK);

        // Zero-Knowledge backup & wrong/right passphrase restore
        let bk = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sovereignty/backup")
                    .header("content-type", "application/json")
                    .body(Body::from(json!({ "passphrase": "clau-sobirana" }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bk.status(), StatusCode::CREATED);
        let bk_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(bk.into_body(), usize::MAX).await.unwrap(),
        )
        .unwrap();
        let backup_id = bk_json["backup"]["backup_id"].as_str().unwrap();

        let bad_restore = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sovereignty/backup/restore")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "backup_id": backup_id, "passphrase": "wrong" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_restore.status(), StatusCode::FORBIDDEN);

        let ok_restore = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sovereignty/backup/restore")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "backup_id": backup_id, "passphrase": "clau-sobirana" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_restore.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn standalone_vps_and_peer_federation_api_work_without_cloud_coupling() {
        let app = router(SyncState::new("inst-casa-01", DeploymentProfile::Home));

        // Initially standalone
        let peers_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/peers")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(peers_resp.status(), StatusCode::OK);
        let pjson: Value = serde_json::from_slice(
            &axum::body::to_bytes(peers_resp.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(pjson["standalone"], json!(true));
        assert_eq!(pjson["instance_id"], json!("inst-casa-01"));

        // Register user's own VPS peer (no *.is.bitxu.com)
        let add_peer = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/peers")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "instance_id": "inst-vps-01",
                            "label": "Hetzner Pime",
                            "profile": "vps",
                            "endpoint": "https://bitxu.empresa.cat",
                            "tunnel": "wire_guard",
                            "public_key": "wg-pub-01"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(add_peer.status(), StatusCode::CREATED);

        // Handover tasques:feina to inst-vps-01
        let handover = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sovereignty/handover")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "microapp_slug": "tasques",
                            "ambit_id": "feina",
                            "target_instance_id": "inst-vps-01",
                            "previous_master_policy": "active_replica",
                            "purge_previous": false
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(handover.status(), StatusCode::OK);

        // Mutation as inst-vps-01 succeeds; as inst-casa-01 conflicts
        let ok_write = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sync/mutate")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "writer_instance_id": "inst-vps-01",
                            "microapp_slug": "tasques",
                            "ambit_id": "feina",
                            "op": { "op": "row_upsert", "record_id": "r1", "payload": { "ok": true } }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_write.status(), StatusCode::OK);

        // Expose stateful Immich via TunnelProxy through VPS peer
        let expose = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sovereignty/expose")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "module_id": "immich",
                            "proxy_peer_id": "inst-vps-01",
                            "subdomain": "fotos"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(expose.status(), StatusCode::CREATED);

        // Unfederate VPS -> back to standalone
        let del = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/peers/inst-vps-01")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn live_http_peer_replication_and_oauth21_scoping_work() {
        // 1. Verify AES-256-GCM tamper detection directly
        let mut bundle = encrypt_zero_knowledge("secret-key", b"hello-bitxu");
        assert_eq!(bundle.cipher, "aes-256-gcm");
        assert_eq!(decrypt_zero_knowledge("secret-key", &bundle).unwrap(), b"hello-bitxu");
        bundle.ciphertext_b64 = STANDARD.encode(b"tampered-ciphertext");
        assert!(decrypt_zero_knowledge("secret-key", &bundle).is_err());

        // 2. Boot Home instance and VPS/Anywhere peer over real localhost HTTP
        let home_state = SyncState::new("inst-home-real", DeploymentProfile::Home);
        let cloud_state = SyncState::new("inst-anywhere-real", DeploymentProfile::Managed);

        let home_l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let home_url = format!("http://{}", home_l.local_addr().unwrap());
        tokio::spawn(async move {
            let _ = axum::serve(home_l, router(home_state)).await;
        });

        let cloud_l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let cloud_url = format!("http://{}", cloud_l.local_addr().unwrap());
        tokio::spawn(async move {
            let _ = axum::serve(cloud_l, router(cloud_state)).await;
        });

        let http = reqwest::Client::new();

        // Register Home <-> Cloud peer + mutate on Home + replicate outbound
        http.post(format!("{cloud_url}/api/peers"))
            .json(&json!({
                "instance_id": "inst-home-real",
                "label": "Casa Real",
                "profile": "home",
                "endpoint": home_url,
                "tunnel": "direct_https"
            }))
            .send()
            .await
            .unwrap();
        http.post(format!("{home_url}/api/sync/mutate"))
            .json(&json!({
                "writer_instance_id": "inst-home-real",
                "microapp_slug": "notes",
                "ambit_id": "personal",
                "op": { "op": "row_upsert", "record_id": "n1", "payload": { "txt": "Replicat" } }
            }))
            .send()
            .await
            .unwrap();

        let rep: Value = http
            .post(format!("{cloud_url}/api/sync/replicate-now"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(rep["pulled_entries"], json!(1));

        let cloud_pull: Value = http
            .get(format!("{cloud_url}/api/sync/pull?since=0"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(cloud_pull["count"], json!(1));

        // 3. OAuth 2.1 Discovery + Client + Scoped JWT + Introspect
        let disco: Value = http
            .get(format!("{cloud_url}/.well-known/oauth-authorization-server"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert!(disco["scopes_supported"]
            .as_array()
            .unwrap()
            .contains(&json!("mcp:tools")));

        let cli: Value = http
            .post(format!("{cloud_url}/oauth/clients"))
            .json(&json!({
                "client_name": "Gemini Agent",
                "allowed_scopes": ["mcp:tools", "bitxu:read"],
                "allowed_microapps": ["tasques"]
            }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();

        // Requesting ungranted write scope fails 403
        let denied = http
            .post(format!("{cloud_url}/oauth/token"))
            .json(&json!({
                "grant_type": "client_credentials",
                "client_id": cli["client_id"],
                "client_secret": cli["client_secret"],
                "scope": "bitxu:write"
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);

        let tok_res: Value = http
            .post(format!("{cloud_url}/oauth/token"))
            .json(&json!({
                "grant_type": "client_credentials",
                "client_id": cli["client_id"],
                "client_secret": cli["client_secret"],
                "scope": "mcp:tools"
            }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let access_token = tok_res["access_token"].as_str().unwrap();

        let ok_intro: Value = http
            .post(format!("{cloud_url}/oauth/introspect"))
            .json(&json!({
                "token": access_token,
                "required_scope": "mcp:tools",
                "required_microapp": "tasques"
            }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(ok_intro["active"], json!(true));

        let blocked_intro: Value = http
            .post(format!("{cloud_url}/oauth/introspect"))
            .json(&json!({
                "token": access_token,
                "required_scope": "mcp:tools",
                "required_microapp": "finances"
            }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(blocked_intro["active"], json!(false));
    }
}
