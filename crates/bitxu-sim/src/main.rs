use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use bitxu_ai::gateway::{LlmProviderInput, ProviderKind};
use bitxu_core::audit::{
    verify_pairing_audit_log, verify_shutdown_audit_log, NewAuditEvent, PairingAuditLog,
    PairingEventType, PairingValidationReport,
};
use bitxu_core::inventory::{Arch, ClusterInventory, NodeInventory, NodeRole};
use bitxu_core::module::{evaluate_hardware_gate, BitxuModuleManifest, HardwareGateDecision};
use bitxu_core::pairing::{
    ApprovalGrant, ControllerFsm, NodeFsm, NodeRegistrationRequest, NodeState, PairingAdvertisement,
    PairingEnvelope, PairingTransport, WifiCredentials,
};
use bitxu_ctl::deployer::try_build_deployer_from_env;
use bitxu_ctl::identity::build_identity_from_env;
use bitxu_ctl::{build_router, ControllerAppState, NodeHealthStatus};
use bitxu_paird::node_agent::{NodeAgentServer, NodeOsState};
use bitxu_paird::{VirtualBleBroker, VirtualBleTransport};
use chrono::Utc;
use serde_json::{json, Value};
use std::env;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

const CONTROLLER_ID: &str = "orange-pi-4-pro";
const CLIENT_NODE_ID: &str = "raspberry-pi-4b";

struct SimConfig {
    serve: bool,
    onboarding_demo: bool,
    ctl_port: u16,
    ble_port: u16,
    node_port: u16,
    audit_path: PathBuf,
}

fn parse_args() -> SimConfig {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut serve = false;
    let mut onboarding_demo = false;
    let mut ctl_port: u16 = 0;
    let mut ble_port: u16 = 0;
    let mut node_port: u16 = 0;
    let mut audit_path = PathBuf::from("dev/.runtime/simulator/pairing-audit.jsonl");

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--serve" => {
                serve = true;
                if ctl_port == 0 {
                    ctl_port = 18080;
                }
                if ble_port == 0 {
                    ble_port = 18095;
                }
                if node_port == 0 {
                    node_port = 18096;
                }
            }
            "--onboarding-demo" => {
                onboarding_demo = true;
                if ctl_port == 0 {
                    ctl_port = 18082;
                }
                if ble_port == 0 {
                    ble_port = 18097;
                }
                if node_port == 0 {
                    node_port = 18098;
                }
            }
            "--once" => {
                serve = false;
                onboarding_demo = false;
            }
            "--ctl-port" if i + 1 < args.len() => {
                ctl_port = args[i + 1].parse().expect("--ctl-port invàlid");
                i += 1;
            }
            "--ble-port" if i + 1 < args.len() => {
                ble_port = args[i + 1].parse().expect("--ble-port invàlid");
                i += 1;
            }
            "--node-port" if i + 1 < args.len() => {
                node_port = args[i + 1].parse().expect("--node-port invàlid");
                i += 1;
            }
            "--audit-file" if i + 1 < args.len() => {
                audit_path = PathBuf::from(&args[i + 1]);
                i += 1;
            }
            other => {
                eprintln!("Argument desconegut: {other}");
                std::process::exit(1);
            }
        }
        i += 1;
    }

    SimConfig {
        serve,
        onboarding_demo,
        ctl_port,
        ble_port,
        node_port,
        audit_path,
    }
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_manifest(rel_path: &str) -> BitxuModuleManifest {
    let full = workspace_root().join(rel_path);
    let raw = std::fs::read_to_string(&full)
        .unwrap_or_else(|e| panic!("No s'ha pogut llegir '{}': {e}", full.display()));
    serde_json::from_str(&raw)
        .unwrap_or_else(|e| panic!("JSON invàlid a '{}': {e}", full.display()))
}

struct SimResult {
    ctl_url: String,
    ble_url: String,
    node_agent_url: String,
    deploy_backend: &'static str,
    pairing_report: PairingValidationReport,
    shutdown_report: Option<PairingValidationReport>,
}

async fn run_simulation(
    ctl_port: u16,
    ble_port: u16,
    node_port: u16,
    test_shutdown_flow: bool,
    audit_path: &Path,
) -> Result<SimResult, String> {
    let audit_log = Arc::new(PairingAuditLog::with_jsonl_file(audit_path)?);
    let deployer = try_build_deployer_from_env()?;
    let deploy_backend = deployer.backend_name();
    let identity = build_identity_from_env();

    // 1. Boot VirtualBleBroker & Controller (Orange Pi 4 Pro 4 GB)
    let ble_listener = TcpListener::bind(format!("127.0.0.1:{ble_port}"))
        .await
        .map_err(|e| format!("No s'ha pogut obrir port VirtualBLE {ble_port}: {e}"))?;
    let ble_addr = ble_listener.local_addr().unwrap();
    let ble_url = format!("http://{ble_addr}");
    tokio::spawn(async move {
        let _ = axum::serve(ble_listener, VirtualBleBroker::default().router()).await;
    });

    let ctl_state =
        ControllerAppState::with_backends(CONTROLLER_ID, "bitxu.localhost", None, deployer, identity)
            .with_audit_log(audit_log.clone());
    let ctl_listener = TcpListener::bind(format!("127.0.0.1:{ctl_port}"))
        .await
        .map_err(|e| format!("No s'ha pogut obrir port Controlador {ctl_port}: {e}"))?;
    let ctl_addr = ctl_listener.local_addr().unwrap();
    let ctl_url = format!("http://{ctl_addr}");
    tokio::spawn(async move {
        let _ = axum::serve(ctl_listener, build_router(ctl_state)).await;
    });

    let http = reqwest::Client::new();
    let ctrl_ble = VirtualBleTransport::new(&ble_url);
    let app_ble = VirtualBleTransport::new(&ble_url);
    let node_ble = VirtualBleTransport::new(&ble_url);

    let orange_pi_inv = NodeInventory {
        node_id: CONTROLLER_ID.into(),
        hostname: "orange-pi-4-pro".into(),
        role: NodeRole::Controller,
        arch: Arch::Arm64,
        cpu_cores: 8.0,
        ram_mb: 4096,
        disk_gb: 64.0,
        accelerators: vec![],
    };

    // Controller boots in UNPROVISIONED_BLE and advertises
    audit_log.append(NewAuditEvent {
        trace_id: "pairing-ctrl".into(),
        component: "controller".into(),
        peer_id: CONTROLLER_ID.into(),
        event_type: PairingEventType::ControllerBootUnprovisionedBle,
        state_before: None,
        state_after: Some("UNPROVISIONED_BLE".into()),
        details: json!({ "board": "Orange Pi 4 Pro", "ram_mb": 4096 }),
    })?;

    ctrl_ble
        .advertise(PairingAdvertisement {
            peer_id: CONTROLLER_ID.into(),
            role: "controller".into(),
            state: "UNPROVISIONED_BLE".into(),
            transport_mode: "virtual_ble".into(),
        })
        .await
        .map_err(|e| e.to_string())?;
    audit_log.append(NewAuditEvent {
        trace_id: "pairing-ctrl".into(),
        component: "controller".into(),
        peer_id: CONTROLLER_ID.into(),
        event_type: PairingEventType::ControllerBleAdvertise,
        state_before: Some("UNPROVISIONED_BLE".into()),
        state_after: Some("UNPROVISIONED_BLE".into()),
        details: json!({ "transport": "virtual_ble" }),
    })?;

    // 2. Test App discovers Orange Pi 4 Pro via VirtualBLE & provisions Wi-Fi
    let ads = app_ble.discover().await.map_err(|e| e.to_string())?;
    if !ads.iter().any(|a| a.peer_id == CONTROLLER_ID) {
        return Err("L'App de prova no ha trobat el controlador Orange Pi 4 Pro per BLE".into());
    }
    audit_log.append(NewAuditEvent {
        trace_id: "pairing-ctrl".into(),
        component: "app".into(),
        peer_id: CONTROLLER_ID.into(),
        event_type: PairingEventType::AppBleDiscoverController,
        state_before: None,
        state_after: None,
        details: json!({ "discovered_peers": ads.len() }),
    })?;

    let wifi = WifiCredentials {
        ssid: "CasaBitxu-5G".into(),
        password: "sobirania-digital".into(),
    };
    app_ble
        .send_to(CONTROLLER_ID, PairingEnvelope::WifiProvision(wifi.clone()))
        .await
        .map_err(|e| e.to_string())?;
    audit_log.append(NewAuditEvent {
        trace_id: "pairing-ctrl".into(),
        component: "app".into(),
        peer_id: CONTROLLER_ID.into(),
        event_type: PairingEventType::AppWifiProvisionSent,
        state_before: None,
        state_after: None,
        details: json!({ "ssid": wifi.ssid }),
    })?;

    let ctrl_msgs = ctrl_ble.recv(CONTROLLER_ID).await.map_err(|e| e.to_string())?;
    let provisioned_creds = ctrl_msgs
        .into_iter()
        .find_map(|m| match m {
            PairingEnvelope::WifiProvision(c) => Some(c),
            _ => None,
        })
        .ok_or("Orange Pi 4 Pro no ha rebut les credencials Wi-Fi via VirtualBLE")?;

    let wifi_resp = http
        .post(format!("{ctl_url}/api/pairing/wifi"))
        .json(&json!({
            "ssid": provisioned_creds.ssid,
            "password": provisioned_creds.password,
            "controller_inventory": orange_pi_inv,
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !wifi_resp.status().is_success() {
        return Err(format!("Error provisionant Wi-Fi: {}", wifi_resp.status()));
    }

    // 3. Client Node (Raspberry Pi 4B 4 GB) boots with NodeAgentServer & Mediateca v1.0.0
    let rpi_agent = NodeAgentServer::new(CLIENT_NODE_ID);
    let rpi_agent_url = rpi_agent.spawn(&format!("127.0.0.1:{node_port}")).await?;

    let rpi_inv = NodeInventory {
        node_id: CLIENT_NODE_ID.into(),
        hostname: "raspberry-pi-4b".into(),
        role: NodeRole::StackableNode,
        arch: Arch::Arm64,
        cpu_cores: 4.0,
        ram_mb: 4096,
        disk_gb: 128.0,
        accelerators: vec![],
    };
    let mediateca_manifest = load_manifest("dev/mock-module-repo/mediateca/v1.0.0/bitxu-module.json");
    let mut rpi_fsm = NodeFsm::new(rpi_inv.clone());
    let trace_node = format!("pairing-{CLIENT_NODE_ID}");

    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeBootUnprovisionedScan,
        state_before: None,
        state_after: Some("UNPROVISIONED_SCAN".into()),
        details: json!({
            "board": "Raspberry Pi 4B",
            "ram_mb": 4096,
            "bundled_module": "mediateca",
            "health_url": rpi_agent_url
        }),
    })?;

    let node_scan = node_ble.discover().await.map_err(|e| e.to_string())?;
    if !node_scan.iter().any(|a| a.peer_id == CONTROLLER_ID) {
        return Err("La Raspberry Pi no ha trobat el controlador per VirtualBLE".into());
    }
    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeBleDiscoverController,
        state_before: Some("UNPROVISIONED_SCAN".into()),
        state_after: Some("UNPROVISIONED_SCAN".into()),
        details: json!({ "target_controller": CONTROLLER_ID }),
    })?;

    let reg_req = NodeRegistrationRequest {
        inventory: rpi_inv.clone(),
        bundled_module: Some(mediateca_manifest),
        health_url: Some(rpi_agent_url.clone()),
    };
    node_ble
        .send_to(CONTROLLER_ID, PairingEnvelope::NodeRegister(reg_req.clone()))
        .await
        .map_err(|e| e.to_string())?;
    rpi_fsm.mark_registered_pending().map_err(|e| e.to_string())?;
    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeRegistrationSent,
        state_before: Some("UNPROVISIONED_SCAN".into()),
        state_after: Some("REGISTERED_PENDING".into()),
        details: json!({ "channel": "virtual_ble" }),
    })?;

    let reg_msgs = ctrl_ble.recv(CONTROLLER_ID).await.map_err(|e| e.to_string())?;
    let forwarded_req = reg_msgs
        .into_iter()
        .find_map(|m| match m {
            PairingEnvelope::NodeRegister(r) => Some(r),
            _ => None,
        })
        .ok_or("El controlador no ha rebut NodeRegister via VirtualBLE")?;

    let reg_resp = http
        .post(format!("{ctl_url}/api/nodes/register"))
        .json(&forwarded_req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if reg_resp.status() != reqwest::StatusCode::CREATED {
        return Err(format!("Error registrant node pendent: {}", reg_resp.status()));
    }

    // 4. Test App approves ("Instal·lar / Aprovar")
    let nodes_json: Value = http
        .get(format!("{ctl_url}/api/nodes"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let rpi_pending = nodes_json["nodes"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find(|n| n["inventory"]["node_id"] == json!(CLIENT_NODE_ID))
        })
        .ok_or("Node raspberry-pi-4b no apareix a /api/nodes")?;
    if rpi_pending["state"] != json!(NodeState::RegisteredPending) {
        return Err("El node no estava en estat REGISTERED_PENDING abans d'aprovar".into());
    }

    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "app".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::AppNodeApprovalRequested,
        state_before: Some("REGISTERED_PENDING".into()),
        state_after: Some("APPROVAL_REQUESTED".into()),
        details: json!({ "action": "install_and_approve" }),
    })?;

    let approve_resp = http
        .post(format!("{ctl_url}/api/nodes/{CLIENT_NODE_ID}/approve"))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !approve_resp.status().is_success() {
        return Err(format!(
            "Aprovació del node ha fallat: {}",
            approve_resp.text().await.unwrap_or_default()
        ));
    }
    let approve_json: Value = approve_resp.json().await.map_err(|e| e.to_string())?;
    let grant: ApprovalGrant = serde_json::from_value(approve_json["grant"].clone())
        .map_err(|e| format!("Error parsejant ApprovalGrant: {e}"))?;

    ctrl_ble
        .send_to(CLIENT_NODE_ID, PairingEnvelope::NodeApproval(grant))
        .await
        .map_err(|e| e.to_string())?;

    let rpi_msgs = node_ble.recv(CLIENT_NODE_ID).await.map_err(|e| e.to_string())?;
    let recv_grant = rpi_msgs
        .into_iter()
        .find_map(|m| match m {
            PairingEnvelope::NodeApproval(g) => Some(g),
            _ => None,
        })
        .ok_or("La Raspberry Pi no ha rebut NodeApproval via VirtualBLE")?;

    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeApprovalReceived,
        state_before: Some("REGISTERED_PENDING".into()),
        state_after: Some("APPROVED_JOINING".into()),
        details: json!({ "controller_endpoint": recv_grant.controller_endpoint }),
    })?;

    let transferred_ssid = recv_grant
        .wifi
        .as_ref()
        .map(|w| w.ssid.clone())
        .ok_or("ApprovalGrant no incloïa les credencials Wi-Fi del Controlador")?;
    if transferred_ssid != "CasaBitxu-5G" {
        return Err(format!("SSID Wi-Fi transferit inesperat: {transferred_ssid}"));
    }

    let now = Utc::now();
    rpi_fsm
        .apply_approval(recv_grant, now)
        .map_err(|e| e.to_string())?;
    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeWifiConfigured,
        state_before: Some("APPROVED_JOINING".into()),
        state_after: Some("APPROVED_JOINING".into()),
        details: json!({ "ssid": transferred_ssid, "via": "virtual_ble" }),
    })?;

    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeJoinTokenVerified,
        state_before: Some("APPROVED_JOINING".into()),
        state_after: Some("APPROVED_JOINING".into()),
        details: json!({ "token_valid": true }),
    })?;

    rpi_fsm.complete_join().map_err(|e| e.to_string())?;
    audit_log.append(NewAuditEvent {
        trace_id: trace_node.clone(),
        component: "node".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::NodeJoinedActive,
        state_before: Some("APPROVED_JOINING".into()),
        state_after: Some("JOINED_ACTIVE".into()),
        details: json!({ "module_mounted": "mediateca" }),
    })?;

    // 5. Active Controller-to-Node Health Check confirms Raspberry Pi is healthy
    let hc_res: Value = http
        .post(format!("{ctl_url}/api/nodes/{CLIENT_NODE_ID}/health-check"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if hc_res["health_status"] != json!(NodeHealthStatus::Healthy) {
        return Err(format!("Health check Raspberry Pi ha fallat: {hc_res}"));
    }

    // 6. Test App validates Phases 1-5 endpoints
    let status: Value = http
        .get(format!("{ctl_url}/api/cluster/status"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if status["summary"]["nodes_total"] != json!(2) || status["summary"]["total_ram_mb"] != json!(8192) {
        return Err(format!("Totals de clúster inesperats: {}", status["summary"]));
    }

    http.post(format!("{ctl_url}/api/llm/providers"))
        .json(&LlmProviderInput {
            id: "zero-ret-demo".into(),
            name: "Bitxu 0-Retention".into(),
            kind: ProviderKind::CloudZeroRetention,
            model: "bitxu-zr-v1".into(),
            endpoint: "mock://zero-retention".into(),
            api_key: "sk-zr-demo-0001".into(),
            priority: 1,
            enabled: true,
        })
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    let voice: Value = http
        .post(format!("{ctl_url}/api/agent/voice-turn"))
        .json(&json!({ "transcript": "Confirma el clúster i les meves subscripcions", "language": "ca" }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if voice["zero_retention"] != json!(true) {
        return Err("L'agent no ha respost amb proveïdor 0-retention".into());
    }

    // Confirm decoupled content apps are NOT served on base controller (404)
    let media_status = http
        .get(format!("{ctl_url}/api/media/items"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .status();
    if media_status != reqwest::StatusCode::NOT_FOUND {
        return Err(format!("El servidor base hauria de retornar 404 a /api/media/items (ha retornat {media_status})"));
    }

    // Install Immich as pluggable multi-pod module inside its own namespace mod-immich
    http.post(format!("{ctl_url}/api/modules/install"))
        .json(&json!({ "module_id": "immich" }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    let metrics: Value = http
        .get(format!("{ctl_url}/api/cluster/metrics"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let immich_ns = metrics["namespaces"]
        .as_array()
        .and_then(|arr| arr.iter().find(|n| n["namespace"] == json!("mod-immich")))
        .ok_or_else(|| "Falta el namespace mod-immich a /api/cluster/metrics".to_string())?;
    if immich_ns["pods_total"].as_u64().unwrap_or(0) != 4 {
        return Err(format!("mod-immich hauria d'agrupar 4 pods: {immich_ns}"));
    }

    let logs_val: Value = http
        .get(format!("{ctl_url}/api/cluster/logs?namespace=mod-immich"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if logs_val["total"].as_u64().unwrap_or(0) == 0 {
        return Err("Falten logs unificats per al namespace mod-immich".into());
    }

    let apps_val: Value = http
        .get(format!("{ctl_url}/api/apps"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if apps_val["total"].as_u64().unwrap_or(0) < 2 {
        return Err(format!("Hub d'Apps inesperat: {apps_val}"));
    }

    if http
        .get(format!("{ctl_url}/phone"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .status()
        != reqwest::StatusCode::OK
    {
        return Err("La UI de Telèfon Minimalista (/phone) no ha retornat 200 OK".into());
    }

    http.post(format!("{ctl_url}/api/sovereignty/residency"))
        .json(&json!({
            "microapp_slug": "tasques",
            "ambit_id": "feina",
            "target_mode": "cloud_high_availability"
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    let slave_write = http
        .post(format!("{ctl_url}/api/sync/mutate"))
        .json(&json!({
            "writer_side": "home",
            "microapp_slug": "tasques",
            "ambit_id": "feina",
            "op": { "op": "row_delete", "record_id": "x" }
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if slave_write.status() != reqwest::StatusCode::CONFLICT {
        return Err("S'esperava 409 Conflict en escriure des del Slave local".into());
    }

    http.post(format!("{ctl_url}/api/sovereignty/residency"))
        .json(&json!({
            "microapp_slug": "tasques",
            "ambit_id": "feina",
            "target_mode": "tunnel_only"
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    let bk: Value = http
        .post(format!("{ctl_url}/api/sovereignty/backup"))
        .json(&json!({ "passphrase": "clau-sobirana-bitxu" }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let backup_id = bk["backup"]["backup_id"].as_str().unwrap_or("");
    http.post(format!("{ctl_url}/api/sovereignty/backup/restore"))
        .json(&json!({ "backup_id": backup_id, "passphrase": "clau-sobirana-bitxu" }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    let llm_local = load_manifest("dev/mock-module-repo/llm-local/v1.0.0/bitxu-module.json");
    let mut sim_cluster = ClusterInventory::default();
    sim_cluster.add_node(orange_pi_inv);
    sim_cluster.add_node(rpi_inv);
    if !matches!(
        evaluate_hardware_gate(&llm_local, &sim_cluster, None),
        HardwareGateDecision::Blocked { .. }
    ) {
        return Err("El Control de Requisits hauria de bloquejar llm-local en nodes de 4 GB sense NPU".into());
    }

    audit_log.append(NewAuditEvent {
        trace_id: trace_node,
        component: "app".into(),
        peer_id: CLIENT_NODE_ID.into(),
        event_type: PairingEventType::AppPairingVerified,
        state_before: Some("JOINED_ACTIVE".into()),
        state_after: Some("VERIFIED".into()),
        details: json!({
            "wifi_ssid": "CasaBitxu-5G",
            "dns_fqdn": "media.bitxu.localhost",
            "setup_wizard_url": "https://media.bitxu.localhost/setup",
            "cluster_ram_mb": 8192,
            "llm_local_gate_blocked": true
        }),
    })?;

    // 7. In --once mode, also verify node unmount detection + remote graceful shutdown on banana-pi-drain
    let shutdown_report = if test_shutdown_flow {
        let drain_node_id = "banana-pi-drain";
        let drain_agent = NodeAgentServer::new(drain_node_id);
        let drain_url = drain_agent.spawn("127.0.0.1:0").await?;
        let subs_manifest = load_manifest("dev/mock-module-repo/subscripcions/v1.0.0/bitxu-module.json");

        http.post(format!("{ctl_url}/api/nodes/register"))
            .json(&NodeRegistrationRequest {
                inventory: NodeInventory {
                    node_id: drain_node_id.into(),
                    hostname: drain_node_id.into(),
                    role: NodeRole::StackableNode,
                    arch: Arch::Arm64,
                    cpu_cores: 4.0,
                    ram_mb: 2048,
                    disk_gb: 64.0,
                    accelerators: vec![],
                },
                bundled_module: Some(subs_manifest),
                health_url: Some(drain_url.clone()),
            })
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;

        http.post(format!("{ctl_url}/api/nodes/{drain_node_id}/approve"))
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;

        // Simulate unmount on banana-pi-drain -> Controller detects Unmounted
        http.post(format!("{drain_url}/node/simulate-unmount"))
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;

        let hc_drain: Value = http
            .post(format!("{ctl_url}/api/nodes/{drain_node_id}/health-check"))
            .send()
            .await
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        if hc_drain["health_status"] != json!(NodeHealthStatus::Unmounted) {
            return Err(format!("El Controlador no ha detectat Unmounted a {drain_node_id}: {hc_drain}"));
        }

        // Controller executes graceful shutdown (unmounts subscripcions + drains node + OS poweroff)
        let shut_val: Value = http
            .post(format!("{ctl_url}/api/nodes/{drain_node_id}/shutdown"))
            .send()
            .await
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        if shut_val["state"] != json!(NodeState::Shutdown)
            || shut_val["os_poweroff_issued"] != json!(true)
            || shut_val["cluster_summary"]["total_ram_mb"] != json!(8192)
        {
            return Err(format!("Shutdown fallit a {drain_node_id}: {shut_val}"));
        }
        if drain_agent.state.os_state().await != NodeOsState::PoweredOff {
            return Err("El NodeAgentServer de banana-pi-drain no ha passat a PoweredOff".into());
        }

        let persisted = PairingAuditLog::load_jsonl(audit_path)?;
        let rep = verify_shutdown_audit_log(&persisted, drain_node_id);
        if !rep.valid || !rep.chain_intact {
            return Err(format!("Validació de shutdown fallida: {:?}", rep.errors));
        }
        Some(rep)
    } else {
        None
    };

    let persisted = PairingAuditLog::load_jsonl(audit_path)?;
    let pairing_report = verify_pairing_audit_log(&persisted, CONTROLLER_ID, CLIENT_NODE_ID);
    if !pairing_report.valid || !pairing_report.chain_intact {
        return Err(format!(
            "Validació del log d'auditoria fallida: {:?}",
            pairing_report.errors
        ));
    }

    Ok(SimResult {
        ctl_url,
        ble_url,
        node_agent_url: rpi_agent_url,
        deploy_backend,
        pairing_report,
        shutdown_report,
    })
}

#[derive(Clone)]
struct DemoControlState {
    wifi_online: Arc<AtomicBool>,
    ctl_state: ControllerAppState,
    ble_tx: VirtualBleTransport,
}

async fn demo_cors_middleware(req: Request, next: Next) -> Response {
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

async fn wifi_gate_middleware(
    State(wifi_online): State<Arc<AtomicBool>>,
    req: Request,
    next: Next,
) -> Response {
    if req.method() == Method::OPTIONS || wifi_online.load(Ordering::SeqCst) {
        return next.run(req).await;
    }
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({
            "error": "wifi_not_connected",
            "controller_state": "UNPROVISIONED_BLE",
            "message": "El controlador Bitxu encara no té Wi-Fi configurada; espera emparellament per Bluetooth."
        })),
    )
        .into_response()
}

async fn handle_demo_reset(State(demo): State<DemoControlState>) -> Response {
    demo.wifi_online.store(false, Ordering::SeqCst);
    {
        let mut guard = demo.ctl_state.inner.write().await;
        guard.controller_fsm = ControllerFsm::new(CONTROLLER_ID);
        guard.cluster = ClusterInventory::default();
        guard.nodes.clear();
        guard.modules.clear();
        guard.workloads.clear();
        guard.dns_records.clear();
        guard.server_name = CONTROLLER_ID.into();
        guard.local_domain = "bitxu.localhost".into();
        guard.timezone = "Europe/Madrid".into();
        guard.locale = "ca".into();
        guard.claim_token = None;
        guard.setup_completed = false;
    }
    demo.ctl_state.logs.clear_and_reseed().await;
    let _ = demo
        .ble_tx
        .advertise(PairingAdvertisement {
            peer_id: CONTROLLER_ID.into(),
            role: "controller".into(),
            state: "UNPROVISIONED_BLE".into(),
            transport_mode: "virtual_ble".into(),
        })
        .await;
    (
        StatusCode::OK,
        Json(json!({ "reset": true, "controller_state": "UNPROVISIONED_BLE", "wifi_online": false })),
    )
        .into_response()
}

async fn run_onboarding_demo(cfg: SimConfig) -> Result<(), String> {
    let audit_log = Arc::new(PairingAuditLog::with_jsonl_file(&cfg.audit_path)?);
    let deployer = try_build_deployer_from_env()?;
    let identity = build_identity_from_env();

    let ble_listener = TcpListener::bind(format!("127.0.0.1:{}", cfg.ble_port))
        .await
        .map_err(|e| format!("No s'ha pogut obrir port VirtualBLE {}: {e}", cfg.ble_port))?;
    let ble_addr = ble_listener.local_addr().unwrap();
    let ble_url = format!("http://{ble_addr}");
    tokio::spawn(async move {
        let _ = axum::serve(ble_listener, VirtualBleBroker::default().router()).await;
    });

    let ctl_state =
        ControllerAppState::with_backends(CONTROLLER_ID, "bitxu.localhost", None, deployer, identity)
            .with_audit_log(audit_log.clone());
    let wifi_online = Arc::new(AtomicBool::new(false));
    let ble_tx = VirtualBleTransport::new(&ble_url);

    let rpi_agent = NodeAgentServer::new(CLIENT_NODE_ID);
    let rpi_agent_url = rpi_agent.spawn(&format!("127.0.0.1:{}", cfg.node_port)).await?;
    let mediateca_v1 = load_manifest("dev/mock-module-repo/mediateca/v1.0.0/bitxu-module.json");

    ble_tx
        .advertise(PairingAdvertisement {
            peer_id: CONTROLLER_ID.into(),
            role: "controller".into(),
            state: "UNPROVISIONED_BLE".into(),
            transport_mode: "virtual_ble".into(),
        })
        .await
        .map_err(|e| e.to_string())?;

    let demo_state = DemoControlState {
        wifi_online: wifi_online.clone(),
        ctl_state: ctl_state.clone(),
        ble_tx: ble_tx.clone(),
    };

    let ctl_router = build_router(ctl_state.clone())
        .layer(middleware::from_fn_with_state(wifi_online.clone(), wifi_gate_middleware));
    let app_router = Router::new()
        .route("/sim/reset", post(handle_demo_reset))
        .with_state(demo_state.clone())
        .merge(ctl_router)
        .layer(middleware::from_fn(demo_cors_middleware));

    let ctl_listener = TcpListener::bind(format!("127.0.0.1:{}", cfg.ctl_port))
        .await
        .map_err(|e| format!("No s'ha pogut obrir port Controlador {}: {e}", cfg.ctl_port))?;
    let ctl_addr = ctl_listener.local_addr().unwrap();
    let ctl_url = format!("http://{ctl_addr}");
    tokio::spawn(async move {
        let _ = axum::serve(ctl_listener, app_router).await;
    });

    let orange_pi_inv = NodeInventory {
        node_id: CONTROLLER_ID.into(),
        hostname: "orange-pi-4-pro".into(),
        role: NodeRole::Controller,
        arch: Arch::Arm64,
        cpu_cores: 8.0,
        ram_mb: 4096,
        disk_gb: 64.0,
        accelerators: vec![],
    };

    // Background BLE pairing daemon for the controller
    let daemon_ctl = ctl_state.clone();
    let daemon_ble = ble_tx.clone();
    let daemon_online = wifi_online.clone();
    tokio::spawn(async move {
        let mut pending_claim: Option<String> = None;
        let mut pending_tz: Option<String> = None;
        let mut pending_locale: Option<String> = None;
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            let Ok(msgs) = daemon_ble.recv(CONTROLLER_ID).await else {
                continue;
            };
            for msg in msgs {
                match msg {
                    PairingEnvelope::BootstrapClaim {
                        claim_token,
                        timezone,
                        locale,
                    } => {
                        pending_claim = Some(claim_token);
                        pending_tz = timezone;
                        pending_locale = locale;
                    }
                    PairingEnvelope::WifiProvision(creds) => {
                        let invalid = creds.ssid.trim().is_empty()
                            || creds.password.trim().len() < 4
                            || creds.password == "WRONG_PASSWORD"
                            || creds.ssid.to_lowercase().contains("fail");
                        if invalid {
                            let _ = daemon_ble
                                .send_to(
                                    "bitxu-mobile-app",
                                    PairingEnvelope::WifiAck {
                                        ok: false,
                                        message: "No s'ha pogut connectar a la Wi-Fi indicada. Comprova el nom i la contrasenya.".into(),
                                    },
                                )
                                .await;
                            continue;
                        }

                        let _ = daemon_ble
                            .send_to(
                                "bitxu-mobile-app",
                                PairingEnvelope::WifiAck {
                                    ok: true,
                                    message: "Credencials Wi-Fi rebudes; connectant i arrencant clúster Bitxu...".into(),
                                },
                            )
                            .await;

                        let _ = daemon_ble
                            .advertise(PairingAdvertisement {
                                peer_id: CONTROLLER_ID.into(),
                                role: "controller".into(),
                                state: "CONNECTING_WIFI".into(),
                                transport_mode: "virtual_ble".into(),
                            })
                            .await;
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

                        let _ = daemon_ble
                            .advertise(PairingAdvertisement {
                                peer_id: CONTROLLER_ID.into(),
                                role: "controller".into(),
                                state: "BOOTING_CLUSTER".into(),
                                transport_mode: "virtual_ble".into(),
                            })
                            .await;
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

                        if daemon_ctl
                            .apply_wifi_provision_direct(
                                creds.ssid,
                                creds.password,
                                pending_claim.take(),
                                pending_tz.take(),
                                pending_locale.take(),
                                Some(orange_pi_inv.clone()),
                            )
                            .await
                            .is_ok()
                        {
                            let rpi_req = NodeRegistrationRequest {
                                inventory: NodeInventory {
                                    node_id: CLIENT_NODE_ID.into(),
                                    hostname: "raspberry-pi-4b".into(),
                                    role: NodeRole::StackableNode,
                                    arch: Arch::Arm64,
                                    cpu_cores: 4.0,
                                    ram_mb: 4096,
                                    disk_gb: 128.0,
                                    accelerators: vec![],
                                },
                                bundled_module: Some(mediateca_v1.clone()),
                                health_url: Some(rpi_agent_url.clone()),
                            };
                            {
                                let mut guard = daemon_ctl.inner.write().await;
                                guard.controller_fsm.register_pending_node(rpi_req.clone());
                                guard.nodes.insert(
                                    CLIENT_NODE_ID.into(),
                                    bitxu_ctl::ManagedNodeRecord {
                                        inventory: rpi_req.inventory,
                                        state: NodeState::RegisteredPending,
                                        bundled_module: rpi_req.bundled_module,
                                        health_url: rpi_req.health_url,
                                        health_status: NodeHealthStatus::Healthy,
                                        last_health_check: None,
                                        consecutive_failures: 0,
                                        last_health_error: None,
                                    },
                                );
                            }
                            let _ = daemon_ble.unadvertise(CONTROLLER_ID).await;
                            daemon_online.store(true, Ordering::SeqCst);
                        }
                    }
                    _ => {}
                }
            }
        }
    });

    println!("==================================================================");
    println!("📡 BITXU ONBOARDING DEMO ACTIU (WI-FI OFFLINE -> BLE -> WI-FI ONLINE)");
    println!("==================================================================");
    println!("  • Controlador HTTP (offline fins BLE) : {ctl_url}");
    println!("  • Broker VirtualBLE                   : {ble_url}");
    println!("  • Reiniciar demo a 0 (POST)           : {ctl_url}/sim/reset");
    println!("  • Construeix error Wi-Fi amb password : 'WRONG_PASSWORD' o SSID amb 'fail'");
    println!("Prem Ctrl+C per aturar.");
    let _ = tokio::signal::ctrl_c().await;
    Ok(())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let cfg = parse_args();
    if cfg.onboarding_demo {
        if let Err(e) = run_onboarding_demo(cfg).await {
            eprintln!("❌ Demo onboarding fallida: {e}");
            std::process::exit(1);
        }
        return;
    }

    let serve_mode = cfg.serve;
    let res = match run_simulation(
        cfg.ctl_port,
        cfg.ble_port,
        cfg.node_port,
        !serve_mode,
        &cfg.audit_path,
    )
    .await
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("❌ Simulació fallida: {e}");
            std::process::exit(1);
        }
    };

    println!("==================================================================");
    println!("✅ SIMULADOR BITXU COMPLETAT — EMPARELLAMENT + WI-FI + HEALTH + SHUTDOWN");
    println!("==================================================================");
    println!("Controlador : Orange Pi 4 Pro (4 GB RAM, 8 cores ARM64) [backend={}]", res.deploy_backend);
    println!("Client      : Raspberry Pi 4B (4 GB RAM, 4 cores ARM64) + Mediateca v1.0.0 + Wi-Fi BLE");
    println!(
        "Events JSONL: {} ({} esdeveniments)",
        cfg.audit_path.display(),
        res.pairing_report.total_events
    );
    println!(
        "Cadena SHA  : intacta = {} | head = {}",
        res.pairing_report.chain_intact,
        &res.pairing_report.head_hash[..16]
    );
    for chk in &res.pairing_report.checks {
        println!(
            "  [{}] {} — {}",
            if chk.passed { "PASS" } else { "FAIL" },
            chk.name,
            chk.detail
        );
    }
    if let Some(ref srep) = res.shutdown_report {
        for chk in &srep.checks {
            if chk.name != "hash_chain_sha256" {
                println!(
                    "  [{}] {} — {}",
                    if chk.passed { "PASS" } else { "FAIL" },
                    chk.name,
                    chk.detail
                );
            }
        }
    }

    if serve_mode {
        println!("------------------------------------------------------------------");
        println!("Serveis en directe actius:");
        println!("  • Panell Admin Web   : {}", res.ctl_url);
        println!("  • Telèfon Minimalista: {}/phone", res.ctl_url);
        println!("  • Auditoria JSON API : {}/api/audit/pairing", res.ctl_url);
        println!("  • Node Agent RPi 4B  : {}/healthz", res.node_agent_url);
        println!("  • Broker VirtualBLE  : {}", res.ble_url);
        println!("Prem Ctrl+C per aturar el simulador.");
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn simulator_validates_orange_pi_controller_and_raspberry_pi_client_pairing() {
        let temp_log = std::env::temp_dir().join(format!(
            "bitxu-sim-audit-{}.jsonl",
            std::process::id()
        ));
        let res = run_simulation(0, 0, 0, true, &temp_log).await.unwrap();
        assert!(res.pairing_report.valid);
        assert!(res.pairing_report.chain_intact);
        assert!(res.shutdown_report.as_ref().unwrap().valid);
        let _ = std::fs::remove_file(&temp_log);
    }
}
