use axum::{http::StatusCode, routing::get, Json, Router};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::BitxuModuleManifest;
use bitxu_core::pairing::NodeRegistrationRequest;
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::net::TcpListener;

async fn spawn_fake_github() -> String {
    let notes_manifest = json!({
        "schema_version": "1.2",
        "id": "notes",
        "name": "Bitxu Notes",
        "description": "Bloc de notes markdown sobirà i sincronitzat",
        "version": "1.0.0",
        "vendor": "Acme OSS",
        "namespace": "mod-notes",
        "github_repo": "acme/bitxu-mod-notes",
        "repo_url": "https://raw.githubusercontent.com/acme/bitxu-mod-notes/main",
        "changelog_url": "https://raw.githubusercontent.com/acme/bitxu-mod-notes/main/CHANGELOG.md",
        "hardware_requirements": {
            "min_cpu_cores": 0.25,
            "min_ram_mb": 64,
            "min_disk_gb": 0.5,
            "supported_arches": ["arm64", "amd64"],
            "placement": "base_server"
        },
        "chart": {
            "reference": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
            "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        },
        "pods": [
            {
                "name": "notes-web",
                "role": "server",
                "image": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
                "repo_url": "https://github.com/acme/bitxu-mod-notes",
                "update_channel": "stable"
            },
            {
                "name": "notes-sqlite-sync",
                "role": "worker",
                "image": "ghcr.io/acme/bitxu-mod-notes-sync:1.0.0",
                "repo_url": "https://github.com/acme/bitxu-mod-notes",
                "update_channel": "stable"
            }
        ],
        "dns_routes": [
            { "subdomain": "notes", "service_name": "notes-web", "port": 8080, "tls": true }
        ],
        "setup_wizard": {
            "enabled": true,
            "path": "/setup",
            "ready_probe": "/healthz",
            "completion_endpoint": "/api/setup/status"
        },
        "marketplace": {
            "summary": "Bloc de notes markdown per instal·lar al servidor base",
            "icon": "notes",
            "tags": ["base-server", "notes", "markdown"]
        },
        "category": "files",
        "replaces": ["Notion", "Apple Notes"]
    });

    let app = Router::new()
        .route(
            "/search/repositories",
            get(|| async {
                Json(json!({
                    "items": [
                        {
                            "name": "bitxu-mod-notes",
                            "full_name": "acme/bitxu-mod-notes",
                            "default_branch": "main",
                            "stargazers_count": 77,
                            "html_url": "https://github.com/acme/bitxu-mod-notes"
                        },
                        {
                            "name": "helper-not-n8n-pattern",
                            "full_name": "other/helper-not-n8n-pattern",
                            "default_branch": "main",
                            "stargazers_count": 10,
                            "html_url": "https://github.com/other/helper-not-n8n-pattern"
                        },
                        {
                            "name": "bitxu-mod-broken",
                            "full_name": "acme/bitxu-mod-broken",
                            "default_branch": "main",
                            "stargazers_count": 2,
                            "html_url": "https://github.com/acme/bitxu-mod-broken"
                        }
                    ]
                }))
            }),
        )
        .route(
            "/acme/bitxu-mod-notes/main/bitxu-module.json",
            get(move || {
                let m = notes_manifest.clone();
                async move { Json(m) }
            }),
        )
        .route(
            "/acme/bitxu-mod-notes/main/CHANGELOG.md",
            get(|| async { "## 1.0.0\n- Initial release for Bitxu Base Server\n" }),
        )
        .route(
            "/acme/bitxu-mod-broken/main/bitxu-module.json",
            get(|| async { Json(json!({ "id": "mismatched" })) }),
        );

    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(l, app).await;
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn github_autodiscovery_marketplace_base_server_pods_and_gated_updater_work_end_to_end() {
    let gh_base = spawn_fake_github().await;
    let state = ControllerAppState::new("orange-pi-ctrl", "bitxu.home", None);
    state.marketplace.set_endpoints(&gh_base, &gh_base).await;

    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_url = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move {
        let _ = axum::serve(l, build_router(state)).await;
    });

    let http = reqwest::Client::new();

    // 1. Provision ONLY the base Controller node (Arm64, 4 GB RAM, 64 GB disk)
    http.post(format!("{ctl_url}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu",
            "password": "secret-password",
            "controller_inventory": NodeInventory {
                node_id: "orange-pi-ctrl".into(),
                hostname: "orange-pi-ctrl".into(),
                role: NodeRole::Controller,
                arch: Arch::Arm64,
                cpu_cores: 4.0,
                ram_mb: 4096,
                disk_gb: 64.0,
                accelerators: vec![],
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // 2. Run n8n-style GitHub Autodiscovery (bitxu-mod-* + topic:bitxu-module)
    let sync_res: Value = http
        .post(format!("{ctl_url}/api/marketplace/sync"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(sync_res["discovered_count"], json!(1));
    assert_eq!(sync_res["rejected"].as_array().unwrap().len(), 2);

    // 3. Query Marketplace -> finds 'notes' with base_server placement & declared pods[]
    let mp_res: Value = http
        .get(format!("{ctl_url}/api/marketplace?q=notes"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(mp_res["total"], json!(1));
    let notes_item = &mp_res["items"][0];
    assert_eq!(notes_item["id"], json!("notes"));
    assert_eq!(notes_item["source"], json!("github"));
    assert_eq!(notes_item["placement"], json!("base_server"));
    assert_eq!(notes_item["can_install"], json!(true));
    assert_eq!(notes_item["pods"].as_array().unwrap().len(), 2);

    // 4. Install 'notes' directly on the Base Server (Controller)
    let inst_notes = http
        .post(format!("{ctl_url}/api/modules/install"))
        .json(&json!({ "module_id": "notes" }))
        .send()
        .await
        .unwrap();
    assert_eq!(inst_notes.status(), StatusCode::CREATED);
    let inst_json: Value = inst_notes.json().await.unwrap();
    assert_eq!(inst_json["installed"]["target_node_id"], json!("orange-pi-ctrl"));

    // Metrics must show mod-notes grouping notes-web-0 and notes-sqlite-sync-0
    let metrics: Value = http
        .get(format!("{ctl_url}/api/cluster/metrics"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let notes_ns = metrics["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["namespace"] == json!("mod-notes"))
        .expect("mod-notes missing in metrics");
    assert_eq!(notes_ns["pods_total"], json!(2));

    // 5. Register & approve a stackable node carrying hello-bitxu v1.0.0 to test the Update Engine
    let hello_v1_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../dev/mock-module-repo/hello-bitxu/v1.0.0/bitxu-module.json");
    let hello_v1: BitxuModuleManifest =
        serde_json::from_str(&std::fs::read_to_string(hello_v1_path).unwrap()).unwrap();

    http.post(format!("{ctl_url}/api/nodes/register"))
        .json(&NodeRegistrationRequest {
            inventory: NodeInventory {
                node_id: "rpi-upd-node".into(),
                hostname: "rpi-upd-node".into(),
                role: NodeRole::StackableNode,
                arch: Arch::Arm64,
                cpu_cores: 4.0,
                ram_mb: 4096,
                disk_gb: 64.0,
                accelerators: vec![],
            },
            bundled_module: Some(hello_v1),
            health_url: None,
        })
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    http.post(format!("{ctl_url}/api/nodes/rpi-upd-node/approve"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // Check updates: v1.1.0 is compatible (best_compatible_version), v2.0.0 is blocked (64 GB RAM)
    let upd_check: Value = http
        .get(format!("{ctl_url}/api/updates/check"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(upd_check["updates_available"], json!(1));
    assert_eq!(upd_check["compatible_updates"], json!(1));
    let hello_upd = upd_check["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["module_id"] == json!("hello-bitxu"))
        .unwrap();
    assert_eq!(hello_upd["current_version"], json!("1.0.0"));
    assert_eq!(hello_upd["latest_version"], json!("2.0.0"));
    assert_eq!(hello_upd["best_compatible_version"], json!("1.1.0"));
    assert_eq!(hello_upd["can_apply_update"], json!(true));
    assert_eq!(hello_upd["hardware_gate_allowed"], json!(false));

    // Requesting v2.0.0 explicitly must be rejected with 422 hardware_gate_blocked
    let blocked_apply = http
        .post(format!("{ctl_url}/api/updates/hello-bitxu/apply"))
        .json(&json!({ "target_version": "2.0.0" }))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked_apply.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // Default apply selects best_compatible_version (1.1.0) safely
    let ok_apply = http
        .post(format!("{ctl_url}/api/updates/hello-bitxu/apply"))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(ok_apply.status(), StatusCode::OK);
    let ok_json: Value = ok_apply.json().await.unwrap();
    assert_eq!(ok_json["upgraded"]["manifest"]["version"], json!("1.1.0"));

    // 6. Verify MCP list_marketplace & check_module_updates
    let mcp_mp: Value = http
        .post(format!("{ctl_url}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 21,
            "method": "tools/call",
            "params": { "name": "list_marketplace", "arguments": { "source": "github" } }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_mp["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("bitxu-mod-notes"));
}
