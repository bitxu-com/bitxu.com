use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::pairing::{
    ControllerFsm, ControllerState, NodeFsm, NodeRegistrationRequest, NodeState, PairingAdvertisement,
    PairingEnvelope, PairingTransport, WifiCredentials,
};
use bitxu_paird::lan::LanDiscoveryTransport;
use chrono::Utc;

#[tokio::test]
async fn lan_udp_discovery_and_http_enrollment_handshake() {
    // 1. Controller binds ephemeral UDP & HTTP ports on loopback
    let ctrl_lan = LanDiscoveryTransport::bind(
        "ctrl-home",
        "127.0.0.1:0",
        "127.0.0.1:0",
        "127.0.0.1:0",
    )
    .await
    .unwrap();
    let ctrl_udp = ctrl_lan.udp_local_addr().to_string();

    let mut ctrl_fsm = ControllerFsm::new("ctrl-home");
    ctrl_fsm
        .provision_wifi(WifiCredentials {
            ssid: "CasaBitxu".into(),
            password: "secret".into(),
        })
        .unwrap();
    ctrl_fsm.mark_cluster_booted().unwrap();
    assert_eq!(ctrl_fsm.state, ControllerState::Ready);

    ctrl_lan
        .advertise(PairingAdvertisement {
            peer_id: "ctrl-home".into(),
            role: "controller".into(),
            state: "READY".into(),
            transport_mode: "lan_udp".into(),
        })
        .await
        .unwrap();

    // 2. Stackable Node discovers Controller over real UDP datagram
    let node_lan = LanDiscoveryTransport::bind(
        "node-lan-01",
        "127.0.0.1:0",
        &ctrl_udp,
        "127.0.0.1:0",
    )
    .await
    .unwrap();
    let discovered = node_lan.discover().await.unwrap();
    assert_eq!(discovered.len(), 1);
    assert_eq!(discovered[0].peer_id, "ctrl-home");

    // 3. Node registers pending over real HTTP mailbox (automatically passing its reply URL)
    let mut node_fsm = NodeFsm::new(NodeInventory {
        node_id: "node-lan-01".into(),
        hostname: "banana-pi-nas".into(),
        role: NodeRole::StackableNode,
        arch: Arch::Arm64,
        cpu_cores: 4.0,
        ram_mb: 4096,
        disk_gb: 1000.0,
        accelerators: vec![],
    });
    node_lan
        .send_to(
            "ctrl-home",
            PairingEnvelope::NodeRegister(NodeRegistrationRequest {
                inventory: node_fsm.inventory.clone(),
                bundled_module: None,
                health_url: None,
            }),
        )
        .await
        .unwrap();
    node_fsm.mark_registered_pending().unwrap();

    for env in ctrl_lan.recv("ctrl-home").await.unwrap() {
        if let PairingEnvelope::NodeRegister(req) = env {
            ctrl_fsm.register_pending_node(req);
        }
    }

    // 4. Controller approves and returns ApprovalGrant over real HTTP back to Node
    let now = Utc::now();
    let grant = ctrl_fsm
        .approve_node("node-lan-01", "https://ctrl.bitxu.localhost:6443", 300, now)
        .unwrap();
    ctrl_lan
        .send_to("node-lan-01", PairingEnvelope::NodeApproval(grant))
        .await
        .unwrap();

    let node_msgs = node_lan.recv("node-lan-01").await.unwrap();
    assert_eq!(node_msgs.len(), 1);
    if let PairingEnvelope::NodeApproval(g) = &node_msgs[0] {
        ctrl_fsm
            .verify_and_consume_join_token(&g.node_id, &g.join_token, now)
            .unwrap();
        node_fsm.apply_approval(g.clone(), now).unwrap();
        node_fsm.complete_join().unwrap();
    } else {
        panic!("esperava NodeApproval");
    }
    assert_eq!(node_fsm.state, NodeState::JoinedActive);
}
