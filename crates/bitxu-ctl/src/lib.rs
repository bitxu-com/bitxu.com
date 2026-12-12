pub mod auth;
pub mod deployer;
pub mod identity;
pub mod storage;
pub mod tls;
pub mod ui;

use crate::auth::{issue_jwt, verify_jwt};
use crate::deployer::{ClusterDeployer, DeployedWorkloadSummary, SimulatedDeployer};
use crate::identity::{
    CreateUserRequest, IdentityDirectory, IdentityError, SimulatedDirectory,
};
use crate::storage::BitxuStore;
use crate::tls::{load_or_generate_local_ca, LocalCaBundle};
use axum::{
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use bitxu_ai::agent::AgentConnector;
use bitxu_ai::gateway::LlmProviderInput;
use bitxu_ai::AiState;
use bitxu_apps::AppsState;
use bitxu_core::audit::{
    verify_pairing_audit_log, NewAuditEvent, PairingAuditEvent, PairingAuditLog, PairingEventType,
};
use bitxu_core::inventory::{Arch, ClusterInventory, NodeInventory, NodeRole};
use bitxu_core::pack::{evaluate_pack_hardware_gate, BitxuPackManifest, PackGateDecision};
use bitxu_core::sync::{DeploymentProfile, PeerInstance};
use bitxu_sync::SyncState;
use bitxu_core::module::{
    evaluate_hardware_gate, BitxuModuleManifest, HardwareGateDecision, SemVer,
};
use bitxu_core::pairing::{
    ApprovalGrant, ControllerFsm, ControllerState, NodeRegistrationRequest, NodeState,
    WifiCredentials,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeHealthStatus {
    Healthy,
    Unhealthy,
    Unmounted,
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagedNodeRecord {
    pub inventory: NodeInventory,
    pub state: NodeState,
    #[serde(default)]
    pub bundled_module: Option<BitxuModuleManifest>,
    #[serde(default)]
    pub health_url: Option<String>,
    pub health_status: NodeHealthStatus,
    #[serde(default)]
    pub last_health_check: Option<DateTime<Utc>>,
    #[serde(default)]
    pub consecutive_failures: u32,
    #[serde(default)]
    pub last_health_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecordEntry {
    pub fqdn: String,
    pub ip: String,
    pub module_id: String,
    pub service_name: String,
    pub port: u16,
    pub tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledModuleRecord {
    pub manifest: BitxuModuleManifest,
    pub target_node_id: String,
    pub setup_wizard_url: Option<String>,
}

pub struct ControllerInner {
    pub controller_fsm: ControllerFsm,
    pub cluster: ClusterInventory,
    pub nodes: BTreeMap<String, ManagedNodeRecord>,
    pub modules: BTreeMap<String, InstalledModuleRecord>,
    pub workloads: BTreeMap<String, DeployedWorkloadSummary>,
    pub dns_records: Vec<DnsRecordEntry>,
    pub server_name: String,
    pub local_domain: String,
    pub timezone: String,
    pub locale: String,
    pub claim_token: Option<String>,
    pub setup_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedControllerState {
    controller_state: ControllerState,
    wifi_ssid: Option<String>,
    server_name: String,
    local_domain: String,
    timezone: String,
    locale: String,
    setup_completed: bool,
    nodes: BTreeMap<String, ManagedNodeRecord>,
    modules: BTreeMap<String, InstalledModuleRecord>,
    workloads: BTreeMap<String, DeployedWorkloadSummary>,
    dns_records: Vec<DnsRecordEntry>,
}

#[derive(Clone)]
pub struct ControllerAppState {
    pub instance_id: String,
    pub profile: DeploymentProfile,
    pub dns_domain: String,
    pub hosts_file: Option<PathBuf>,
    pub http_client: reqwest::Client,
    pub deployer: Arc<dyn ClusterDeployer>,
    pub identity: Arc<dyn IdentityDirectory>,
    pub audit_log: Arc<PairingAuditLog>,
    pub apps: AppsState,
    pub ai: AiState,
    pub sync: SyncState,
    pub store: Option<Arc<BitxuStore>>,
    pub auth_required: bool,
    pub jwt_secret: Vec<u8>,
    pub ca_bundle: Arc<LocalCaBundle>,
    pub inner: Arc<RwLock<ControllerInner>>,
}

impl ControllerAppState {
    pub fn new(
        controller_id: impl Into<String>,
        dns_domain: impl Into<String>,
        hosts_file: Option<PathBuf>,
    ) -> Self {
        Self::with_backends(
            controller_id,
            dns_domain,
            hosts_file,
            Arc::new(SimulatedDeployer::default()),
            Arc::new(SimulatedDirectory::default()),
        )
    }

    pub fn with_deployer(
        controller_id: impl Into<String>,
        dns_domain: impl Into<String>,
        hosts_file: Option<PathBuf>,
        deployer: Arc<dyn ClusterDeployer>,
    ) -> Self {
        Self::with_backends(
            controller_id,
            dns_domain,
            hosts_file,
            deployer,
            Arc::new(SimulatedDirectory::default()),
        )
    }

    pub fn with_backends(
        controller_id: impl Into<String>,
        dns_domain: impl Into<String>,
        hosts_file: Option<PathBuf>,
        deployer: Arc<dyn ClusterDeployer>,
        identity: Arc<dyn IdentityDirectory>,
    ) -> Self {
        Self::with_profile(
            controller_id,
            DeploymentProfile::Home,
            dns_domain,
            hosts_file,
            deployer,
            identity,
        )
    }

    pub fn with_profile(
        controller_id: impl Into<String>,
        profile: DeploymentProfile,
        dns_domain: impl Into<String>,
        hosts_file: Option<PathBuf>,
        deployer: Arc<dyn ClusterDeployer>,
        identity: Arc<dyn IdentityDirectory>,
    ) -> Self {
        let id = controller_id.into();
        let instance_id = format!("inst-{id}");
        let dns_domain_str = dns_domain.into();
        let mut controller_fsm = ControllerFsm::new(id.clone());
        let is_managed_or_vps = matches!(profile, DeploymentProfile::Vps | DeploymentProfile::Managed);
        if is_managed_or_vps {
            // VPS i Managed arrenquen sense BLE i entren directament en Ready
            let _ = controller_fsm.provision_wifi(WifiCredentials {
                ssid: format!("{}-uplink", profile.as_str()),
                password: "no-ble-uplink".into(),
            });
            let _ = controller_fsm.mark_cluster_booted();
        }
        let inner = ControllerInner {
            controller_fsm,
            cluster: ClusterInventory::default(),
            nodes: BTreeMap::new(),
            modules: BTreeMap::new(),
            workloads: BTreeMap::new(),
            dns_records: Vec::new(),
            server_name: id,
            local_domain: dns_domain_str.clone(),
            timezone: "Europe/Madrid".into(),
            locale: "ca".into(),
            claim_token: None,
            setup_completed: is_managed_or_vps,
        };
        let ca_dir = std::env::var("BITXU_CERT_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
        let ca_bundle = Arc::new(
            load_or_generate_local_ca(&dns_domain_str, ca_dir.as_deref()).unwrap_or_else(|_| {
                load_or_generate_local_ca(&dns_domain_str, None).expect("CA fallida")
            }),
        );
        let jwt_secret = std::env::var("BITXU_JWT_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|s| {
                use sha2::Digest;
                sha2::Sha256::digest(s.as_bytes()).to_vec()
            })
            .unwrap_or_else(|| b"bitxu-dev-ephemeral-jwt-secret-key".to_vec());

        Self {
            instance_id: instance_id.clone(),
            profile,
            dns_domain: dns_domain_str,
            hosts_file,
            http_client: reqwest::Client::new(),
            deployer,
            identity,
            audit_log: Arc::new(PairingAuditLog::in_memory()),
            apps: AppsState::default(),
            ai: AiState::default(),
            sync: SyncState::new(instance_id, profile),
            store: None,
            auth_required: false,
            jwt_secret,
            ca_bundle,
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    pub fn with_auth_required(mut self, required: bool) -> Self {
        self.auth_required = required;
        self
    }

    pub fn with_tls_dir(mut self, cert_dir: Option<&std::path::Path>) -> Result<Self, String> {
        let bundle = load_or_generate_local_ca(&self.dns_domain, cert_dir)?;
        self.ca_bundle = Arc::new(bundle);
        Ok(self)
    }

    pub async fn with_store(mut self, store: Arc<BitxuStore>) -> Result<Self, String> {
        self.jwt_secret = store.get_or_create_jwt_secret()?;
        self.store = Some(store);
        self.restore_from_store().await?;
        Ok(self)
    }

    pub async fn persist_to_store(&self) {
        let Some(ref store) = self.store else {
            return;
        };
        let snap = {
            let guard = self.inner.read().await;
            PersistedControllerState {
                controller_state: guard.controller_fsm.state,
                wifi_ssid: guard.controller_fsm.wifi_ssid.clone(),
                server_name: guard.server_name.clone(),
                local_domain: guard.local_domain.clone(),
                timezone: guard.timezone.clone(),
                locale: guard.locale.clone(),
                setup_completed: guard.setup_completed,
                nodes: guard.nodes.clone(),
                modules: guard.modules.clone(),
                workloads: guard.workloads.clone(),
                dns_records: guard.dns_records.clone(),
            }
        };
        if let Ok(val) = serde_json::to_value(&snap) {
            let _ = store.set_kv_json("controller", &val);
        }
        if let Ok(sync_val) = self.sync.export_snapshot().await {
            let _ = store.set_kv_json("sync", &sync_val);
        }
        let apps_val = self.apps.export_snapshot().await;
        let _ = store.set_kv_json("apps", &apps_val);

        let (allow_non_zr, providers) = self.ai.gateway.export_state().await;
        let _ = store.set_encrypted_json(
            "llm_providers",
            &json!({
                "allow_non_zero_retention": allow_non_zr,
                "providers": providers,
            }),
        );
        let connectors = self.ai.agent.export_connectors().await;
        let _ = store.set_encrypted_json("agent_connectors", &json!({ "connectors": connectors }));
    }

    pub async fn restore_from_store(&self) -> Result<(), String> {
        let Some(ref store) = self.store else {
            return Ok(());
        };
        if let Some(ctrl_val) = store.get_kv_json("controller")? {
            let snap: PersistedControllerState =
                serde_json::from_value(ctrl_val).map_err(|e| e.to_string())?;
            let mut guard = self.inner.write().await;
            let mut fsm = ControllerFsm::new(guard.controller_fsm.controller_id.clone());
            if let Some(ssid) = snap.wifi_ssid.clone() {
                if matches!(
                    snap.controller_state,
                    ControllerState::Ready | ControllerState::BootingCluster
                ) {
                    fsm.restore_wifi_ready(WifiCredentials {
                        ssid,
                        password: String::new(),
                    });
                }
            }
            let mut cluster = ClusterInventory::default();
            for rec in snap.nodes.values() {
                if rec.state == NodeState::JoinedActive {
                    cluster.add_node(rec.inventory.clone());
                } else if rec.state == NodeState::RegisteredPending {
                    fsm.register_pending_node(NodeRegistrationRequest {
                        inventory: rec.inventory.clone(),
                        bundled_module: rec.bundled_module.clone(),
                        health_url: rec.health_url.clone(),
                    });
                }
            }
            guard.controller_fsm = fsm;
            guard.cluster = cluster;
            guard.server_name = snap.server_name;
            guard.local_domain = snap.local_domain;
            guard.timezone = snap.timezone;
            guard.locale = snap.locale;
            guard.setup_completed = snap.setup_completed;
            guard.nodes = snap.nodes;
            guard.modules = snap.modules;
            guard.workloads = snap.workloads;
            guard.dns_records = snap.dns_records;
        }
        if let Some(sync_val) = store.get_kv_json("sync")? {
            self.sync.import_snapshot(&sync_val).await?;
        }
        if let Some(apps_val) = store.get_kv_json("apps")? {
            self.apps.import_snapshot(&apps_val).await?;
        }
        if let Some(llm_val) = store.get_encrypted_json("llm_providers")? {
            let allow_nz = llm_val
                .get("allow_non_zero_retention")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let providers: Vec<LlmProviderInput> = llm_val
                .get("providers")
                .cloned()
                .map(|v| serde_json::from_value(v).unwrap_or_default())
                .unwrap_or_default();
            self.ai.gateway.import_state(allow_nz, providers).await;
        }
        if let Some(conn_val) = store.get_encrypted_json("agent_connectors")? {
            let connectors: Vec<AgentConnector> = conn_val
                .get("connectors")
                .cloned()
                .map(|v| serde_json::from_value(v).unwrap_or_default())
                .unwrap_or_default();
            if !connectors.is_empty() {
                self.ai.agent.import_connectors(connectors).await;
            }
        }
        Ok(())
    }

    pub async fn register_vps_host(&self, host_inventory: NodeInventory) {
        let mut guard = self.inner.write().await;
        let node_id = host_inventory.node_id.clone();
        guard.cluster.add_node(host_inventory.clone());
        guard.nodes.insert(
            node_id,
            ManagedNodeRecord {
                inventory: host_inventory,
                state: NodeState::JoinedActive,
                bundled_module: None,
                health_url: None,
                health_status: NodeHealthStatus::Healthy,
                last_health_check: Some(Utc::now()),
                consecutive_failures: 0,
                last_health_error: None,
            },
        );
    }

    pub fn with_audit_log(mut self, audit_log: Arc<PairingAuditLog>) -> Self {
        self.audit_log = audit_log;
        self
    }

    pub async fn apply_wifi_provision_direct(
        &self,
        ssid: String,
        password: String,
        claim_token: Option<String>,
        timezone: Option<String>,
        locale: Option<String>,
        controller_inventory: Option<NodeInventory>,
    ) -> Result<Value, (StatusCode, Value)> {
        let mut guard = self.inner.write().await;
        if let Err(err) = guard.controller_fsm.provision_wifi(WifiCredentials { ssid, password }) {
            return Err((StatusCode::CONFLICT, json!({ "error": err.to_string() })));
        }
        if let Err(err) = guard.controller_fsm.mark_cluster_booted() {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({ "error": err.to_string() }),
            ));
        }

        if let Some(tok) = claim_token.filter(|s| !s.trim().is_empty()) {
            guard.claim_token = Some(tok);
        }
        if let Some(tz) = timezone.filter(|s| !s.trim().is_empty()) {
            guard.timezone = tz;
        }
        if let Some(loc) = locale.filter(|s| !s.trim().is_empty()) {
            guard.locale = loc;
        }

        let ctrl_inv = controller_inventory.unwrap_or_else(|| NodeInventory {
            node_id: guard.controller_fsm.controller_id.clone(),
            hostname: "bitxu-controller".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 2048,
            disk_gb: 32.0,
            accelerators: vec![],
        });
        let ctrl_id = ctrl_inv.node_id.clone();
        let ssid_log = guard.controller_fsm.wifi_ssid.clone();
        guard.cluster.add_node(ctrl_inv.clone());
        guard.nodes.insert(
            ctrl_id.clone(),
            ManagedNodeRecord {
                inventory: ctrl_inv,
                state: NodeState::JoinedActive,
                bundled_module: None,
                health_url: None,
                health_status: NodeHealthStatus::Healthy,
                last_health_check: None,
                consecutive_failures: 0,
                last_health_error: None,
            },
        );
        let final_state = guard.controller_fsm.state;
        drop(guard);

        let _ = self.audit_log.append(NewAuditEvent {
            trace_id: "pairing-ctrl".into(),
            component: "controller".into(),
            peer_id: ctrl_id.clone(),
            event_type: PairingEventType::ControllerWifiConnected,
            state_before: Some("UNPROVISIONED_BLE".into()),
            state_after: Some("CONNECTING_WIFI".into()),
            details: json!({ "ssid": ssid_log }),
        });
        let _ = self.audit_log.append(NewAuditEvent {
            trace_id: "pairing-ctrl".into(),
            component: "controller".into(),
            peer_id: ctrl_id,
            event_type: PairingEventType::ControllerClusterReady,
            state_before: Some("CONNECTING_WIFI".into()),
            state_after: Some("READY".into()),
            details: json!({ "deploy_backend": self.deployer.backend_name() }),
        });

        Ok(json!({
            "controller_state": final_state,
            "wifi_ssid": ssid_log,
        }))
    }

    async fn sync_hosts_file(&self, records: &[DnsRecordEntry]) {
        if let Some(ref path) = self.hosts_file {
            let mut body = String::from("# Generated by bitxu-ctl\n");
            for rec in records {
                body.push_str(&format!("{} {}\n", rec.ip, rec.fqdn));
            }
            let _ = tokio::fs::write(path, body).await;
        }
    }
}

pub fn build_router(state: ControllerAppState) -> Router {
    let apps_router = bitxu_apps::router(state.apps.clone());
    let ai_router = bitxu_ai::router(state.ai.clone());
    let sync_router = bitxu_sync::router(state.sync.clone());

    Router::new()
        .route("/", get(handle_dashboard_ui))
        .route("/healthz", get(|| async { StatusCode::OK }))
        .route("/api/instance", get(handle_instance_info))
        .route("/api/auth/login", post(handle_auth_login))
        .route("/api/auth/me", get(handle_auth_me))
        .route("/api/tls/ca.crt", get(handle_tls_ca_cert))
        .route("/api/tls/status", get(handle_tls_status))
        .route("/api/system/snapshot", post(handle_persist_snapshot))
        .route("/api/setup/status", get(handle_setup_status))
        .route("/api/setup/complete", post(handle_setup_complete))
        .route("/api/cluster/status", get(handle_cluster_status))
        .route("/api/cluster/health", get(handle_cluster_health))
        .route("/api/cluster/workloads", get(handle_list_workloads))
        .route("/api/packs/evaluate", post(handle_evaluate_pack))
        .route("/api/packs/install", post(handle_install_pack))
        .route("/api/pairing/wifi", post(handle_provision_wifi))
        .route("/api/pairing/wifi-loss", post(handle_wifi_loss))
        .route("/api/pairing/wifi-restore", post(handle_wifi_restore))
        .route("/api/nodes", get(handle_list_nodes))
        .route("/api/nodes/register", post(handle_register_node))
        .route("/api/nodes/health-check", post(handle_check_all_nodes_health))
        .route("/api/nodes/{id}/approve", post(handle_approve_node))
        .route("/api/nodes/{id}/health-check", post(handle_check_node_health))
        .route("/api/nodes/{id}/shutdown", post(handle_shutdown_node))
        .route("/api/modules/{id}/upgrade", post(handle_upgrade_module))
        .route("/api/users", get(handle_list_users).post(handle_create_user))
        .route("/api/users/{id}", delete(handle_delete_user))
        .route("/api/dns/records", get(handle_list_dns))
        .route(
            "/api/audit/pairing",
            get(handle_get_pairing_audit).post(handle_post_pairing_audit),
        )
        .route("/mcp", post(handle_mcp))
        .with_state(state.clone())
        .merge(apps_router)
        .merge(ai_router)
        .merge(sync_router)
        .layer(middleware::from_fn_with_state(
            state,
            auth_and_persistence_middleware,
        ))
        .layer(middleware::from_fn(cors_middleware))
}

fn is_public_auth_allowlisted(path: &str) -> bool {
    matches!(
        path,
        "/"
            | "/healthz"
            | "/phone"
            | "/api/setup/status"
            | "/api/setup/complete"
            | "/api/auth/login"
            | "/api/pairing/wifi"
            | "/api/tls/ca.crt"
            | "/api/tls/status"
            | "/.well-known/oauth-authorization-server"
            | "/oauth/clients"
            | "/oauth/token"
            | "/oauth/introspect"
    )
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

async fn auth_and_persistence_middleware(
    State(state): State<ControllerAppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let protected = state.auth_required
        && method != Method::OPTIONS
        && !is_public_auth_allowlisted(&path)
        && (path.starts_with("/api/") || path == "/mcp");

    if protected {
        let Some(token) = extract_bearer_token(req.headers()) else {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error": "unauthorized",
                    "message": "Autenticació requerida via Authorization: Bearer <token>"
                })),
            )
                .into_response();
        };
        match verify_jwt(&state.jwt_secret, token) {
            Ok(claims) => {
                req.extensions_mut().insert(claims);
            }
            Err(err) => {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({ "error": "invalid_token", "message": err })),
                )
                    .into_response();
            }
        }
    }

    let is_mutation = matches!(
        method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    let resp = next.run(req).await;
    if is_mutation && resp.status().is_success() {
        state.persist_to_store().await;
    }
    resp
}

async fn cors_middleware(req: Request, next: Next) -> Response {
    let mut response = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    let headers = response.headers_mut();
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type, Authorization, X-Bitxu-Claim-Token"),
    );
    response
}

async fn handle_dashboard_ui() -> Html<&'static str> {
    Html(ui::render_dashboard_html())
}

#[derive(Debug, Deserialize)]
struct ProvisionWifiBody {
    ssid: String,
    password: String,
    #[serde(default)]
    claim_token: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    controller_inventory: Option<NodeInventory>,
}

#[derive(Debug, Deserialize)]
struct AuthLoginBody {
    username: String,
    password: String,
}

async fn handle_auth_login(
    State(state): State<ControllerAppState>,
    Json(body): Json<AuthLoginBody>,
) -> Response {
    match state
        .identity
        .verify_credentials(&body.username, &body.password)
        .await
    {
        Ok(Some(user)) => match issue_jwt(&state.jwt_secret, &user, 60 * 60 * 24 * 7) {
            Ok((token, expires_at)) => (
                StatusCode::OK,
                Json(json!({
                    "token": token,
                    "token_type": "Bearer",
                    "expires_at": expires_at,
                    "user": user,
                })),
            )
                .into_response(),
            Err(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e })),
            )
                .into_response(),
        },
        Ok(None) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Credencials incorrectes" })),
        )
            .into_response(),
        Err(err) => identity_err_response(err),
    }
}

async fn handle_auth_me(
    State(state): State<ControllerAppState>,
    headers: HeaderMap,
) -> Response {
    let Some(token) = extract_bearer_token(&headers) else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Falta capçalera Bearer" })),
        )
            .into_response();
    };
    match verify_jwt(&state.jwt_secret, token) {
        Ok(claims) => (StatusCode::OK, Json(json!({ "claims": claims }))).into_response(),
        Err(err) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": err })),
        )
            .into_response(),
    }
}

async fn handle_tls_ca_cert(State(state): State<ControllerAppState>) -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-pem-file"),
        )],
        state.ca_bundle.ca_cert_pem.clone(),
    )
        .into_response()
}

async fn handle_tls_status(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(json!({
        "ca_subject": state.ca_bundle.ca_subject,
        "leaf_domains": state.ca_bundle.leaf_domains,
        "fingerprint_sha256": state.ca_bundle.fingerprint_sha256,
    }))
}

async fn handle_persist_snapshot(State(state): State<ControllerAppState>) -> Json<Value> {
    state.persist_to_store().await;
    Json(json!({ "persisted": state.store.is_some() }))
}

async fn handle_instance_info(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let sync_snap = state.sync.instance_snapshot().await;
    Json(json!({
        "instance_id": state.instance_id,
        "controller_id": guard.controller_fsm.controller_id,
        "server_name": guard.server_name,
        "local_domain": guard.local_domain,
        "setup_completed": guard.setup_completed,
        "profile": state.profile,
        "dns_domain": state.dns_domain,
        "ble_enabled": state.profile == DeploymentProfile::Home,
        "controller_state": guard.controller_fsm.state,
        "deploy_backend": state.deployer.backend_name(),
        "identity_backend": state.identity.backend_name(),
        "standalone": sync_snap["standalone"],
        "peers": sync_snap["peers"],
    }))
}

async fn handle_setup_status(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    Json(json!({
        "controller_id": guard.controller_fsm.controller_id,
        "controller_state": guard.controller_fsm.state,
        "wifi_ssid": guard.controller_fsm.wifi_ssid,
        "server_name": guard.server_name,
        "local_domain": guard.local_domain,
        "timezone": guard.timezone,
        "locale": guard.locale,
        "setup_completed": guard.setup_completed,
        "requires_claim_token": guard.claim_token.is_some(),
    }))
}

#[derive(Debug, Deserialize)]
struct CompleteSetupBody {
    #[serde(default)]
    claim_token: Option<String>,
    server_name: String,
    #[serde(default)]
    local_domain: Option<String>,
    admin_username: String,
    #[serde(default)]
    admin_email: Option<String>,
    #[serde(default)]
    admin_display_name: Option<String>,
    admin_password: String,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    locale: Option<String>,
}

async fn handle_setup_complete(
    State(state): State<ControllerAppState>,
    Json(body): Json<CompleteSetupBody>,
) -> Response {
    let server_name = body.server_name.trim().to_string();
    let admin_username = body.admin_username.trim().to_lowercase();
    if server_name.is_empty() || admin_username.is_empty() || body.admin_password.len() < 6 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "Cal indicar nom del servidor, usuari administrador i contrasenya (mínim 6 caràcters)."
            })),
        )
            .into_response();
    }

    {
        let guard = state.inner.read().await;
        if let Some(ref expected) = guard.claim_token {
            if body.claim_token.as_deref() != Some(expected.as_str()) {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({ "error": "invalid_claim_token" })),
                )
                    .into_response();
            }
        }
    }

    let domain = body
        .local_domain
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| state.dns_domain.clone());
    let admin_email = body
        .admin_email
        .as_deref()
        .map(str::trim)
        .filter(|s| s.contains('@'))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("{admin_username}@{domain}"));
    let admin_display_name = body
        .admin_display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("Admin {server_name}"));

    let admin_password_plain = body.admin_password.clone();
    let admin_user = match state
        .identity
        .create_user(CreateUserRequest {
            username: admin_username.clone(),
            email: admin_email,
            display_name: admin_display_name,
            role: "admin".into(),
            modules: vec!["*".into()],
            password: Some(body.admin_password),
        })
        .await
    {
        Ok(u) => u,
        Err(IdentityError::Conflict(_)) => {
            let _ = state
                .identity
                .set_user_password(&admin_username, &admin_password_plain)
                .await;
            match state.identity.list_users().await {
                Ok(users) => match users.into_iter().find(|u| u.username == admin_username) {
                    Some(existing) => existing,
                    None => {
                        return (
                            StatusCode::CONFLICT,
                            Json(json!({ "error": "Conflicte creant l'usuari administrador" })),
                        )
                            .into_response();
                    }
                },
                Err(err) => return identity_err_response(err),
            }
        }
        Err(err) => return identity_err_response(err),
    };

    let (tz, loc) = {
        let mut guard = state.inner.write().await;
        guard.server_name = server_name.clone();
        guard.local_domain = domain.clone();
        if let Some(tz) = body.timezone.filter(|s| !s.trim().is_empty()) {
            guard.timezone = tz;
        }
        if let Some(loc) = body.locale.filter(|s| !s.trim().is_empty()) {
            guard.locale = loc;
        }
        guard.claim_token = None;
        guard.setup_completed = true;
        (guard.timezone.clone(), guard.locale.clone())
    };
    let issued_token = issue_jwt(&state.jwt_secret, &admin_user, 60 * 60 * 24 * 7)
        .ok()
        .map(|(t, _)| t);

    (
        StatusCode::OK,
        Json(json!({
            "setup_completed": true,
            "server_name": server_name,
            "local_domain": domain,
            "timezone": tz,
            "locale": loc,
            "admin_user": admin_user,
            "token": issued_token,
        })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct PackActionBody {
    pack: BitxuPackManifest,
    modules: Vec<BitxuModuleManifest>,
}

async fn handle_evaluate_pack(
    State(state): State<ControllerAppState>,
    Json(body): Json<PackActionBody>,
) -> Response {
    let mod_map: BTreeMap<String, BitxuModuleManifest> =
        body.modules.into_iter().map(|m| (m.id.clone(), m)).collect();
    let decision = {
        let guard = state.inner.read().await;
        evaluate_pack_hardware_gate(&body.pack, &mod_map, &guard.cluster, state.profile)
    };
    let status = match decision {
        PackGateDecision::Allowed { .. } => StatusCode::OK,
        PackGateDecision::Blocked { .. } => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (status, Json(decision)).into_response()
}

async fn handle_install_pack(
    State(state): State<ControllerAppState>,
    Json(body): Json<PackActionBody>,
) -> Response {
    let mod_map: BTreeMap<String, BitxuModuleManifest> =
        body.modules.into_iter().map(|m| (m.id.clone(), m)).collect();
    let decision = {
        let guard = state.inner.read().await;
        evaluate_pack_hardware_gate(&body.pack, &mod_map, &guard.cluster, state.profile)
    };
    let PackGateDecision::Allowed {
        plan,
        total_min_cpu_cores,
        total_min_ram_mb,
        total_min_disk_gb,
    } = decision
    else {
        return (StatusCode::UNPROCESSABLE_ENTITY, Json(decision)).into_response();
    };

    let mut installed = Vec::new();
    let mut new_dns = Vec::new();
    let mut workloads = Vec::new();
    for placement in &plan {
        let Some(manifest) = mod_map.get(&placement.module_id).cloned() else {
            continue;
        };
        let workload = match state
            .deployer
            .deploy_module(&manifest, &placement.target_node_id, &state.dns_domain)
            .await
        {
            Ok(w) => w,
            Err(err) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "error": format!("Error desplegant '{}': {err}", manifest.id)
                    })),
                )
                    .into_response();
            }
        };

        for r in &manifest.dns_routes {
            new_dns.push(DnsRecordEntry {
                fqdn: format!("{}.{}", r.subdomain, state.dns_domain),
                ip: "127.0.0.1".into(),
                module_id: manifest.id.clone(),
                service_name: r.service_name.clone(),
                port: r.port,
                tls: r.tls,
            });
        }
        let wizard_url = manifest.dns_routes.first().and_then(|r| {
            if manifest.setup_wizard.enabled {
                let scheme = if r.tls { "https" } else { "http" };
                Some(format!(
                    "{scheme}://{}.{}{}",
                    r.subdomain, state.dns_domain, manifest.setup_wizard.path
                ))
            } else {
                None
            }
        });
        let rec = InstalledModuleRecord {
            manifest,
            target_node_id: placement.target_node_id.clone(),
            setup_wizard_url: wizard_url,
        };
        installed.push(rec);
        workloads.push(workload);
    }

    let snapshot_dns = {
        let mut guard = state.inner.write().await;
        for (rec, w) in installed.iter().zip(workloads.iter()) {
            guard.modules.insert(rec.manifest.id.clone(), rec.clone());
            guard.workloads.insert(rec.manifest.id.clone(), w.clone());
        }
        guard.dns_records.extend(new_dns);
        guard.dns_records.clone()
    };
    state.sync_hosts_file(&snapshot_dns).await;

    (
        StatusCode::CREATED,
        Json(json!({
            "pack_id": body.pack.id,
            "profile": state.profile,
            "identity_profile": body.pack.identity_profile,
            "installed_count": installed.len(),
            "total_min_cpu_cores": total_min_cpu_cores,
            "total_min_ram_mb": total_min_ram_mb,
            "total_min_disk_gb": total_min_disk_gb,
            "installed_modules": installed,
        })),
    )
        .into_response()
}

async fn handle_cluster_status(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    Json(json!({
        "controller_id": guard.controller_fsm.controller_id,
        "controller_state": guard.controller_fsm.state,
        "wifi_ssid": guard.controller_fsm.wifi_ssid,
        "dns_domain": state.dns_domain,
        "deploy_backend": state.deployer.backend_name(),
        "identity_backend": state.identity.backend_name(),
        "summary": {
            "nodes_total": guard.cluster.nodes.len(),
            "total_cpu_cores": guard.cluster.total_cpu_cores(),
            "total_ram_mb": guard.cluster.total_ram_mb(),
            "total_disk_gb": guard.cluster.total_disk_gb(),
            "modules_installed": guard.modules.len(),
            "workloads_active": guard.workloads.len(),
        },
        "modules": guard.modules.values().collect::<Vec<_>>(),
    }))
}

async fn handle_cluster_health(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let ctrl_state = guard.controller_fsm.state;
    let pending_nodes = guard
        .nodes
        .values()
        .filter(|n| n.state == NodeState::RegisteredPending)
        .count();

    let mut alerts = Vec::new();
    let mut degraded = false;
    match ctrl_state {
        ControllerState::UnprovisionedBle => {
            degraded = true;
            alerts.push(json!({
                "severity": "warning",
                "code": "controller_unprovisioned",
                "message": "El Controlador espera emparellament Wi-Fi inicial via BLE"
            }));
        }
        ControllerState::RecoveryBle => {
            degraded = true;
            alerts.push(json!({
                "severity": "critical",
                "code": "wifi_lost_recovery",
                "message": "S'ha perdut la connexió Wi-Fi; Controlador en mode recuperació BLE"
            }));
        }
        _ => {}
    }
    if pending_nodes > 0 {
        alerts.push(json!({
            "severity": "info",
            "code": "nodes_pending_approval",
            "message": format!("Hi ha {pending_nodes} node(s) apilable(s) pendents d'aprovació")
        }));
    }
    for n in guard.nodes.values() {
        match n.health_status {
            NodeHealthStatus::Unmounted => {
                degraded = true;
                alerts.push(json!({
                    "severity": "critical",
                    "code": "node_unmounted",
                    "node_id": n.inventory.node_id,
                    "message": format!("El node '{}' s'ha desmuntat; recomanat executar POST /api/nodes/{}/shutdown", n.inventory.node_id, n.inventory.node_id)
                }));
            }
            NodeHealthStatus::Unhealthy => {
                degraded = true;
                alerts.push(json!({
                    "severity": "critical",
                    "code": "node_unhealthy",
                    "node_id": n.inventory.node_id,
                    "message": format!("El node '{}' no respon al health check ({})", n.inventory.node_id, n.last_health_error.as_deref().unwrap_or("error"))
                }));
            }
            _ => {}
        }
    }

    Json(json!({
        "status": if degraded { "degraded" } else { "healthy" },
        "controller_state": ctrl_state,
        "pending_nodes": pending_nodes,
        "deploy_backend": state.deployer.backend_name(),
        "identity_backend": state.identity.backend_name(),
        "alerts": alerts,
    }))
}

async fn handle_list_workloads(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let workloads: Vec<&DeployedWorkloadSummary> = guard.workloads.values().collect();
    Json(json!({
        "backend": state.deployer.backend_name(),
        "workloads": workloads,
    }))
}

async fn handle_provision_wifi(
    State(state): State<ControllerAppState>,
    Json(body): Json<ProvisionWifiBody>,
) -> Response {
    match state
        .apply_wifi_provision_direct(
            body.ssid,
            body.password,
            body.claim_token,
            body.timezone,
            body.locale,
            body.controller_inventory,
        )
        .await
    {
        Ok(val) => (StatusCode::OK, Json(val)).into_response(),
        Err((status, val)) => (status, Json(val)).into_response(),
    }
}

async fn handle_wifi_loss(State(state): State<ControllerAppState>) -> Json<Value> {
    let mut guard = state.inner.write().await;
    let new_state = guard.controller_fsm.on_wifi_lost();
    Json(json!({ "controller_state": new_state }))
}

async fn handle_wifi_restore(State(state): State<ControllerAppState>) -> Response {
    let mut guard = state.inner.write().await;
    match guard.controller_fsm.on_wifi_restored() {
        Ok(new_state) => (StatusCode::OK, Json(json!({ "controller_state": new_state }))).into_response(),
        Err(e) => (StatusCode::CONFLICT, Json(json!({ "error": e.to_string() }))).into_response(),
    }
}

fn identity_err_response(err: IdentityError) -> Response {
    let status = match &err {
        IdentityError::InvalidInput(_) => StatusCode::BAD_REQUEST,
        IdentityError::Conflict(_) => StatusCode::CONFLICT,
        IdentityError::NotFound(_) => StatusCode::NOT_FOUND,
        IdentityError::Backend(_) => StatusCode::BAD_GATEWAY,
    };
    (status, Json(json!({ "error": err.to_string() }))).into_response()
}

async fn handle_list_users(State(state): State<ControllerAppState>) -> Response {
    match state.identity.list_users().await {
        Ok(users) => (
            StatusCode::OK,
            Json(json!({
                "backend": state.identity.backend_name(),
                "users": users,
            })),
        )
            .into_response(),
        Err(err) => identity_err_response(err),
    }
}

async fn handle_create_user(
    State(state): State<ControllerAppState>,
    Json(req): Json<CreateUserRequest>,
) -> Response {
    match state.identity.create_user(req).await {
        Ok(user) => (StatusCode::CREATED, Json(json!({ "user": user }))).into_response(),
        Err(err) => identity_err_response(err),
    }
}

async fn handle_delete_user(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.identity.delete_user(&id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => identity_err_response(err),
    }
}

async fn handle_list_nodes(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let list: Vec<&ManagedNodeRecord> = guard.nodes.values().collect();
    Json(json!({ "nodes": list }))
}

async fn handle_register_node(
    State(state): State<ControllerAppState>,
    Json(req): Json<NodeRegistrationRequest>,
) -> Response {
    if let Some(ref m) = req.bundled_module {
        if let Err(reasons) = m.validate() {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "invalid_module_manifest", "reasons": reasons })),
            )
                .into_response();
        }
    }

    let node_id = req.inventory.node_id.clone();
    let arch_str = req.inventory.arch.as_str().to_string();
    let ram_mb = req.inventory.ram_mb;
    let mut guard = state.inner.write().await;
    guard.controller_fsm.register_pending_node(req.clone());
    guard.nodes.insert(
        node_id.clone(),
        ManagedNodeRecord {
            inventory: req.inventory,
            state: NodeState::RegisteredPending,
            bundled_module: req.bundled_module,
            health_url: req.health_url,
            health_status: NodeHealthStatus::Healthy,
            last_health_check: None,
            consecutive_failures: 0,
            last_health_error: None,
        },
    );
    drop(guard);

    let _ = state.audit_log.append(NewAuditEvent {
        trace_id: format!("pairing-{node_id}"),
        component: "controller".into(),
        peer_id: node_id.clone(),
        event_type: PairingEventType::ControllerNodeRegisteredPending,
        state_before: Some("UNPROVISIONED_SCAN".into()),
        state_after: Some("REGISTERED_PENDING".into()),
        details: json!({ "arch": arch_str, "ram_mb": ram_mb }),
    });

    (
        StatusCode::CREATED,
        Json(json!({
            "node_id": node_id,
            "state": NodeState::RegisteredPending,
        })),
    )
        .into_response()
}

async fn approve_node_internal(
    state: &ControllerAppState,
    node_id: &str,
) -> Result<(ApprovalGrant, Option<InstalledModuleRecord>), (StatusCode, Value)> {
    // Phase 1: Validate controller state, pending node, and Hardware Gate before external K8s calls
    let (node_rec, planned_install, new_dns) = {
        let guard = state.inner.read().await;
        if guard.controller_fsm.state != ControllerState::Ready {
            return Err((
                StatusCode::CONFLICT,
                json!({ "error": "controller_not_ready", "state": guard.controller_fsm.state }),
            ));
        }
        let Some(node_rec) = guard.nodes.get(node_id).cloned() else {
            return Err((
                StatusCode::NOT_FOUND,
                json!({ "error": "node_not_found", "node_id": node_id }),
            ));
        };
        if node_rec.state != NodeState::RegisteredPending {
            return Err((
                StatusCode::CONFLICT,
                json!({ "error": "node_already_processed", "state": node_rec.state }),
            ));
        }

        let mut simulated_cluster = guard.cluster.clone();
        simulated_cluster.add_node(node_rec.inventory.clone());

        let mut installed_rec: Option<InstalledModuleRecord> = None;
        let mut new_dns: Vec<DnsRecordEntry> = Vec::new();
        if let Some(manifest) = node_rec.bundled_module.clone() {
            match evaluate_hardware_gate(&manifest, &simulated_cluster, Some(node_id)) {
                HardwareGateDecision::Allowed { target_node_id } => {
                    let mut wizard_url = None;
                    for route in &manifest.dns_routes {
                        let fqdn = format!("{}.{}", route.subdomain, state.dns_domain);
                        if wizard_url.is_none() && manifest.setup_wizard.enabled {
                            let scheme = if route.tls { "https" } else { "http" };
                            wizard_url = Some(format!(
                                "{scheme}://{fqdn}{}",
                                manifest.setup_wizard.path
                            ));
                        }
                        new_dns.push(DnsRecordEntry {
                            fqdn,
                            ip: "127.0.0.1".into(),
                            module_id: manifest.id.clone(),
                            service_name: route.service_name.clone(),
                            port: route.port,
                            tls: route.tls,
                        });
                    }
                    installed_rec = Some(InstalledModuleRecord {
                        manifest,
                        target_node_id,
                        setup_wizard_url: wizard_url,
                    });
                }
                HardwareGateDecision::Blocked { reasons } => {
                    let _ = state.audit_log.append(NewAuditEvent {
                        trace_id: format!("pairing-{node_id}"),
                        component: "controller".into(),
                        peer_id: node_id.into(),
                        event_type: PairingEventType::ControllerHardwareGateBlocked,
                        state_before: Some("REGISTERED_PENDING".into()),
                        state_after: Some("REGISTERED_PENDING".into()),
                        details: json!({ "reasons": reasons }),
                    });
                    return Err((
                        StatusCode::UNPROCESSABLE_ENTITY,
                        json!({
                            "error": "hardware_gate_blocked",
                            "node_id": node_id,
                            "reasons": reasons,
                        }),
                    ));
                }
            }
        }
        (node_rec, installed_rec, new_dns)
    };

    // Phase 2: Perform async deployer calls without holding the state lock
    let _ = state.audit_log.append(NewAuditEvent {
        trace_id: format!("pairing-{node_id}"),
        component: "controller".into(),
        peer_id: node_id.into(),
        event_type: PairingEventType::ControllerHardwareGatePassed,
        state_before: Some("REGISTERED_PENDING".into()),
        state_after: Some("APPROVED_JOINING".into()),
        details: json!({
            "module": planned_install.as_ref().map(|m| &m.manifest.id),
        }),
    });

    state
        .deployer
        .label_node(&node_rec.inventory)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                json!({ "error": "deployer_label_failed", "detail": e }),
            )
        })?;

    let deployed_workload = if let Some(ref inst) = planned_install {
        let w = state
            .deployer
            .deploy_module(&inst.manifest, &inst.target_node_id, &state.dns_domain)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_GATEWAY,
                    json!({ "error": "deployer_apply_failed", "detail": e }),
                )
            })?;
        Some(w)
    } else {
        None
    };

    // Phase 3: Commit approval grant, node activation, module, workload, and DNS records
    let (grant, snapshot_dns) = {
        let mut guard = state.inner.write().await;
        let now = Utc::now();
        let endpoint = format!("https://ctrl.{}:6443", state.dns_domain);
        let grant = guard
            .controller_fsm
            .approve_node(node_id, endpoint, 300, now)
            .map_err(|e| (StatusCode::CONFLICT, json!({ "error": e.to_string() })))?;
        guard
            .controller_fsm
            .verify_and_consume_join_token(node_id, &grant.join_token, now)
            .map_err(|e| (StatusCode::CONFLICT, json!({ "error": e.to_string() })))?;

        guard.cluster.add_node(node_rec.inventory);
        if let Some(rec) = guard.nodes.get_mut(node_id) {
            rec.state = NodeState::JoinedActive;
        }
        if let Some(ref inst) = planned_install {
            guard.modules.insert(inst.manifest.id.clone(), inst.clone());
            guard.dns_records.extend(new_dns.clone());
        }
        if let Some(w) = deployed_workload {
            guard.workloads.insert(w.module_id.clone(), w);
        }
        (grant, guard.dns_records.clone())
    };

    let _ = state.audit_log.append(NewAuditEvent {
        trace_id: format!("pairing-{node_id}"),
        component: "controller".into(),
        peer_id: node_id.into(),
        event_type: PairingEventType::ControllerJoinTokenIssued,
        state_before: None,
        state_after: Some("JOIN_TOKEN_ISSUED".into()),
        details: json!({ "endpoint": grant.controller_endpoint }),
    });
    if let Some(ref inst) = planned_install {
        let _ = state.audit_log.append(NewAuditEvent {
            trace_id: format!("pairing-{node_id}"),
            component: "controller".into(),
            peer_id: node_id.into(),
            event_type: PairingEventType::ControllerModuleDeployed,
            state_before: None,
            state_after: Some(inst.manifest.namespace.clone()),
            details: json!({ "module_id": inst.manifest.id, "version": inst.manifest.version }),
        });
        let _ = state.audit_log.append(NewAuditEvent {
            trace_id: format!("pairing-{node_id}"),
            component: "controller".into(),
            peer_id: node_id.into(),
            event_type: PairingEventType::ControllerDnsPublished,
            state_before: None,
            state_after: Some("DNS_PUBLISHED".into()),
            details: json!({
                "routes": new_dns.iter().map(|d| &d.fqdn).collect::<Vec<_>>(),
            }),
        });
        if let Some(ref wiz) = inst.setup_wizard_url {
            let _ = state.audit_log.append(NewAuditEvent {
                trace_id: format!("pairing-{node_id}"),
                component: "controller".into(),
                peer_id: node_id.into(),
                event_type: PairingEventType::ControllerWizardEnabled,
                state_before: None,
                state_after: Some("WIZARD_ACTIVE".into()),
                details: json!({ "setup_wizard_url": wiz }),
            });
        }
    }

    state.sync_hosts_file(&snapshot_dns).await;
    Ok((grant, planned_install))
}

async fn handle_approve_node(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match approve_node_internal(&state, &id).await {
        Ok((grant, installed)) => (
            StatusCode::OK,
            Json(json!({
                "node_id": id,
                "state": NodeState::JoinedActive,
                "grant": grant,
                "installed_module": installed,
            })),
        )
            .into_response(),
        Err((status, body)) => (status, Json(body)).into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct UpgradeModuleBody {
    #[serde(default)]
    manifest: Option<BitxuModuleManifest>,
    #[serde(default)]
    target_version: Option<String>,
    #[serde(default)]
    preferred_node_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RepoIndex {
    versions: BTreeMap<String, RepoVersionEntry>,
}

#[derive(Debug, Deserialize)]
struct RepoVersionEntry {
    manifest: String,
}

async fn resolve_upgrade_manifest(
    state: &ControllerAppState,
    repo_url: &str,
    body: &UpgradeModuleBody,
) -> Result<BitxuModuleManifest, (StatusCode, Value)> {
    if let Some(ref m) = body.manifest {
        return Ok(m.clone());
    }
    let Some(ref target_ver) = body.target_version else {
        return Err((
            StatusCode::BAD_REQUEST,
            json!({ "error": "Cal indicar 'manifest' o 'target_version'" }),
        ));
    };
    let base = repo_url.trim_end_matches('/');
    let index_url = format!("{base}/index.json");
    let idx: RepoIndex = state
        .http_client
        .get(&index_url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                json!({ "error": format!("Error llegint {index_url}: {e}") }),
            )
        })?
        .json()
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                json!({ "error": format!("JSON invàlid a {index_url}: {e}") }),
            )
        })?;

    let Some(ver_entry) = idx.versions.get(target_ver) else {
        return Err((
            StatusCode::NOT_FOUND,
            json!({ "error": format!("Versió '{target_ver}' no trobada al repositori") }),
        ));
    };
    let manifest_url = format!("{base}/{}", ver_entry.manifest.trim_start_matches('/'));
    state
        .http_client
        .get(&manifest_url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                json!({ "error": format!("Error llegint {manifest_url}: {e}") }),
            )
        })?
        .json::<BitxuModuleManifest>()
        .await
        .map_err(|e| {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({ "error": format!("Manifest invàlid a {manifest_url}: {e}") }),
            )
        })
}

async fn handle_upgrade_module(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    Json(body): Json<UpgradeModuleBody>,
) -> Response {
    let existing = {
        let guard = state.inner.read().await;
        guard.modules.get(&id).cloned()
    };
    let Some(current) = existing else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("El mòdul '{id}' no està instal·lat") })),
        )
            .into_response();
    };

    let candidate = match resolve_upgrade_manifest(&state, &current.manifest.repo_url, &body).await {
        Ok(m) => m,
        Err((st, err)) => return (st, Json(err)).into_response(),
    };

    if candidate.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "L'id del manifest no coincideix amb el mòdul" })),
        )
            .into_response();
    }

    match (
        SemVer::parse(&candidate.version),
        SemVer::parse(&current.manifest.version),
    ) {
        (Ok(new_v), Ok(cur_v)) if new_v > cur_v => {}
        (Ok(_), Ok(_)) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "error": "version_not_newer",
                    "current_version": current.manifest.version,
                    "requested_version": candidate.version,
                })),
            )
                .into_response();
        }
        (Err(e), _) | (_, Err(e)) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": e })),
            )
                .into_response();
        }
    }

    let target_node_id = {
        let guard = state.inner.read().await;
        let pref = body
            .preferred_node_id
            .as_deref()
            .or(Some(current.target_node_id.as_str()));
        match evaluate_hardware_gate(&candidate, &guard.cluster, pref) {
            HardwareGateDecision::Allowed { target_node_id } => target_node_id,
            HardwareGateDecision::Blocked { reasons } => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({
                        "error": "hardware_gate_blocked",
                        "current_version": current.manifest.version,
                        "requested_version": candidate.version,
                        "reasons": reasons,
                    })),
                )
                    .into_response();
            }
        }
    };

    let workload = match state
        .deployer
        .upgrade_module(&candidate, &target_node_id, &state.dns_domain)
        .await
    {
        Ok(w) => w,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": "deployer_upgrade_failed", "detail": e })),
            )
                .into_response();
        }
    };

    let wizard_url = candidate.dns_routes.first().and_then(|r| {
        if candidate.setup_wizard.enabled {
            let scheme = if r.tls { "https" } else { "http" };
            Some(format!(
                "{scheme}://{}.{}{}",
                r.subdomain, state.dns_domain, candidate.setup_wizard.path
            ))
        } else {
            None
        }
    });
    let updated = InstalledModuleRecord {
        manifest: candidate,
        target_node_id,
        setup_wizard_url: wizard_url,
    };

    let mut guard = state.inner.write().await;
    guard.modules.insert(id.clone(), updated.clone());
    guard.workloads.insert(id, workload.clone());
    (
        StatusCode::OK,
        Json(json!({ "upgraded": updated, "workload": workload })),
    )
        .into_response()
}

async fn handle_list_dns(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    Json(json!({ "records": guard.dns_records }))
}

async fn check_single_node_health(
    state: &ControllerAppState,
    node_id: &str,
) -> Result<Value, (StatusCode, Value)> {
    let (node_state, health_url, current_status) = {
        let guard = state.inner.read().await;
        let Some(rec) = guard.nodes.get(node_id) else {
            return Err((
                StatusCode::NOT_FOUND,
                json!({ "error": "node_not_found", "node_id": node_id }),
            ));
        };
        (rec.state, rec.health_url.clone(), rec.health_status)
    };

    if matches!(node_state, NodeState::RegisteredPending | NodeState::Shutdown) {
        return Ok(json!({
            "node_id": node_id,
            "state": node_state,
            "health_status": current_status,
            "skipped": true,
        }));
    }

    let now = Utc::now();
    let Some(url) = health_url else {
        let mut guard = state.inner.write().await;
        if let Some(rec) = guard.nodes.get_mut(node_id) {
            rec.last_health_check = Some(now);
        }
        return Ok(json!({
            "node_id": node_id,
            "state": node_state,
            "health_status": current_status,
            "checked_via": "inventory_only",
        }));
    };

    let endpoint = format!("{}/healthz", url.trim_end_matches('/'));
    let probe_res = state
        .http_client
        .get(&endpoint)
        .timeout(Duration::from_secs(2))
        .send()
        .await;

    let (new_status, err_msg) = match probe_res {
        Ok(resp) => {
            let http_ok = resp.status().is_success();
            let payload: Value = resp.json().await.unwrap_or_else(|_| json!({}));
            let mounted = payload.get("mounted").and_then(Value::as_bool);
            if http_ok && mounted != Some(false) {
                (NodeHealthStatus::Healthy, None)
            } else if mounted == Some(false) {
                (
                    NodeHealthStatus::Unmounted,
                    Some("El node informa que s'ha desmuntat del clúster".into()),
                )
            } else {
                (
                    NodeHealthStatus::Unhealthy,
                    Some("Endpoint /healthz no disponible".into()),
                )
            }
        }
        Err(e) => (
            NodeHealthStatus::Unhealthy,
            Some(format!("Sense resposta de /healthz: {e}")),
        ),
    };

    let consecutive = {
        let mut guard = state.inner.write().await;
        if let Some(rec) = guard.nodes.get_mut(node_id) {
            rec.health_status = new_status;
            rec.last_health_check = Some(now);
            rec.last_health_error = err_msg.clone();
            if new_status == NodeHealthStatus::Healthy {
                rec.consecutive_failures = 0;
            } else {
                rec.consecutive_failures += 1;
            }
            rec.consecutive_failures
        } else {
            0
        }
    };

    if new_status != NodeHealthStatus::Healthy {
        let _ = state.audit_log.append(NewAuditEvent {
            trace_id: format!("health-{node_id}"),
            component: "controller".into(),
            peer_id: node_id.into(),
            event_type: PairingEventType::NodeHealthCheckFailed,
            state_before: Some(format!("{current_status:?}")),
            state_after: Some(format!("{new_status:?}")),
            details: json!({
                "health_url": endpoint,
                "consecutive_failures": consecutive,
                "error": err_msg,
            }),
        });
    }

    Ok(json!({
        "node_id": node_id,
        "state": node_state,
        "health_status": new_status,
        "consecutive_failures": consecutive,
        "error": err_msg,
        "checked_at": now,
    }))
}

async fn handle_check_node_health(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match check_single_node_health(&state, &id).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err((st, body)) => (st, Json(body)).into_response(),
    }
}

async fn handle_check_all_nodes_health(State(state): State<ControllerAppState>) -> Json<Value> {
    let ids: Vec<String> = {
        let guard = state.inner.read().await;
        guard.nodes.keys().cloned().collect()
    };
    let mut results = Vec::with_capacity(ids.len());
    for id in ids {
        if let Ok(r) = check_single_node_health(&state, &id).await {
            results.push(r);
        }
    }
    Json(json!({
        "checked": results.len(),
        "results": results,
    }))
}

async fn shutdown_node_internal(
    state: &ControllerAppState,
    node_id: &str,
) -> Result<Value, (StatusCode, Value)> {
    let (health_url, modules_on_node) = {
        let mut guard = state.inner.write().await;
        let Some(rec) = guard.nodes.get_mut(node_id) else {
            return Err((
                StatusCode::NOT_FOUND,
                json!({ "error": "node_not_found", "node_id": node_id }),
            ));
        };
        if rec.inventory.role == NodeRole::Controller {
            return Err((
                StatusCode::CONFLICT,
                json!({ "error": "cannot_shutdown_controller_remotely" }),
            ));
        }
        rec.state = NodeState::Draining;
        let health_url = rec.health_url.clone();
        let mods: Vec<InstalledModuleRecord> = guard
            .modules
            .values()
            .filter(|m| m.target_node_id == node_id)
            .cloned()
            .collect();
        (health_url, mods)
    };

    let _ = state.audit_log.append(NewAuditEvent {
        trace_id: format!("shutdown-{node_id}"),
        component: "controller".into(),
        peer_id: node_id.into(),
        event_type: PairingEventType::NodeShutdownRequested,
        state_before: Some("JOINED_ACTIVE".into()),
        state_after: Some("DRAINING".into()),
        details: json!({
            "modules_to_unmount": modules_on_node.iter().map(|m| &m.manifest.id).collect::<Vec<_>>(),
        }),
    });

    let mut unmounted_modules = Vec::new();
    for m in &modules_on_node {
        let removed_resources = state
            .deployer
            .unmount_module(&m.manifest)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_GATEWAY,
                    json!({ "error": "deployer_unmount_failed", "detail": e }),
                )
            })?;
        unmounted_modules.push(json!({
            "module_id": m.manifest.id,
            "namespace": m.manifest.namespace,
            "resources_removed": removed_resources,
        }));
    }

    let drain_details = state
        .deployer
        .drain_and_remove_node(node_id)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                json!({ "error": "deployer_drain_failed", "detail": e }),
            )
        })?;

    let (removed_dns, snapshot_dns, cluster_summary) = {
        let mut guard = state.inner.write().await;
        let mod_ids: Vec<String> = modules_on_node
            .iter()
            .map(|m| m.manifest.id.clone())
            .collect();
        let mut removed_dns = Vec::new();
        for mid in &mod_ids {
            guard.modules.remove(mid);
            guard.workloads.remove(mid);
        }
        guard.dns_records.retain(|d| {
            let keep = !mod_ids.contains(&d.module_id);
            if !keep {
                removed_dns.push(d.fqdn.clone());
            }
            keep
        });
        guard.cluster.remove_node(node_id);
        if let Some(rec) = guard.nodes.get_mut(node_id) {
            rec.state = NodeState::Shutdown;
            rec.health_status = NodeHealthStatus::Shutdown;
            rec.last_health_error = None;
        }
        let summary = json!({
            "nodes_total": guard.cluster.nodes.len(),
            "total_cpu_cores": guard.cluster.total_cpu_cores(),
            "total_ram_mb": guard.cluster.total_ram_mb(),
            "total_disk_gb": guard.cluster.total_disk_gb(),
            "modules_installed": guard.modules.len(),
        });
        (removed_dns, guard.dns_records.clone(), summary)
    };

    state.sync_hosts_file(&snapshot_dns).await;

    let _ = state.audit_log.append(NewAuditEvent {
        trace_id: format!("shutdown-{node_id}"),
        component: "controller".into(),
        peer_id: node_id.into(),
        event_type: PairingEventType::NodeClusterUnmounted,
        state_before: Some("DRAINING".into()),
        state_after: Some("CLUSTER_UNMOUNTED".into()),
        details: json!({
            "unmounted_modules": unmounted_modules,
            "drain": drain_details,
            "removed_dns_records": removed_dns,
            "cluster_summary": cluster_summary,
        }),
    });

    // Best-effort OS poweroff call to the node's agent
    let (os_poweroff_issued, os_poweroff_detail) = if let Some(url) = health_url {
        let endpoint = format!("{}/node/shutdown", url.trim_end_matches('/'));
        match state
            .http_client
            .post(&endpoint)
            .timeout(Duration::from_secs(2))
            .json(&json!({ "reason": "controller_graceful_shutdown" }))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                let val: Value = resp.json().await.unwrap_or_else(|_| json!({}));
                (
                    true,
                    val.get("detail")
                        .and_then(Value::as_str)
                        .unwrap_or("os_poweroff_ok")
                        .to_string(),
                )
            }
            Ok(resp) => (false, format!("node_shutdown_http_{}", resp.status())),
            Err(e) => (false, format!("node_unreachable_or_offline: {e}")),
        }
    } else {
        (false, "no_health_url_configured".into())
    };

    let _ = state.audit_log.append(NewAuditEvent {
        trace_id: format!("shutdown-{node_id}"),
        component: "controller".into(),
        peer_id: node_id.into(),
        event_type: PairingEventType::NodeOsPoweroffIssued,
        state_before: Some("CLUSTER_UNMOUNTED".into()),
        state_after: Some("SHUTDOWN".into()),
        details: json!({
            "os_poweroff_issued": os_poweroff_issued,
            "detail": os_poweroff_detail,
        }),
    });

    Ok(json!({
        "node_id": node_id,
        "state": NodeState::Shutdown,
        "unmounted_modules": unmounted_modules,
        "removed_dns_records": removed_dns,
        "cluster_summary": cluster_summary,
        "os_poweroff_issued": os_poweroff_issued,
        "os_poweroff_detail": os_poweroff_detail,
    }))
}

async fn handle_shutdown_node(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match shutdown_node_internal(&state, &id).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err((st, body)) => (st, Json(body)).into_response(),
    }
}

#[derive(Debug, Default, Deserialize)]
struct AuditQuery {
    #[serde(default)]
    controller_id: Option<String>,
    #[serde(default)]
    node_id: Option<String>,
}

async fn handle_get_pairing_audit(
    State(state): State<ControllerAppState>,
    Query(q): Query<AuditQuery>,
) -> Json<Value> {
    let (default_ctrl, default_node) = {
        let guard = state.inner.read().await;
        let c = guard.controller_fsm.controller_id.clone();
        let n = guard
            .nodes
            .values()
            .find(|rec| rec.inventory.role == NodeRole::StackableNode)
            .map(|rec| rec.inventory.node_id.clone())
            .unwrap_or_else(|| "raspberry-pi-4b".into());
        (c, n)
    };
    let ctrl_id = q.controller_id.unwrap_or(default_ctrl);
    let node_id = q.node_id.unwrap_or(default_node);
    let events = state.audit_log.events();
    let report = verify_pairing_audit_log(&events, &ctrl_id, &node_id);
    Json(json!({
        "jsonl_path": state.audit_log.jsonl_path(),
        "controller_id": ctrl_id,
        "node_id": node_id,
        "report": report,
        "events": events,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AuditAppendBody {
    Signed { event: PairingAuditEvent },
    Unsigned {
        trace_id: String,
        component: String,
        peer_id: String,
        event_type: PairingEventType,
        #[serde(default)]
        state_before: Option<String>,
        #[serde(default)]
        state_after: Option<String>,
        #[serde(default)]
        details: Value,
    },
}

async fn handle_post_pairing_audit(
    State(state): State<ControllerAppState>,
    Json(body): Json<AuditAppendBody>,
) -> Response {
    match body {
        AuditAppendBody::Signed { event } => match state.audit_log.append_raw_verified(event) {
            Ok(()) => (StatusCode::CREATED, Json(json!({ "ok": true }))).into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
        },
        AuditAppendBody::Unsigned {
            trace_id,
            component,
            peer_id,
            event_type,
            state_before,
            state_after,
            details,
        } => {
            match state.audit_log.append(NewAuditEvent {
                trace_id,
                component,
                peer_id,
                event_type,
                state_before,
                state_after,
                details,
            }) {
                Ok(ev) => (StatusCode::CREATED, Json(json!({ "event": ev }))).into_response(),
                Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e }))).into_response(),
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct McpRequest {
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

async fn handle_mcp(
    State(state): State<ControllerAppState>,
    Json(req): Json<McpRequest>,
) -> Response {
    let Some(rpc_id) = req.id else {
        return StatusCode::NO_CONTENT.into_response();
    };

    let result = match req.method.as_str() {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "bitxu-ctl-mcp", "version": "0.1.0" },
        })),
        "tools/list" => Ok(json!({
            "tools": [
                {
                    "name": "cluster_status",
                    "description": "Estat actual del Controlador, nodes, recursos del clúster i mòduls instal·lats.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "list_nodes",
                    "description": "Llista els nodes del clúster (pendents d'aprovació i actius) amb el seu inventari.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "approve_node",
                    "description": "Aprova un Node Apilable pendent validant el Control de Requisits.",
                    "inputSchema": {
                        "type": "object",
                        "properties": { "node_id": { "type": "string" } },
                        "required": ["node_id"],
                        "additionalProperties": false
                    }
                },
                {
                    "name": "check_module_upgrade",
                    "description": "Comprova si una nova versió d'un Bitxu Module compleix els requisits de maquinari.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "module_id": { "type": "string" },
                            "target_version": { "type": "string" }
                        },
                        "required": ["module_id", "target_version"],
                        "additionalProperties": false
                    }
                },
                {
                    "name": "list_workloads",
                    "description": "Llista els workloads desplegats al clúster i el backend d'orquestració actiu.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "list_users",
                    "description": "Llista els usuaris del directori d'identitat del sistema Bitxu.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "create_user",
                    "description": "Dona d'alta un nou usuari al directori d'identitat local.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "username": { "type": "string" },
                            "email": { "type": "string" },
                            "display_name": { "type": "string" },
                            "role": { "type": "string", "enum": ["admin", "member"] }
                        },
                        "required": ["username", "email", "display_name"],
                        "additionalProperties": false
                    }
                },
                {
                    "name": "check_nodes_health",
                    "description": "Comprova en directe l'estat /healthz de tots els nodes del clúster per detectar nodes desmuntats.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "shutdown_node",
                    "description": "Desmunta mòduls, DNS i recursos del clúster d'un node i en demana l'apagada de sistema operatiu.",
                    "inputSchema": {
                        "type": "object",
                        "properties": { "node_id": { "type": "string" } },
                        "required": ["node_id"],
                        "additionalProperties": false
                    }
                },
                {
                    "name": "instance_info",
                    "description": "Retorna el perfil d'aquesta Instància Bitxu (home, vps, managed), el seu instance_id i estat autònom o federat.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "list_peers",
                    "description": "Llista les Instàncies Bitxu federades amb aquesta instància i les rutes TunnelProxy exposades.",
                    "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
                },
                {
                    "name": "add_peer",
                    "description": "Federa opcionalment una altra Instància Bitxu (Casa, VPS propi o *.is.bitxu.com).",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "instance_id": { "type": "string" },
                            "label": { "type": "string" },
                            "profile": { "type": "string", "enum": ["home", "vps", "managed"] },
                            "endpoint": { "type": "string" },
                            "tunnel": { "type": "string", "enum": ["direct_https", "wire_guard", "local_loopback"] }
                        },
                        "required": ["instance_id", "label", "profile", "endpoint", "tunnel"],
                        "additionalProperties": false
                    }
                },
                {
                    "name": "evaluate_pack",
                    "description": "Avalua amb el Control de Requisits si un Pack Bitxu cap dins del clúster actual.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "pack": { "type": "object" },
                            "modules": { "type": "array" }
                        },
                        "required": ["pack", "modules"],
                        "additionalProperties": false
                    }
                }
            ]
        })),
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = req.params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match name {
                "cluster_status" => {
                    let guard = state.inner.read().await;
                    let payload = json!({
                        "controller_state": guard.controller_fsm.state,
                        "nodes_total": guard.cluster.nodes.len(),
                        "total_cpu_cores": guard.cluster.total_cpu_cores(),
                        "total_ram_mb": guard.cluster.total_ram_mb(),
                        "total_disk_gb": guard.cluster.total_disk_gb(),
                        "modules": guard.modules.keys().collect::<Vec<_>>(),
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "list_nodes" => {
                    let guard = state.inner.read().await;
                    let list: Vec<&ManagedNodeRecord> = guard.nodes.values().collect();
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&list).unwrap() }] }))
                }
                "approve_node" => {
                    let node_id = args.get("node_id").and_then(Value::as_str).unwrap_or("");
                    match approve_node_internal(&state, node_id).await {
                        Ok((grant, inst)) => {
                            let payload = json!({ "approved": true, "grant": grant, "module": inst });
                            Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                        }
                        Err((_, err_val)) => Ok(json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&err_val).unwrap() }]
                        })),
                    }
                }
                "check_module_upgrade" => {
                    let mod_id = args.get("module_id").and_then(Value::as_str).unwrap_or("");
                    let ver = args.get("target_version").and_then(Value::as_str).unwrap_or("");
                    let existing = state.inner.read().await.modules.get(mod_id).cloned();
                    match existing {
                        None => Ok(json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": format!("Mòdul '{mod_id}' no instal·lat") }]
                        })),
                        Some(cur) => {
                            let body = UpgradeModuleBody {
                                manifest: None,
                                target_version: Some(ver.to_string()),
                                preferred_node_id: Some(cur.target_node_id.clone()),
                            };
                            match resolve_upgrade_manifest(&state, &cur.manifest.repo_url, &body).await {
                                Ok(cand) => {
                                    let guard = state.inner.read().await;
                                    let decision = evaluate_hardware_gate(
                                        &cand,
                                        &guard.cluster,
                                        Some(&cur.target_node_id),
                                    );
                                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&decision).unwrap() }] }))
                                }
                                Err((_, err_val)) => Ok(json!({
                                    "isError": true,
                                    "content": [{ "type": "text", "text": serde_json::to_string_pretty(&err_val).unwrap() }]
                                })),
                            }
                        }
                    }
                }
                "list_workloads" => {
                    let guard = state.inner.read().await;
                    let workloads: Vec<&DeployedWorkloadSummary> = guard.workloads.values().collect();
                    let payload = json!({
                        "backend": state.deployer.backend_name(),
                        "workloads": workloads,
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "list_users" => match state.identity.list_users().await {
                    Ok(users) => {
                        let payload = json!({ "backend": state.identity.backend_name(), "users": users });
                        Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                    }
                    Err(e) => Ok(json!({
                        "isError": true,
                        "content": [{ "type": "text", "text": e.to_string() }]
                    })),
                },
                "create_user" => {
                    match serde_json::from_value::<CreateUserRequest>(args) {
                        Ok(req) => match state.identity.create_user(req).await {
                            Ok(u) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&u).unwrap() }] })),
                            Err(e) => Ok(json!({
                                "isError": true,
                                "content": [{ "type": "text", "text": e.to_string() }]
                            })),
                        },
                        Err(e) => Ok(json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": format!("Arguments invàlids: {e}") }]
                        })),
                    }
                }
                "check_nodes_health" => {
                    let ids: Vec<String> = state.inner.read().await.nodes.keys().cloned().collect();
                    let mut results = Vec::new();
                    for id in ids {
                        if let Ok(r) = check_single_node_health(&state, &id).await {
                            results.push(r);
                        }
                    }
                    let payload = json!({ "checked": results.len(), "results": results });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "shutdown_node" => {
                    let node_id = args.get("node_id").and_then(Value::as_str).unwrap_or("");
                    match shutdown_node_internal(&state, node_id).await {
                        Ok(res) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] })),
                        Err((_, err_val)) => Ok(json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&err_val).unwrap() }]
                        })),
                    }
                }
                "instance_info" => {
                    let sync_snap = state.sync.instance_snapshot().await;
                    let guard = state.inner.read().await;
                    let payload = json!({
                        "instance_id": state.instance_id,
                        "controller_id": guard.controller_fsm.controller_id,
                        "profile": state.profile,
                        "dns_domain": state.dns_domain,
                        "ble_enabled": state.profile == DeploymentProfile::Home,
                        "standalone": sync_snap["standalone"],
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "list_peers" => {
                    let sync_snap = state.sync.instance_snapshot().await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&sync_snap).unwrap() }] }))
                }
                "add_peer" => match serde_json::from_value::<PeerInstance>(args) {
                    Ok(peer) => match state.sync.register_peer_direct(peer.clone()).await {
                        Ok(()) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&peer).unwrap() }] })),
                        Err(e) => Ok(json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": e.to_string() }]
                        })),
                    },
                    Err(e) => Ok(json!({
                        "isError": true,
                        "content": [{ "type": "text", "text": format!("Arguments invàlids: {e}") }]
                    })),
                },
                "evaluate_pack" => match serde_json::from_value::<PackActionBody>(args) {
                    Ok(body) => {
                        let mod_map: BTreeMap<String, BitxuModuleManifest> =
                            body.modules.into_iter().map(|m| (m.id.clone(), m)).collect();
                        let guard = state.inner.read().await;
                        let dec = evaluate_pack_hardware_gate(
                            &body.pack,
                            &mod_map,
                            &guard.cluster,
                            state.profile,
                        );
                        Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&dec).unwrap() }] }))
                    }
                    Err(e) => Ok(json!({
                        "isError": true,
                        "content": [{ "type": "text", "text": format!("Arguments invàlids: {e}") }]
                    })),
                },
                unknown => Err((-32602, format!("Eina MCP desconeguda: {unknown}"))),
            }
        }
        other => Err((-32601, format!("Mètode MCP no suportat: {other}"))),
    };

    let body = match result {
        Ok(res) => json!({ "jsonrpc": "2.0", "id": rpc_id, "result": res }),
        Err((code, msg)) => json!({
            "jsonrpc": "2.0",
            "id": rpc_id,
            "error": { "code": code, "message": msg }
        }),
    };
    (StatusCode::OK, Json(body)).into_response()
}
