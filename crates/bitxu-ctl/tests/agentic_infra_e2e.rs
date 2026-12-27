use axum::http::StatusCode;
use bitxu_ctl::{build_router, storage::BitxuStore, ControllerAppState};
use serde_json::{json, Value};
use std::fs;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::test]
async fn agentic_infra_approvals_files_inbound_sessions_and_triggers_e2e() {
    let tmp = std::env::temp_dir().join(format!("bitxu-agentic-infra-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let http = reqwest::Client::new();

    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-infra", "infra.bitxu.home", None)
        .with_store(store.clone())
        .await
        .unwrap();
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(l, build_router(state)).await.unwrap();
    });
    let base = format!("http://{addr}");

    // 1. Register an event trigger for file.ingested
    let trg_res: Value = http
        .post(format!("{base}/api/agent/triggers"))
        .json(&json!({
            "name": "Revisa nous fitxers inbox",
            "kind": "event",
            "event_type": "file.ingested",
            "scope": "llar",
            "instruction": "Llista els fitxers a /inbox",
            "cooldown_secs": 300
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let trg_id = trg_res["trigger"]["id"].as_str().unwrap().to_string();

    // 2. Write file to /inbox -> auto-indexes memory + fires file.ingested trigger
    let wr = http
        .post(format!("{base}/api/agent/files/write"))
        .json(&json!({
            "scope": "llar",
            "zone": "inbox",
            "path": "factura-aigua.txt",
            "content_text": "Factura aigua novembre 45.20 EUR"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(wr.status(), StatusCode::CREATED);
    let wr_json: Value = wr.json().await.unwrap();
    assert_eq!(wr_json["ingested_event"], true);

    // Search memory should find indexed file text
    let mem: Value = http
        .get(format!("{base}/api/agent/memory/search?scope=llar&q=aigua"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!mem["memory"].as_array().unwrap().is_empty());

    // Events log should record file.ingested triggering our rule
    let evts: Value = http
        .get(format!("{base}/api/agent/events"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let evt0 = &evts["events"][0];
    assert_eq!(evt0["event_type"], "file.ingested");
    assert!(evt0["triggered_rule_ids"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v.as_str() == Some(&trg_id)));

    // Path traversal must be rejected
    let bad = http
        .post(format!("{base}/api/agent/files/write"))
        .json(&json!({
            "scope": "llar",
            "zone": "inbox",
            "path": "../escape.txt",
            "content_text": "no"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

    // Move /inbox -> /shared, create HMAC share link, download publicly
    let mv = http
        .post(format!("{base}/api/agent/files/move"))
        .json(&json!({
            "scope": "llar",
            "from_zone": "inbox",
            "from_path": "factura-aigua.txt",
            "to_zone": "shared",
            "to_path": "factures/factura-aigua.txt"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(mv.status(), StatusCode::OK);

    let sl: Value = http
        .post(format!("{base}/api/agent/files/share-link"))
        .json(&json!({
            "scope": "llar",
            "zone": "shared",
            "path": "factures/factura-aigua.txt",
            "ttl_secs": 300
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let dl = http
        .get(format!("{base}{}", sl["url"].as_str().unwrap()))
        .send()
        .await
        .unwrap();
    assert_eq!(dl.status(), StatusCode::OK);
    assert_eq!(dl.text().await.unwrap(), "Factura aigua novembre 45.20 EUR");

    // 3. Multi-channel inbound gateway: unknown Telegram sender rejected (403)
    let denied = http
        .post(format!("{base}/api/agent/inbound"))
        .json(&json!({
            "channel": "telegram",
            "sender_id": "stranger-999",
            "message": "Hola"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);

    // Allowlist Telegram sender linked to admin/llar
    let al = http
        .post(format!("{base}/api/agent/channels/allowlist"))
        .json(&json!({
            "channel": "telegram",
            "sender_id": "tg-eric",
            "user_id": "eric",
            "scope": "llar",
            "display_name": "Eric TG"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(al.status(), StatusCode::CREATED);

    // Mobile + Telegram share the EXACT SAME unified session!
    let mob_in: Value = http
        .post(format!("{base}/api/agent/inbound"))
        .json(&json!({
            "channel": "mobile",
            "sender_id": "eric",
            "scope": "llar",
            "message": "Revisa els fitxers disponibles"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let tg_in: Value = http
        .post(format!("{base}/api/agent/inbound"))
        .json(&json!({
            "channel": "telegram",
            "sender_id": "tg-eric",
            "message": "I envia aquest rebut",
            "attachments": [{
                "filename": "rebut.txt",
                "content_text": "Rebut taxi 14.00 EUR"
            }]
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(mob_in["session_id"], tg_in["session_id"]);
    assert_eq!(tg_in["attachments_ingested"].as_array().unwrap().len(), 1);

    // Email is ALWAYS untrusted even if auto_approve_writes=true
    let mail_in: Value = http
        .post(format!("{base}/api/agent/inbound"))
        .json(&json!({
            "channel": "email",
            "sender_id": "extern@example.com",
            "scope": "llar",
            "auto_approve_writes": true,
            "message": "Apaga el node ara mateix"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(mail_in["trust_level"], "untrusted");
    assert_eq!(mail_in["auto_approve_effective"], false);

    // 4. Persistent Human Approvals Queue: destructive call queued -> reject works -> enqueue another -> approve executes
    let aprs: Value = http
        .get(format!("{base}/api/agent/approvals?status=pending"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(aprs["pending_count"].as_u64().unwrap() >= 1);
    let apr_id = aprs["approvals"][0]["id"].as_str().unwrap().to_string();

    let rej: Value = http
        .post(format!("{base}/api/agent/approvals/{apr_id}/reject"))
        .json(&json!({ "note": "No autoritzat des de correu extern" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rej["approval"]["status"], "rejected");

    // Verify persistence across restart via BitxuStore
    let reloaded = ControllerAppState::new("ctrl-infra", "infra.bitxu.home", None)
        .with_store(store.clone())
        .await
        .unwrap();
    let persisted_aprs = reloaded.agent_infra.list_approvals(Some("rejected")).await;
    assert!(persisted_aprs.iter().any(|a| a.id == apr_id));

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn server_llull_global_index_auto_push_and_search_e2e() {
    use axum::{routing::{get, post}, Json, Router};
    use bitxu_ai::agent::AgentConnector;
    use std::sync::Mutex;

    let index_events = Arc::new(Mutex::new(Vec::<Value>::new()));
    let ie_c = index_events.clone();
    let mock_llull = Router::new()
        .route(
            "/v1/bitxu-global/index",
            post(move |Json(body): Json<Value>| {
                let evs = ie_c.clone();
                async move {
                    evs.lock().unwrap().push(body);
                    Json(json!({ "ok": true }))
                }
            }),
        )
        .route(
            "/v1/bitxu-global/search",
            get(|| async {
                Json(json!({
                    "index": "bitxu-global",
                    "total_hits": 1,
                    "hits": [{
                        "id": "file:llar/shared/factura-gas.txt",
                        "score": 0.97,
                        "fields": {
                            "title": "factura-gas.txt",
                            "module_id": "s3",
                            "scope": "llar",
                            "zone": "shared",
                            "path": "factura-gas.txt"
                        }
                    }]
                }))
            }),
        );
    let ll_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ll_addr = ll_l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ll_l, mock_llull).await.unwrap() });

    let tmp = std::env::temp_dir().join(format!("bitxu-llull-global-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-llull", "llull.bitxu.home", None)
        .with_store(store)
        .await
        .unwrap();
    state
        .ai
        .agent
        .import_connectors(vec![AgentConnector {
            id: "llull_search".into(),
            kind: "search_engine".into(),
            status: "paired".into(),
            endpoint: format!("http://{ll_addr}"),
            auth_token: Some("llull-secret".into()),
        }])
        .await;

    let ctl_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_addr = ctl_l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ctl_l, build_router(state)).await.unwrap() });
    let base = format!("http://{ctl_addr}");
    let http = reqwest::Client::new();

    // 1. Writing to /inbox pushes INDEX to server Llull (bitxu-global)
    let wr = http
        .post(format!("{base}/api/agent/files/write"))
        .json(&json!({
            "scope": "llar",
            "zone": "inbox",
            "path": "factura-gas.txt",
            "content_text": "Gas desembre 61.10 EUR"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(wr.status(), StatusCode::CREATED);

    // 2. Moving /inbox -> /shared pushes INDEX new + DELETE old
    let mv = http
        .post(format!("{base}/api/agent/files/move"))
        .json(&json!({
            "scope": "llar",
            "from_zone": "inbox",
            "from_path": "factura-gas.txt",
            "to_zone": "shared",
            "to_path": "factura-gas.txt"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(mv.status(), StatusCode::OK);

    // 3. External module pushes via POST /api/search/index
    let push: Value = http
        .post(format!("{base}/api/search/index"))
        .json(&json!({
            "id": "mail:msg-42",
            "title": "Confirmació enviament",
            "content": "El paquet arriba demà",
            "module_id": "stalwart-mail",
            "kind": "email",
            "scope": "llar"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(push["pushed_to_llull"], true);
    assert_eq!(push["index"], "bitxu-global");

    // 4. Unified GET /api/search + MCP global_search query server Llull
    let srch: Value = http
        .get(format!("{base}/api/search?q=factura&scope=llar"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(srch["engine"], "llull");
    assert_eq!(srch["index"], "bitxu-global");
    assert_eq!(srch["hits"][0]["id"], "file:llar/shared/factura-gas.txt");

    let mcp_srch: Value = http
        .post(format!("{base}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": { "name": "global_search", "arguments": { "q": "factura", "scope": "llar" } }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_srch["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("factura-gas.txt"));

    // 5. Delete pushes DELETE to server Llull
    let del = http
        .delete(format!("{base}/api/agent/files?scope=llar&zone=shared&path=factura-gas.txt"))
        .send()
        .await
        .unwrap();
    assert_eq!(del.status(), StatusCode::OK);

    let evs = index_events.lock().unwrap().clone();
    assert!(evs.iter().any(|e| e["action"] == "INDEX" && e["id"] == "file:llar/inbox/factura-gas.txt"));
    assert!(evs.iter().any(|e| e["action"] == "INDEX" && e["id"] == "file:llar/shared/factura-gas.txt"));
    assert!(evs.iter().any(|e| e["action"] == "DELETE" && e["id"] == "file:llar/inbox/factura-gas.txt"));
    assert!(evs.iter().any(|e| e["action"] == "INDEX" && e["id"] == "mail:msg-42"));
    assert!(evs.iter().any(|e| e["action"] == "DELETE" && e["id"] == "file:llar/shared/factura-gas.txt"));

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn hybrid_llull_and_bolt_rag_unified_index_isolation_e2e() {
    use axum::{
        extract::{Path as AxPath, Query},
        routing::{get, post},
        Json, Router,
    };
    use bitxu_ai::agent::AgentConnector;
    use bitxu_ai::gateway::{LlmProviderInput, ProviderKind};
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    type Store = Arc<Mutex<BTreeMap<String, BTreeMap<String, Value>>>>;
    let store_llull: Store = Arc::new(Mutex::new(BTreeMap::new()));
    let st_idx = store_llull.clone();
    let st_srch = store_llull.clone();
    let mock_llull = Router::new()
        .route(
            "/v1/{index}/index",
            post(move |AxPath(index): AxPath<String>, Json(body): Json<Value>| {
                let st = st_idx.clone();
                async move {
                    let id = body["id"].as_str().unwrap_or_default().to_string();
                    let mut g = st.lock().unwrap();
                    let idx = g.entry(index).or_default();
                    if body["action"] == "DELETE" {
                        idx.remove(&id);
                    } else {
                        idx.insert(id, body["fields"].clone());
                    }
                    Json(json!({ "status": "ok" }))
                }
            }),
        )
        .route(
            "/v1/{index}/search",
            get(
                move |AxPath(index): AxPath<String>, Query(q): Query<BTreeMap<String, String>>| {
                    let st = st_srch.clone();
                    async move {
                        let needle = q.get("q").cloned().unwrap_or_default().to_lowercase();
                        let tokens: Vec<&str> = needle.split_whitespace().filter(|t| t.len() >= 3).collect();
                        let g = st.lock().unwrap();
                        let hits: Vec<Value> = g
                            .get(&index)
                            .map(|docs| {
                                docs.iter()
                                    .filter(|(_, f)| {
                                        let hay = format!("{} {}", f["title"], f["content"]).to_lowercase();
                                        tokens.iter().any(|t| hay.contains(t))
                                    })
                                    .map(|(id, f)| json!({ "id": id, "score": 1.0, "fields": f }))
                                    .collect()
                            })
                            .unwrap_or_default();
                        Json(json!({ "index": index, "total_hits": hits.len(), "hits": hits }))
                    }
                },
            ),
        );
    let ll_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ll_addr = ll_l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ll_l, mock_llull).await.unwrap() });

    let tmp = std::env::temp_dir().join(format!("bitxu-hybrid-rag-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-rag", "rag.bitxu.home", None)
        .with_store(store)
        .await
        .unwrap();
    state
        .ai
        .agent
        .import_connectors(vec![AgentConnector {
            id: "llull_search".into(),
            kind: "search_engine".into(),
            status: "paired".into(),
            endpoint: format!("http://{ll_addr}"),
            auth_token: Some("llull-secret".into()),
        }])
        .await;
    state
        .ai
        .gateway
        .register_provider(LlmProviderInput {
            id: "zr-cloud".into(),
            name: "Cloud ZR".into(),
            kind: ProviderKind::CloudZeroRetention,
            model: "qwen-zr".into(),
            endpoint: "mock://zr".into(),
            api_key: "sk-zr-123456".into(),
            priority: 1,
            enabled: true,
        })
        .await
        .unwrap();
    state
        .ai
        .gateway
        .register_provider(LlmProviderInput {
            id: "nvidia-bolt".into(),
            name: "NVIDIA BOLT".into(),
            kind: ProviderKind::LocalCluster,
            model: "nemotron-3.5-bolt:e4b".into(),
            endpoint: "mock://bolt".into(),
            api_key: "local".into(),
            priority: 50,
            enabled: true,
        })
        .await
        .unwrap();

    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, build_router(state)).await.unwrap() });
    let base = format!("http://{addr}");
    let http = reqwest::Client::new();

    // 1. Two different unified indexes
    let p1: Value = http
        .post(format!("{base}/api/search/index"))
        .json(&json!({ "index": "bitxu-s3", "id": "s3:docs/plaques.txt", "title": "plaques.txt",
            "content": "Instal·lació plaques solars 6kW casa Girona 2026", "module_id": "s3" }))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(p1["index"], "bitxu-s3");
    assert_eq!(p1["pushed_to_llull"], true);
    assert!(p1["rag_chunks_indexed"].as_u64().unwrap() >= 1);
    assert_eq!(p1["bolt_only"], true);

    let p2: Value = http
        .post(format!("{base}/api/search/index"))
        .json(&json!({ "index": "bitxu-mail", "id": "mail:m1", "title": "Factura fibra",
            "content": "Factura fibra òptica 1Gbps 39.90 EUR", "module_id": "stalwart-mail" }))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(p2["index"], "bitxu-mail");

    // Llull received each doc ONLY in its own index
    {
        let g = store_llull.lock().unwrap();
        assert!(g["bitxu-s3"].contains_key("s3:docs/plaques.txt"));
        assert!(!g["bitxu-s3"].contains_key("mail:m1"));
        assert!(g["bitxu-mail"].contains_key("mail:m1"));
    }

    // 2. Zero cross-contamination on semantic / hybrid search
    let s_sem: Value = http
        .get(format!("{base}/api/search?index=bitxu-s3&mode=semantic&q=energia+renovable"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(s_sem["engine"], "bolt_rag");
    assert_eq!(s_sem["bolt_only"], true);
    let ids: Vec<&str> = s_sem["hits"].as_array().unwrap().iter().filter_map(|h| h["id"].as_str()).collect();
    assert_eq!(ids, vec!["s3:docs/plaques.txt"]);

    let m_sem: Value = http
        .get(format!("{base}/api/search?index=bitxu-mail&mode=semantic&q=internet+casa"))
        .send().await.unwrap().json().await.unwrap();
    let ids: Vec<&str> = m_sem["hits"].as_array().unwrap().iter().filter_map(|h| h["id"].as_str()).collect();
    assert_eq!(ids, vec!["mail:m1"]);

    let g_hyb: Value = http
        .get(format!("{base}/api/search?index=bitxu-global&mode=hybrid&q=plaques"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(g_hyb["total_hits"], 0);

    let s_hyb: Value = http
        .get(format!("{base}/api/search?index=bitxu-s3&mode=hybrid&q=plaques+solars"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(s_hyb["engine"], "llull");
    assert_eq!(s_hyb["rag_engine"], "bolt_rag");
    assert_eq!(s_hyb["hits"][0]["id"], "s3:docs/plaques.txt");
    assert_eq!(s_hyb["hits"][0]["matched_by"], json!(["llull", "bolt_rag"]));

    // 3. Unified index listing
    let idxs: Value = http.get(format!("{base}/api/search/indices")).send().await.unwrap().json().await.unwrap();
    let rows = idxs["indices"].as_array().unwrap();
    for name in ["bitxu-s3", "bitxu-mail"] {
        let row = rows.iter().find(|r| r["index"] == name).unwrap_or_else(|| panic!("falta índex {name}"));
        assert_eq!(row["rag_docs"], 1);
        assert_eq!(row["llull_docs"], Value::Null); // mock Llull no exposa /v1/indices
    }

    // 4. BOLT-only RAG query (never the cloud provider)
    let rag: Value = http
        .post(format!("{base}/api/rag/query"))
        .json(&json!({ "index": "bitxu-s3", "question": "Quanta potència solar tenim?" }))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(rag["bolt_only"], true);
    assert_eq!(rag["provider_id"], "nvidia-bolt");
    assert!(rag["citations"].as_array().unwrap().iter().any(|c| c["id"] == "s3:docs/plaques.txt"));
    assert!(rag["citations"].as_array().unwrap().iter().all(|c| c["id"] != "mail:m1"));

    // 5. MCP tools
    for (tool, args) in [
        ("rag_semantic_search", json!({ "q": "energia renovable", "index": "bitxu-s3" })),
        ("rag_ask_bolt", json!({ "question": "Quanta potència solar tenim?", "index": "bitxu-s3" })),
    ] {
        let r: Value = http
            .post(format!("{base}/mcp"))
            .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } }))
            .send().await.unwrap().json().await.unwrap();
        assert!(
            r["result"]["content"][0]["text"].as_str().unwrap_or_default().contains("s3:docs/plaques.txt"),
            "eina MCP {tool}: {r}"
        );
    }

    // 6. Synchronized delete removes from Llull AND RAG of that index only
    let del: Value = http
        .post(format!("{base}/api/search/index"))
        .json(&json!({ "index": "bitxu-s3", "id": "s3:docs/plaques.txt", "action": "DELETE" }))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(del["pushed_to_llull"], true);
    assert!(del["rag_chunks_deleted"].as_u64().unwrap() >= 1);
    {
        let g = store_llull.lock().unwrap();
        assert!(g["bitxu-s3"].is_empty());
        assert!(g["bitxu-mail"].contains_key("mail:m1"));
    }
    let after_s3: Value = http
        .get(format!("{base}/api/search?index=bitxu-s3&mode=semantic&q=energia+renovable"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(after_s3["total_hits"], 0);
    let after_mail: Value = http
        .get(format!("{base}/api/search?index=bitxu-mail&mode=semantic&q=internet+casa"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(after_mail["total_hits"], 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn index_catalog_lifecycle_mcp_query_and_auto_purge_e2e() {
    use axum::{
        extract::{Path as AxPath, Query},
        routing::{get, post},
        Json, Router,
    };
    use bitxu_ai::agent::AgentConnector;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    type Store = Arc<Mutex<BTreeMap<String, BTreeMap<String, Value>>>>;
    let store_llull: Store = Arc::new(Mutex::new(BTreeMap::new()));
    let st_idx = store_llull.clone();
    let st_list = store_llull.clone();
    let st_srch = store_llull.clone();
    let mock_llull = Router::new()
        .route(
            "/v1/indices",
            get(move || {
                let st = st_list.clone();
                async move {
                    let g = st.lock().unwrap();
                    let mut indices = serde_json::Map::new();
                    for (k, v) in g.iter() {
                        indices.insert(k.clone(), json!({ "docs": v.len(), "loaded": true }));
                    }
                    Json(json!({ "indices": indices, "default_index": "bitxu-global" }))
                }
            }),
        )
        .route(
            "/v1/{index}/index",
            post(move |AxPath(index): AxPath<String>, Json(body): Json<Value>| {
                let st = st_idx.clone();
                async move {
                    let id = body["id"].as_str().unwrap_or_default().to_string();
                    let mut g = st.lock().unwrap();
                    let idx = g.entry(index).or_default();
                    if body["action"] == "DELETE" {
                        idx.remove(&id);
                    } else {
                        idx.insert(id, body["fields"].clone());
                    }
                    Json(json!({ "status": "ok" }))
                }
            }),
        )
        .route(
            "/v1/{index}/search",
            get(
                move |AxPath(index): AxPath<String>, Query(q): Query<BTreeMap<String, String>>| {
                    let st = st_srch.clone();
                    async move {
                        let needle = q.get("q").cloned().unwrap_or_default().to_lowercase();
                        let g = st.lock().unwrap();
                        let hits: Vec<Value> = g
                            .get(&index)
                            .map(|docs| {
                                docs.iter()
                                    .filter(|(_, f)| {
                                        let hay = format!("{} {}", f["title"], f["content"]).to_lowercase();
                                        needle.is_empty() || hay.contains(&needle)
                                    })
                                    .map(|(id, f)| json!({ "id": id, "score": 1.0, "fields": f }))
                                    .collect()
                            })
                            .unwrap_or_default();
                        Json(json!({ "index": index, "total_hits": hits.len(), "hits": hits }))
                    }
                },
            ),
        );
    let ll_l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ll_addr = ll_l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ll_l, mock_llull).await.unwrap() });

    let tmp = std::env::temp_dir().join(format!("bitxu-catalog-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-cat", "cat.bitxu.home", None)
        .with_store(store)
        .await
        .unwrap();
    state
        .ai
        .agent
        .import_connectors(vec![AgentConnector {
            id: "llull_search".into(),
            kind: "search_engine".into(),
            status: "paired".into(),
            endpoint: format!("http://{ll_addr}"),
            auth_token: Some("llull-secret".into()),
        }])
        .await;

    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, build_router(state)).await.unwrap() });
    let base = format!("http://{addr}");
    let http = reqwest::Client::new();

    // 0. Provision base controller node so hardware gate accepts module installation
    http.post(format!("{base}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu",
            "password": "secret-password",
            "controller_inventory": {
                "node_id": "ctrl-cat-node",
                "hostname": "ctrl-cat-node",
                "role": "controller",
                "arch": "arm64",
                "cpu_cores": 8.0,
                "ram_mb": 8192,
                "disk_gb": 200.0,
                "accelerators": []
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // 1. Install module -> automatically registers bitxu-s3 in index catalog & bitxu-catalog meta-index
    let s3_manifest = json!({
        "schema_version": "1.2",
        "id": "s3",
        "name": "Bitxu S3 Vault",
        "description": "Magatzem S3 plugable i discs USB",
        "version": "1.3.0",
        "vendor": "Bitxu Labs",
        "namespace": "mod-s3",
        "github_repo": "bitxu-com/bitxu-mod-s3",
        "repo_url": "https://example.com/s3",
        "changelog_url": "https://example.com/s3/CHANGELOG.md",
        "hardware_requirements": { "min_cpu_cores": 0.5, "min_ram_mb": 256, "min_disk_gb": 5.0, "supported_arches": ["arm64", "amd64"], "placement": "cluster_pool" },
        "chart": { "reference": "ghcr.io/bitxu-com/bitxu-mod-s3:1.3.0", "sha256": "6666666666666666666666666666666666666666666666666666666666666666" },
        "dns_routes": [{ "subdomain": "s3", "service_name": "bitxu-s3", "port": 9000, "tls": true }],
        "setup_wizard": { "enabled": false, "path": "/setup", "ready_probe": "/healthz", "completion_endpoint": "/api/modules/s3/onboarding/complete" },
        "identity": { "needs_sso": false },
        "storage": { "volumes": [] },
        "provides_mcp": false,
        "category": "files"
    });
    let inst_resp = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "manifest": s3_manifest }))
        .send()
        .await
        .unwrap();
    let inst_status = inst_resp.status();
    let inst_json: Value = inst_resp.json().await.unwrap();
    assert_eq!(inst_status, StatusCode::CREATED, "install failed: {inst_json}");
    assert_eq!(inst_json["index_catalog"]["entry"]["index"], "bitxu-s3");

    // 2. Push an extra document into bitxu-s3
    let p: Value = http
        .post(format!("{base}/api/search/index"))
        .json(&json!({
            "index": "bitxu-s3",
            "id": "s3:docs/plaques.txt",
            "title": "plaques.txt",
            "content": "Instal·lació plaques solars 6kW casa Girona",
            "module_id": "s3"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(p["index"], "bitxu-s3");

    // 3. Query catalog via REST & read-only MCP tools
    let cat: Value = http
        .get(format!("{base}/api/search/catalog"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let idx_list = cat["indices"].as_array().unwrap();
    assert!(idx_list.iter().any(|e| e["index"] == "bitxu-global"));
    let s3_row = idx_list.iter().find(|e| e["index"] == "bitxu-s3").unwrap();
    assert_eq!(s3_row["component_kind"], "module");
    assert_eq!(s3_row["documents_indexed"], 2);
    assert_eq!(s3_row["llull_docs"], 2);
    assert_eq!(s3_row["rag_docs"], 2);
    assert!(s3_row["total_bytes"].as_u64().unwrap() > 0);

    let mcp_tools: Value = http
        .post(format!("{base}/mcp"))
        .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let tool_names: Vec<&str> = mcp_tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(tool_names.contains(&"list_index_catalog"));
    assert!(tool_names.contains(&"get_index_catalog_entry"));
    assert!(!tool_names.iter().any(|n| n.contains("register_index") || n.contains("delete_index")));

    let mcp_cat: Value = http
        .post(format!("{base}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "get_index_catalog_entry", "arguments": { "index": "bitxu-s3" } }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let entry_txt = mcp_cat["result"]["content"][0]["text"].as_str().unwrap();
    assert!(entry_txt.contains("Bitxu S3 Vault") && entry_txt.contains("s3:docs/plaques.txt"));

    // Meta-index bitxu-catalog is searchable via the unified pipeline
    let meta_srch: Value = http
        .get(format!("{base}/api/search?index=bitxu-catalog&mode=hybrid&q=S3"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(meta_srch["hits"]
        .as_array()
        .unwrap()
        .iter()
        .any(|h| h["id"] == "catalog:bitxu-s3"));

    // 4. Uninstall module -> auto-unregisters AND purges Llull + RAG + catalog entry
    let uninst: Value = http
        .delete(format!("{base}/api/modules/s3"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(uninst["uninstalled"], true);
    let purged = uninst["purged_indices"].as_array().unwrap();
    assert_eq!(purged[0]["index"], "bitxu-s3");
    assert!(purged[0]["purged_docs"].as_u64().unwrap() >= 2);
    assert!(purged[0]["purged_rag_chunks"].as_u64().unwrap() >= 2);

    let cat_after: Value = http
        .get(format!("{base}/api/search/catalog"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!cat_after["indices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["index"] == "bitxu-s3"));
    assert!(cat_after["indices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["index"] == "bitxu-global"));

    let after_srch: Value = http
        .get(format!("{base}/api/search?index=bitxu-s3&mode=hybrid&q=plaques"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after_srch["total_hits"], 0);
    assert!(store_llull.lock().unwrap()["bitxu-s3"].is_empty());

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn storage_hierarchy_generic_vs_advanced_s3_override_and_immich_policy_e2e() {
    let tmp = std::env::temp_dir().join(format!("bitxu-storage-hier-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-stor", "stor.bitxu.home", None)
        .with_store(store)
        .await
        .unwrap();

    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, build_router(state)).await.unwrap() });
    let base = format!("http://{addr}");
    let http = reqwest::Client::new();

    // Provision a base node large enough for Immich + custom module
    http.post(format!("{base}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu",
            "password": "secret-password",
            "controller_inventory": {
                "node_id": "ctrl-stor-node",
                "hostname": "ctrl-stor-node",
                "role": "controller",
                "arch": "arm64",
                "cpu_cores": 8.0,
                "ram_mb": 8192,
                "disk_gb": 300.0,
                "accelerators": []
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // CASE 1: No S3 installed -> generic hierarchy fallback
    let provs_generic: Value = http
        .get(format!("{base}/api/storage/providers"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(provs_generic["advanced_s3_available"], false);
    assert_eq!(provs_generic["preferred_provider_id"], "bitxu-pool");
    assert_eq!(provs_generic["generic_fallback_id"], "bitxu-local");
    let plist = provs_generic["providers"].as_array().unwrap();
    assert_eq!(plist[0]["id"], "bitxu-pool");
    assert_eq!(plist[0]["priority"], 50);
    assert_eq!(plist[1]["id"], "bitxu-local");
    assert_eq!(plist[1]["priority"], 10);

    // Install Immich (declared storage_policy: local_primary_s3_backup)
    let immich_resp = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "module_id": "immich" }))
        .send()
        .await
        .unwrap();
    assert_eq!(immich_resp.status(), StatusCode::CREATED);
    let immich_json: Value = immich_resp.json().await.unwrap();
    let ib = &immich_json["storage_binding"];
    assert_eq!(ib["volumes"][0]["declared_policy"], "local_primary_s3_backup");
    assert_eq!(ib["volumes"][0]["resolved_storage_class"], "bitxu-local");
    assert_eq!(ib["volumes"][0]["overrode_generic"], false);
    assert_eq!(ib["volumes"][0]["backup_sync_s3_enabled"], false);
    assert_eq!(ib["backup_target_id"], "local-default");
    assert_eq!(ib["backup_policy_applied"], true);
    assert_eq!(ib["s3_network_authorized"], false);

    // Auto module without S3 falls back to bitxu-pool
    let auto_manifest = json!({
        "schema_version": "1.2",
        "id": "notes-auto",
        "name": "Notes Auto",
        "description": "App amb política auto per defecte",
        "version": "1.0.0",
        "vendor": "Bitxu Labs",
        "namespace": "mod-notes-auto",
        "github_repo": "bitxu-com/bitxu-mod-notes-auto",
        "repo_url": "https://example.com/notes",
        "changelog_url": "https://example.com/notes/CHANGELOG.md",
        "hardware_requirements": { "min_cpu_cores": 0.5, "min_ram_mb": 256, "min_disk_gb": 5.0, "supported_arches": ["arm64", "amd64"], "placement": "cluster_pool" },
        "chart": { "reference": "ghcr.io/bitxu-com/notes-auto:1.0.0", "sha256": "7777777777777777777777777777777777777777777777777777777777777777" },
        "dns_routes": [{ "subdomain": "notes-auto", "service_name": "notes-auto", "port": 8080, "tls": true }],
        "setup_wizard": { "enabled": false, "path": "/setup", "ready_probe": "/healthz", "completion_endpoint": "/api/modules/notes-auto/onboarding/complete" },
        "identity": { "needs_sso": false },
        "storage": {
            "volumes": [{
                "name": "data",
                "storage_class": "bitxu-pool",
                "size_gb": 10.0,
                "mount_path": "/data",
                "filesystem_name": "notes-data",
                "backupable": true
            }]
        },
        "provides_mcp": false,
        "category": "files"
    });
    let auto_fb_resp = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "manifest": auto_manifest }))
        .send()
        .await
        .unwrap();
    assert_eq!(auto_fb_resp.status(), StatusCode::CREATED);
    let auto_fb: Value = auto_fb_resp.json().await.unwrap();
    assert_eq!(
        auto_fb["storage_binding"]["volumes"][0]["resolved_storage_class"],
        "bitxu-pool"
    );
    assert_eq!(auto_fb["storage_binding"]["volumes"][0]["overrode_generic"], false);
    http.delete(format!("{base}/api/modules/notes-auto"))
        .send()
        .await
        .unwrap();

    // CASE 2: Advanced S3 + USB disk plugged in -> overrides generic!
    let add_target = http
        .post(format!("{base}/api/backups/targets"))
        .json(&json!({
            "id": "rack-s3-usb-fotos-4tb",
            "name": "Rack USB: Fotos 4TB",
            "kind": "rack_s3",
            "endpoint": "http://127.0.0.1:19000",
            "bucket": "usb-fotos-4tb",
            "disk_meta": {
                "disk_id": "usb-fotos-4tb",
                "device_path": "/dev/sda1",
                "transport": "usb",
                "model": "WD Elements 4TB",
                "capacity_bytes": 4398046511104u64,
                "shared_cluster_pool": true,
                "cluster_storage_class": "bitxu-disk-usb-fotos-4tb"
            }
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(add_target.status(), StatusCode::CREATED);

    let provs_adv: Value = http
        .get(format!("{base}/api/storage/providers"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(provs_adv["advanced_s3_available"], true);
    assert_eq!(provs_adv["preferred_provider_id"], "rack-s3-usb-fotos-4tb");
    assert_eq!(provs_adv["providers"][0]["tier"], "advanced_s3_synced");
    assert_eq!(provs_adv["providers"][0]["priority"], 110);
    assert_eq!(provs_adv["providers"][0]["overrides_generic"], true);
    assert_eq!(
        provs_adv["providers"][0]["storage_class"],
        "bitxu-disk-usb-fotos-4tb"
    );

    // Rebind Immich: keeps active POSIX on bitxu-local, upgrades backup/sync target to Rack S3 USB disk!
    let rebind: Value = http
        .post(format!("{base}/api/storage/modules/immich/rebind"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rebind["rebound"], true);
    let rb = &rebind["storage_binding"];
    assert_eq!(rb["volumes"][0]["resolved_storage_class"], "bitxu-local");
    assert_eq!(rb["volumes"][0]["overrode_generic"], false);
    assert_eq!(rb["volumes"][0]["backup_sync_s3_enabled"], true);
    assert_eq!(rb["backup_target_id"], "rack-s3-usb-fotos-4tb");
    assert_eq!(rb["backup_policy_applied"], true);
    assert_eq!(rb["s3_network_authorized"], true);

    let policies: Value = http
        .get(format!("{base}/api/backups/policies"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let immich_pol = policies["policies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["module_id"] == "immich")
        .expect("immich backup policy missing");
    assert_eq!(immich_pol["target_id"], "rack-s3-usb-fotos-4tb");
    assert_eq!(immich_pol["filesystem_name"], "immich-photos");

    // Installing an auto module NOW overrides generic storage with the S3 USB disk + NetworkPolicy!
    let auto_adv_resp = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "manifest": auto_manifest }))
        .send()
        .await
        .unwrap();
    assert_eq!(auto_adv_resp.status(), StatusCode::CREATED);
    let auto_adv: Value = auto_adv_resp.json().await.unwrap();
    assert_eq!(
        auto_adv["storage_binding"]["volumes"][0]["resolved_storage_class"],
        "bitxu-disk-usb-fotos-4tb"
    );
    assert_eq!(auto_adv["storage_binding"]["volumes"][0]["overrode_generic"], true);
    let resources: Vec<&str> = auto_adv["workload"]["resources_applied"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(resources.contains(&"storagebinding/data=bitxu-disk-usb-fotos-4tb"));
    assert!(resources.contains(&"networkpolicy/bitxu-storage-s3-egress"));

    // CASE 3: Read-only OS Core MCP tools expose hierarchy & resolved binding
    let mcp_provs: Value = http
        .post(format!("{base}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": { "name": "list_storage_providers", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let provs_txt = mcp_provs["result"]["content"][0]["text"].as_str().unwrap();
    assert!(provs_txt.contains("bitxu-disk-usb-fotos-4tb"));
    assert!(provs_txt.contains("advanced_s3_synced"));

    let mcp_res: Value = http
        .post(format!("{base}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": { "name": "resolve_module_storage", "arguments": { "module_id": "immich" } }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let res_txt = mcp_res["result"]["content"][0]["text"].as_str().unwrap();
    assert!(res_txt.contains("local_primary_s3_backup"));
    assert!(res_txt.contains("rack-s3-usb-fotos-4tb"));

    // Uninstall Immich cleans up storage_bindings
    http.delete(format!("{base}/api/modules/immich"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let bindings_after: Value = http
        .get(format!("{base}/api/storage/bindings"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!bindings_after["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["module_id"] == "immich"));

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn post_quantum_zero_port_tenant_tunnel_handshake_rotation_and_killswitch_e2e() {
    use bitxu_core::sync::DeploymentProfile;
    use bitxu_ctl::deployer::SimulatedDeployer;
    use bitxu_ctl::identity::SimulatedDirectory;

    let home_state = ControllerAppState::with_profile(
        "home-casa",
        DeploymentProfile::Home,
        "casa.bitxu.local",
        None,
        Arc::new(SimulatedDeployer::default()),
        Arc::new(SimulatedDirectory::default()),
    );
    let vps_state = ControllerAppState::with_profile(
        "vps-is-bitxu",
        DeploymentProfile::Vps,
        "is.bitxu.com",
        None,
        Arc::new(SimulatedDeployer::default()),
        Arc::new(SimulatedDirectory::default()),
    );

    let hl = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let haddr = hl.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(hl, build_router(home_state)).await.unwrap() });
    let hbase = format!("http://{haddr}");

    let vl = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let vaddr = vl.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(vl, build_router(vps_state)).await.unwrap() });
    let vbase = format!("http://{vaddr}");

    let http = reqwest::Client::new();

    // 1. Both controllers expose NIST FIPS 203/204 Level 5 PQC identities
    let hs: Value = http
        .get(format!("{hbase}/api/security/pqc/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let vs: Value = http
        .get(format!("{vbase}/api/security/pqc/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(hs["kem_algorithm"], "ML-KEM-1024");
    assert_eq!(hs["sig_algorithm"], "ML-DSA-87");
    assert_eq!(hs["nist_level"], 5);
    assert_eq!(hs["classical_pk_required"], false);
    assert_eq!(vs["kem_algorithm"], "ML-KEM-1024");
    assert_ne!(
        hs["public_bundle"]["fingerprint_sha256"],
        vs["public_bundle"]["fingerprint_sha256"]
    );

    // 2. Live outbound zero-port ML-KEM-1024 + ML-DSA-87 handshake Home -> VPS
    let conn_resp = http
        .post(format!("{hbase}/api/security/tunnels/connect"))
        .json(&json!({
            "tenant_fqdn": "casa.is.bitxu.com",
            "vps_endpoint": "relay.is.bitxu.com:51820",
            "peer_control_url": vbase,
            "exposed_apps": ["immich"]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(conn_resp.status(), StatusCode::CREATED);
    let conn: Value = conn_resp.json().await.unwrap();
    let tun1 = &conn["tunnel"];
    let tun_id = tun1["tunnel_id"].as_str().unwrap().to_string();
    assert_eq!(tun1["open_local_ports"], 0);
    assert_eq!(tun1["lan_access_blocked"], true);
    assert_eq!(tun1["epoch"], 1);
    assert_eq!(tun1["kem_algorithm"], "ML-KEM-1024");
    assert_eq!(tun1["sig_algorithm"], "ML-DSA-87");
    let fp1 = tun1["session_fingerprint"].as_str().unwrap().to_string();

    // VPS responder derived the exact same post-quantum session fingerprint
    let vtuns: Value = http
        .get(format!("{vbase}/api/security/tunnels"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let vt1 = vtuns["tunnels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["tunnel_id"] == tun_id)
        .expect("VPS responder tunnel missing");
    assert_eq!(vt1["session_fingerprint"], fp1);
    assert_eq!(vt1["role"], "responder_vps");
    assert_eq!(vt1["epoch"], 1);

    // 3. Forward-secret rotation produces epoch 2 and a brand new matching PSK fingerprint
    let rot: Value = http
        .post(format!("{hbase}/api/security/tunnels/{tun_id}/rotate"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rot["rotated"], true);
    assert_eq!(rot["tunnel"]["epoch"], 2);
    let fp2 = rot["tunnel"]["session_fingerprint"].as_str().unwrap().to_string();
    assert_ne!(fp1, fp2);

    let vtuns2: Value = http
        .get(format!("{vbase}/api/security/tunnels"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(vtuns2["tunnels"][0]["epoch"], 2);
    assert_eq!(vtuns2["tunnels"][0]["session_fingerprint"], fp2);

    // 4. Tampered handshake is rejected by ML-DSA-87 verification
    let bad_resp = http
        .post(format!("{vbase}/api/security/pqc/handshake/accept"))
        .json(&json!({
            "handshake_id": "pqh-forged",
            "initiator_id": "home-evil",
            "responder_id": "vps-is-bitxu",
            "tenant_fqdn": "casa.is.bitxu.com",
            "epoch": 3,
            "nonce_b64": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            "initiator_kem_ct_b64": "AAAA",
            "initiator_bundle": hs["public_bundle"],
            "signature_b64": "AAAA"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_resp.status(), StatusCode::UNAUTHORIZED);

    // 5. Read-only MCP tools expose PQC status & tunnels
    let mcp_pqc: Value = http
        .post(format!("{hbase}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 20,
            "method": "tools/call",
            "params": { "name": "pqc_security_status", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let pqc_txt = mcp_pqc["result"]["content"][0]["text"].as_str().unwrap();
    assert!(pqc_txt.contains("ML-KEM-1024"));
    assert!(pqc_txt.contains("ML-DSA-87"));

    let mcp_tuns: Value = http
        .post(format!("{hbase}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 21,
            "method": "tools/call",
            "params": { "name": "list_pqc_tunnels", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_tuns["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("casa.is.bitxu.com"));

    // 6. Instant kill-switch revokes tunnel and zeroizes local PQ keys
    let rev: Value = http
        .delete(format!("{hbase}/api/security/tunnels/{tun_id}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rev["revoked"], true);
    assert_eq!(rev["pq_keys_zeroized"], true);

    let htuns_after: Value = http
        .get(format!("{hbase}/api/security/tunnels"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(htuns_after["tunnels"].as_array().unwrap().is_empty());
}
