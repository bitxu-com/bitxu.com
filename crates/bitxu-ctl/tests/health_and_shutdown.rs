use bitxu_core::audit::{verify_shutdown_audit_log, PairingAuditLog};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::BitxuModuleManifest;
use bitxu_core::pairing::{NodeRegistrationRequest, NodeState};
use bitxu_ctl::{build_router, ControllerAppState, NodeHealthStatus};
use bitxu_paird::node_agent::{NodeAgentServer, NodeOsState, SimulatedPowerControl};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

fn load_mediateca_manifest() -> BitxuModuleManifest {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../dev/mock-module-repo/mediateca/v1.0.0/bitxu-module.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[tokio::test]
async fn detects_unmounted_node_via_health_check_and_executes_graceful_shutdown() {
    let power_ctrl = Arc::new(SimulatedPowerControl::default());
    let node_agent =
        NodeAgentServer::with_power_control("raspberry-pi-4b", power_ctrl.clone());
    let agent_url = node_agent.spawn("127.0.0.1:0").await.unwrap();

    let audit_log = Arc::new(PairingAuditLog::in_memory());
    let state = ControllerAppState::new("orange-pi-4-pro", "bitxu.localhost", None)
        .with_audit_log(audit_log.clone());
    let ctl_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_addr = ctl_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(ctl_listener, build_router(state)).await.unwrap();
    });
    let ctl_url = format!("http://{ctl_addr}");
    let client = reqwest::Client::new();

    // 1. Provision controller Wi-Fi & register Raspberry Pi with real health_url
    client
        .post(format!("{ctl_url}/api/pairing/wifi"))
        .json(&json!({ "ssid": "CasaBitxu", "password": "secret" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    client
        .post(format!("{ctl_url}/api/nodes/register"))
        .json(&NodeRegistrationRequest {
            inventory: NodeInventory {
                node_id: "raspberry-pi-4b".into(),
                hostname: "raspberry-pi-4b".into(),
                role: NodeRole::StackableNode,
                arch: Arch::Arm64,
                cpu_cores: 4.0,
                ram_mb: 4096,
                disk_gb: 128.0,
                accelerators: vec![],
            },
            bundled_module: Some(load_mediateca_manifest()),
            health_url: Some(agent_url.clone()),
        })
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    client
        .post(format!("{ctl_url}/api/nodes/raspberry-pi-4b/approve"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // 2. Active health check reports node healthy
    let hc1: Value = client
        .post(format!("{ctl_url}/api/nodes/raspberry-pi-4b/health-check"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(hc1["health_status"], json!(NodeHealthStatus::Healthy));

    // 3. Simulate unmount on node -> Controller detects Unmounted + critical alert
    client
        .post(format!("{agent_url}/node/simulate-unmount"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let hc2: Value = client
        .post(format!("{ctl_url}/api/nodes/health-check"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let rpi_res = hc2["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["node_id"] == json!("raspberry-pi-4b"))
        .unwrap();
    assert_eq!(rpi_res["health_status"], json!(NodeHealthStatus::Unmounted));

    let cluster_health: Value = client
        .get(format!("{ctl_url}/api/cluster/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(cluster_health["status"], json!("degraded"));
    assert!(cluster_health["alerts"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["code"] == json!("node_unmounted")));

    // 4. Execute shutdown from Controller -> unmounts module/DNS/cluster, then powers off OS
    let shut: Value = client
        .post(format!("{ctl_url}/api/nodes/raspberry-pi-4b/shutdown"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(shut["state"], json!(NodeState::Shutdown));
    assert_eq!(shut["os_poweroff_issued"], json!(true));
    assert_eq!(shut["unmounted_modules"][0]["module_id"], json!("mediateca"));
    assert_eq!(
        shut["removed_dns_records"],
        json!(["media.bitxu.localhost", "setup-mediateca.bitxu.localhost"])
    );
    assert_eq!(shut["cluster_summary"]["nodes_total"], json!(1));
    assert_eq!(shut["cluster_summary"]["total_ram_mb"], json!(2048));

    assert_eq!(node_agent.state.os_state().await, NodeOsState::PoweredOff);
    assert_eq!(power_ctrl.recorded_calls().await.len(), 1);

    // 5. Audit log validator confirms shutdown sequence & intact SHA-256 chain
    let report = verify_shutdown_audit_log(&audit_log.events(), "raspberry-pi-4b");
    assert!(report.valid, "errors: {:?}", report.errors);
    assert!(report.chain_intact);
}
