use axum::http::StatusCode;
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::sync::DeploymentProfile;
use bitxu_ctl::deployer::SimulatedDeployer;
use bitxu_ctl::identity::IdentityDirectory;
use bitxu_ctl::storage::{BitxuStore, SqliteIdentityDirectory};
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::test]
async fn sqlite_persistence_encrypted_secrets_jwt_auth_and_local_ca_work_end_to_end() {
    let temp_dir = std::env::temp_dir().join(format!("bitxu-persist-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();
    let db_path = temp_dir.join("bitxu.db");
    let cert_dir = temp_dir.join("certs");

    // 1. Boot first instance with SQLite + AES-GCM secret vault + Auth Required + Local CA
    let store1 = Arc::new(BitxuStore::open(&db_path).unwrap());
    let dir1: Arc<dyn IdentityDirectory> =
        Arc::new(SqliteIdentityDirectory::new(store1.clone()).unwrap());
    let state1 = ControllerAppState::with_profile(
        "orange-pi-persist",
        DeploymentProfile::Home,
        "casa.bitxu.home",
        None,
        Arc::new(SimulatedDeployer::default()),
        dir1,
    )
    .with_tls_dir(Some(&cert_dir))
    .unwrap()
    .with_auth_required(true)
    .with_store(store1)
    .await
    .unwrap();

    let l1 = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url1 = format!("http://{}", l1.local_addr().unwrap());
    let srv1 = tokio::spawn(async move {
        let _ = axum::serve(l1, build_router(state1)).await;
    });

    let http = reqwest::Client::new();

    // Protected route blocked with 401 before login
    let unauth = http
        .get(format!("{url1}/api/cluster/status"))
        .send()
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // Public TLS CA endpoint works and returns PEM cert
    let ca_pem = http
        .get(format!("{url1}/api/tls/ca.crt"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(ca_pem.contains("-----BEGIN CERTIFICATE-----"));
    let tls_status: Value = http
        .get(format!("{url1}/api/tls/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(tls_status["fingerprint_sha256"].as_str().unwrap().len(), 64);

    // Onboarding Wi-Fi + complete setup creates admin user and returns JWT
    let wifi = http
        .post(format!("{url1}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "BitxuCasa-5G",
            "password": "secret",
            "claim_token": "claim-persist-1",
            "controller_inventory": NodeInventory {
                node_id: "orange-pi-persist".into(),
                hostname: "orange-pi-persist".into(),
                role: NodeRole::Controller,
                arch: Arch::Arm64,
                cpu_cores: 8.0,
                ram_mb: 4096,
                disk_gb: 64.0,
                accelerators: vec![],
            }
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(wifi.status(), StatusCode::OK);

    let setup: Value = http
        .post(format!("{url1}/api/setup/complete"))
        .json(&json!({
            "claim_token": "claim-persist-1",
            "server_name": "Torre Sobirana",
            "local_domain": "casa.bitxu.home",
            "admin_username": "eric",
            "admin_password": "password-super-segur"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = setup["token"].as_str().unwrap().to_string();

    // Authorized request to register an encrypted 0-retention LLM provider
    let add_llm = http
        .post(format!("{url1}/api/llm/providers"))
        .bearer_auth(&token)
        .json(&json!({
            "id": "zr-prod",
            "name": "Bitxu ZeroRetention",
            "kind": "cloud_zero_retention",
            "model": "gpt-4o-zr",
            "endpoint": "mock://zero-retention",
            "api_key": "sk-ultra-secret-test-key-999",
            "priority": 1
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(add_llm.status(), StatusCode::CREATED);

    // Confirm raw SQLite DB does NOT contain plaintext secret key!
    let db_bytes = std::fs::read(&db_path).unwrap();
    let db_lossy = String::from_utf8_lossy(&db_bytes);
    assert!(
        !db_lossy.contains("sk-ultra-secret-test-key-999"),
        "La API key no pot quedar en text pla dins SQLite!"
    );

    srv1.abort();

    // 2. Restart brand new instance from the same SQLite DB & certs dir
    let store2 = Arc::new(BitxuStore::open(&db_path).unwrap());
    let dir2: Arc<dyn IdentityDirectory> =
        Arc::new(SqliteIdentityDirectory::new(store2.clone()).unwrap());
    let state2 = ControllerAppState::with_profile(
        "orange-pi-persist",
        DeploymentProfile::Home,
        "casa.bitxu.home",
        None,
        Arc::new(SimulatedDeployer::default()),
        dir2,
    )
    .with_tls_dir(Some(&cert_dir))
    .unwrap()
    .with_auth_required(true)
    .with_store(store2)
    .await
    .unwrap();

    let l2 = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url2 = format!("http://{}", l2.local_addr().unwrap());
    let srv2 = tokio::spawn(async move {
        let _ = axum::serve(l2, build_router(state2)).await;
    });

    // Login using persisted user credentials on restarted instance
    let login_res: Value = http
        .post(format!("{url2}/api/auth/login"))
        .json(&json!({
            "username": "eric",
            "password": "password-super-segur"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token2 = login_res["token"].as_str().unwrap();

    let status_after: Value = http
        .get(format!("{url2}/api/setup/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status_after["setup_completed"], json!(true));
    assert_eq!(status_after["server_name"], json!("Torre Sobirana"));
    assert_eq!(status_after["wifi_ssid"], json!("BitxuCasa-5G"));

    let providers_after: Value = http
        .get(format!("{url2}/api/llm/providers"))
        .bearer_auth(token2)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(providers_after["providers"][0]["id"], json!("zr-prod"));

    srv2.abort();
    let _ = std::fs::remove_dir_all(&temp_dir);
}
