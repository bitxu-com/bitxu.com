use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::pairing::{
    ControllerFsm, ControllerState, NodeFsm, NodeRegistrationRequest, NodeState, PairingAdvertisement,
    PairingEnvelope, PairingTransport, WifiCredentials,
};
use bitxu_paird::{VirtualBleBroker, VirtualBleTransport};
use chrono::Utc;
use tokio::net::TcpListener;

#[tokio::test]
async fn virtual_ble_tcp_handshake_between_app_controller_and_node() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, VirtualBleBroker::default().router())
            .await
            .unwrap();
    });

    let base_url = format!("http://{addr}");
    let app_ble = VirtualBleTransport::new(&base_url);
    let ctrl_ble = VirtualBleTransport::new(&base_url);
    let node_ble = VirtualBleTransport::new(&base_url);

    // 1. Controller announces UNPROVISIONED_BLE
    let mut ctrl = ControllerFsm::new("ctrl-rpi-01");
    ctrl_ble
        .advertise(PairingAdvertisement {
            peer_id: ctrl.controller_id.clone(),
            role: "controller".into(),
            state: "UNPROVISIONED_BLE".into(),
            transport_mode: "virtual_ble".into(),
        })
        .await
        .unwrap();

    // 2. Mobile App scans over VirtualBLE and sends Wi-Fi credentials
    let found = app_ble.discover().await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].peer_id, "ctrl-rpi-01");

    app_ble
        .send_to(
            "ctrl-rpi-01",
            PairingEnvelope::WifiProvision(WifiCredentials {
                ssid: "XarxaSobirana".into(),
                password: "pass-super-segura".into(),
            }),
        )
        .await
        .unwrap();

    for env in ctrl_ble.recv("ctrl-rpi-01").await.unwrap() {
        if let PairingEnvelope::WifiProvision(creds) = env {
            ctrl.provision_wifi(creds).unwrap();
            ctrl.mark_cluster_booted().unwrap();
        }
    }
    assert_eq!(ctrl.state, ControllerState::Ready);

    // 3. New Stackable Node registers pending over VirtualBLE
    let mut node = NodeFsm::new(NodeInventory {
        node_id: "node-op-01".into(),
        hostname: "orange-pi-01".into(),
        role: NodeRole::StackableNode,
        arch: Arch::Arm64,
        cpu_cores: 4.0,
        ram_mb: 4096,
        disk_gb: 256.0,
        accelerators: vec![],
    });
    node_ble
        .send_to(
            "ctrl-rpi-01",
            PairingEnvelope::NodeRegister(NodeRegistrationRequest {
                inventory: node.inventory.clone(),
                bundled_module: None,
                health_url: None,
            }),
        )
        .await
        .unwrap();
    node.mark_registered_pending().unwrap();

    for env in ctrl_ble.recv("ctrl-rpi-01").await.unwrap() {
        if let PairingEnvelope::NodeRegister(req) = env {
            ctrl.register_pending_node(req);
        }
    }

    // 4. User approves -> Controller sends ApprovalGrant back over VirtualBLE
    let now = Utc::now();
    let grant = ctrl
        .approve_node("node-op-01", "https://ctrl.bitxu.localhost:6443", 120, now)
        .unwrap();
    ctrl_ble
        .send_to("node-op-01", PairingEnvelope::NodeApproval(grant))
        .await
        .unwrap();

    for env in node_ble.recv("node-op-01").await.unwrap() {
        if let PairingEnvelope::NodeApproval(g) = env {
            ctrl.verify_and_consume_join_token(&g.node_id, &g.join_token, now)
                .unwrap();
            node.apply_approval(g, now).unwrap();
            node.complete_join().unwrap();
        }
    }
    assert_eq!(node.state, NodeState::JoinedActive);
}
