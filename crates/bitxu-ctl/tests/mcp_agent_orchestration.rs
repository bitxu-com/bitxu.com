use axum::{routing::post, Json, Router};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::BitxuModuleManifest;
use bitxu_ctl::{build_router, storage::BitxuStore, ControllerAppState};
use serde_json::{json, Value};
use std::fs;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tokio::net::TcpListener;

#[tokio::test]
async fn mcp_first_auto_registration_simulate_pair_and_autonomous_bolt_agent_e2e() {
    let tmp = std::env::temp_dir().join(format!("bitxu-mcp-agent-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let http = reqwest::Client::new();

    // 1. Live Module MCP server (e.g. Mediateca exposing /mcp JSON-RPC 2.0)
    let mod_mcp_app = Router::new().route(
        "/mcp",
        post(|Json(req): Json<Value>| async move {
            let id = req["id"].clone();
            match req["method"].as_str().unwrap_or("") {
                "tools/list" => Json(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "tools": [
                            {
                                "name": "mediateca_health",
                                "description": "Estat de Mediateca Sobirana",
                                "inputSchema": { "type": "object" },
                                "annotations": { "readOnlyHint": true }
                            },
                            {
                                "name": "list_media_items",
                                "description": "Llista els fitxers multimedia de l'usuari",
                                "inputSchema": { "type": "object" },
                                "annotations": { "readOnlyHint": true }
                            }
                        ]
                    }
                })),
                "tools/call" => {
                    let tool = req["params"]["name"].as_str().unwrap_or("");
                    match tool {
                        "mediateca_health" => Json(json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": { "content": [{ "type": "text", "text": "{\"status\":\"healthy\",\"items\":1}" }] }
                        })),
                        "list_media_items" => Json(json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": { "content": [{ "type": "text", "text": "[{\"title\":\"Simfonia Sobirana.flac\"}]" }] }
                        })),
                        _ => Json(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32602, "message": "unknown" } })),
                    }
                }
                _ => Json(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601 } })),
            }
        }),
    );
    let mod_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mod_addr = mod_l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(mod_l, mod_mcp_app).await.unwrap();
    });

    // 2. Multi-turn NVIDIA BOLT mock OpenAI server exercising read tools across OS + module and 1 destructive guardrailed call
    let turn_counter = Arc::new(AtomicUsize::new(0));
    let tc_clone = turn_counter.clone();
    let bolt_app = Router::new().route(
        "/chat/completions",
        post(move |Json(body): Json<Value>| {
            let counter = tc_clone.clone();
            async move {
                let turn = counter.fetch_add(1, Ordering::SeqCst);
                let model = body["model"].as_str().unwrap_or("nemotron-3.5-bolt:e4b");
                let msgs = body["messages"].as_array().unwrap();

                match turn {
                    0 => {
                        let tools = body["tools"].as_array().unwrap();
                        assert!(tools.iter().any(|t| t["function"]["name"] == "bitxu_os_core__cluster_status"));
                        assert!(tools.iter().any(|t| t["function"]["name"] == "mod_mediateca__list_media_items"));
                        Json(json!({
                            "id": "chatcmpl-1",
                            "object": "chat.completion",
                            "model": model,
                            "choices": [{
                                "index": 0,
                                "finish_reason": "tool_calls",
                                "message": {
                                    "role": "assistant",
                                    "content": "",
                                    "tool_calls": [
                                        {
                                            "id": "call_os",
                                            "type": "function",
                                            "function": { "name": "bitxu_os_core__cluster_status", "arguments": "{}" }
                                        },
                                        {
                                            "id": "call_med",
                                            "type": "function",
                                            "function": { "name": "mod_mediateca__list_media_items", "arguments": "{}" }
                                        }
                                    ]
                                }
                            }]
                        }))
                    }
                    1 => {
                        assert!(msgs.iter().any(|m| m["role"] == "tool" && m["content"].as_str().unwrap_or("").contains("Simfonia Sobirana.flac")));
                        Json(json!({
                            "id": "chatcmpl-2",
                            "object": "chat.completion",
                            "model": model,
                            "choices": [{
                                "index": 0,
                                "finish_reason": "tool_calls",
                                "message": {
                                    "role": "assistant",
                                    "content": "",
                                    "tool_calls": [{
                                        "id": "call_shut",
                                        "type": "function",
                                        "function": { "name": "bitxu_os_core__shutdown_node", "arguments": "{\"node_id\":\"ctrl-mcp\"}" }
                                    }]
                                }
                            }]
                        }))
                    }
                    _ => {
                        assert!(msgs.iter().any(|m| m["role"] == "tool" && m["content"].as_str().unwrap_or("").contains("\"blocked\":true")));
                        Json(json!({
                            "id": "chatcmpl-3",
                            "object": "chat.completion",
                            "model": model,
                            "choices": [{
                                "index": 0,
                                "finish_reason": "stop",
                                "message": {
                                    "role": "assistant",
                                    "content": "Clúster sa i Simfonia Sobirana.flac indexada; apagada pendent d'aprovació."
                                }
                            }]
                        }))
                    }
                }
            }
        }),
    );
    let bolt_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bolt_addr = bolt_l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(bolt_l, bolt_app).await.unwrap();
    });

    // 3. Boot controller with auth_required=true and BitxuStore persistence
    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-mcp", "mcp.bitxu.home", None)
        .with_auth_required(true)
        .with_store(store.clone())
        .await
        .unwrap();
    let ctl_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_addr = ctl_l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(ctl_l, build_router(state)).await.unwrap();
    });
    let ctl = format!("http://{ctl_addr}");

    http.post(format!("{ctl}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaNet",
            "password": "secret",
            "controller_inventory": NodeInventory {
                node_id: "ctrl-mcp".into(),
                hostname: "ctrl-mcp".into(),
                role: NodeRole::Controller,
                arch: Arch::Arm64,
                cpu_cores: 8.0,
                ram_mb: 12288,
                disk_gb: 256.0,
                accelerators: vec![],
            }
        }))
        .send()
        .await
        .unwrap();
    let setup: Value = http
        .post(format!("{ctl}/api/setup/complete"))
        .json(&json!({
            "server_name": "Bitxu MCP Core",
            "local_domain": "mcp.bitxu.home",
            "admin_username": "eric",
            "admin_password": "secret-password-123"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let jwt = setup["token"].as_str().unwrap().to_string();

    // Activate NVIDIA BOLT preset pointing to our mock OpenAI server
    assert_eq!(
        http.post(format!("{ctl}/api/llm/providers/bolt-preset"))
            .bearer_auth(&jwt)
            .json(&json!({ "variant": "e4b", "endpoint": format!("http://{bolt_addr}") }))
            .send()
            .await
            .unwrap()
            .status(),
        reqwest::StatusCode::CREATED
    );

    // 4. Installing mediateca auto-registers mod-mediateca at McpRegistry immediately
    let med_raw = fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../dev/mock-module-repo/mediateca/v1.0.0/bitxu-module.json"),
    )
    .unwrap();
    let med_manifest: BitxuModuleManifest = serde_json::from_str(&med_raw).unwrap();
    assert_eq!(
        http.post(format!("{ctl}/api/modules/install"))
            .bearer_auth(&jwt)
            .json(&json!({ "manifest": med_manifest }))
            .send()
            .await
            .unwrap()
            .status(),
        reqwest::StatusCode::CREATED
    );

    let reg1: Value = http
        .get(format!("{ctl}/api/agent/mcp-registry"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let servers1 = reg1["servers"].as_array().unwrap();
    assert!(servers1.iter().any(|s| s["server_id"] == "bitxu-os-core" && s["tools"].as_array().unwrap().len() == 26));
    assert!(servers1.iter().any(|s| s["server_id"] == "mod-mediateca" && s["source"] == "paired_on_install"));

    // 5. Self-announce from the live module MCP server upgrades mod-mediateca via live tools/list discovery!
    let ann_resp: Value = http
        .post(format!("{ctl}/api/agent/mcp/announce"))
        .bearer_auth(&jwt)
        .json(&json!({
            "module_id": "mediateca",
            "name": "Mediateca Live MCP",
            "namespace": "mod-mediateca",
            "mcp_url": format!("http://{mod_addr}/mcp"),
            "health_tool": "mediateca_health"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(ann_resp["agent_acknowledged"], json!(true));
    assert_eq!(ann_resp["server"]["status"], json!("online"));
    assert_eq!(ann_resp["server"]["tools"].as_array().unwrap().len(), 2);

    // 6. Simulate pairing an additional brand-new MCP service before hardware deployment
    let sim_resp: Value = http
        .post(format!("{ctl}/api/agent/mcp/simulate-pair"))
        .bearer_auth(&jwt)
        .json(&json!({ "module_id": "domotica-sim", "name": "Domòtica Casa" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(sim_resp["server"]["server_id"], json!("mod-domotica-sim"));
    assert_eq!(sim_resp["server"]["status"], json!("simulated"));

    // 7. Run autonomous agent loop via BOLT: calls OS Core + Mediateca live MCP + blocks destructive shutdown!
    let run_resp: Value = http
        .post(format!("{ctl}/api/agent/run"))
        .bearer_auth(&jwt)
        .json(&json!({ "instruction": "Comprova salut, llista fitxers de mediateca i apaga el node" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(run_resp["mode"], json!("llm_tool_loop"));
    assert_eq!(run_resp["model"], json!("nemotron-3.5-bolt:e4b"));
    let trace = run_resp["tool_trace"].as_array().unwrap();
    assert!(trace.iter().any(|t| t["tool_name"] == "cluster_status" && t["status"] == "ok"));
    assert!(trace.iter().any(|t| t["tool_name"] == "list_media_items" && t["status"] == "ok"));
    assert!(trace.iter().any(|t| t["tool_name"] == "shutdown_node" && t["status"] == "pending_approval"));
    assert_eq!(run_resp["pending_approvals"].as_array().unwrap().len(), 1);

    // 8. Global autonomous diagnosis sweeps OS + live mod-mediateca + simulated mod-domotica-sim
    let diag: Value = http
        .post(format!("{ctl}/api/agent/diagnose"))
        .bearer_auth(&jwt)
        .json(&json!({}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(diag["status"], json!("healthy"));
    let checked = diag["module_mcps_checked"].as_array().unwrap();
    assert!(checked.iter().any(|c| c["server_id"] == "mod-mediateca" && c["status"] == "ok"));
    assert!(checked.iter().any(|c| c["server_id"] == "mod-domotica-sim" && c["status"] == "ok"));

    // 9. Persisted encrypted mcp_registry snapshot exists in BitxuStore
    assert!(store.get_encrypted_json("mcp_registry").await.unwrap().is_some());

    // 10. Uninstall mediateca removes mod-mediateca from agent registry automatically
    assert_eq!(
        http.delete(format!("{ctl}/api/modules/mediateca"))
            .bearer_auth(&jwt)
            .send()
            .await
            .unwrap()
            .status(),
        reqwest::StatusCode::OK
    );
    let reg2: Value = http
        .get(format!("{ctl}/api/agent/mcp-registry"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!reg2["servers"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["server_id"] == "mod-mediateca"));

    let _ = fs::remove_dir_all(&tmp);
}
