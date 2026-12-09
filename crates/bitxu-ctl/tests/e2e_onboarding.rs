use axum::{
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::BitxuModuleManifest;
use bitxu_core::pairing::{ControllerState, NodeRegistrationRequest, NodeState};
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::net::TcpListener;

fn mock_repo_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dev/mock-module-repo")
}

async fn spawn_mock_repo() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let repo_root = mock_repo_dir();

    let app = Router::new()
        .route(
            "/hello-bitxu/index.json",
            get({
                let root = repo_root.clone();
                move || {
                    let root = root.clone();
                    async move {
                        let raw = std::fs::read_to_string(root.join("hello-bitxu/index.json")).unwrap();
                        let val: Value = serde_json::from_str(&raw).unwrap();
                        Json(val)
                    }
                }
            }),
        )
        .route(
            "/hello-bitxu/{ver}/bitxu-module.json",
            get({
                let root = repo_root.clone();
                move |Path(ver): Path<String>| {
                    let root = root.clone();
                    async move {
                        let path = root.join(format!("hello-bitxu/{ver}/bitxu-module.json"));
                        match std::fs::read_to_string(path) {
                            Ok(raw) => {
                                let val: Value = serde_json::from_str(&raw).unwrap();
                                Json(val).into_response()
                            }
                            Err(_) => StatusCode::NOT_FOUND.into_response(),
                        }
                    }
                }
            }),
        );

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn end_to_end_onboarding_hardware_gate_dns_mcp_and_wifi_recovery() {
    let mock_repo_url = spawn_mock_repo().await;
    let client = reqwest::Client::new();

    // Load v1.0.0 fixture from dev/mock-module-repo and point its repo_url to the ephemeral HTTP mock
    let raw_v1 = std::fs::read_to_string(
        mock_repo_dir().join("hello-bitxu/v1.0.0/bitxu-module.json"),
    )
    .unwrap();
    let mut manifest_v1: BitxuModuleManifest = serde_json::from_str(&raw_v1).unwrap();
    manifest_v1.repo_url = format!("{mock_repo_url}/hello-bitxu");

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_addr = listener.local_addr().unwrap();
    let state = ControllerAppState::new("ctrl-home", "bitxu.localhost", None);
    tokio::spawn(async move {
        axum::serve(listener, build_router(state)).await.unwrap();
    });
    let ctl_url = format!("http://{ctl_addr}");

    // 1. Controller starts in UNPROVISIONED_BLE
    let status: Value = client
        .get(format!("{ctl_url}/api/cluster/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status["controller_state"], json!(ControllerState::UnprovisionedBle));

    // 2. App provisions Wi-Fi -> Controller becomes READY
    let prov: Value = client
        .post(format!("{ctl_url}/api/pairing/wifi"))
        .json(&json!({ "ssid": "CasaBitxu", "password": "secret" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(prov["controller_state"], json!(ControllerState::Ready));

    // 3. Stackable Node registers in REGISTERED_PENDING carrying hello-bitxu v1.0.0
    let reg_resp = client
        .post(format!("{ctl_url}/api/nodes/register"))
        .json(&NodeRegistrationRequest {
            inventory: NodeInventory {
                node_id: "orange-pi-media".into(),
                hostname: "orange-pi-media".into(),
                role: NodeRole::StackableNode,
                arch: Arch::Arm64,
                cpu_cores: 4.0,
                ram_mb: 4096,
                disk_gb: 500.0,
                accelerators: vec![],
            },
            bundled_module: Some(manifest_v1),
            health_url: None,
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reg_resp.status(), StatusCode::CREATED);
    let reg_json: Value = reg_resp.json().await.unwrap();
    assert_eq!(reg_json["state"], json!(NodeState::RegisteredPending));

    // 4. App approves node ("Instal·lar") -> resources pooled, DNS published, wizard URL active
    let approve_resp = client
        .post(format!("{ctl_url}/api/nodes/orange-pi-media/approve"))
        .send()
        .await
        .unwrap();
    assert_eq!(approve_resp.status(), StatusCode::OK);
    let approve_json: Value = approve_resp.json().await.unwrap();
    assert_eq!(approve_json["state"], json!(NodeState::JoinedActive));
    assert_eq!(
        approve_json["installed_module"]["setup_wizard_url"],
        json!("https://hello.bitxu.localhost/setup")
    );

    let dns_json: Value = client
        .get(format!("{ctl_url}/api/dns/records"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(dns_json["records"][0]["fqdn"], json!("hello.bitxu.localhost"));

    // 5. Upgrade attempt to hello-bitxu v2.0.0 (64 GB RAM) from mock repo -> 422 blocked!
    let upg_resp = client
        .post(format!("{ctl_url}/api/modules/hello-bitxu/upgrade"))
        .json(&json!({ "target_version": "2.0.0" }))
        .send()
        .await
        .unwrap();
    assert_eq!(upg_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let upg_json: Value = upg_resp.json().await.unwrap();
    assert_eq!(upg_json["error"], json!("hardware_gate_blocked"));
    assert_eq!(upg_json["current_version"], json!("1.0.0"));

    // 6. MCP endpoint exposes live cluster status & tools
    let mcp_list: Value = client
        .post(format!("{ctl_url}/mcp"))
        .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(mcp_list["result"]["tools"].as_array().unwrap().len(), 13);

    let mcp_call: Value = client
        .post(format!("{ctl_url}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "cluster_status", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let status_text = mcp_call["result"]["content"][0]["text"].as_str().unwrap();
    assert!(status_text.contains("hello-bitxu"));
    assert!(status_text.contains("6144")); // 2048 MB controller + 4096 MB stackable node

    // 7. Simulated Wi-Fi loss puts Controller into RECOVERY_BLE
    let lost: Value = client
        .post(format!("{ctl_url}/api/pairing/wifi-loss"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(lost["controller_state"], json!(ControllerState::RecoveryBle));
}
