use axum::http::StatusCode;
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::sync::DeploymentProfile;
use bitxu_ctl::deployer::SimulatedDeployer;
use bitxu_ctl::identity::IdentityDirectory;
use bitxu_ctl::storage::{
    has_module_onboarding_sentinel, has_server_bootstrap_sentinel, BitxuStore,
    PostgresIdentityDirectory,
};
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::net::TcpListener;

async fn verify_persistence_roundtrip_with_stores(
    store1: Arc<BitxuStore>,
    store2: Arc<BitxuStore>,
    state_dir: &std::path::Path,
) {
    let cert_dir = state_dir.join("certs");
    let dir1: Arc<dyn IdentityDirectory> =
        Arc::new(PostgresIdentityDirectory::new(store1.clone()).await.unwrap());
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

    // Onboarding Wi-Fi + complete setup creates admin user, returns JWT, and writes bootstrap sentinel
    let wifi = http
        .post(format!("{url1}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "BitxuCasa-5G",
            "password": "secret",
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
    assert!(has_server_bootstrap_sentinel(state_dir));

    // Register an encrypted 0-retention LLM provider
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

    // Install and complete onboarding for mediateca -> writes onboarding sentinel
    let med_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../dev/mock-module-repo/mediateca/v1.0.0/bitxu-module.json");
    let med_manifest: Value = serde_json::from_str(&std::fs::read_to_string(med_path).unwrap()).unwrap();
    let inst = http
        .post(format!("{url1}/api/modules/install"))
        .bearer_auth(&token)
        .json(&json!({ "manifest": med_manifest }))
        .send()
        .await
        .unwrap();
    assert_eq!(inst.status(), StatusCode::CREATED);

    let ob_done = http
        .post(format!("{url1}/api/modules/mediateca/onboarding/complete"))
        .bearer_auth(&token)
        .json(&json!({ "config_summary": { "library": "Casa" } }))
        .send()
        .await
        .unwrap();
    assert_eq!(ob_done.status(), StatusCode::OK);
    assert!(has_module_onboarding_sentinel(state_dir, "mod-mediateca"));

    srv1.abort();

    // 2. Restart brand new instance from store2 & same state_dir
    let dir2: Arc<dyn IdentityDirectory> =
        Arc::new(PostgresIdentityDirectory::new(store2.clone()).await.unwrap());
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

    // Setup remains locked after restart
    let locked_again = http
        .post(format!("{url2}/api/setup/complete"))
        .json(&json!({
            "server_name": "Reset",
            "admin_username": "evil",
            "admin_password": "password-super-segur"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(locked_again.status(), StatusCode::CONFLICT);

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
}

#[tokio::test]
async fn in_memory_and_filesystem_sentinels_persistence_auth_tls_work_end_to_end() {
    let temp_dir = std::env::temp_dir().join(format!("bitxu-mem-persist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    let store1 = Arc::new(BitxuStore::in_memory(Some(&temp_dir)).unwrap());
    // Note: master.key stays on disk inside temp_dir outside database!
    assert!(temp_dir.join("master.key").is_file());

    // Simulate second instance sharing restored kv snapshot via in-memory backend after setup
    verify_persistence_roundtrip_with_stores(store1.clone(), store1, &temp_dir).await;

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[tokio::test]
async fn postgres_real_persistence_encrypted_secrets_and_onboarding_sentinels() {
    let Ok(db_url) = std::env::var("BITXU_TEST_DATABASE_URL") else {
        eprintln!("BITXU_TEST_DATABASE_URL no definit; ometent test PostgreSQL en viu");
        return;
    };

    let temp_dir = std::env::temp_dir().join(format!("bitxu-pg-persist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    // Clean schema before test
    let (raw_client, raw_conn) = tokio_postgres::connect(&db_url, tokio_postgres::NoTls)
        .await
        .expect("No s'ha pogut connectar a BITXU_TEST_DATABASE_URL");
    tokio::spawn(async move {
        let _ = raw_conn.await;
    });
    raw_client
        .batch_execute("DROP SCHEMA IF EXISTS bitxu_core CASCADE;")
        .await
        .unwrap();

    let store1 = Arc::new(
        BitxuStore::connect_postgres(&db_url, Some(&temp_dir))
            .await
            .expect("Error connectant BitxuStore PostgreSQL"),
    );
    assert_eq!(store1.backend_name(), "postgresql");

    let store2 = Arc::new(
        BitxuStore::connect_postgres(&db_url, Some(&temp_dir))
            .await
            .expect("Error connectant segon BitxuStore PostgreSQL"),
    );

    verify_persistence_roundtrip_with_stores(store1, store2, &temp_dir).await;

    // Prove raw PostgreSQL table does NOT contain plaintext API key!
    let rows = raw_client
        .query("SELECT ciphertext_b64 FROM bitxu_core.encrypted_secrets", &[])
        .await
        .unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        let ct: String = row.get(0);
        assert!(
            !ct.contains("sk-ultra-secret-test-key-999"),
            "La clau LLM no pot quedar en text pla dins PostgreSQL!"
        );
    }

    let onboarding_row = raw_client
        .query_opt(
            "SELECT namespace, version FROM bitxu_core.module_onboardings WHERE module_id = 'mediateca'",
            &[],
        )
        .await
        .unwrap()
        .expect("Cal registrar bitxu_core.module_onboardings a PostgreSQL");
    let ns: String = onboarding_row.get(0);
    assert_eq!(ns, "mod-mediateca");

    let _ = std::fs::remove_dir_all(&temp_dir);
}
