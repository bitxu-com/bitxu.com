use axum::http::{header, Method, StatusCode};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::pairing::ControllerState;
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use tokio::net::TcpListener;

#[tokio::test]
async fn onboarding_setup_claim_token_cors_and_admin_creation() {
    let temp_dir = std::env::temp_dir().join(format!("bitxu-onboard-setup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    let state = ControllerAppState::new("orange-pi-4-pro", "bitxu.home", None)
        .with_state_dir(temp_dir.clone())
        .await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");

    tokio::spawn(async move {
        let _ = axum::serve(listener, build_router(state)).await;
    });

    let http = reqwest::Client::new();

    // 1. CORS preflight works
    let preflight = http
        .request(Method::OPTIONS, format!("{base_url}/api/setup/status"))
        .header(header::ORIGIN, "http://localhost:8081")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .send()
        .await
        .unwrap();
    assert_eq!(preflight.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        preflight
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("*")
    );

    // 2. Before Wi-Fi provision: unprovisioned & setup incomplete
    let before: Value = http
        .get(format!("{base_url}/api/setup/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(before["controller_state"], json!(ControllerState::UnprovisionedBle));
    assert_eq!(before["setup_completed"], json!(false));

    // 3. Provision Wi-Fi with ephemeral claim token + timezone/locale
    let claim_token = "claim-test-token-123";
    let wifi_res = http
        .post(format!("{base_url}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu-5G",
            "password": "sobirania-segura",
            "claim_token": claim_token,
            "timezone": "Europe/Madrid",
            "locale": "ca",
            "controller_inventory": NodeInventory {
                node_id: "orange-pi-4-pro".into(),
                hostname: "orange-pi-4-pro".into(),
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
    assert_eq!(wifi_res.status(), StatusCode::OK);

    let after_wifi: Value = http
        .get(format!("{base_url}/api/setup/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after_wifi["controller_state"], json!(ControllerState::Ready));
    assert_eq!(after_wifi["setup_completed"], json!(false));
    assert_eq!(after_wifi["requires_claim_token"], json!(true));
    assert_eq!(after_wifi["wifi_ssid"], json!("CasaBitxu-5G"));

    // 4. Invalid claim token is rejected with 403 Forbidden
    let bad_claim = http
        .post(format!("{base_url}/api/setup/complete"))
        .json(&json!({
            "claim_token": "wrong-token",
            "server_name": "Bitxu Casa",
            "local_domain": "casa.bitxu.home",
            "admin_username": "eric",
            "admin_password": "password-super-segur"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_claim.status(), StatusCode::FORBIDDEN);

    // 5. Valid claim token completes setup, updates server name, creates admin user
    let ok_claim = http
        .post(format!("{base_url}/api/setup/complete"))
        .json(&json!({
            "claim_token": claim_token,
            "server_name": "Bitxu Casa",
            "local_domain": "casa.bitxu.home",
            "admin_username": "eric",
            "admin_email": "eric@casa.bitxu.home",
            "admin_password": "password-super-segur",
            "timezone": "Europe/Madrid",
            "locale": "ca"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(ok_claim.status(), StatusCode::OK);
    let ok_val: Value = ok_claim.json().await.unwrap();
    assert_eq!(ok_val["setup_completed"], json!(true));
    assert_eq!(ok_val["server_name"], json!("Bitxu Casa"));
    assert_eq!(ok_val["admin_user"]["username"], json!("eric"));

    let final_status: Value = http
        .get(format!("{base_url}/api/setup/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(final_status["setup_completed"], json!(true));
    assert_eq!(final_status["requires_claim_token"], json!(false));
    assert_eq!(final_status["server_name"], json!("Bitxu Casa"));

    // 6. Filesystem sentinel exists and blocks any repeat /api/setup/complete call with 409 Conflict
    assert!(
        temp_dir.join("server-bootstrap.done.json").is_file(),
        "Cal guardar el sentinella server-bootstrap.done.json al filesystem"
    );
    let repeat_setup = http
        .post(format!("{base_url}/api/setup/complete"))
        .json(&json!({
            "server_name": "Hack",
            "admin_username": "attacker",
            "admin_password": "password-super-segur"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(repeat_setup.status(), StatusCode::CONFLICT);
    let repeat_val: Value = repeat_setup.json().await.unwrap();
    assert_eq!(
        repeat_val["error"],
        json!("server_setup_already_completed")
    );
    let _ = std::fs::remove_dir_all(&temp_dir);
}
