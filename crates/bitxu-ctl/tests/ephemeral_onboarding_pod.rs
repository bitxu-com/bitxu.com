use axum::http::StatusCode;
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use tokio::net::TcpListener;

#[tokio::test]
async fn ephemeral_onboarding_pod_dns_webhook_teardown_and_filesystem_sentinel() {
    let state_dir =
        std::env::temp_dir().join(format!("bitxu-ephemeral-ob-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&state_dir);

    let state = ControllerAppState::new("orange-pi-base", "casa.bitxu.home", None)
        .with_state_dir(state_dir.clone())
        .await;
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(l, build_router(state)).await;
    });
    let base = format!("http://{addr}");
    let http = reqwest::Client::new();

    http.post(format!("{base}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu",
            "password": "secret",
            "controller_inventory": NodeInventory {
                node_id: "orange-pi-base".into(),
                hostname: "orange-pi-base".into(),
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
        .unwrap()
        .error_for_status()
        .unwrap();

    // Install module with ephemeral_pod onboarding enabled
    let manifest = json!({
        "schema_version": "1.2",
        "id": "demo-app",
        "name": "Demo Ephemeral App",
        "version": "1.0.0",
        "vendor": "Bitxu",
        "namespace": "mod-demo-app",
        "repo_url": "https://raw.githubusercontent.com/bitxu-com/bitxu-mod-demo-app/main",
        "changelog_url": "https://raw.githubusercontent.com/bitxu-com/bitxu-mod-demo-app/main/CHANGELOG.md",
        "hardware_requirements": {
            "min_cpu_cores": 0.5,
            "min_ram_mb": 128,
            "min_disk_gb": 1.0,
            "supported_arches": ["arm64", "amd64"],
            "placement": "base_server"
        },
        "chart": {
            "reference": "ghcr.io/bitxu-com/bitxu-mod-demo-app:1.0.0",
            "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        },
        "pods": [
            {
                "name": "demo-app-web",
                "role": "server",
                "image": "ghcr.io/bitxu-com/bitxu-mod-demo-app:1.0.0",
                "repo_url": "https://github.com/bitxu-com/bitxu-mod-demo-app",
                "update_channel": "stable"
            }
        ],
        "dns_routes": [
            { "subdomain": "demo", "service_name": "demo-app-web", "port": 8080, "tls": true }
        ],
        "setup_wizard": {
            "enabled": true,
            "path": "/setup",
            "ready_probe": "/healthz",
            "completion_endpoint": "/api/modules/demo-app/onboarding/complete",
            "ephemeral_pod": true,
            "subdomain": "setup-demo-app",
            "port": 8081
        }
    });

    let inst: Value = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "manifest": manifest }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(inst["installed"]["onboarding_pod_active"], json!(true));
    assert_eq!(inst["installed"]["onboarding_completed"], json!(false));
    assert_eq!(
        inst["installed"]["setup_wizard_url"],
        json!("https://setup-demo-app.casa.bitxu.home/setup")
    );
    let ob_token = inst["installed"]["onboarding_token"]
        .as_str()
        .unwrap()
        .to_string();

    // 1. Both main pod AND ephemeral onboarding pod appear in mod-demo-app namespace
    let metrics1: Value = http
        .get(format!("{base}/api/cluster/metrics"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ns1 = metrics1["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["namespace"] == json!("mod-demo-app"))
        .unwrap();
    let names1: Vec<&str> = ns1["pods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert!(names1.contains(&"demo-app-web-0"));
    assert!(names1.contains(&"demo-app-onboarding-0"));

    // 2. Onboarding DNS route is published alongside app DNS route
    let dns1: Value = http
        .get(format!("{base}/api/dns/records"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let fqdns1: Vec<&str> = dns1["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["fqdn"].as_str().unwrap())
        .collect();
    assert!(fqdns1.contains(&"demo.casa.bitxu.home"));
    assert!(fqdns1.contains(&"setup-demo-app.casa.bitxu.home"));

    // 3. Complete onboarding webhook -> stops ephemeral pod, deletes setup DNS route, writes sentinel
    let done: Value = http
        .post(format!("{base}/api/modules/demo-app/onboarding/complete"))
        .header("X-Bitxu-Onboarding-Token", &ob_token)
        .json(&json!({ "config_summary": { "library_name": "Biblioteca Familiar" } }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(done["onboarding_completed"], json!(true));
    assert_eq!(done["onboarding_pod_active"], json!(false));
    assert!(state_dir.join("onboarding/mod-demo-app.done.json").is_file());

    // Ephemeral pod is gone, main server pod keeps running
    let metrics2: Value = http
        .get(format!("{base}/api/cluster/metrics"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ns2 = metrics2["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["namespace"] == json!("mod-demo-app"))
        .unwrap();
    let names2: Vec<&str> = ns2["pods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names2, vec!["demo-app-web-0"]);

    // Onboarding DNS route is gone; app DNS route stays
    let dns2: Value = http
        .get(format!("{base}/api/dns/records"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let fqdns2: Vec<&str> = dns2["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["fqdn"].as_str().unwrap())
        .collect();
    assert!(fqdns2.contains(&"demo.casa.bitxu.home"));
    assert!(!fqdns2.contains(&"setup-demo-app.casa.bitxu.home"));

    // 4. Reinstalling after uninstall does NOT re-spawn onboarding pod because sentinel persists
    assert_eq!(
        http.delete(format!("{base}/api/modules/demo-app"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let reinst: Value = http
        .post(format!("{base}/api/modules/install"))
        .json(&json!({ "manifest": manifest }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(reinst["installed"]["onboarding_completed"], json!(true));
    assert_eq!(reinst["installed"]["onboarding_pod_active"], json!(false));
    assert_eq!(reinst["installed"]["setup_wizard_url"], Value::Null);

    let metrics3: Value = http
        .get(format!("{base}/api/cluster/metrics"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ns3 = metrics3["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["namespace"] == json!("mod-demo-app"))
        .unwrap();
    assert_eq!(ns3["pods_total"], json!(1));

    let _ = std::fs::remove_dir_all(&state_dir);
}
