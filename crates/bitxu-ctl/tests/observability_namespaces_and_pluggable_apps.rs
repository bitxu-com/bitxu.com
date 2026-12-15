use axum::http::StatusCode;
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use tokio::net::TcpListener;

#[tokio::test]
async fn decouples_content_apps_isolates_namespaces_and_serves_metrics_logs_and_apps_hub() {
    let state = ControllerAppState::new("orange-pi-base", "casa.bitxu.home", None);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://{addr}");
    tokio::spawn(async move {
        let _ = axum::serve(listener, build_router(state)).await;
    });

    let http = reqwest::Client::new();

    // 1. Mediateca and Subscripcions must NOT be baked into bitxu-ctl anymore
    assert_eq!(
        http.get(format!("{base}/api/media/items"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        http.get(format!("{base}/api/subscriptions"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );

    // 2. All 6 default connectors start as 'unpaired'
    let conns: Value = http
        .get(format!("{base}/api/agent/connectors"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let conn_arr = conns["connectors"].as_array().unwrap();
    assert_eq!(conn_arr.len(), 6);
    assert!(conn_arr.iter().all(|c| c["status"] == json!("unpaired")));

    // 3. Provision Wi-Fi on base controller (8 cores, 8 GB RAM, 200 GB disk)
    http.post(format!("{base}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu",
            "password": "secret-password",
            "controller_inventory": NodeInventory {
                node_id: "orange-pi-base".into(),
                hostname: "orange-pi-base".into(),
                role: NodeRole::Controller,
                arch: Arch::Arm64,
                cpu_cores: 8.0,
                ram_mb: 8192,
                disk_gb: 200.0,
                accelerators: vec![],
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // 4. Install Immich from pluggable catalog -> creates namespace mod-immich grouping 4 pods
    let inst_immich = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "module_id": "immich" }))
        .send()
        .await
        .unwrap();
    assert_eq!(inst_immich.status(), StatusCode::CREATED);

    let metrics: Value = http
        .get(format!("{base}/api/cluster/metrics"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(metrics["cluster"]["modules_installed"], json!(1));
    assert!(metrics["cluster"]["pods_total"].as_u64().unwrap() >= 10);

    let namespaces = metrics["namespaces"].as_array().unwrap();
    let sys_ns = namespaces
        .iter()
        .find(|n| n["namespace"] == json!("bitxu-system"))
        .expect("bitxu-system missing");
    assert_eq!(sys_ns["layer"], json!("system"));

    let immich_ns = namespaces
        .iter()
        .find(|n| n["namespace"] == json!("mod-immich"))
        .expect("mod-immich missing");
    assert_eq!(immich_ns["layer"], json!("module"));
    assert_eq!(immich_ns["pods_total"], json!(4));
    let pod_names: Vec<&str> = immich_ns["pods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert!(pod_names.contains(&"immich-server-0"));
    assert!(pod_names.contains(&"immich-machine-learning-0"));
    assert!(pod_names.contains(&"immich-postgres-0"));
    assert!(pod_names.contains(&"immich-redis-0"));

    // 5. Query unified logs filtered by namespace mod-immich
    let logs: Value = http
        .get(format!("{base}/api/cluster/logs?namespace=mod-immich"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let log_arr = logs["logs"].as_array().unwrap();
    assert_eq!(log_arr.len(), 4);
    assert!(log_arr.iter().all(|l| l["namespace"] == json!("mod-immich")));

    // 6. Install Llull-search -> auto-pairs llull_search connector; DELETE unmounts & unpairs it
    let inst_llull = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "module_id": "llull-search" }))
        .send()
        .await
        .unwrap();
    assert_eq!(inst_llull.status(), StatusCode::CREATED);

    let conns_after_install: Value = http
        .get(format!("{base}/api/agent/connectors"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let llull_conn = conns_after_install["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!("llull_search"))
        .unwrap();
    assert_eq!(llull_conn["status"], json!("paired"));

    let apps: Value = http
        .get(format!("{base}/api/apps"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(apps["total"], json!(2));

    // Verify new MCP tools (cluster_metrics, query_cluster_logs, list_installed_apps)
    let mcp_logs: Value = http
        .post(format!("{base}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "tools/call",
            "params": {
                "name": "query_cluster_logs",
                "arguments": { "namespace": "mod-immich" }
            }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_logs["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("immich-server-0"));

    // Uninstall llull-search -> removes mod-llull-search & restores connector to 'unpaired'
    let del_llull = http
        .delete(format!("{base}/api/modules/llull-search"))
        .send()
        .await
        .unwrap();
    assert_eq!(del_llull.status(), StatusCode::OK);

    let conns_after_del: Value = http
        .get(format!("{base}/api/agent/connectors"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let llull_conn_after = conns_after_del["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!("llull_search"))
        .unwrap();
    assert_eq!(llull_conn_after["status"], json!("unpaired"));
}
