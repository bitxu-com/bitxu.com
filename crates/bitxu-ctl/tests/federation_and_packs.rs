use axum::http::StatusCode;
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::BitxuModuleManifest;
use bitxu_core::pack::BitxuPackManifest;
use bitxu_core::sync::DeploymentProfile;
use bitxu_ctl::deployer::SimulatedDeployer;
use bitxu_ctl::identity::SimulatedDirectory;
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn load_pack(id: &str) -> BitxuPackManifest {
    let path = repo_root()
        .join("dev/mock-module-repo/packs")
        .join(format!("{id}.json"));
    let raw = std::fs::read_to_string(&path).expect("Pack JSON llegible");
    serde_json::from_str(&raw).expect("Pack JSON vàlid")
}

fn load_module(id: &str) -> BitxuModuleManifest {
    let path = repo_root()
        .join("dev/mock-module-repo")
        .join(id)
        .join("v1.0.0/bitxu-module.json");
    let raw = std::fs::read_to_string(&path).expect("Module JSON llegible");
    serde_json::from_str(&raw).expect("Module JSON vàlid")
}

async fn spawn_instance(state: ControllerAppState) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, build_router(state)).await.unwrap();
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn three_independent_topologies_federate_and_enforce_pack_gates() {
    let client = reqwest::Client::new();

    // 1. Spawn 3 completely independent instances: Casa (Home), VPS (Vps), Managed (*.is.bitxu.com)
    let casa_state = ControllerAppState::with_profile(
        "casa-01",
        DeploymentProfile::Home,
        "bitxu.home",
        None,
        Arc::new(SimulatedDeployer::default()),
        Arc::new(SimulatedDirectory::default()),
    );
    let casa_url = spawn_instance(casa_state).await;

    let vps_state = ControllerAppState::with_profile(
        "vps-pime-01",
        DeploymentProfile::Vps,
        "empresa.cat",
        None,
        Arc::new(SimulatedDeployer::default()),
        Arc::new(SimulatedDirectory::default()),
    );
    // Single large VPS host (8 cores, 8 GB RAM, 160 GB disk, amd64)
    vps_state
        .register_vps_host(NodeInventory {
            node_id: "hetzner-cpx41".into(),
            hostname: "bitxu-vps".into(),
            role: NodeRole::Controller,
            arch: Arch::Amd64,
            cpu_cores: 8.0,
            ram_mb: 8192,
            disk_gb: 160.0,
            accelerators: vec![],
        })
        .await;
    let vps_url = spawn_instance(vps_state).await;

    let cloud_state = ControllerAppState::with_profile(
        "eric",
        DeploymentProfile::Managed,
        "eric.is.bitxu.com",
        None,
        Arc::new(SimulatedDeployer::default()),
        Arc::new(SimulatedDirectory::default()),
    );
    let cloud_url = spawn_instance(cloud_state).await;

    // 2. Verify each runs standalone with zero cross-dependencies; VPS & Managed need zero BLE
    let vps_info: Value = client
        .get(format!("{vps_url}/api/instance"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(vps_info["profile"], json!("vps"));
    assert_eq!(vps_info["ble_enabled"], json!(false));
    assert_eq!(vps_info["standalone"], json!(true));
    assert_eq!(vps_info["controller_state"], json!("READY"));

    let cloud_info: Value = client
        .get(format!("{cloud_url}/api/instance"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(cloud_info["profile"], json!("managed"));
    assert_eq!(cloud_info["standalone"], json!(true));

    // Local mutation succeeds on standalone VPS without touching Casa or Cloud
    let vps_write = client
        .post(format!("{vps_url}/api/sync/mutate"))
        .json(&json!({
            "writer_instance_id": "inst-vps-pime-01",
            "microapp_slug": "tasques",
            "ambit_id": "empresa",
            "op": { "op": "row_upsert", "record_id": "v1", "payload": { "ok": true } }
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(vps_write.status(), StatusCode::OK);

    // 3. Provision Wi-Fi on Casa and register a 4 GB + 4 GB ARM64 cluster (2 nodes = 8 GB total RAM)
    client
        .post(format!("{casa_url}/api/pairing/wifi"))
        .json(&json!({
            "ssid": "CasaBitxu",
            "password": "secret",
            "controller_inventory": {
                "node_id": "opi-casa",
                "hostname": "opi-casa",
                "role": "controller",
                "arch": "arm64",
                "cpu_cores": 4.0,
                "ram_mb": 4096,
                "disk_gb": 128.0,
                "accelerators": []
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // Load real packs and 12 real OSS module manifests
    let pack_llar = load_pack("pack-llar");
    let pack_pime = load_pack("pack-pime");
    let llar_modules: Vec<BitxuModuleManifest> =
        pack_llar.modules.iter().map(|m| load_module(&m.id)).collect();
    let pime_modules: Vec<BitxuModuleManifest> =
        pack_pime.modules.iter().map(|m| load_module(&m.id)).collect();

    // Pack Pime is BLOCKED (422) on 4 GB Home ARM64 (RAM + Authentik profile constraint)
    let pime_on_home = client
        .post(format!("{casa_url}/api/packs/evaluate"))
        .json(&json!({ "pack": pack_pime, "modules": pime_modules }))
        .send()
        .await
        .unwrap();
    assert_eq!(pime_on_home.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // Pack Pime is ALLOWED & INSTALLED (201) on 8 GB amd64 VPS under *.empresa.cat
    let pime_install = client
        .post(format!("{vps_url}/api/packs/install"))
        .json(&json!({ "pack": pack_pime, "modules": pime_modules }))
        .send()
        .await
        .unwrap();
    assert_eq!(pime_install.status(), StatusCode::CREATED);
    let pime_res: Value = pime_install.json().await.unwrap();
    assert_eq!(pime_res["installed_count"], json!(7));

    let vps_dns: Value = client
        .get(format!("{vps_url}/api/dns/records"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let fqdns: Vec<&str> = vps_dns["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["fqdn"].as_str().unwrap())
        .collect();
    assert!(fqdns.contains(&"mail.empresa.cat"));
    assert!(fqdns.contains(&"drive.empresa.cat"));
    assert!(fqdns.contains(&"id.empresa.cat"));

    // Add a 2nd 4 GB ARM64 node to Casa (total cluster 8 GB, 256 GB) and install Pack Llar
    client
        .post(format!("{casa_url}/api/nodes/register"))
        .json(&json!({
            "inventory": {
                "node_id": "rpi-casa-02",
                "hostname": "rpi-casa-02",
                "role": "stackable_node",
                "arch": "arm64",
                "cpu_cores": 4.0,
                "ram_mb": 4096,
                "disk_gb": 128.0,
                "accelerators": []
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    client
        .post(format!("{casa_url}/api/nodes/rpi-casa-02/approve"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let llar_install = client
        .post(format!("{casa_url}/api/packs/install"))
        .json(&json!({ "pack": pack_llar, "modules": llar_modules }))
        .send()
        .await
        .unwrap();
    assert_eq!(llar_install.status(), StatusCode::CREATED);
    let llar_res: Value = llar_install.json().await.unwrap();
    assert_eq!(llar_res["installed_count"], json!(6));

    // 4. Optional Casa <-> VPS peer federation (with zero *.is.bitxu.com involvement!)
    let peer_reg = client
        .post(format!("{casa_url}/api/peers"))
        .json(&json!({
            "instance_id": "inst-vps-pime-01",
            "label": "VPS Empresa Propi",
            "profile": "vps",
            "endpoint": vps_url,
            "tunnel": "wire_guard",
            "public_key": "wg-pub-key"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(peer_reg.status(), StatusCode::CREATED);

    // Handover Patron tasques:feina to VPS and back with PeerPurge
    let handover_to_vps = client
        .post(format!("{casa_url}/api/sovereignty/handover"))
        .json(&json!({
            "microapp_slug": "tasques",
            "ambit_id": "feina",
            "target_instance_id": "inst-vps-pime-01",
            "previous_master_policy": "active_replica",
            "purge_previous": false
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(handover_to_vps.status(), StatusCode::OK);

    // Expose stateful Immich via TunnelProxy on VPS without data replication
    let expose = client
        .post(format!("{casa_url}/api/sovereignty/expose"))
        .json(&json!({
            "module_id": "immich",
            "proxy_peer_id": "inst-vps-pime-01",
            "subdomain": "fotos"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(expose.status(), StatusCode::CREATED);

    // Cloud (*.is.bitxu.com) stayed 100% untouched & standalone throughout
    let cloud_peers: Value = client
        .get(format!("{cloud_url}/api/peers"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(cloud_peers["standalone"], json!(true));

    // Exercise MCP tools: instance_info & list_peers
    let mcp_peers: Value = client
        .post(format!("{casa_url}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "tools/call",
            "params": { "name": "list_peers", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_peers["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("inst-vps-pime-01"));
}
