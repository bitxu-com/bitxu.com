pub mod agent_infra;
pub mod agent_orchestrator;
pub mod auth;
pub mod backup;
pub mod catalog;
pub mod deployer;
pub mod identity;
pub mod marketplace;
pub mod observability;
pub mod pqc_tunnel;
pub mod profiles;
pub mod rag;
pub mod storage;
pub mod storage_resolver;
pub mod tls;
pub mod ui;
pub mod updater;

use crate::auth::{issue_jwt, verify_jwt};
use crate::backup::{
    BackupEngineError, CreateBackupTargetRequest, CreateMeshClusterRequest,
    MeshReplicationUpdateRequest, UpsertAppBackupPolicyRequest,
};
use crate::catalog::{load_catalog_modules, load_catalog_packs};
use crate::deployer::{
    classify_namespace_layer, ClusterDeployer, DeployOptions, DeployedWorkloadSummary,
    PodStatusInfo, SimulatedDeployer,
};
use crate::identity::{
    CreateUserRequest, IdentityDirectory, IdentityError, SimulatedDirectory,
};
use crate::profiles::{
    decode_avatar_payload, CreateProfileRequest, ProfileError, ProfileManager,
    SetActiveProfileRequest, UpdateProfileRequest, UploadAvatarJson,
};
use crate::marketplace::MarketplaceState;
use crate::observability::{ClusterLogEntry, ClusterLogStore, LogQuery};
use crate::storage::{
    has_module_onboarding_sentinel, has_server_bootstrap_sentinel,
    module_onboarding_sentinel_path, read_server_bootstrap_sentinel,
    write_module_onboarding_sentinel, write_server_bootstrap_sentinel, BitxuStore,
    ModuleOnboardingSentinel, ServerBootstrapSentinel,
};
use crate::tls::{load_or_generate_local_ca, LocalCaBundle};
use crate::updater::{check_single_module_update, resolve_update_candidate_manifest};
use axum::{
    body::Bytes,
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use bitxu_ai::agent::AgentConnector;
use bitxu_ai::gateway::LlmProviderInput;
use bitxu_ai::registry::{RegisteredMcpServer, RegisteredMcpTool};
use bitxu_ai::AiState;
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

#[derive(Debug, Clone)]
struct PreparedModuleOnboarding {
    deploy_opts: DeployOptions,
    setup_wizard_url: Option<String>,
    onboarding_dns: Option<DnsRecordEntry>,
    onboarding_token: Option<String>,
    onboarding_completed: bool,
    onboarding_pod_active: bool,
    sentinel_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledModuleRecord {
    pub manifest: BitxuModuleManifest,
    pub target_node_id: String,
    pub setup_wizard_url: Option<String>,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default)]
    pub onboarding_pod_active: bool,
    #[serde(default)]
    pub onboarding_token: Option<String>,
    #[serde(default)]
    pub onboarding_sentinel_path: Option<String>,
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
    pub logs: Arc<ClusterLogStore>,
    pub marketplace: MarketplaceState,
    pub backups: Arc<backup::BackupManager>,
    pub ai: AiState,
    pub agent_infra: agent_infra::AgentInfraState,
    pub pqc_tunnels: Arc<pqc_tunnel::PqcTunnelManager>,
    pub profiles: Arc<ProfileManager>,
    pub sync: SyncState,
    pub store: Option<Arc<BitxuStore>>,
    pub state_dir: Option<PathBuf>,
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

        let ai = AiState::default();
        ai.registry
            .try_init_os_core_tools(agent_orchestrator::registered_os_core_tools());
        if let Ok(llull_url) = std::env::var("BITXU_LLULL_URL") {
            let trimmed = llull_url.trim().trim_end_matches('/').to_string();
            if !trimmed.is_empty() {
                let auth_token = std::env::var("BITXU_LLULL_TOKEN")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let ai_clone = ai.clone();
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.spawn(async move {
                        let _ = ai_clone
                            .agent
                            .import_connectors(vec![AgentConnector {
                                id: "llull_search".into(),
                                kind: "search_engine".into(),
                                status: "paired".into(),
                                endpoint: trimmed,
                                auth_token,
                            }])
                            .await;
                    });
                }
            }
        }

        Self {
            instance_id: instance_id.clone(),
            profile,
            dns_domain: dns_domain_str,
            hosts_file,
            http_client: reqwest::Client::new(),
            deployer,
            identity,
            audit_log: Arc::new(PairingAuditLog::in_memory()),
            logs: Arc::new(ClusterLogStore::from_env()),
            marketplace: MarketplaceState::from_env(),
            backups: Arc::new(backup::BackupManager::from_env()),
            ai,
            agent_infra: agent_infra::AgentInfraState::default(),
            pqc_tunnels: Arc::new(pqc_tunnel::PqcTunnelManager::load_or_generate(&instance_id, None)),
            profiles: Arc::new(ProfileManager::from_env()),
            sync: SyncState::new(instance_id, profile),
            store: None,
            state_dir: None,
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

    pub fn effective_state_dir(&self) -> Option<&std::path::Path> {
        self.state_dir
            .as_deref()
            .or_else(|| self.store.as_deref().and_then(|s| s.state_dir()))
    }

    async fn apply_bootstrap_sentinel_if_present(&self) {
        let Some(dir) = self.effective_state_dir() else {
            return;
        };
        if let Some(sent) = read_server_bootstrap_sentinel(dir) {
            let mut guard = self.inner.write().await;
            guard.setup_completed = true;
            guard.claim_token = None;
            guard.server_name = sent.server_name;
            guard.local_domain = sent.local_domain;
            if let Some(ssid) = sent.wifi_ssid {
                if guard.controller_fsm.state == ControllerState::UnprovisionedBle {
                    guard.controller_fsm.restore_wifi_ready(WifiCredentials {
                        ssid,
                        password: String::new(),
                    });
                }
            }
        }
    }

    pub async fn with_state_dir(mut self, state_dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(state_dir.join("onboarding"));
        self.backups = Arc::new(backup::BackupManager::from_env_with_state_dir(&state_dir));
        self.agent_infra.set_state_dir(&state_dir).await;
        self.profiles.set_state_dir(&state_dir).await;
        self.state_dir = Some(state_dir);
        self.apply_bootstrap_sentinel_if_present().await;
        self
    }

    pub async fn with_store(mut self, store: Arc<BitxuStore>) -> Result<Self, String> {
        self.jwt_secret = store.get_or_create_jwt_secret().await?;
        if self.state_dir.is_none() {
            if let Some(dir) = store.state_dir() {
                let _ = std::fs::create_dir_all(dir.join("onboarding"));
                self.backups = Arc::new(backup::BackupManager::from_env_with_state_dir(dir));
                self.agent_infra.set_state_dir(dir).await;
                self.profiles.set_state_dir(dir).await;
                self.state_dir = Some(dir.to_path_buf());
            }
        }
        self.store = Some(store);
        self.restore_from_store().await?;
        self.apply_bootstrap_sentinel_if_present().await;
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
            let _ = store.set_kv_json("controller", &val).await;
        }
        if let Ok(sync_val) = self.sync.export_snapshot().await {
            let _ = store.set_kv_json("sync", &sync_val).await;
        }

        let (allow_non_zr, providers) = self.ai.gateway.export_state().await;
        let _ = store
            .set_encrypted_json(
                "llm_providers",
                &json!({
                    "allow_non_zero_retention": allow_non_zr,
                    "providers": providers,
                }),
            )
            .await;
        let connectors = self.ai.agent.export_connectors().await;
        let _ = store
            .set_encrypted_json("agent_connectors", &json!({ "connectors": connectors }))
            .await;
        let mcp_snap = self.ai.registry.export_snapshot().await;
        let _ = store.set_encrypted_json("mcp_registry", &mcp_snap).await;
        let mp_snap = self.marketplace.export_snapshot().await;
        let _ = store.set_kv_json("marketplace_github", &mp_snap).await;
        let bk_targets = self.backups.export_targets_secret().await;
        let _ = store.set_encrypted_json("backup_targets", &bk_targets).await;
        let bk_policies = self.backups.export_policies_and_history().await;
        let _ = store.set_kv_json("backup_policies", &bk_policies).await;
        let infra_snap = self.agent_infra.export_snapshot().await;
        let _ = store.set_kv_json("agent_infra", &infra_snap).await;
        let prof_snap = self.profiles.export_snapshot().await;
        let _ = store.set_kv_json("user_profiles", &prof_snap).await;
    }

    pub async fn restore_from_store(&self) -> Result<(), String> {
        let Some(ref store) = self.store else {
            return Ok(());
        };
        if let Some(ctrl_val) = store.get_kv_json("controller").await? {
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
        if let Some(sync_val) = store.get_kv_json("sync").await? {
            self.sync.import_snapshot(&sync_val).await?;
        }
        if let Some(llm_val) = store.get_encrypted_json("llm_providers").await? {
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
        if let Some(conn_val) = store.get_encrypted_json("agent_connectors").await? {
            let connectors: Vec<AgentConnector> = conn_val
                .get("connectors")
                .cloned()
                .map(|v| serde_json::from_value(v).unwrap_or_default())
                .unwrap_or_default();
            if !connectors.is_empty() {
                self.ai.agent.import_connectors(connectors).await;
            }
        }
        if let Some(mcp_val) = store.get_encrypted_json("mcp_registry").await? {
            self.ai.registry.import_snapshot(&mcp_val).await?;
        }
        if let Some(mp_val) = store.get_kv_json("marketplace_github").await? {
            self.marketplace.import_snapshot(&mp_val).await?;
        }
        if let Some(bk_targets) = store.get_encrypted_json("backup_targets").await? {
            self.backups.import_targets_secret(&bk_targets).await?;
        }
        if let Some(bk_policies) = store.get_kv_json("backup_policies").await? {
            self.backups
                .import_policies_and_history(&bk_policies)
                .await?;
        }
        if let Some(infra_val) = store.get_kv_json("agent_infra").await? {
            self.agent_infra.import_snapshot(&infra_val).await?;
        }
        if let Some(prof_val) = store.get_kv_json("user_profiles").await? {
            self.profiles.import_snapshot(&prof_val).await;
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
            peer_id: ctrl_id.clone(),
            event_type: PairingEventType::ControllerClusterReady,
            state_before: Some("CONNECTING_WIFI".into()),
            state_after: Some("READY".into()),
            details: json!({ "deploy_backend": self.deployer.backend_name() }),
        });
        self.logs
            .log_system(
                "bitxu-system",
                "bitxu-paird-0",
                "bitxu-paird",
                &ctrl_id,
                "INFO",
                format!(
                    "Controlador connectat a Wi-Fi '{}' i clúster K3s READY (deploy={})",
                    ssid_log.as_deref().unwrap_or("uplink"),
                    self.deployer.backend_name()
                ),
            )
            .await;

        Ok(json!({
            "controller_state": final_state,
            "wifi_ssid": ssid_log,
        }))
    }

    async fn sync_connector_for_module(&self, manifest: &BitxuModuleManifest, installed: bool) {
        let primary_host = manifest
            .dns_routes
            .first()
            .map(|r| format!("https://{}.{}", r.subdomain, self.dns_domain));
        let mapped: Option<(&str, String)> = match manifest.id.as_str() {
            "patron-core" => Some((
                "patron_mcp",
                primary_host
                    .map(|h| format!("{h}/mcp"))
                    .unwrap_or_else(|| format!("http://patron.{}/mcp", self.dns_domain)),
            )),
            "llull-search" => Some((
                "llull_search",
                primary_host.unwrap_or_else(|| format!("http://llull.{}", self.dns_domain)),
            )),
            "stalwart-mail" => Some((
                "smtp",
                format!("smtp://mail.{}:587", self.dns_domain),
            )),
            "channels" => {
                let status = if installed { "paired" } else { "unpaired" };
                let base_url = primary_host
                    .clone()
                    .unwrap_or_else(|| format!("https://channels.{}", self.dns_domain));
                let _ = self
                    .ai
                    .agent
                    .set_connector_status("telegram", status, Some(format!("{base_url}/webhooks/telegram")))
                    .await;
                let _ = self
                    .ai
                    .agent
                    .set_connector_status("whatsapp", status, Some(format!("{base_url}/webhooks/whatsapp")))
                    .await;
                None
            }
            _ => None,
        };
        if let Some((conn_id, ep)) = mapped {
            let status = if installed { "paired" } else { "unpaired" };
            let _ = self
                .ai
                .agent
                .set_connector_status(conn_id, status, Some(ep))
                .await;
        }
        if manifest.id == "s3" {
            let ep = manifest.dns_routes.first().map(|r| {
                let scheme = if r.tls { "https" } else { "http" };
                format!("{scheme}://{}.{}", r.subdomain, self.dns_domain)
            });
            let browser = ep.as_ref().map(|u| format!("{u}/ui"));
            self.backups
                .sync_rack_s3_target(installed, ep, browser)
                .await;
        }
        agent_orchestrator::sync_module_mcp_registration(self, manifest, installed).await;
    }

    pub async fn is_module_onboarding_completed(
        &self,
        module_id: &str,
        namespace: &str,
    ) -> bool {
        {
            let guard = self.inner.read().await;
            if guard
                .modules
                .get(module_id)
                .is_some_and(|m| m.onboarding_completed)
            {
                return true;
            }
        }
        if self
            .effective_state_dir()
            .is_some_and(|d| has_module_onboarding_sentinel(d, namespace))
        {
            return true;
        }
        if let Some(ref st) = self.store {
            if st
                .get_module_onboarding(module_id)
                .await
                .ok()
                .flatten()
                .is_some()
            {
                return true;
            }
        }
        false
    }

    async fn prepare_module_onboarding(
        &self,
        manifest: &BitxuModuleManifest,
    ) -> PreparedModuleOnboarding {
        let already_done = self
            .is_module_onboarding_completed(&manifest.id, &manifest.namespace)
            .await;
        let sentinel_path = self
            .effective_state_dir()
            .map(|d| module_onboarding_sentinel_path(d, &manifest.namespace).display().to_string());

        if already_done || !manifest.setup_wizard.enabled {
            return PreparedModuleOnboarding {
                deploy_opts: DeployOptions {
                    skip_onboarding_pod: true,
                    onboarding_webhook_url: None,
                    onboarding_token: None,
                    ..DeployOptions::default()
                },
                setup_wizard_url: None,
                onboarding_dns: None,
                onboarding_token: None,
                onboarding_completed: already_done,
                onboarding_pod_active: false,
                sentinel_path,
            };
        }

        if manifest.setup_wizard.ephemeral_pod {
            let ob_sub = manifest
                .resolved_onboarding_subdomain()
                .unwrap_or_else(|| format!("setup-{}", manifest.id));
            let ob_service = format!("{}-onboarding", manifest.id);
            let ob_port = manifest.setup_wizard.port.unwrap_or(8081);
            let use_tls = manifest.dns_routes.first().map(|r| r.tls).unwrap_or(true);
            let fqdn = format!("{ob_sub}.{}", self.dns_domain);
            let wizard_url = manifest.onboarding_url(&self.dns_domain);
            let token = uuid::Uuid::new_v4().simple().to_string();
            let default_webhook = format!(
                "http://bitxu-ctl.bitxu-system.svc.cluster.local:8080/api/modules/{}/onboarding/complete",
                manifest.id
            );
            let webhook_url = match manifest.setup_wizard.webhook_callback.as_deref() {
                Some(cb) if cb.starts_with("http://") || cb.starts_with("https://") => cb.to_string(),
                Some(cb) if cb.starts_with('/') => {
                    format!("http://bitxu-ctl.bitxu-system.svc.cluster.local:8080{cb}")
                }
                _ => default_webhook,
            };
            return PreparedModuleOnboarding {
                deploy_opts: DeployOptions {
                    skip_onboarding_pod: false,
                    onboarding_webhook_url: Some(webhook_url),
                    onboarding_token: Some(token.clone()),
                    ..DeployOptions::default()
                },
                setup_wizard_url: wizard_url,
                onboarding_dns: Some(DnsRecordEntry {
                    fqdn,
                    ip: "127.0.0.1".into(),
                    module_id: manifest.id.clone(),
                    service_name: ob_service,
                    port: ob_port,
                    tls: use_tls,
                }),
                onboarding_token: Some(token),
                onboarding_completed: false,
                onboarding_pod_active: true,
                sentinel_path,
            };
        }

        PreparedModuleOnboarding {
            deploy_opts: DeployOptions::default(),
            setup_wizard_url: manifest.onboarding_url(&self.dns_domain),
            onboarding_dns: None,
            onboarding_token: None,
            onboarding_completed: false,
            onboarding_pod_active: false,
            sentinel_path,
        }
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
    let ai_router = bitxu_ai::router(state.ai.clone());
    let sync_router = bitxu_sync::router(state.sync.clone());

    Router::new()
        .route("/", get(handle_dashboard_ui))
        .route("/phone", get(handle_minimalist_phone))
        .route("/healthz", get(|| async { StatusCode::OK }))
        .route("/api/instance", get(handle_instance_info))
        .route("/api/auth/login", post(handle_auth_login))
        .route("/api/auth/me", get(handle_auth_me))
        .route("/api/tls/ca.crt", get(handle_tls_ca_cert))
        .route("/api/tls/status", get(handle_tls_status))
        .route("/api/system/snapshot", post(handle_persist_snapshot))
        .route("/api/backups", get(handle_list_backups).post(handle_create_backup))
        .route("/api/backups/{id}/verify", post(handle_verify_backup))
        .route("/api/backups/{id}/restore", post(handle_restore_cluster_backup))
        .route(
            "/api/backups/targets",
            get(handle_list_backup_targets).post(handle_upsert_backup_target),
        )
        .route("/api/backups/targets/{id}", delete(handle_delete_backup_target))
        .route(
            "/api/backups/systems",
            get(handle_list_backup_targets).post(handle_upsert_backup_target),
        )
        .route("/api/backups/systems/{id}", delete(handle_delete_backup_target))
        .route(
            "/api/backups/rack-s3/sync-disks",
            post(handle_sync_rack_s3_disks),
        )
        .route(
            "/api/backups/targets/{id}/quota",
            get(handle_refresh_backup_quota),
        )
        .route("/api/backups/policies", get(handle_list_backup_policies))
        .route(
            "/api/backups/policies/{module_id}",
            put(handle_upsert_backup_policy),
        )
        .route("/api/backups/run/{module_id}", post(handle_run_app_backup))
        .route("/api/backups/history", get(handle_list_backup_history))
        .route("/api/backups/managed/plans", get(handle_list_managed_plans))
        .route(
            "/api/backups/managed/checkout",
            post(handle_create_managed_checkout),
        )
        .route(
            "/api/backups/managed/subscription",
            get(handle_get_managed_subscription),
        )
        .route(
            "/api/backups/managed/portal",
            post(handle_create_managed_portal),
        )
        .route(
            "/api/backups/managed/invoices",
            get(handle_list_managed_invoices),
        )
        .route(
            "/api/backups/managed/invoices/{invoice_id}/pdf",
            get(handle_download_managed_invoice_pdf),
        )
        .route(
            "/api/backups/managed/change-plan",
            post(handle_change_managed_plan),
        )
        .route(
            "/api/backups/managed/cancel",
            post(handle_cancel_managed_subscription),
        )
        .route(
            "/api/backups/managed/storage-box",
            get(handle_get_managed_storage_box),
        )
        .route(
            "/api/backups/managed/snapshots",
            get(handle_list_managed_snapshots).post(handle_create_managed_snapshot),
        )
        .route("/api/mesh/status", get(handle_mesh_status))
        .route(
            "/api/mesh/clusters",
            get(handle_list_mesh_clusters).post(handle_upsert_mesh_cluster),
        )
        .route("/api/mesh/clusters/{peer_id}", delete(handle_delete_mesh_cluster))
        .route(
            "/api/mesh/clusters/{peer_id}/discover-backups",
            post(handle_discover_peer_backups),
        )
        .route(
            "/api/mesh/clusters/{peer_id}/replication",
            put(handle_set_mesh_replication),
        )
        .route("/api/mesh/replicate-now", post(handle_replicate_mesh_now))
        .route("/api/mesh/backups/receive", put(handle_receive_mesh_backup))
        .route("/api/mesh/backups/list", get(handle_list_mesh_received_backups))
        .route("/api/agent/multi-cluster-blueprint", get(handle_multi_cluster_blueprint))
        .route("/api/agent/mcp-registry", get(agent_orchestrator::handle_get_mcp_registry))
        .route("/api/agent/mcp/announce", post(agent_orchestrator::handle_announce_mcp))
        .route("/api/agent/mcp/simulate-pair", post(agent_orchestrator::handle_simulate_pair_mcp))
        .route(
            "/api/agent/mcp-registry/{server_id}/discover",
            post(agent_orchestrator::handle_discover_mcp_server),
        )
        .route(
            "/api/agent/mcp-registry/{server_id}",
            axum::routing::delete(agent_orchestrator::handle_unregister_mcp_server),
        )
        .route("/api/agent/run", post(agent_orchestrator::handle_agent_run))
        .route("/api/agent/diagnose", post(agent_orchestrator::handle_agent_diagnose))
        .route("/api/agent/approvals", get(agent_infra::handle_list_approvals))
        .route(
            "/api/agent/approvals/{id}/approve",
            post(agent_infra::handle_approve_action),
        )
        .route(
            "/api/agent/approvals/{id}/reject",
            post(agent_infra::handle_reject_action),
        )
        .route(
            "/api/agent/files",
            get(agent_infra::handle_list_agent_files).delete(agent_infra::handle_delete_agent_file),
        )
        .route("/api/agent/files/read", get(agent_infra::handle_read_agent_file))
        .route("/api/agent/files/write", post(agent_infra::handle_write_agent_file))
        .route("/api/agent/files/move", post(agent_infra::handle_move_agent_file))
        .route(
            "/api/agent/files/share-link",
            post(agent_infra::handle_create_share_link),
        )
        .route(
            "/api/agent/files/share/{token}",
            get(agent_infra::handle_download_shared_file),
        )
        .route("/api/agent/inbound", post(agent_infra::handle_agent_inbound))
        .route("/api/agent/sessions", get(agent_infra::handle_list_sessions))
        .route("/api/agent/sessions/{id}", get(agent_infra::handle_get_session))
        .route(
            "/api/agent/channels/allowlist",
            get(agent_infra::handle_list_allowlist).post(agent_infra::handle_upsert_allowlist),
        )
        .route(
            "/api/agent/channels/allowlist/{channel}/{sender_id}",
            delete(agent_infra::handle_delete_allowlist),
        )
        .route(
            "/api/agent/memory",
            get(agent_infra::handle_list_memory).post(agent_infra::handle_create_memory),
        )
        .route("/api/agent/memory/search", get(agent_infra::handle_list_memory))
        .route(
            "/api/agent/triggers",
            get(agent_infra::handle_list_triggers).post(agent_infra::handle_create_trigger),
        )
        .route(
            "/api/agent/triggers/{id}",
            delete(agent_infra::handle_delete_trigger),
        )
        .route(
            "/api/agent/triggers/{id}/run",
            post(agent_infra::handle_run_trigger),
        )
        .route("/api/agent/events", get(agent_infra::handle_list_events))
        .route("/api/agent/events/emit", post(agent_infra::handle_emit_event))
        .route("/api/search", get(agent_infra::handle_global_search))
        .route("/api/search/index", post(agent_infra::handle_global_index_push))
        .route("/api/search/indices", get(rag::handle_list_search_indices))
        .route(
            "/api/search/catalog",
            get(rag::handle_get_index_catalog).post(rag::handle_register_index_catalog),
        )
        .route(
            "/api/search/catalog/{index}",
            get(rag::handle_get_index_catalog_entry).delete(rag::handle_delete_index_catalog),
        )
        .route("/api/rag/status", get(rag::handle_rag_status))
        .route("/api/rag/query", post(rag::handle_rag_query))
        .route("/api/rag/reindex", post(rag::handle_rag_reindex))
        .route(
            "/api/storage/providers",
            get(storage_resolver::handle_list_storage_providers),
        )
        .route(
            "/api/storage/resolve",
            post(storage_resolver::handle_resolve_module_storage),
        )
        .route(
            "/api/storage/bindings",
            get(storage_resolver::handle_list_storage_bindings),
        )
        .route(
            "/api/storage/modules/{id}/rebind",
            post(storage_resolver::handle_rebind_module_storage),
        )
        .route("/api/security/pqc/status", get(pqc_tunnel::handle_pqc_status))
        .route(
            "/api/security/pqc/handshake/accept",
            post(pqc_tunnel::handle_pqc_handshake_accept),
        )
        .route("/api/security/tunnels", get(pqc_tunnel::handle_list_pqc_tunnels))
        .route(
            "/api/security/tunnels/connect",
            post(pqc_tunnel::handle_connect_pqc_tunnel),
        )
        .route(
            "/api/security/tunnels/{id}/rotate",
            post(pqc_tunnel::handle_rotate_pqc_tunnel),
        )
        .route(
            "/api/security/tunnels/{id}",
            delete(pqc_tunnel::handle_revoke_pqc_tunnel),
        )
        .route("/api/setup/status", get(handle_setup_status))
        .route("/api/setup/complete", post(handle_setup_complete))
        .route("/api/cluster/status", get(handle_cluster_status))
        .route("/api/cluster/health", get(handle_cluster_health))
        .route("/api/cluster/metrics", get(handle_cluster_metrics))
        .route(
            "/api/cluster/logs",
            get(handle_query_cluster_logs).post(handle_ingest_cluster_log),
        )
        .route("/api/cluster/workloads", get(handle_list_workloads))
        .route("/api/catalog", get(handle_list_catalog))
        .route("/api/marketplace", get(handle_list_marketplace))
        .route("/api/marketplace/sync", post(handle_sync_github_marketplace))
        .route("/api/marketplace/import-repo", post(handle_import_github_repo))
        .route("/api/updates/check", get(handle_check_updates))
        .route("/api/updates/{id}/apply", post(handle_apply_module_update))
        .route("/api/apps", get(handle_list_installed_apps))
        .route("/api/modules/install", post(handle_install_module))
        .route(
            "/api/modules/{id}/onboarding/complete",
            post(handle_complete_module_onboarding),
        )
        .route("/api/modules/{id}", delete(handle_uninstall_module))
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
        .route(
            "/api/profiles",
            get(handle_list_profiles).post(handle_create_profile),
        )
        .route(
            "/api/profiles/active",
            get(handle_get_active_profile).put(handle_set_active_profile),
        )
        .route(
            "/api/profiles/{id}",
            get(handle_get_profile)
                .put(handle_update_profile)
                .delete(handle_delete_profile),
        )
        .route(
            "/api/profiles/{id}/avatar",
            get(handle_get_profile_avatar)
                .put(handle_upload_profile_avatar)
                .post(handle_upload_profile_avatar)
                .delete(handle_delete_profile_avatar),
        )
        .route("/api/dns/records", get(handle_list_dns))
        .route(
            "/api/audit/pairing",
            get(handle_get_pairing_audit).post(handle_post_pairing_audit),
        )
        .route("/mcp", post(handle_mcp))
        .with_state(state.clone())
        .merge(ai_router)
        .merge(sync_router)
        .layer(middleware::from_fn_with_state(
            state,
            auth_and_persistence_middleware,
        ))
        .layer(middleware::from_fn(cors_middleware))
}

fn is_public_auth_allowlisted(path: &str) -> bool {
    if path.starts_with("/api/agent/files/share/")
        || (path.starts_with("/api/profiles/") && path.ends_with("/avatar"))
    {
        return true;
    }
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

fn parse_onboarding_complete_module_id(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("/api/modules/")?;
    let id = rest.strip_suffix("/onboarding/complete")?;
    if !id.is_empty() && !id.contains('/') {
        Some(id)
    } else {
        None
    }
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
        let valid_announce_token = if path == "/api/agent/mcp/announce" {
            let mcp_tok = req
                .headers()
                .get("X-Bitxu-Mcp-Token")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let expected_env = std::env::var("BITXU_MCP_ANNOUNCE_TOKEN")
                .ok()
                .filter(|s| !s.trim().is_empty());
            if let Some(tok) = mcp_tok {
                if expected_env.as_deref() == Some(tok) || state.backups.has_mesh_token(tok).await {
                    true
                } else {
                    let guard = state.inner.read().await;
                    guard
                        .modules
                        .values()
                        .any(|m| m.onboarding_token.as_deref() == Some(tok))
                }
            } else {
                false
            }
        } else {
            false
        };
        let valid_mesh_header = valid_announce_token
            || if is_mesh_token_allowed_path(&path) {
                let hdr_tok = req
                    .headers()
                    .get("X-Bitxu-Mesh-Token")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("");
                state.backups.has_mesh_token(hdr_tok).await
            } else {
                false
            };
        if valid_mesh_header {
            // Peer cluster authenticated via shared WireGuard mesh secret
        } else if let Some(tok) = extract_bearer_token(req.headers()) {
            match verify_jwt(&state.jwt_secret, tok) {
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
        } else if let Some(mod_id) = parse_onboarding_complete_module_id(&path) {
            let hdr_tok = req
                .headers()
                .get("X-Bitxu-Onboarding-Token")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let guard = state.inner.read().await;
            let expected = guard
                .modules
                .get(mod_id)
                .and_then(|m| m.onboarding_token.as_deref());
            match (hdr_tok, expected) {
                (Some(got), Some(exp)) if got == exp => {}
                _ => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({
                            "error": "unauthorized",
                            "message": "Autenticació Bearer o X-Bitxu-Onboarding-Token requerit"
                        })),
                    )
                        .into_response();
                }
            }
        } else if is_mesh_token_allowed_path(&path) {
            let hdr_tok = req
                .headers()
                .get("X-Bitxu-Mesh-Token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if !state.backups.has_mesh_token(hdr_tok).await {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({
                        "error": "unauthorized",
                        "message": "Token de malla X-Bitxu-Mesh-Token invàlid o absent"
                    })),
                )
                    .into_response();
            }
        } else {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error": "unauthorized",
                    "message": "Autenticació requerida via Authorization: Bearer <token>"
                })),
            )
                .into_response();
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
        HeaderValue::from_static(
            "Content-Type, Authorization, X-Bitxu-Claim-Token, X-Bitxu-Onboarding-Token, X-Bitxu-Mesh-Token, X-Bitxu-Mcp-Token",
        ),
    );
    response
}

async fn handle_dashboard_ui() -> Html<&'static str> {
    Html(ui::render_dashboard_html())
}

async fn handle_minimalist_phone() -> Html<&'static str> {
    Html(ui::render_minimalist_phone_html())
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

#[derive(Debug, Deserialize)]
struct BackupPassBody {
    passphrase: String,
}

fn backup_err(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

async fn handle_list_backups(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(json!({
        "dir": state.backups.dir().display().to_string(),
        "backups": state.backups.list(),
    }))
}

async fn handle_create_backup(
    State(state): State<ControllerAppState>,
    Json(body): Json<BackupPassBody>,
) -> Response {
    let Some(store) = state.store.clone() else {
        return backup_err(StatusCode::CONFLICT, "Cal PostgreSQL (BITXU_DATABASE_URL) per fer backups del cl\u{fa}ster");
    };
    state.persist_to_store().await;
    match state
        .backups
        .create(&store, &body.passphrase, &state.http_client)
        .await
    {
        Ok(rec) => (StatusCode::CREATED, Json(json!({ "backup": rec }))).into_response(),
        Err(e) => backup_err(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

async fn handle_verify_backup(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    Json(body): Json<BackupPassBody>,
) -> Response {
    match state.backups.verify(&id, &body.passphrase) {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_err(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

async fn handle_restore_cluster_backup(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    Json(body): Json<BackupPassBody>,
) -> Response {
    let Some(store) = state.store.clone() else {
        return backup_err(StatusCode::CONFLICT, "Cal PostgreSQL per restaurar");
    };
    match state.backups.restore(&store, &id, &body.passphrase).await {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_err(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

fn backup_engine_err_response(err: BackupEngineError) -> Response {
    match err {
        BackupEngineError::Validation(m) => {
            (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": "validation_error", "message": m }))).into_response()
        }
        BackupEngineError::NotFound(m) => {
            (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found", "message": m }))).into_response()
        }
        BackupEngineError::QuotaExceeded {
            message,
            used_bytes,
            quota_bytes,
            upgrade_endpoint,
        } => (
            StatusCode::INSUFFICIENT_STORAGE,
            Json(json!({
                "error": "quota_exceeded",
                "message": message,
                "used_bytes": used_bytes,
                "quota_bytes": quota_bytes,
                "upgrade_endpoint": upgrade_endpoint,
            })),
        )
            .into_response(),
        BackupEngineError::PaymentRequired(m) => (
            StatusCode::PAYMENT_REQUIRED,
            Json(json!({ "error": "subscription_inactive", "message": m })),
        )
            .into_response(),
        BackupEngineError::Transport(m) => {
            (StatusCode::BAD_GATEWAY, Json(json!({ "error": "backup_transport_error", "message": m }))).into_response()
        }
    }
}

async fn resolve_backup_app_meta(
    state: &ControllerAppState,
    module_id: &str,
) -> Result<(String, String, String, String, Vec<String>), BackupEngineError> {
    if module_id == "bitxu-core" {
        return Ok((
            "Bitxu Control Plane (Core)".into(),
            "bitxu-system".into(),
            env!("CARGO_PKG_VERSION").into(),
            "bitxu-core-state".into(),
            vec!["/var/lib/bitxu/state".into()],
        ));
    }
    let guard = state.inner.read().await;
    let rec = guard.modules.get(module_id).ok_or_else(|| {
        BackupEngineError::NotFound(format!("L'app '{module_id}' no està instal·lada"))
    })?;
    let fs_name = rec
        .manifest
        .declared_filesystem_name()
        .ok_or_else(|| {
            BackupEngineError::Validation(format!(
                "L'app '{module_id}' no declara cap filesystem per backup"
            ))
        })?;
    let paths = rec
        .manifest
        .backup
        .as_ref()
        .map(|b| b.paths.clone())
        .or_else(|| {
            rec.manifest.storage.as_ref().map(|s| {
                s.volumes
                    .iter()
                    .map(|v| v.mount_path.clone())
                    .collect::<Vec<_>>()
            })
        })
        .unwrap_or_else(|| vec!["/data".into()]);
    Ok((
        rec.manifest.name.clone(),
        rec.manifest.namespace.clone(),
        rec.manifest.version.clone(),
        fs_name,
        paths,
    ))
}

pub async fn run_module_backup_internal(
    state: &ControllerAppState,
    module_id: &str,
    passphrase: &str,
) -> Result<crate::backup::AppBackupRunRecord, BackupEngineError> {
    let (app_name, namespace, version, fs_name, paths) =
        resolve_backup_app_meta(state, module_id).await?;
    state.persist_to_store().await;
    state
        .backups
        .run_app_backup(
            module_id,
            &app_name,
            &namespace,
            &version,
            &fs_name,
            &paths,
            state.store.as_deref(),
            passphrase,
            &state.http_client,
        )
        .await
}

async fn handle_list_backup_targets(State(state): State<ControllerAppState>) -> Json<Value> {
    let targets = state.backups.list_targets().await;
    Json(json!({ "targets": targets, "systems": targets }))
}

async fn handle_upsert_backup_target(
    State(state): State<ControllerAppState>,
    Json(body): Json<CreateBackupTargetRequest>,
) -> Response {
    match state.backups.upsert_target(body, &state.http_client).await {
        Ok(t) => (StatusCode::CREATED, Json(json!({ "target": t, "system": t }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_delete_backup_target(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.backups.delete_target(&id).await {
        Ok(()) => (StatusCode::OK, Json(json!({ "deleted": true, "id": id }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_refresh_backup_quota(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state
        .backups
        .refresh_managed_quota(&id, &state.http_client)
        .await
    {
        Ok(t) => (StatusCode::OK, Json(json!({ "target": t }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_list_backup_policies(State(state): State<ControllerAppState>) -> Json<Value> {
    let policies = state.backups.list_policies().await;
    Json(json!({ "policies": policies }))
}

async fn handle_upsert_backup_policy(
    State(state): State<ControllerAppState>,
    Path(module_id): Path<String>,
    Json(body): Json<UpsertAppBackupPolicyRequest>,
) -> Response {
    let (app_name, _ns, _ver, default_fs, _paths) =
        match resolve_backup_app_meta(&state, &module_id).await {
            Ok(m) => m,
            Err(e) => return backup_engine_err_response(e),
        };
    match state
        .backups
        .upsert_policy(module_id, app_name, default_fs, body)
        .await
    {
        Ok(p) => (StatusCode::OK, Json(json!({ "policy": p }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_run_app_backup(
    State(state): State<ControllerAppState>,
    Path(module_id): Path<String>,
    Json(body): Json<BackupPassBody>,
) -> Response {
    match run_module_backup_internal(&state, &module_id, &body.passphrase).await {
        Ok(rec) => (StatusCode::CREATED, Json(json!({ "backup": rec }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_list_backup_history(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(json!({ "history": state.backups.list_history().await }))
}

#[derive(Debug, Default, Deserialize)]
struct ManagedPlansQuery {
    #[serde(default)]
    target_id: Option<String>,
    #[serde(default)]
    service_url: Option<String>,
}

async fn handle_list_managed_plans(
    State(state): State<ControllerAppState>,
    Query(q): Query<ManagedPlansQuery>,
) -> Response {
    match state
        .backups
        .fetch_managed_plans(q.target_id.as_deref(), q.service_url.as_deref(), &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

#[derive(Debug, Deserialize)]
struct ManagedCheckoutBody {
    target_id: String,
    plan_id: String,
}

async fn handle_create_managed_checkout(
    State(state): State<ControllerAppState>,
    Json(body): Json<ManagedCheckoutBody>,
) -> Response {
    match state
        .backups
        .create_managed_checkout(&body.target_id, &body.plan_id, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::CREATED, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

#[derive(Debug, Deserialize)]
struct ManagedTargetQuery {
    target_id: String,
}

async fn handle_get_managed_subscription(
    State(state): State<ControllerAppState>,
    Query(q): Query<ManagedTargetQuery>,
) -> Response {
    match state
        .backups
        .fetch_managed_subscription(&q.target_id, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

#[derive(Debug, Deserialize)]
struct ManagedPortalBody {
    target_id: String,
    #[serde(default)]
    return_url: Option<String>,
}

async fn handle_create_managed_portal(
    State(state): State<ControllerAppState>,
    Json(body): Json<ManagedPortalBody>,
) -> Response {
    match state
        .backups
        .create_managed_portal(
            &body.target_id,
            body.return_url.as_deref(),
            &state.http_client,
        )
        .await
    {
        Ok(v) => (StatusCode::CREATED, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_list_managed_invoices(
    State(state): State<ControllerAppState>,
    Query(q): Query<ManagedTargetQuery>,
) -> Response {
    match state
        .backups
        .list_managed_invoices(&q.target_id, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_download_managed_invoice_pdf(
    State(state): State<ControllerAppState>,
    Path(invoice_id): Path<String>,
    Query(q): Query<ManagedTargetQuery>,
) -> Response {
    match state
        .backups
        .download_managed_invoice_pdf(&q.target_id, &invoice_id, &state.http_client)
        .await
    {
        Ok((bytes, filename)) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/pdf".to_string()),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{filename}\""),
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_change_managed_plan(
    State(state): State<ControllerAppState>,
    Json(body): Json<ManagedCheckoutBody>,
) -> Response {
    match state
        .backups
        .change_managed_plan(&body.target_id, &body.plan_id, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

#[derive(Debug, Deserialize)]
struct ManagedCancelBody {
    target_id: String,
    #[serde(default)]
    immediate: bool,
}

async fn handle_cancel_managed_subscription(
    State(state): State<ControllerAppState>,
    Json(body): Json<ManagedCancelBody>,
) -> Response {
    match state
        .backups
        .cancel_managed_subscription(&body.target_id, body.immediate, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_get_managed_storage_box(
    State(state): State<ControllerAppState>,
    Query(q): Query<ManagedTargetQuery>,
) -> Response {
    match state
        .backups
        .fetch_managed_storage_box_status(&q.target_id, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_list_managed_snapshots(
    State(state): State<ControllerAppState>,
    Query(q): Query<ManagedTargetQuery>,
) -> Response {
    match state
        .backups
        .list_managed_snapshots(&q.target_id, &state.http_client)
        .await
    {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

#[derive(Debug, Deserialize)]
struct ManagedSnapshotBody {
    target_id: String,
    #[serde(default)]
    description: Option<String>,
}

async fn handle_create_managed_snapshot(
    State(state): State<ControllerAppState>,
    Json(body): Json<ManagedSnapshotBody>,
) -> Response {
    match state
        .backups
        .create_managed_snapshot(
            &body.target_id,
            body.description.as_deref(),
            &state.http_client,
        )
        .await
    {
        Ok(v) => (StatusCode::CREATED, Json(v)).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

fn is_mesh_token_allowed_path(path: &str) -> bool {
    path.starts_with("/api/search/catalog/")
        || matches!(
            path,
            "/api/mesh/backups/receive"
                | "/api/mesh/backups/list"
                | "/api/backups/systems"
                | "/api/backups/targets"
                | "/api/cluster/status"
                | "/api/cluster/health"
                | "/api/cluster/metrics"
                | "/api/agent/mcp/announce"
                | "/api/search/index"
                | "/api/search/indices"
                | "/api/search/catalog"
                | "/api/rag/status"
                | "/api/storage/providers"
                | "/api/storage/bindings"
                | "/api/security/pqc/status"
                | "/api/security/pqc/handshake/accept"
                | "/mcp"
        )
}

#[derive(Debug, Default, Deserialize)]
struct SyncRackDisksBody {
    #[serde(default)]
    endpoint: Option<String>,
}

async fn handle_sync_rack_s3_disks(
    State(state): State<ControllerAppState>,
    body: Bytes,
) -> Response {
    let req_ep = serde_json::from_slice::<SyncRackDisksBody>(&body)
        .ok()
        .and_then(|b| b.endpoint)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let ep = match req_ep {
        Some(u) => u,
        None => {
            let from_target = state
                .backups
                .list_targets()
                .await
                .into_iter()
                .find(|t| t.id == "rack-s3")
                .and_then(|t| t.endpoint);
            if let Some(u) = from_target {
                u
            } else {
                let guard = state.inner.read().await;
                guard
                    .modules
                    .get("s3")
                    .and_then(|m| m.manifest.dns_routes.first())
                    .map(|r| {
                        let scheme = if r.tls { "https" } else { "http" };
                        format!("{scheme}://{}.{}", r.subdomain, state.dns_domain)
                    })
                    .unwrap_or_default()
            }
        }
    };
    if ep.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "validation", "message": "El mòdul plugable Rack S3 no té cap endpoint actiu configurat" })),
        )
            .into_response();
    }
    match state.backups.sync_rack_s3_disks(&ep, &state.http_client).await {
        Ok(disks) => {
            let targets = state.backups.list_targets().await;
            (
                StatusCode::OK,
                Json(json!({ "synced": disks, "targets": targets, "systems": targets })),
            )
                .into_response()
        }
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_mesh_status(State(state): State<ControllerAppState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let peers = state.backups.list_mesh_clusters().await;
    let received = state.backups.list_received_mesh_backups().await;
    let wg_installed = guard.modules.contains_key("wireguard-mesh");
    Json(json!({
        "local_cluster_id": guard.controller_fsm.controller_id,
        "server_name": guard.server_name,
        "local_domain": guard.local_domain,
        "no_public_router_ports_required": true,
        "wireguard_mesh_module_installed": wg_installed,
        "outbound_relay_default": "relay.is.bitxu.com:51820",
        "peers": peers,
        "received_replicas_count": received.len(),
    }))
}

async fn handle_list_mesh_clusters(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(json!({ "clusters": state.backups.list_mesh_clusters().await }))
}

async fn handle_upsert_mesh_cluster(
    State(state): State<ControllerAppState>,
    Json(body): Json<CreateMeshClusterRequest>,
) -> Response {
    let local_id = state.inner.read().await.controller_fsm.controller_id.clone();
    let mesh_token = body.mesh_token.clone();
    match state
        .backups
        .upsert_mesh_cluster(&local_id, body, &state.http_client)
        .await
    {
        Ok(peer) => {
            let srv_id = format!("peer-{}", peer.peer_id);
            let mcp_ep = format!("{}/mcp", peer.endpoint.trim_end_matches('/'));
            let srv = RegisteredMcpServer {
                server_id: srv_id.clone(),
                module_id: None,
                name: format!("{} ({}) MCP", peer.label, peer.location),
                namespace: "mesh-peer".into(),
                kind: "mesh_peer".into(),
                endpoint: mcp_ep,
                auth_header: Some("X-Bitxu-Mesh-Token".into()),
                auth_token: mesh_token,
                capabilities: vec!["mesh".into(), "backups".into(), "cluster".into()],
                health_tool: Some("cluster_health".into()),
                tools: vec![RegisteredMcpTool {
                    name: "cluster_health".into(),
                    description: format!("Comprova la salut remota de {}", peer.label),
                    input_schema: json!({ "type": "object", "properties": {}, "additionalProperties": true }),
                    mutating: false,
                    risk_level: "read".into(),
                }],
                status: peer.status.clone(),
                source: "mesh_peer".into(),
                registered_at: Utc::now(),
                last_seen_at: Some(Utc::now()),
                last_error: None,
            };
            state
                .ai
                .registry
                .register_server(srv, "mesh_peer_paired")
                .await;
            let reg_bg = state.ai.registry.clone();
            let http_bg = state.http_client.clone();
            tokio::spawn(async move {
                let _ = reg_bg.discover_live_tools(&srv_id, &http_bg).await;
            });
            (StatusCode::CREATED, Json(json!({ "cluster": peer }))).into_response()
        }
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_delete_mesh_cluster(
    State(state): State<ControllerAppState>,
    Path(peer_id): Path<String>,
) -> Response {
    match state.backups.delete_mesh_cluster(&peer_id).await {
        Ok(()) => {
            state
                .ai
                .registry
                .unregister_server(&format!("peer-{peer_id}"))
                .await;
            (StatusCode::OK, Json(json!({ "deleted": true, "peer_id": peer_id }))).into_response()
        }
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_discover_peer_backups(
    State(state): State<ControllerAppState>,
    Path(peer_id): Path<String>,
) -> Response {
    match state
        .backups
        .discover_peer_backups(&peer_id, &state.http_client)
        .await
    {
        Ok(peer) => (StatusCode::OK, Json(json!({ "cluster": peer }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

async fn handle_set_mesh_replication(
    State(state): State<ControllerAppState>,
    Path(peer_id): Path<String>,
    Json(body): Json<MeshReplicationUpdateRequest>,
) -> Response {
    match state.backups.set_mesh_replication(&peer_id, body).await {
        Ok(peer) => (StatusCode::OK, Json(json!({ "cluster": peer }))).into_response(),
        Err(e) => backup_engine_err_response(e),
    }
}

#[derive(Debug, Deserialize)]
struct ReplicateMeshNowBody {
    #[serde(default)]
    peer_id: Option<String>,
    passphrase: String,
    #[serde(default)]
    apps: Option<Vec<String>>,
}

async fn handle_replicate_mesh_now(
    State(state): State<ControllerAppState>,
    Json(body): Json<ReplicateMeshNowBody>,
) -> Response {
    let peers = state.backups.list_mesh_clusters().await;
    let mut target_apps: Vec<String> = Vec::new();
    for p in peers {
        if body
            .peer_id
            .as_deref()
            .is_some_and(|want| want != p.peer_id)
        {
            continue;
        }
        if let Some(ref forced) = body.apps {
            for a in forced {
                if !target_apps.contains(a) {
                    target_apps.push(a.clone());
                }
            }
        } else if p.auto_replicate_enabled {
            for a in p.auto_replicate_apps {
                if !target_apps.contains(&a) {
                    target_apps.push(a);
                }
            }
        }
    }
    if target_apps.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "validation", "message": "Cap app seleccionada per a replicació automàtica al clúster parell" })),
        )
            .into_response();
    }
    let mut records = Vec::new();
    for mod_id in target_apps {
        match run_module_backup_internal(&state, &mod_id, &body.passphrase).await {
            Ok(rec) => records.push(rec),
            Err(e) => return backup_engine_err_response(e),
        }
    }
    (
        StatusCode::CREATED,
        Json(json!({ "replicated_runs": records })),
    )
        .into_response()
}

async fn handle_receive_mesh_backup(
    State(state): State<ControllerAppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let source = headers
        .get("X-Bitxu-Source-Cluster")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("peer");
    let app_id = headers
        .get("X-Bitxu-App-Id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let fs_name = headers
        .get("X-Bitxu-Filesystem")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let filename = headers
        .get("X-Bitxu-Filename")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("replica.bitxubak");

    match state
        .backups
        .store_received_mesh_backup(
            source,
            app_id,
            fs_name,
            filename,
            &body,
            &state.http_client,
        )
        .await
    {
        Ok(rec) => (StatusCode::CREATED, Json(json!({ "received": rec }))).into_response(),
        Err(msg) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "validation", "message": msg })),
        )
            .into_response(),
    }
}

async fn handle_list_mesh_received_backups(
    State(state): State<ControllerAppState>,
) -> Json<Value> {
    let replicas = state.backups.list_received_mesh_backups().await;
    Json(json!({ "replicas": replicas }))
}

async fn handle_multi_cluster_blueprint(
    State(state): State<ControllerAppState>,
) -> Json<Value> {
    let (ctrl_id, srv_name, local_domain) = {
        let guard = state.inner.read().await;
        (
            guard.controller_fsm.controller_id.clone(),
            guard.server_name.clone(),
            guard.local_domain.clone(),
        )
    };
    let providers = state.ai.gateway.list_providers().await;
    let bolt = providers.iter().find(|p| p.id == "nvidia-bolt");
    let peers = state.backups.list_mesh_clusters().await;
    let reg_mcps = state.ai.registry.list_servers().await;

    let mut mcp_servers = vec![json!({
        "cluster_id": ctrl_id,
        "server_name": srv_name,
        "role": "local_controller",
        "mcp_url": "http://127.0.0.1:8080/mcp",
        "dns_mcp_url": format!("https://{local_domain}/mcp"),
        "auth": "Authorization: Bearer <jwt>",
        "no_public_ports": true,
    })];
    for p in &peers {
        mcp_servers.push(json!({
            "cluster_id": p.peer_id,
            "label": p.label,
            "location": p.location,
            "role": "mesh_peer",
            "tunnel_mode": p.tunnel_mode,
            "mcp_url": format!("{}/mcp", p.endpoint.trim_end_matches('/')),
            "auth": "X-Bitxu-Mesh-Token: <peer_mesh_token>",
            "no_public_ports": p.no_public_ports,
        }));
    }

    let bolt_model = bolt
        .map(|b| b.model.clone())
        .unwrap_or_else(|| "nemotron-3.5-bolt:e4b".into());
    let bolt_ctx: u32 = std::env::var("BITXU_BOLT_CONTEXT_LENGTH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(65536);
    let bolt_max_mb: u32 = std::env::var("BITXU_BOLT_MAX_MEMORY_MB")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6144);
    let bolt_kv = std::env::var("BITXU_BOLT_KV_CACHE_TYPE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "q8_0".into());
    Json(json!({
        "architecture": "patron_agent -> embedded_bolt_openai_api + federated_mesh_mcp",
        "controller_llm": {
            "provider_id": "nvidia-bolt",
            "bolt_active": bolt.is_some(),
            "model": bolt_model,
            "context_window": bolt_ctx,
            "max_experimental_context_window": 131072,
            "kv_cache_type": bolt_kv,
            "flash_attention": true,
            "quantization": "UD-Q3_K_XL",
            "memory_limit_mb": bolt_max_mb,
            "controller_ram_target_mb": 12288,
            "openai_base_url": "/v1",
            "chat_completions_endpoint": "/v1/chat/completions",
            "models_endpoint": "/v1/models",
            "embedded_k8s_service": "http://bitxu-bolt.bitxu-system.svc.cluster.local:11434/v1",
            "zero_retention": true,
            "supports_tool_calling": true
        },
        "mcp_federation": mcp_servers,
        "registered_mcps": reg_mcps,
        "patron_agent_blueprint": {
            "agent_name": "bitxu-multicluster-ops",
            "framework": "patron",
            "llm": {
                "api_standard": "openai",
                "base_url": format!("https://{local_domain}/v1"),
                "model": bolt_model,
                "fallback_priority": ["nvidia-bolt", "zero-retention-cloud"]
            },
            "mcp_tools": [
                "cluster_status",
                "list_nodes",
                "list_backup_targets",
                "list_mesh_clusters",
                "replicate_app_backups_to_peer",
                "list_registered_mcps",
                "run_agent_diagnosis"
            ],
            "transport": "wireguard_mesh (PersistentKeepalive=25, zero exposed router ports)"
        }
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
    {
        let guard = state.inner.read().await;
        if guard.setup_completed
            || state
                .effective_state_dir()
                .is_some_and(has_server_bootstrap_sentinel)
        {
            return (
                StatusCode::CONFLICT,
                Json(json!({
                    "error": "server_setup_already_completed",
                    "message": "La configuració inicial del servidor ja s'ha completat i està bloquejada al sistema de fitxers."
                })),
            )
                .into_response();
        }
    }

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

    let (tz, loc, controller_id, wifi_ssid) = {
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
        (
            guard.timezone.clone(),
            guard.locale.clone(),
            guard.controller_fsm.controller_id.clone(),
            guard.controller_fsm.wifi_ssid.clone(),
        )
    };
    let bootstrap_sentinel_path = state.effective_state_dir().and_then(|dir| {
        write_server_bootstrap_sentinel(
            dir,
            &ServerBootstrapSentinel {
                controller_id,
                server_name: server_name.clone(),
                local_domain: domain.clone(),
                wifi_ssid,
                admin_username: admin_user.username.clone(),
                completed_at: Utc::now(),
            },
        )
        .ok()
        .map(|p| p.display().to_string())
    });
    state.persist_to_store().await;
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
            "bootstrap_sentinel_path": bootstrap_sentinel_path,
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
        let ob = state.prepare_module_onboarding(&manifest).await;
        let workload = match state
            .deployer
            .deploy_module_with_options(
                &manifest,
                &placement.target_node_id,
                &state.dns_domain,
                &ob.deploy_opts,
            )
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
        if let Some(ob_dns) = ob.onboarding_dns {
            new_dns.push(ob_dns);
        }
        let rec = InstalledModuleRecord {
            manifest,
            target_node_id: placement.target_node_id.clone(),
            setup_wizard_url: ob.setup_wizard_url,
            onboarding_completed: ob.onboarding_completed,
            onboarding_pod_active: ob.onboarding_pod_active,
            onboarding_token: ob.onboarding_token,
            onboarding_sentinel_path: ob.sentinel_path,
        };
        installed.push(rec);
        workloads.push(workload);
    }

    for rec in &installed {
        state.sync_connector_for_module(&rec.manifest, true).await;
        state
            .logs
            .emit_module_lifecycle(&rec.manifest, &rec.target_node_id, "desplegat")
            .await;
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

#[derive(Debug, Serialize)]
struct NamespaceMetricsSummary {
    namespace: String,
    layer: String,
    module_id: Option<String>,
    module_name: String,
    pods_total: usize,
    pods_running: usize,
    cpu_millicores: u64,
    memory_mb: u64,
    disk_gb_requested: f64,
    pods: Vec<PodStatusInfo>,
}

async fn collect_cluster_metrics(state: &ControllerAppState) -> Value {
    let pods = state.deployer.list_pods().await.unwrap_or_default();
    let (nodes_snapshot, modules_snapshot, ctrl_state, ctrl_id) = {
        let guard = state.inner.read().await;
        (
            guard.nodes.values().cloned().collect::<Vec<_>>(),
            guard.modules.clone(),
            guard.controller_fsm.state,
            guard.controller_fsm.controller_id.clone(),
        )
    };

    let mut node_metrics = Vec::new();
    let mut active_nodes = 0usize;
    let mut healthy_nodes = 0usize;
    let mut total_cpu_cores = 0.0f64;
    let mut cpu_pct_weighted_sum = 0.0f64;
    let mut total_ram_mb = 0u64;
    let mut used_ram_mb = 0u64;
    let mut total_disk_gb = 0.0f64;
    let mut used_disk_gb = 0.0f64;

    for n in &nodes_snapshot {
        let is_shutdown = n.state == NodeState::Shutdown;
        let is_active = n.state == NodeState::JoinedActive;
        let matched_pods: Vec<&PodStatusInfo> = pods
            .iter()
            .filter(|p| {
                p.node_id == n.inventory.node_id
                    || (n.inventory.role == NodeRole::Controller && p.node_id == "controller")
            })
            .collect();
        let pod_cpu_m: u64 = matched_pods.iter().map(|p| p.cpu_millicores).sum();
        let pod_mem_mb: u64 = matched_pods.iter().map(|p| p.memory_mb).sum();
        let node_disk_mods: f64 = modules_snapshot
            .values()
            .filter(|m| m.target_node_id == n.inventory.node_id)
            .filter_map(|m| m.manifest.storage.as_ref())
            .flat_map(|s| s.volumes.iter())
            .map(|v| v.size_gb)
            .sum();

        let live_agent: Option<Value> = if !is_shutdown {
            if let Some(ref url) = n.health_url {
                let ep = format!("{}/metrics/inventory", url.trim_end_matches('/'));
                match state
                    .http_client
                    .get(&ep)
                    .timeout(Duration::from_millis(900))
                    .send()
                    .await
                {
                    Ok(r) if r.status().is_success() => r.json::<Value>().await.ok(),
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        let (cpu_usage_pct, node_ram_used_mb, node_disk_used_gb, cpu_temp_c, telemetry_source) =
            if let Some(ref live) = live_agent {
                let cpu_pct = live["cpu_usage_percent"]
                    .as_f64()
                    .unwrap_or(5.0)
                    .clamp(0.0, 100.0);
                let raw_ram_used = live["ram_used_mb"]
                    .as_u64()
                    .unwrap_or_else(|| pod_mem_mb + 280);
                // Escala coherentment amb la RAM inventariada del node
                let capped_ram = raw_ram_used.min(n.inventory.ram_mb);
                let disk_used = live["disk_used_gb"]
                    .as_f64()
                    .unwrap_or(6.5 + node_disk_mods)
                    .min(n.inventory.disk_gb);
                let temp = live["cpu_temp_celsius"].as_f64();
                (cpu_pct, capped_ram, disk_used, temp, "node_agent_live")
            } else if is_shutdown {
                (0.0, 0, 0.0, None, "node_shutdown")
            } else {
                let est_cpu = ((pod_cpu_m as f64 / (n.inventory.cpu_cores.max(1.0) * 1000.0))
                    * 100.0)
                    .clamp(1.0, 99.0);
                let est_cpu_round = (est_cpu * 10.0).round() / 10.0;
                let base_os_ram = if is_active { 280 } else { 128 };
                let est_ram = (base_os_ram + pod_mem_mb).min(n.inventory.ram_mb);
                let base_os_disk = 6.2;
                let est_disk = (((base_os_disk + node_disk_mods) * 10.0).round() / 10.0)
                    .min(n.inventory.disk_gb);
                (est_cpu_round, est_ram, est_disk, None, "pod_aggregate_estimate")
            };

        if is_active {
            active_nodes += 1;
            if n.health_status == NodeHealthStatus::Healthy {
                healthy_nodes += 1;
            }
            total_cpu_cores += n.inventory.cpu_cores;
            cpu_pct_weighted_sum += cpu_usage_pct * n.inventory.cpu_cores;
            total_ram_mb += n.inventory.ram_mb;
            used_ram_mb += node_ram_used_mb;
            total_disk_gb += n.inventory.disk_gb;
            used_disk_gb += node_disk_used_gb;
        }

        node_metrics.push(json!({
            "node_id": n.inventory.node_id,
            "hostname": n.inventory.hostname,
            "role": n.inventory.role,
            "arch": n.inventory.arch,
            "state": n.state,
            "health_status": n.health_status,
            "cpu_cores": n.inventory.cpu_cores,
            "cpu_usage_percent": cpu_usage_pct,
            "ram_total_mb": n.inventory.ram_mb,
            "ram_used_mb": node_ram_used_mb,
            "disk_total_gb": n.inventory.disk_gb,
            "disk_used_gb": node_disk_used_gb,
            "disk_available_gb": ((n.inventory.disk_gb - node_disk_used_gb).max(0.0) * 10.0).round() / 10.0,
            "cpu_temp_celsius": cpu_temp_c,
            "pods_count": matched_pods.len(),
            "telemetry_source": telemetry_source,
        }));
    }

    let mut ns_map: BTreeMap<String, NamespaceMetricsSummary> = BTreeMap::new();
    for p in &pods {
        let entry = ns_map
            .entry(p.namespace.clone())
            .or_insert_with(|| {
                let (mod_id, mod_name, disk_req) = match p.namespace.as_str() {
                    "bitxu-system" => (
                        None,
                        "Servidor Base i Observabilitat".to_string(),
                        5.0,
                    ),
                    "longhorn-system" => (
                        None,
                        "Emmagatzematge Distribuït (Longhorn)".to_string(),
                        0.0,
                    ),
                    "kube-system" => (None, "Nucli Kubernetes (K3s)".to_string(), 0.0),
                    _ => {
                        let mid = p
                            .module_id
                            .clone()
                            .or_else(|| p.namespace.strip_prefix("mod-").map(ToOwned::to_owned));
                        let (mname, dreq) = mid
                            .as_deref()
                            .and_then(|id| modules_snapshot.get(id))
                            .map(|rec| {
                                let d = rec
                                    .manifest
                                    .storage
                                    .as_ref()
                                    .map(|s| s.volumes.iter().map(|v| v.size_gb).sum())
                                    .unwrap_or(0.0);
                                (rec.manifest.name.clone(), d)
                            })
                            .unwrap_or_else(|| (p.namespace.clone(), 0.0));
                        (mid, mname, dreq)
                    }
                };
                NamespaceMetricsSummary {
                    namespace: p.namespace.clone(),
                    layer: if p.layer.is_empty() {
                        classify_namespace_layer(&p.namespace).to_string()
                    } else {
                        p.layer.clone()
                    },
                    module_id: mod_id,
                    module_name: mod_name,
                    pods_total: 0,
                    pods_running: 0,
                    cpu_millicores: 0,
                    memory_mb: 0,
                    disk_gb_requested: disk_req,
                    pods: Vec::new(),
                }
            });
        entry.pods_total += 1;
        if p.phase == "Running" || p.ready {
            entry.pods_running += 1;
        }
        entry.cpu_millicores += p.cpu_millicores;
        entry.memory_mb += p.memory_mb;
        entry.pods.push(p.clone());
    }

    for rec in modules_snapshot.values() {
        ns_map.entry(rec.manifest.namespace.clone()).or_insert_with(|| {
            let disk_req = rec
                .manifest
                .storage
                .as_ref()
                .map(|s| s.volumes.iter().map(|v| v.size_gb).sum())
                .unwrap_or(0.0);
            NamespaceMetricsSummary {
                namespace: rec.manifest.namespace.clone(),
                layer: "module".into(),
                module_id: Some(rec.manifest.id.clone()),
                module_name: rec.manifest.name.clone(),
                pods_total: 0,
                pods_running: 0,
                cpu_millicores: 0,
                memory_mb: 0,
                disk_gb_requested: disk_req,
                pods: Vec::new(),
            }
        });
    }

    let namespaces: Vec<NamespaceMetricsSummary> = ns_map.into_values().collect();
    let pods_running = pods
        .iter()
        .filter(|p| p.phase == "Running" || p.ready)
        .count();
    let cluster_cpu_pct = if total_cpu_cores > 0.0 {
        ((cpu_pct_weighted_sum / total_cpu_cores) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let ram_usage_pct = if total_ram_mb > 0 {
        ((used_ram_mb as f64 / total_ram_mb as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let disk_usage_pct = if total_disk_gb > 0.0 {
        ((used_disk_gb / total_disk_gb) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    json!({
        "collected_at": Utc::now(),
        "controller_id": ctrl_id,
        "controller_state": ctrl_state,
        "logging": {
            "engine": "VictoriaLogs + Fluent Bit",
            "victorialogs_url": state.logs.victorialogs_url(),
        },
        "cluster": {
            "nodes_total": active_nodes,
            "nodes_healthy": healthy_nodes,
            "cpu_cores_total": total_cpu_cores,
            "cpu_usage_percent": cluster_cpu_pct,
            "ram_total_mb": total_ram_mb,
            "ram_used_mb": used_ram_mb,
            "ram_usage_percent": ram_usage_pct,
            "disk_total_gb": (total_disk_gb * 10.0).round() / 10.0,
            "disk_used_gb": (used_disk_gb * 10.0).round() / 10.0,
            "disk_usage_percent": disk_usage_pct,
            "pods_total": pods.len(),
            "pods_running": pods_running,
            "namespaces_total": namespaces.len(),
            "modules_installed": modules_snapshot.len(),
        },
        "nodes": node_metrics,
        "namespaces": namespaces,
        "pods": pods,
    })
}

async fn handle_cluster_metrics(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(collect_cluster_metrics(&state).await)
}

async fn handle_query_cluster_logs(
    State(state): State<ControllerAppState>,
    Query(q): Query<LogQuery>,
) -> Json<Value> {
    let res = state.logs.query(&state.http_client, &q).await;
    Json(json!(res))
}

#[derive(Debug, Deserialize)]
struct IngestLogBody {
    #[serde(default = "default_log_ns")]
    namespace: String,
    #[serde(default = "default_log_pod")]
    pod: String,
    #[serde(default = "default_log_container")]
    container: String,
    #[serde(default = "default_log_node")]
    node: String,
    #[serde(default = "default_log_level")]
    level: String,
    message: String,
}

fn default_log_ns() -> String {
    "bitxu-system".into()
}
fn default_log_pod() -> String {
    "bitxu-ctl-0".into()
}
fn default_log_container() -> String {
    "bitxu-ctl".into()
}
fn default_log_node() -> String {
    "controller".into()
}
fn default_log_level() -> String {
    "INFO".into()
}

async fn handle_ingest_cluster_log(
    State(state): State<ControllerAppState>,
    Json(body): Json<IngestLogBody>,
) -> Response {
    if body.message.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "El camp 'message' no pot ser buit" })),
        )
            .into_response();
    }
    let entry = ClusterLogEntry {
        timestamp: Utc::now(),
        namespace: body.namespace,
        pod: body.pod,
        container: body.container,
        node: body.node,
        level: body.level.to_uppercase(),
        message: body.message,
        source: "api".into(),
    };
    state.logs.push(entry.clone()).await;
    (StatusCode::CREATED, Json(json!({ "logged": true, "entry": entry }))).into_response()
}

async fn build_installed_apps_response(state: &ControllerAppState) -> Value {
    let pods = state.deployer.list_pods().await.unwrap_or_default();
    let guard = state.inner.read().await;
    let apps: Vec<Value> = guard
        .modules
        .values()
        .map(|rec| {
            let ns_pods: Vec<&PodStatusInfo> = pods
                .iter()
                .filter(|p| p.namespace == rec.manifest.namespace)
                .collect();
            let pods_running = ns_pods
                .iter()
                .filter(|p| p.phase == "Running" || p.ready)
                .count();
            let cpu_m: u64 = ns_pods.iter().map(|p| p.cpu_millicores).sum();
            let mem_mb: u64 = ns_pods.iter().map(|p| p.memory_mb).sum();
            let disk_gb: f64 = rec
                .manifest
                .storage
                .as_ref()
                .map(|s| s.volumes.iter().map(|v| v.size_gb).sum())
                .unwrap_or(0.0);
            let app_url = rec.manifest.dns_routes.first().map(|r| {
                let scheme = if r.tls { "https" } else { "http" };
                format!("{scheme}://{}.{}", r.subdomain, state.dns_domain)
            });
            json!({
                "id": rec.manifest.id,
                "name": rec.manifest.name,
                "description": rec.manifest.description,
                "version": rec.manifest.version,
                "vendor": rec.manifest.vendor,
                "category": rec.manifest.category,
                "namespace": rec.manifest.namespace,
                "target_node_id": rec.target_node_id,
                "app_url": app_url,
                "setup_wizard_url": rec.setup_wizard_url,
                "onboarding_completed": rec.onboarding_completed,
                "onboarding_pod_active": rec.onboarding_pod_active,
                "onboarding_sentinel_path": rec.onboarding_sentinel_path,
                "ephemeral_onboarding_pod": rec.manifest.setup_wizard.ephemeral_pod,
                "pods_total": ns_pods.len(),
                "pods_running": pods_running,
                "cpu_millicores": cpu_m,
                "memory_mb": mem_mb,
                "disk_gb": disk_gb,
                "filesystem_name": rec.manifest.declared_filesystem_name(),
                "backup_filesystems": rec.manifest.declared_filesystems(),
                "provides_mcp": rec.manifest.provides_mcp,
                "pods": ns_pods,
            })
        })
        .collect();
    json!({
        "total": apps.len(),
        "apps": apps,
    })
}

async fn handle_list_installed_apps(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(build_installed_apps_response(&state).await)
}

async fn handle_list_catalog(State(state): State<ControllerAppState>) -> Json<Value> {
    let raw_modules = load_catalog_modules();
    let raw_packs = load_catalog_packs();
    let guard = state.inner.read().await;
    let mod_map: BTreeMap<String, BitxuModuleManifest> =
        raw_modules.iter().map(|m| (m.id.clone(), m.clone())).collect();

    let modules: Vec<Value> = raw_modules
        .into_iter()
        .map(|m| {
            let installed = guard.modules.contains_key(&m.id);
            let gate = evaluate_hardware_gate(&m, &guard.cluster, None);
            let (can_install, target_node_id, blocked_reasons) = match gate {
                HardwareGateDecision::Allowed { target_node_id } => (true, Some(target_node_id), Vec::new()),
                HardwareGateDecision::Blocked { reasons } => (false, None, reasons),
            };
            json!({
                "id": m.id,
                "name": m.name,
                "description": m.description,
                "version": m.version,
                "namespace": m.namespace,
                "category": m.category,
                "replaces": m.replaces,
                "provides_mcp": m.provides_mcp,
                "hardware_requirements": m.hardware_requirements,
                "installed": installed,
                "can_install": can_install,
                "target_node_id": target_node_id,
                "blocked_reasons": blocked_reasons,
            })
        })
        .collect();

    let packs: Vec<Value> = raw_packs
        .into_iter()
        .map(|p| {
            let gate = evaluate_pack_hardware_gate(&p, &mod_map, &guard.cluster, state.profile);
            let (can_install, blocked_reasons) = match gate {
                PackGateDecision::Allowed { .. } => (true, Vec::new()),
                PackGateDecision::Blocked { reasons } => (false, reasons),
            };
            json!({
                "id": p.id,
                "name": p.name,
                "tagline": p.tagline,
                "description": p.description,
                "target_audience": p.target_audience,
                "replaces": p.replaces,
                "modules": p.modules,
                "aggregate_hardware_requirements": p.aggregate_hardware_requirements,
                "can_install": can_install,
                "blocked_reasons": blocked_reasons,
            })
        })
        .collect();

    Json(json!({
        "modules": modules,
        "packs": packs,
    }))
}

#[derive(Debug, Default, Deserialize)]
struct MarketplaceQuery {
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    source: Option<String>,
}

async fn build_marketplace_payload(
    state: &ControllerAppState,
    q: &MarketplaceQuery,
) -> Value {
    let official = load_catalog_modules();
    let discovered = state.marketplace.list_discovered().await;
    let last_sync = state.marketplace.last_sync_at().await;
    let guard = state.inner.read().await;

    struct EntryMeta {
        source: &'static str,
        github_repo: Option<String>,
        stars: u64,
        html_url: Option<String>,
        manifest: BitxuModuleManifest,
    }

    let mut combined: BTreeMap<String, EntryMeta> = BTreeMap::new();
    for m in official {
        let html_url = m
            .marketplace
            .as_ref()
            .and_then(|mp| mp.source_repo.clone().or_else(|| mp.homepage_url.clone()));
        combined.insert(
            m.id.clone(),
            EntryMeta {
                source: "official",
                github_repo: m.github_repo.clone(),
                stars: 0,
                html_url,
                manifest: m,
            },
        );
    }
    for d in discovered {
        combined.insert(
            d.manifest.id.clone(),
            EntryMeta {
                source: "github",
                github_repo: Some(d.repo_full_name),
                stars: d.stars,
                html_url: Some(d.html_url),
                manifest: d.manifest,
            },
        );
    }

    let needle = q.q.as_deref().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
    let cat_filter = q
        .category
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "all");
    let src_filter = q
        .source
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "all");

    let items: Vec<Value> = combined
        .into_values()
        .filter(|e| src_filter.as_deref().is_none_or(|sf| e.source == sf))
        .filter(|e| {
            let cat_str = e
                .manifest
                .category
                .and_then(|c| serde_json::to_value(c).ok())
                .and_then(|v| v.as_str().map(ToOwned::to_owned))
                .unwrap_or_else(|| "other".into());
            cat_filter.as_deref().is_none_or(|cf| cat_str == cf)
        })
        .filter(|e| {
            let Some(ref n) = needle else {
                return true;
            };
            let tags_hit = e
                .manifest
                .marketplace
                .as_ref()
                .map(|mp| mp.tags.iter().any(|t| t.to_lowercase().contains(n)))
                .unwrap_or(false);
            let replaces_hit = e.manifest.replaces.iter().any(|r| r.to_lowercase().contains(n));
            e.manifest.id.to_lowercase().contains(n)
                || e.manifest.name.to_lowercase().contains(n)
                || e.manifest
                    .description
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(n)
                || tags_hit
                || replaces_hit
        })
        .map(|e| {
            let m = e.manifest;
            let installed = guard.modules.contains_key(&m.id);
            let gate = evaluate_hardware_gate(&m, &guard.cluster, None);
            let (can_install, target_node_id, blocked_reasons) = match gate {
                HardwareGateDecision::Allowed { target_node_id } => {
                    (true, Some(target_node_id), Vec::new())
                }
                HardwareGateDecision::Blocked { reasons } => (false, None, reasons),
            };
            let summary = m
                .marketplace
                .as_ref()
                .map(|mp| mp.summary.clone())
                .or_else(|| m.description.clone())
                .unwrap_or_default();
            json!({
                "id": m.id,
                "name": m.name,
                "summary": summary,
                "description": m.description,
                "version": m.version,
                "vendor": m.vendor,
                "namespace": m.namespace,
                "source": e.source,
                "github_repo": e.github_repo,
                "stars": e.stars,
                "html_url": e.html_url,
                "repo_url": m.repo_url,
                "changelog_url": m.changelog_url,
                "category": m.category,
                "placement": m.hardware_requirements.placement,
                "hardware_requirements": m.hardware_requirements,
                "pods": m.pods,
                "setup_wizard": m.setup_wizard,
                "marketplace": m.marketplace,
                "replaces": m.replaces,
                "provides_mcp": m.provides_mcp,
                "installed": installed,
                "can_install": can_install,
                "target_node_id": target_node_id,
                "blocked_reasons": blocked_reasons,
            })
        })
        .collect();

    json!({
        "convention": {
            "repo_prefix": "bitxu-mod-<id>",
            "github_topic": "bitxu-module",
            "manifest_file": "bitxu-module.json",
            "namespace_pattern": "mod-<id>",
        },
        "last_github_sync": last_sync,
        "total": items.len(),
        "items": items,
    })
}

async fn handle_list_marketplace(
    State(state): State<ControllerAppState>,
    Query(q): Query<MarketplaceQuery>,
) -> Json<Value> {
    Json(build_marketplace_payload(&state, &q).await)
}

async fn handle_sync_github_marketplace(State(state): State<ControllerAppState>) -> Response {
    match state.marketplace.sync_github(&state.http_client).await {
        Ok(report) => {
            state
                .logs
                .log_system(
                    "bitxu-system",
                    "bitxu-ctl-0",
                    "bitxu-ctl",
                    "controller",
                    "INFO",
                    format!(
                        "Autodescobriment GitHub (bitxu-mod-*): {} mòduls vàlids, {} rebutjats",
                        report.discovered_count,
                        report.rejected.len()
                    ),
                )
                .await;
            (StatusCode::OK, Json(json!(report))).into_response()
        }
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": "github_sync_failed", "detail": err })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct ImportGithubRepoBody {
    repo: String,
    #[serde(default)]
    branch: Option<String>,
}

async fn handle_import_github_repo(
    State(state): State<ControllerAppState>,
    Json(body): Json<ImportGithubRepoBody>,
) -> Response {
    match state
        .marketplace
        .import_repo(&state.http_client, &body.repo, body.branch.as_deref())
        .await
    {
        Ok(rec) => {
            state
                .logs
                .log_system(
                    "bitxu-system",
                    "bitxu-ctl-0",
                    "bitxu-ctl",
                    "controller",
                    "INFO",
                    format!(
                        "Repositori GitHub '{}' importat al Marketplace com a '{}' v{}",
                        rec.repo_full_name, rec.manifest.id, rec.manifest.version
                    ),
                )
                .await;
            (StatusCode::CREATED, Json(json!({ "imported": rec }))).into_response()
        }
        Err(err) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "github_import_invalid", "detail": err })),
        )
            .into_response(),
    }
}

async fn build_updates_report(state: &ControllerAppState) -> Value {
    let raw_base = state.marketplace.raw_base().await;
    let (modules_snap, cluster_snap) = {
        let guard = state.inner.read().await;
        (
            guard.modules.values().cloned().collect::<Vec<_>>(),
            guard.cluster.clone(),
        )
    };
    let mut reports = Vec::with_capacity(modules_snap.len());
    for rec in &modules_snap {
        reports.push(
            check_single_module_update(&state.http_client, &raw_base, rec, &cluster_snap).await,
        );
    }
    let updates_available = reports.iter().filter(|r| r.update_available).count();
    let compatible_updates = reports.iter().filter(|r| r.can_apply_update).count();
    let blocked_updates = reports
        .iter()
        .filter(|r| r.update_available && !r.hardware_gate_allowed)
        .count();

    json!({
        "checked_at": Utc::now(),
        "total_installed": reports.len(),
        "updates_available": updates_available,
        "compatible_updates": compatible_updates,
        "blocked_updates": blocked_updates,
        "modules": reports,
    })
}

async fn handle_check_updates(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(build_updates_report(&state).await)
}

#[derive(Debug, Default, Deserialize)]
struct ApplyUpdateBody {
    #[serde(default)]
    target_version: Option<String>,
    #[serde(default)]
    preferred_node_id: Option<String>,
}

async fn handle_apply_module_update(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    body: Option<Json<ApplyUpdateBody>>,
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
    let req = body.map(|b| b.0).unwrap_or_default();
    let cluster_snap = state.inner.read().await.cluster.clone();
    let raw_base = state.marketplace.raw_base().await;

    let candidate = match resolve_update_candidate_manifest(
        &state.http_client,
        &raw_base,
        &current,
        &cluster_snap,
        req.target_version.as_deref(),
    )
    .await
    {
        Ok(m) => m,
        Err((st, err)) => return (st, Json(err)).into_response(),
    };

    execute_module_upgrade(&state, &id, &current, candidate, req.preferred_node_id.as_deref()).await
}

#[derive(Debug, Deserialize)]
struct InstallModuleBody {
    #[serde(default)]
    module_id: Option<String>,
    #[serde(default)]
    manifest: Option<BitxuModuleManifest>,
    #[serde(default)]
    preferred_node_id: Option<String>,
}

async fn handle_install_module(
    State(state): State<ControllerAppState>,
    Json(body): Json<InstallModuleBody>,
) -> Response {
    let manifest = if let Some(m) = body.manifest {
        if let Err(reasons) = m.validate() {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "invalid_module_manifest", "reasons": reasons })),
            )
                .into_response();
        }
        m
    } else if let Some(ref id) = body.module_id {
        let Some(found) = state.marketplace.find_module(id.trim()).await else {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": format!("Mòdul '{id}' no trobat al Marketplace") })),
            )
                .into_response();
        };
        found
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar 'module_id' o 'manifest'" })),
        )
            .into_response();
    };

    let target_node_id = {
        let guard = state.inner.read().await;
        match evaluate_hardware_gate(&manifest, &guard.cluster, body.preferred_node_id.as_deref()) {
            HardwareGateDecision::Allowed { target_node_id } => target_node_id,
            HardwareGateDecision::Blocked { reasons } => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "error": "hardware_gate_blocked", "reasons": reasons })),
                )
                    .into_response();
            }
        }
    };

    storage_resolver::ensure_live_s3_targets_synced(&state).await;
    let mut ob = state.prepare_module_onboarding(&manifest).await;
    let mut storage_binding = storage_resolver::resolve_module_storage(&state, &manifest).await;
    storage_resolver::populate_deploy_options(&mut ob.deploy_opts, &storage_binding);
    let workload = match state
        .deployer
        .deploy_module_with_options(&manifest, &target_node_id, &state.dns_domain, &ob.deploy_opts)
        .await
    {
        Ok(w) => w,
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": "deployer_apply_failed", "detail": err })),
            )
                .into_response();
        }
    };

    let mut new_dns = Vec::new();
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
    if let Some(ob_dns) = ob.onboarding_dns {
        new_dns.push(ob_dns);
    }
    let installed_rec = InstalledModuleRecord {
        manifest: manifest.clone(),
        target_node_id: target_node_id.clone(),
        setup_wizard_url: ob.setup_wizard_url,
        onboarding_completed: ob.onboarding_completed,
        onboarding_pod_active: ob.onboarding_pod_active,
        onboarding_token: ob.onboarding_token,
        onboarding_sentinel_path: ob.sentinel_path,
    };

    let snapshot_dns = {
        let mut guard = state.inner.write().await;
        guard.modules.insert(manifest.id.clone(), installed_rec.clone());
        guard.workloads.insert(manifest.id.clone(), workload.clone());
        guard.dns_records.retain(|d| d.module_id != manifest.id);
        guard.dns_records.extend(new_dns);
        guard.dns_records.clone()
    };
    state.sync_hosts_file(&snapshot_dns).await;
    state.sync_connector_for_module(&manifest, true).await;
    storage_resolver::apply_resolved_backup_policy(&state, &manifest, &mut storage_binding, false)
        .await;
    state
        .agent_infra
        .upsert_storage_binding(storage_binding.clone())
        .await;
    let index_catalog_reg = rag::register_module_in_catalog(&state, &manifest, &target_node_id).await;
    state
        .logs
        .emit_module_lifecycle(&manifest, &target_node_id, "instal·lat")
        .await;

    (
        StatusCode::CREATED,
        Json(json!({
            "installed": installed_rec,
            "workload": workload,
            "storage_binding": storage_binding,
            "index_catalog": index_catalog_reg,
        })),
    )
        .into_response()
}

async fn handle_uninstall_module(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    let existing = {
        let guard = state.inner.read().await;
        guard.modules.get(&id).cloned()
    };
    let Some(rec) = existing else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("El mòdul '{id}' no està instal·lat") })),
        )
            .into_response();
    };

    let removed_resources = match state.deployer.unmount_module(&rec.manifest).await {
        Ok(r) => r,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": "deployer_unmount_failed", "detail": e })),
            )
                .into_response();
        }
    };

    let (removed_dns, snapshot_dns) = {
        let mut guard = state.inner.write().await;
        guard.modules.remove(&id);
        guard.workloads.remove(&id);
        let mut removed = Vec::new();
        guard.dns_records.retain(|d| {
            let keep = d.module_id != id;
            if !keep {
                removed.push(d.fqdn.clone());
            }
            keep
        });
        (removed, guard.dns_records.clone())
    };
    state.sync_hosts_file(&snapshot_dns).await;
    state.sync_connector_for_module(&rec.manifest, false).await;
    state.agent_infra.remove_storage_binding(&rec.manifest.id).await;
    let purged_indices = rag::unregister_and_purge_module_indices(&state, &rec.manifest.id).await;
    state
        .logs
        .log_system(
            "bitxu-system",
            "bitxu-ctl-0",
            "bitxu-ctl",
            &rec.target_node_id,
            "INFO",
            format!(
                "Mòdul '{}' desinstal·lat i namespace '{}' eliminat",
                rec.manifest.id, rec.manifest.namespace
            ),
        )
        .await;

    (
        StatusCode::OK,
        Json(json!({
            "uninstalled": true,
            "module_id": id,
            "namespace": rec.manifest.namespace,
            "resources_removed": removed_resources,
            "removed_dns_records": removed_dns,
            "purged_indices": purged_indices,
        })),
    )
        .into_response()
}

#[derive(Debug, Default, Deserialize)]
struct CompleteModuleOnboardingBody {
    #[serde(default)]
    onboarding_token: Option<String>,
    #[serde(default)]
    config_summary: Option<Value>,
}

async fn handle_complete_module_onboarding(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    body: Option<Json<CompleteModuleOnboardingBody>>,
) -> Response {
    let existing = {
        let guard = state.inner.read().await;
        guard.modules.get(&id).cloned()
    };
    let Some(mut rec) = existing else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("El mòdul '{id}' no està instal·lat") })),
        )
            .into_response();
    };

    let req = body.map(|b| b.0).unwrap_or_default();
    let supplied_tok = headers
        .get("X-Bitxu-Onboarding-Token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            req.onboarding_token
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        });
    if let (Some(got), Some(ref exp)) = (supplied_tok, &rec.onboarding_token) {
        if got != exp {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "invalid_onboarding_token" })),
            )
                .into_response();
        }
    }

    if rec.onboarding_completed && !rec.onboarding_pod_active {
        return (
            StatusCode::OK,
            Json(json!({
                "module_id": id,
                "namespace": rec.manifest.namespace,
                "onboarding_completed": true,
                "onboarding_pod_active": false,
                "already_completed": true,
                "sentinel_path": rec.onboarding_sentinel_path,
            })),
        )
            .into_response();
    }

    let stopped_resources = if rec.manifest.setup_wizard.ephemeral_pod || rec.onboarding_pod_active {
        match state.deployer.stop_onboarding_pod(&rec.manifest).await {
            Ok(r) => r,
            Err(err) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({ "error": "stop_onboarding_pod_failed", "detail": err })),
                )
                    .into_response();
            }
        }
    } else {
        Vec::new()
    };

    let config_summary = req.config_summary.unwrap_or_else(|| json!({ "configured": true }));
    let sentinel_path = state.effective_state_dir().and_then(|dir| {
        write_module_onboarding_sentinel(
            dir,
            &ModuleOnboardingSentinel {
                module_id: rec.manifest.id.clone(),
                namespace: rec.manifest.namespace.clone(),
                version: rec.manifest.version.clone(),
                completed_at: Utc::now(),
                onboarding_pod_stopped: true,
                config_summary: config_summary.clone(),
            },
        )
        .ok()
        .map(|p| p.display().to_string())
    });

    if let Some(ref st) = state.store {
        let _ = st
            .set_module_onboarding(
                &rec.manifest.id,
                &rec.manifest.namespace,
                &rec.manifest.version,
                &config_summary,
            )
            .await;
    }

    let ephemeral_ob_fqdn = if rec.manifest.setup_wizard.ephemeral_pod {
        rec.manifest
            .resolved_onboarding_subdomain()
            .map(|sub| format!("{sub}.{}", state.dns_domain))
    } else {
        None
    };

    rec.onboarding_completed = true;
    rec.onboarding_pod_active = false;
    rec.setup_wizard_url = None;
    rec.onboarding_token = None;
    rec.onboarding_sentinel_path = sentinel_path.clone();

    let (removed_dns, snapshot_dns) = {
        let mut guard = state.inner.write().await;
        guard.modules.insert(id.clone(), rec.clone());
        if let Some(w) = guard.workloads.get_mut(&id) {
            w.onboarding_pod_active = false;
            w.onboarding_pod_name = None;
            w.updated_at = Utc::now();
        }
        let mut removed = Vec::new();
        if let Some(ref ob_fqdn) = ephemeral_ob_fqdn {
            guard.dns_records.retain(|d| {
                let remove = d.module_id == id && &d.fqdn == ob_fqdn;
                if remove {
                    removed.push(d.fqdn.clone());
                }
                !remove
            });
        }
        (removed, guard.dns_records.clone())
    };
    state.sync_hosts_file(&snapshot_dns).await;
    state.persist_to_store().await;

    state
        .logs
        .log_system(
            &rec.manifest.namespace,
            &format!("{}-onboarding-0", rec.manifest.id),
            "onboarding",
            &rec.target_node_id,
            "INFO",
            format!(
                "Onboarding de '{}' completat; pod temporal aturat i sentinella persistent desat",
                rec.manifest.id
            ),
        )
        .await;

    (
        StatusCode::OK,
        Json(json!({
            "module_id": id,
            "namespace": rec.manifest.namespace,
            "onboarding_completed": true,
            "onboarding_pod_active": false,
            "stopped_resources": stopped_resources,
            "removed_dns_records": removed_dns,
            "sentinel_path": sentinel_path,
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

fn profile_err_response(err: ProfileError) -> Response {
    let status = match &err {
        ProfileError::InvalidInput(_) => StatusCode::BAD_REQUEST,
        ProfileError::Conflict(_) => StatusCode::CONFLICT,
        ProfileError::NotFound(_) => StatusCode::NOT_FOUND,
        ProfileError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({ "error": err.to_string() }))).into_response()
}

async fn sync_profiles_with_identity(state: &ControllerAppState) {
    if let Ok(users) = state.identity.list_users().await {
        state.profiles.sync_from_identity_users(&users).await;
    }
}

async fn handle_list_profiles(State(state): State<ControllerAppState>) -> Response {
    sync_profiles_with_identity(&state).await;
    let (active_profile_id, profiles) = state.profiles.list_profiles().await;
    (
        StatusCode::OK,
        Json(json!({
            "active_profile_id": active_profile_id,
            "profiles": profiles,
        })),
    )
        .into_response()
}

async fn handle_get_active_profile(State(state): State<ControllerAppState>) -> Response {
    sync_profiles_with_identity(&state).await;
    match state.profiles.get_active_profile().await {
        Some(p) => (StatusCode::OK, Json(json!({ "profile": p }))).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Cap perfil actiu" })),
        )
            .into_response(),
    }
}

async fn handle_set_active_profile(
    State(state): State<ControllerAppState>,
    Json(req): Json<SetActiveProfileRequest>,
) -> Response {
    sync_profiles_with_identity(&state).await;
    match state.profiles.set_active_profile(&req.profile_id).await {
        Ok(profile) => {
            state.persist_to_store().await;
            (
                StatusCode::OK,
                Json(json!({ "active_profile_id": profile.id, "profile": profile })),
            )
                .into_response()
        }
        Err(err) => profile_err_response(err),
    }
}

async fn handle_get_profile(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    sync_profiles_with_identity(&state).await;
    match state.profiles.get_profile(&id).await {
        Some(profile) => (StatusCode::OK, Json(json!({ "profile": profile }))).into_response(),
        None => profile_err_response(ProfileError::NotFound(id)),
    }
}

async fn handle_create_profile(
    State(state): State<ControllerAppState>,
    Json(req): Json<CreateProfileRequest>,
) -> Response {
    sync_profiles_with_identity(&state).await;
    match state.profiles.create_profile(req).await {
        Ok(profile) => {
            let local_domain = state.inner.read().await.local_domain.clone();
            let _ = state
                .identity
                .create_user(CreateUserRequest {
                    username: profile.username.clone(),
                    email: format!("{}@{}", profile.username, local_domain),
                    display_name: profile.display_name.clone(),
                    role: "member".into(),
                    modules: vec!["*".into()],
                    password: None,
                })
                .await;
            state.persist_to_store().await;
            (StatusCode::CREATED, Json(json!({ "profile": profile }))).into_response()
        }
        Err(err) => profile_err_response(err),
    }
}

async fn handle_update_profile(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProfileRequest>,
) -> Response {
    match state.profiles.update_profile(&id, req).await {
        Ok(profile) => {
            state.persist_to_store().await;
            (StatusCode::OK, Json(json!({ "profile": profile }))).into_response()
        }
        Err(err) => profile_err_response(err),
    }
}

async fn handle_delete_profile(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.profiles.delete_profile(&id).await {
        Ok(()) => {
            if id != "admin" {
                let _ = state.identity.delete_user(&id).await;
            }
            state.persist_to_store().await;
            StatusCode::NO_CONTENT.into_response()
        }
        Err(err) => profile_err_response(err),
    }
}

async fn handle_get_profile_avatar(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.profiles.get_avatar(&id).await {
        Some((mime, bytes)) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, HeaderValue::from_str(&mime).unwrap_or_else(|_| HeaderValue::from_static("image/png"))),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            ],
            bytes,
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Avatar no trobat" })),
        )
            .into_response(),
    }
}

async fn handle_upload_profile_avatar(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let ct = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let img_bytes = if ct.contains("application/json") {
        let payload: UploadAvatarJson = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return profile_err_response(ProfileError::InvalidInput(format!("JSON invàlid: {e}"))),
        };
        let Some(raw) = payload
            .data_url
            .or(payload.base64)
            .filter(|s| !s.trim().is_empty())
        else {
            return profile_err_response(ProfileError::InvalidInput("Cal indicar 'data_url' o 'base64'".into()));
        };
        match decode_avatar_payload(&raw) {
            Ok(b) => b,
            Err(e) => return profile_err_response(e),
        }
    } else {
        body.to_vec()
    };
    match state.profiles.set_avatar(&id, img_bytes).await {
        Ok(profile) => {
            state.persist_to_store().await;
            (StatusCode::OK, Json(json!({ "profile": profile }))).into_response()
        }
        Err(err) => profile_err_response(err),
    }
}

async fn handle_delete_profile_avatar(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.profiles.delete_avatar(&id).await {
        Ok(profile) => {
            state.persist_to_store().await;
            (StatusCode::OK, Json(json!({ "profile": profile }))).into_response()
        }
        Err(err) => profile_err_response(err),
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
    let (node_rec, planned_manifest_target) = {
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

        let mut planned_manifest_target: Option<(BitxuModuleManifest, String)> = None;
        if let Some(manifest) = node_rec.bundled_module.clone() {
            match evaluate_hardware_gate(&manifest, &simulated_cluster, Some(node_id)) {
                HardwareGateDecision::Allowed { target_node_id } => {
                    planned_manifest_target = Some((manifest, target_node_id));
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
        (node_rec, planned_manifest_target)
    };

    let (planned_install, planned_deploy_opts, new_dns) =
        if let Some((manifest, target_node_id)) = planned_manifest_target {
            let ob = state.prepare_module_onboarding(&manifest).await;
            let mut dns = Vec::new();
            for route in &manifest.dns_routes {
                dns.push(DnsRecordEntry {
                    fqdn: format!("{}.{}", route.subdomain, state.dns_domain),
                    ip: "127.0.0.1".into(),
                    module_id: manifest.id.clone(),
                    service_name: route.service_name.clone(),
                    port: route.port,
                    tls: route.tls,
                });
            }
            if let Some(ob_dns) = ob.onboarding_dns {
                dns.push(ob_dns);
            }
            let rec = InstalledModuleRecord {
                manifest,
                target_node_id,
                setup_wizard_url: ob.setup_wizard_url,
                onboarding_completed: ob.onboarding_completed,
                onboarding_pod_active: ob.onboarding_pod_active,
                onboarding_token: ob.onboarding_token,
                onboarding_sentinel_path: ob.sentinel_path,
            };
            (Some(rec), Some(ob.deploy_opts), dns)
        } else {
            (None, None, Vec::new())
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

    let deployed_workload = if let (Some(ref inst), Some(ref deploy_opts)) =
        (&planned_install, &planned_deploy_opts)
    {
        let w = state
            .deployer
            .deploy_module_with_options(
                &inst.manifest,
                &inst.target_node_id,
                &state.dns_domain,
                deploy_opts,
            )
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
        state.sync_connector_for_module(&inst.manifest, true).await;
        let _ = rag::register_module_in_catalog(state, &inst.manifest, &inst.target_node_id).await;
        state
            .logs
            .emit_module_lifecycle(&inst.manifest, &inst.target_node_id, "desplegat")
            .await;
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

async fn execute_module_upgrade(
    state: &ControllerAppState,
    id: &str,
    current: &InstalledModuleRecord,
    candidate: BitxuModuleManifest,
    preferred_node_id: Option<&str>,
) -> Response {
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
        let pref = preferred_node_id.or(Some(current.target_node_id.as_str()));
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

    let ob = state.prepare_module_onboarding(&candidate).await;
    let workload = match state
        .deployer
        .upgrade_module_with_options(&candidate, &target_node_id, &state.dns_domain, &ob.deploy_opts)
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

    let updated = InstalledModuleRecord {
        manifest: candidate,
        target_node_id,
        setup_wizard_url: ob.setup_wizard_url,
        onboarding_completed: ob.onboarding_completed,
        onboarding_pod_active: ob.onboarding_pod_active,
        onboarding_token: ob.onboarding_token,
        onboarding_sentinel_path: ob.sentinel_path,
    };

    state.sync_connector_for_module(&updated.manifest, true).await;
    state
        .logs
        .emit_module_lifecycle(&updated.manifest, &updated.target_node_id, "actualitzat")
        .await;

    let snapshot_dns = {
        let mut guard = state.inner.write().await;
        guard.modules.insert(id.to_string(), updated.clone());
        guard.workloads.insert(id.to_string(), workload.clone());
        if let Some(ob_dns) = ob.onboarding_dns {
            if !guard.dns_records.iter().any(|d| d.fqdn == ob_dns.fqdn) {
                guard.dns_records.push(ob_dns);
            }
        }
        guard.dns_records.clone()
    };
    state.sync_hosts_file(&snapshot_dns).await;
    (
        StatusCode::OK,
        Json(json!({ "upgraded": updated, "workload": workload })),
    )
        .into_response()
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

    execute_module_upgrade(&state, &id, &current, candidate, body.preferred_node_id.as_deref()).await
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
        state.sync_connector_for_module(&m.manifest, false).await;
        let purged_indices = rag::unregister_and_purge_module_indices(state, &m.manifest.id).await;
        state
            .logs
            .log_system(
                "bitxu-system",
                "bitxu-ctl-0",
                "bitxu-ctl",
                node_id,
                "WARN",
                format!(
                    "Mòdul '{}' desmuntat del namespace '{}' per shutdown del node '{}'",
                    m.manifest.id, m.manifest.namespace, node_id
                ),
            )
            .await;
        unmounted_modules.push(json!({
            "module_id": m.manifest.id,
            "namespace": m.manifest.namespace,
            "resources_removed": removed_resources,
            "purged_indices": purged_indices,
        }));
    }
    let _ = rag::unregister_and_purge_node_indices(state, node_id).await;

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
            "tools": agent_orchestrator::os_core_mcp_tool_defs()
        })),
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = req.params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            execute_os_mcp_tool(&state, name, args).await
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

pub(crate) async fn execute_os_mcp_tool(
    state: &ControllerAppState,
    name: &str,
    args: Value,
) -> Result<Value, (i32, String)> {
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
                "cluster_metrics" => {
                    let metrics = collect_cluster_metrics(&state).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&metrics).unwrap() }] }))
                }
                "query_cluster_logs" => {
                    let q: LogQuery = serde_json::from_value(args).unwrap_or_default();
                    let res = state.logs.query(&state.http_client, &q).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "list_installed_apps" => {
                    let apps = build_installed_apps_response(&state).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&apps).unwrap() }] }))
                }
                "list_marketplace" => {
                    let mq: MarketplaceQuery = serde_json::from_value(args).unwrap_or_default();
                    let payload = build_marketplace_payload(&state, &mq).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "sync_github_marketplace" => match state.marketplace.sync_github(&state.http_client).await {
                    Ok(rep) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&rep).unwrap() }] })),
                    Err(e) => Ok(json!({
                        "isError": true,
                        "content": [{ "type": "text", "text": e }]
                    })),
                },
                "check_module_updates" => {
                    let payload = build_updates_report(&state).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "list_backup_targets" => {
                    let payload = json!({
                        "targets": state.backups.list_targets().await,
                        "policies": state.backups.list_policies().await,
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "configure_app_backup" => {
                    let mod_id = args.get("module_id").and_then(Value::as_str).unwrap_or("");
                    let target_id = args.get("target_id").and_then(Value::as_str).unwrap_or("local-default").to_string();
                    let enabled = args.get("enabled").and_then(Value::as_bool).unwrap_or(true);
                    let periodicity: Option<crate::backup::BackupPeriodicity> = args
                        .get("periodicity")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok());
                    let replica_target_ids: Vec<String> = args
                        .get("replica_target_ids")
                        .and_then(Value::as_array)
                        .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_string).collect())
                        .unwrap_or_default();
                    let auto_replicate = args
                        .get("auto_replicate")
                        .and_then(Value::as_bool)
                        .unwrap_or(!replica_target_ids.is_empty());
                    let req = UpsertAppBackupPolicyRequest {
                        enabled,
                        target_id,
                        replica_target_ids: Some(replica_target_ids),
                        auto_replicate: Some(auto_replicate),
                        filesystem_name: args.get("filesystem_name").and_then(Value::as_str).map(str::to_string),
                        periodicity,
                        schedule_hours: None,
                        retention: Some(crate::backup::RetentionPolicy {
                            keep_daily: args.get("keep_daily").and_then(Value::as_u64).unwrap_or(7) as usize,
                            keep_weekly: args.get("keep_weekly").and_then(Value::as_u64).unwrap_or(4) as usize,
                            keep_monthly: args.get("keep_monthly").and_then(Value::as_u64).unwrap_or(12) as usize,
                        }),
                    };
                    match resolve_backup_app_meta(&state, mod_id).await {
                        Ok((app_name, _, _, default_fs, _)) => {
                            match state.backups.upsert_policy(mod_id.to_string(), app_name, default_fs, req).await {
                                Ok(p) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&p).unwrap() }] })),
                                Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e.to_string() }] })),
                            }
                        }
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e.to_string() }] })),
                    }
                }
                "run_app_backup" => {
                    let mod_id = args.get("module_id").and_then(Value::as_str).unwrap_or("");
                    let pass = args.get("passphrase").and_then(Value::as_str).unwrap_or("");
                    match run_module_backup_internal(&state, mod_id, pass).await {
                        Ok(rec) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&rec).unwrap() }] })),
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e.to_string() }] })),
                    }
                }
                "list_mesh_clusters" => {
                    let peers = state.backups.list_mesh_clusters().await;
                    let received = state.backups.list_received_mesh_backups().await;
                    Ok(json!({
                        "content": [{
                            "type": "text",
                            "text": serde_json::to_string_pretty(&json!({
                                "peers": peers,
                                "received_replicas_count": received.len()
                            })).unwrap()
                        }]
                    }))
                }
                "replicate_app_backups_to_peer" => {
                    let peer_id = args.get("peer_id").and_then(Value::as_str).unwrap_or("");
                    let apps: Vec<String> = args
                        .get("apps")
                        .and_then(Value::as_array)
                        .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_string).collect())
                        .unwrap_or_default();
                    let enabled = args.get("auto_replicate_enabled").and_then(Value::as_bool).unwrap_or(true);
                    let schedule_hours = args.get("schedule_hours").and_then(Value::as_u64).map(|h| h as u32);
                    match state.backups.set_mesh_replication(peer_id, MeshReplicationUpdateRequest {
                        apps: apps.clone(),
                        auto_replicate_enabled: enabled,
                        schedule_hours,
                    }).await {
                        Ok(peer) => {
                            let mut runs = Vec::new();
                            let mut err_msg: Option<String> = None;
                            if let Some(pass) = args.get("passphrase").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                                for mod_id in &apps {
                                    match run_module_backup_internal(&state, mod_id, pass).await {
                                        Ok(rec) => runs.push(rec),
                                        Err(e) => {
                                            err_msg = Some(e.to_string());
                                            break;
                                        }
                                    }
                                }
                            }
                            if let Some(msg) = err_msg {
                                Ok(json!({ "isError": true, "content": [{ "type": "text", "text": msg }] }))
                            } else {
                                Ok(json!({
                                    "content": [{
                                        "type": "text",
                                        "text": serde_json::to_string_pretty(&json!({
                                            "cluster": peer,
                                            "immediate_replications": runs
                                        })).unwrap()
                                    }]
                                }))
                            }
                        }
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e.to_string() }] })),
                    }
                }
                "list_registered_mcps" => {
                    let servers = state.ai.registry.list_servers().await;
                    let announcements = state.ai.registry.list_announcements().await;
                    let payload = json!({
                        "servers": servers,
                        "announcements": announcements,
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "run_agent_diagnosis" => {
                    let nodes_health = check_nodes_health_snapshot(state).await;
                    let metrics = collect_cluster_metrics(state).await;
                    let servers = state.ai.registry.list_servers().await;
                    let payload = json!({
                        "nodes_health": nodes_health,
                        "metrics": metrics,
                        "registered_mcps_count": servers.len(),
                        "registered_mcps": servers,
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "fs_list_files" | "fs_search_files" => {
                    let scope = args.get("scope").and_then(Value::as_str);
                    let zone = args.get("zone").and_then(Value::as_str);
                    let q = args.get("q").and_then(Value::as_str);
                    match agent_infra::fs_list_files_internal(state, scope, zone, q).await {
                        Ok((backend, files)) => Ok(json!({
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&json!({ "backend": backend, "files": files })).unwrap() }]
                        })),
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e }] })),
                    }
                }
                "fs_read_file" => {
                    let scope = args.get("scope").and_then(Value::as_str).unwrap_or("personal");
                    let zone = args.get("zone").and_then(Value::as_str).unwrap_or("shared");
                    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
                    match agent_infra::fs_read_file_internal(state, scope, zone, path).await {
                        Ok((backend, file, bytes)) => {
                            let payload = json!({
                                "backend": backend,
                                "file": file,
                                "content_text": std::str::from_utf8(&bytes).ok(),
                            });
                            Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                        }
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e }] })),
                    }
                }
                "fs_write_file" => {
                    use base64::Engine as _;
                    let scope = args.get("scope").and_then(Value::as_str).unwrap_or("personal");
                    let zone = args.get("zone").and_then(Value::as_str).unwrap_or("scratch");
                    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
                    let bytes = if let Some(b64) = args.get("content_base64").and_then(Value::as_str) {
                        base64::engine::general_purpose::STANDARD.decode(b64).unwrap_or_default()
                    } else {
                        args.get("content_text").and_then(Value::as_str).unwrap_or("").as_bytes().to_vec()
                    };
                    match agent_infra::fs_write_file_internal(state, scope, zone, path, &bytes, "mcp", true).await {
                        Ok((backend, file)) => Ok(json!({
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&json!({ "backend": backend, "file": file })).unwrap() }]
                        })),
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e }] })),
                    }
                }
                "fs_move_file" => {
                    let scope = args.get("scope").and_then(Value::as_str).unwrap_or("personal");
                    let from_zone = args.get("from_zone").and_then(Value::as_str).unwrap_or("inbox");
                    let from_path = args.get("from_path").and_then(Value::as_str).unwrap_or("");
                    let to_zone = args.get("to_zone").and_then(Value::as_str).unwrap_or("shared");
                    let to_path = args.get("to_path").and_then(Value::as_str).unwrap_or("");
                    match agent_infra::fs_move_file_internal(state, scope, from_zone, from_path, to_zone, to_path).await {
                        Ok((backend, file)) => Ok(json!({
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&json!({ "backend": backend, "file": file })).unwrap() }]
                        })),
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e }] })),
                    }
                }
                "fs_create_share_link" => {
                    let scope = args.get("scope").and_then(Value::as_str).unwrap_or("personal");
                    let zone = args.get("zone").and_then(Value::as_str).unwrap_or("shared");
                    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
                    let ttl = args.get("ttl_secs").and_then(Value::as_u64).unwrap_or(3600);
                    let (token, exp) = state.agent_infra.sign_share_token(scope, zone, path, ttl).await;
                    let payload = json!({
                        "token": token,
                        "url": format!("/api/agent/files/share/{token}"),
                        "expires_at": exp,
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap() }] }))
                }
                "fs_delete_file" => {
                    let scope = args.get("scope").and_then(Value::as_str).unwrap_or("personal");
                    let zone = args.get("zone").and_then(Value::as_str).unwrap_or("scratch");
                    let path = args.get("path").and_then(Value::as_str).unwrap_or("");
                    match agent_infra::fs_delete_file_internal(state, scope, zone, path).await {
                        Ok(backend) => Ok(json!({
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&json!({ "deleted": true, "backend": backend })).unwrap() }]
                        })),
                        Err(e) => Ok(json!({ "isError": true, "content": [{ "type": "text", "text": e }] })),
                    }
                }
                "list_pending_approvals" => {
                    let items = state.agent_infra.list_approvals(Some("pending")).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&items).unwrap() }] }))
                }
                "search_agent_memory" => {
                    let q = args.get("q").and_then(Value::as_str).unwrap_or("");
                    let scope = args.get("scope").and_then(Value::as_str);
                    let items = state.agent_infra.search_memory(q, scope, 20).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&items).unwrap() }] }))
                }
                "save_agent_memory" => {
                    let scope = args.get("scope").and_then(Value::as_str).unwrap_or("personal");
                    let title = args.get("title").and_then(Value::as_str).unwrap_or("");
                    let content = args.get("content").and_then(Value::as_str).unwrap_or("");
                    let entry = state.agent_infra.add_memory(scope, "note", title, content, vec![], Some("mcp".into())).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&entry).unwrap() }] }))
                }
                "list_agent_triggers" => {
                    let items = state.agent_infra.list_triggers().await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&items).unwrap() }] }))
                }
                "list_index_catalog" => {
                    let component_kind = args.get("component_kind").and_then(Value::as_str);
                    let module_id = args.get("module_id").and_then(Value::as_str);
                    let q = args.get("q").and_then(Value::as_str);
                    let res = rag::build_index_catalog(state, component_kind, module_id, q).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "get_index_catalog_entry" => {
                    let index = args.get("index").and_then(Value::as_str).unwrap_or("");
                    match rag::get_index_catalog_entry_detail(state, index).await {
                        Some(res) => Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] })),
                        None => Err((-32000, format!("Índex '{index}' no trobat al catàleg"))),
                    }
                }
                "list_storage_providers" => {
                    storage_resolver::ensure_live_s3_targets_synced(state).await;
                    let res = storage_resolver::build_providers_payload(state).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "pqc_security_status" => {
                    let res = state.pqc_tunnels.status_json().await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "list_pqc_tunnels" => {
                    let tunnels = state.pqc_tunnels.list_tunnels().await;
                    let res = json!({
                        "zero_open_local_ports": true,
                        "pqc_suite": bitxu_sync::pqc::PQC_SUITE_NAME,
                        "tunnels": tunnels,
                    });
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "resolve_module_storage" => {
                    let module_id = args.get("module_id").and_then(Value::as_str).unwrap_or("").trim();
                    let installed = {
                        let g = state.inner.read().await;
                        g.modules.get(module_id).map(|r| r.manifest.clone())
                    };
                    let manifest_opt = match installed {
                        Some(m) => Some(m),
                        None => state.marketplace.find_module(module_id).await,
                    };
                    match manifest_opt {
                        Some(m) => {
                            storage_resolver::ensure_live_s3_targets_synced(state).await;
                            let res = storage_resolver::resolve_module_storage(state, &m).await;
                            Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                        }
                        None => Err((-32000, format!("Mòdul '{module_id}' no trobat"))),
                    }
                }
                "global_search" => {
                    let q = args.get("q").and_then(Value::as_str).unwrap_or("");
                    let scope = args.get("scope").and_then(Value::as_str);
                    let module_id = args.get("module_id").and_then(Value::as_str);
                    let index = args.get("index").and_then(Value::as_str);
                    let mode = args.get("mode").and_then(Value::as_str);
                    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20) as usize;
                    let res = agent_infra::search_unified_internal(state, q, index, Some(mode.unwrap_or("hybrid")), scope, module_id, limit).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "rag_semantic_search" => {
                    let q = args.get("q").and_then(Value::as_str).unwrap_or("");
                    let scope = args.get("scope").and_then(Value::as_str);
                    let module_id = args.get("module_id").and_then(Value::as_str);
                    let index = args.get("index").and_then(Value::as_str);
                    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(10) as usize;
                    let res = agent_infra::search_unified_internal(state, q, index, Some("semantic"), scope, module_id, limit).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "rag_ask_bolt" => {
                    let req = rag::RagQueryRequest {
                        question: args.get("question").and_then(Value::as_str).unwrap_or("").to_string(),
                        index: args.get("index").and_then(Value::as_str).map(str::to_string),
                        scope: args.get("scope").and_then(Value::as_str).map(str::to_string),
                        module_id: args.get("module_id").and_then(Value::as_str).map(str::to_string),
                        top_k: args.get("top_k").and_then(Value::as_u64).map(|n| n as usize),
                        mode: args.get("mode").and_then(Value::as_str).map(str::to_string),
                    };
                    let res = rag::rag_query_with_bolt(state, req).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                "index_global_document" => {
                    let id = args.get("id").and_then(Value::as_str).unwrap_or("");
                    let doc = agent_infra::GlobalIndexDoc {
                        id: id.to_string(),
                        index: rag::sanitize_index_name(args.get("index").and_then(Value::as_str)),
                        title: args.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
                        content: args.get("content").and_then(Value::as_str).unwrap_or("").to_string(),
                        module_id: args.get("module_id").and_then(Value::as_str).unwrap_or("mcp").to_string(),
                        kind: args.get("kind").and_then(Value::as_str).unwrap_or("document").to_string(),
                        scope: agent_infra::sanitize_scope(args.get("scope").and_then(Value::as_str).unwrap_or("personal")),
                        zone: args.get("zone").and_then(Value::as_str).unwrap_or("").to_string(),
                        path: args.get("path").and_then(Value::as_str).unwrap_or("").to_string(),
                        updated_at: Utc::now(),
                    };
                    let res = agent_infra::index_global_doc_internal(state, doc).await;
                    Ok(json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&res).unwrap() }] }))
                }
                unknown => Err((-32602, format!("Eina MCP desconeguda: {unknown}"))),
            }
}

async fn check_nodes_health_snapshot(state: &ControllerAppState) -> Value {
    let ids: Vec<String> = state.inner.read().await.nodes.keys().cloned().collect();
    let mut results = Vec::new();
    for id in ids {
        if let Ok(r) = check_single_node_health(state, &id).await {
            results.push(r);
        }
    }
    json!({ "checked": results.len(), "results": results })
}
