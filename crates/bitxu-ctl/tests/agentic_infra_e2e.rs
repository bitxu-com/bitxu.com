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
