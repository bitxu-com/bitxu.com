use crate::inventory::NodeInventory;
use crate::module::BitxuModuleManifest;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ControllerState {
    UnprovisionedBle,
    ConnectingWifi,
    BootingCluster,
    Ready,
    RecoveryBle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeState {
    UnprovisionedScan,
    RegisteredPending,
    ApprovedJoining,
    JoinedActive,
    Draining,
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingAdvertisement {
    pub peer_id: String,
    pub role: String,
    pub state: String,
    pub transport_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WifiCredentials {
    pub ssid: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRegistrationRequest {
    pub inventory: NodeInventory,
    #[serde(default)]
    pub bundled_module: Option<BitxuModuleManifest>,
    #[serde(default)]
    pub health_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalGrant {
    pub node_id: String,
    pub join_token: String,
    pub controller_endpoint: String,
    pub expires_at: DateTime<Utc>,
    #[serde(default)]
    pub wifi: Option<WifiCredentials>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PairingEnvelope {
    WifiProvision(WifiCredentials),
    BootstrapClaim {
        claim_token: String,
        #[serde(default)]
        timezone: Option<String>,
        #[serde(default)]
        locale: Option<String>,
    },
    WifiAck { ok: bool, message: String },
    NodeRegister(NodeRegistrationRequest),
    NodePendingAck { node_id: String },
    NodeApproval(ApprovalGrant),
    NodeJoinConfirm { node_id: String, join_token: String },
}

#[derive(Debug, Error)]
pub enum PairingError {
    #[error("Transició d'estat invàlida: {0}")]
    InvalidTransition(String),
    #[error("El node '{0}' encara no ha estat aprovat manualment")]
    NotApproved(String),
    #[error("Token d'unió invàlid o ja consumit")]
    InvalidToken,
    #[error("El token d'unió ha caducat")]
    TokenExpired,
    #[error("Error de transport: {0}")]
    Transport(String),
}

#[async_trait]
pub trait PairingTransport: Send + Sync {
    async fn advertise(&self, ad: PairingAdvertisement) -> Result<(), PairingError>;
    async fn discover(&self) -> Result<Vec<PairingAdvertisement>, PairingError>;
    async fn send_to(&self, target_peer_id: &str, envelope: PairingEnvelope) -> Result<(), PairingError>;
    async fn recv(&self, peer_id: &str) -> Result<Vec<PairingEnvelope>, PairingError>;
}

#[derive(Default)]
struct BusInner {
    ads: BTreeMap<String, PairingAdvertisement>,
    mailboxes: HashMap<String, VecDeque<PairingEnvelope>>,
}

#[derive(Clone, Default)]
pub struct InMemoryPairingBus {
    inner: Arc<Mutex<BusInner>>,
}

pub struct InMemoryTransport {
    bus: InMemoryPairingBus,
}

impl InMemoryPairingBus {
    pub fn transport(&self) -> InMemoryTransport {
        InMemoryTransport { bus: self.clone() }
    }
}

#[async_trait]
impl PairingTransport for InMemoryTransport {
    async fn advertise(&self, ad: PairingAdvertisement) -> Result<(), PairingError> {
        let mut inner = self.bus.inner.lock().unwrap();
        inner.ads.insert(ad.peer_id.clone(), ad);
        Ok(())
    }

    async fn discover(&self) -> Result<Vec<PairingAdvertisement>, PairingError> {
        let inner = self.bus.inner.lock().unwrap();
        Ok(inner.ads.values().cloned().collect())
    }

    async fn send_to(
        &self,
        target_peer_id: &str,
        envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        let mut inner = self.bus.inner.lock().unwrap();
        inner
            .mailboxes
            .entry(target_peer_id.to_string())
            .or_default()
            .push_back(envelope);
        Ok(())
    }

    async fn recv(&self, peer_id: &str) -> Result<Vec<PairingEnvelope>, PairingError> {
        let mut inner = self.bus.inner.lock().unwrap();
        let out = inner
            .mailboxes
            .get_mut(peer_id)
            .map(|q| q.drain(..).collect())
            .unwrap_or_default();
        Ok(out)
    }
}

#[derive(Debug, Clone)]
struct PendingOrActiveGrant {
    grant: ApprovalGrant,
    consumed: bool,
}

#[derive(Debug, Clone)]
pub struct ControllerFsm {
    pub controller_id: String,
    pub state: ControllerState,
    pub wifi_ssid: Option<String>,
    wifi_credentials: Option<WifiCredentials>,
    pending_nodes: BTreeMap<String, NodeRegistrationRequest>,
    grants: BTreeMap<String, PendingOrActiveGrant>,
}

impl ControllerFsm {
    pub fn new(controller_id: impl Into<String>) -> Self {
        Self {
            controller_id: controller_id.into(),
            state: ControllerState::UnprovisionedBle,
            wifi_ssid: None,
            wifi_credentials: None,
            pending_nodes: BTreeMap::new(),
            grants: BTreeMap::new(),
        }
    }

    pub fn current_wifi_credentials(&self) -> Option<&WifiCredentials> {
        self.wifi_credentials.as_ref()
    }

    pub fn restore_wifi_ready(&mut self, creds: WifiCredentials) {
        self.wifi_ssid = Some(creds.ssid.clone());
        self.wifi_credentials = Some(creds);
        self.state = ControllerState::Ready;
    }

    pub fn provision_wifi(&mut self, creds: WifiCredentials) -> Result<ControllerState, PairingError> {
        if creds.ssid.trim().is_empty() {
            return Err(PairingError::InvalidTransition("SSID buit".into()));
        }
        match self.state {
            ControllerState::UnprovisionedBle | ControllerState::RecoveryBle => {
                self.wifi_ssid = Some(creds.ssid.clone());
                self.wifi_credentials = Some(creds);
                self.state = ControllerState::ConnectingWifi;
                Ok(self.state)
            }
            other => Err(PairingError::InvalidTransition(format!(
                "No es pot configurar Wi-Fi des de l'estat {other:?}"
            ))),
        }
    }

    pub fn mark_cluster_booted(&mut self) -> Result<ControllerState, PairingError> {
        match self.state {
            ControllerState::ConnectingWifi => {
                self.state = ControllerState::BootingCluster;
                self.state = ControllerState::Ready;
                Ok(self.state)
            }
            other => Err(PairingError::InvalidTransition(format!(
                "No es pot arrencar el clúster des de {other:?}"
            ))),
        }
    }

    pub fn on_wifi_lost(&mut self) -> ControllerState {
        if self.state == ControllerState::Ready || self.state == ControllerState::BootingCluster {
            self.state = ControllerState::RecoveryBle;
        }
        self.state
    }

    pub fn on_wifi_restored(&mut self) -> Result<ControllerState, PairingError> {
        if self.state == ControllerState::RecoveryBle {
            self.state = ControllerState::Ready;
            Ok(self.state)
        } else {
            Err(PairingError::InvalidTransition(
                "El controlador no estava en mode recuperació".into(),
            ))
        }
    }

    pub fn register_pending_node(&mut self, req: NodeRegistrationRequest) {
        self.pending_nodes.insert(req.inventory.node_id.clone(), req);
    }

    pub fn get_pending_node(&self, node_id: &str) -> Option<&NodeRegistrationRequest> {
        self.pending_nodes.get(node_id)
    }

    pub fn approve_node(
        &mut self,
        node_id: &str,
        controller_endpoint: impl Into<String>,
        ttl_secs: i64,
        now: DateTime<Utc>,
    ) -> Result<ApprovalGrant, PairingError> {
        if !self.pending_nodes.contains_key(node_id) {
            return Err(PairingError::InvalidTransition(format!(
                "El node '{node_id}' no està registrat com a pendent"
            )));
        }
        let grant = ApprovalGrant {
            node_id: node_id.into(),
            join_token: format!("bitxu_join_{}", Uuid::new_v4().simple()),
            controller_endpoint: controller_endpoint.into(),
            expires_at: now + Duration::seconds(ttl_secs),
            wifi: self.wifi_credentials.clone(),
        };
        self.grants.insert(
            node_id.into(),
            PendingOrActiveGrant {
                grant: grant.clone(),
                consumed: false,
            },
        );
        Ok(grant)
    }

    pub fn verify_and_consume_join_token(
        &mut self,
        node_id: &str,
        token: &str,
        now: DateTime<Utc>,
    ) -> Result<(), PairingError> {
        let Some(entry) = self.grants.get_mut(node_id) else {
            return Err(PairingError::NotApproved(node_id.into()));
        };
        if entry.consumed || entry.grant.join_token != token {
            return Err(PairingError::InvalidToken);
        }
        if now > entry.grant.expires_at {
            return Err(PairingError::TokenExpired);
        }
        entry.consumed = true;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct NodeFsm {
    pub inventory: NodeInventory,
    pub state: NodeState,
    pub wifi_ssid: Option<String>,
    pub grant: Option<ApprovalGrant>,
}

impl NodeFsm {
    pub fn new(inventory: NodeInventory) -> Self {
        Self {
            inventory,
            state: NodeState::UnprovisionedScan,
            wifi_ssid: None,
            grant: None,
        }
    }

    pub fn mark_registered_pending(&mut self) -> Result<NodeState, PairingError> {
        if self.state != NodeState::UnprovisionedScan {
            return Err(PairingError::InvalidTransition(format!(
                "No es pot registrar des de {:?}",
                self.state
            )));
        }
        self.state = NodeState::RegisteredPending;
        Ok(self.state)
    }

    pub fn apply_approval(
        &mut self,
        grant: ApprovalGrant,
        now: DateTime<Utc>,
    ) -> Result<NodeState, PairingError> {
        if self.state != NodeState::RegisteredPending {
            return Err(PairingError::InvalidTransition(format!(
                "No es pot aprovar des de {:?}",
                self.state
            )));
        }
        if now > grant.expires_at {
            return Err(PairingError::TokenExpired);
        }
        self.wifi_ssid = grant.wifi.as_ref().map(|w| w.ssid.clone());
        self.grant = Some(grant);
        self.state = NodeState::ApprovedJoining;
        Ok(self.state)
    }

    pub fn complete_join(&mut self) -> Result<NodeState, PairingError> {
        if self.state != NodeState::ApprovedJoining {
            return Err(PairingError::NotApproved(self.inventory.node_id.clone()));
        }
        self.state = NodeState::JoinedActive;
        Ok(self.state)
    }

    pub fn mark_draining(&mut self) -> NodeState {
        self.state = NodeState::Draining;
        self.state
    }

    pub fn mark_shutdown(&mut self) -> NodeState {
        self.state = NodeState::Shutdown;
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{Arch, NodeRole};

    fn test_node_inventory() -> NodeInventory {
        NodeInventory {
            node_id: "node-media-01".into(),
            hostname: "orange-pi-media".into(),
            role: NodeRole::StackableNode,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 500.0,
            accelerators: vec![],
        }
    }

    #[tokio::test]
    async fn full_lifecycle_and_explicit_approval_enforced_over_in_memory_transport() {
        let bus = InMemoryPairingBus::default();
        let app_tx = bus.transport();
        let ctrl_tx = bus.transport();
        let node_tx = bus.transport();

        let mut ctrl = ControllerFsm::new("ctrl-home");
        assert_eq!(ctrl.state, ControllerState::UnprovisionedBle);
        ctrl_tx
            .advertise(PairingAdvertisement {
                peer_id: "ctrl-home".into(),
                role: "controller".into(),
                state: "UNPROVISIONED_BLE".into(),
                transport_mode: "in_memory".into(),
            })
            .await
            .unwrap();

        let ads = app_tx.discover().await.unwrap();
        assert_eq!(ads.len(), 1);
        app_tx
            .send_to(
                "ctrl-home",
                PairingEnvelope::WifiProvision(WifiCredentials {
                    ssid: "CasaBitxu".into(),
                    password: "secret".into(),
                }),
            )
            .await
            .unwrap();

        let msgs = ctrl_tx.recv("ctrl-home").await.unwrap();
        for msg in msgs {
            if let PairingEnvelope::WifiProvision(creds) = msg {
                ctrl.provision_wifi(creds).unwrap();
                ctrl.mark_cluster_booted().unwrap();
            }
        }
        assert_eq!(ctrl.state, ControllerState::Ready);

        // Node scans and registers pending, cannot join before approval!
        let mut node = NodeFsm::new(test_node_inventory());
        assert!(matches!(node.complete_join(), Err(PairingError::NotApproved(_))));

        node_tx
            .send_to(
                "ctrl-home",
                PairingEnvelope::NodeRegister(NodeRegistrationRequest {
                    inventory: node.inventory.clone(),
                    bundled_module: None,
                    health_url: None,
                }),
            )
            .await
            .unwrap();
        node.mark_registered_pending().unwrap();
        assert!(matches!(node.complete_join(), Err(PairingError::NotApproved(_))));

        let ctrl_msgs = ctrl_tx.recv("ctrl-home").await.unwrap();
        for msg in ctrl_msgs {
            if let PairingEnvelope::NodeRegister(req) = msg {
                ctrl.register_pending_node(req);
            }
        }

        let now = Utc::now();
        let grant = ctrl
            .approve_node("node-media-01", "https://ctrl.bitxu.home:6443", 300, now)
            .unwrap();
        let token = grant.join_token.clone();
        node.apply_approval(grant, now).unwrap();
        assert_eq!(node.wifi_ssid.as_deref(), Some("CasaBitxu"));
        ctrl.verify_and_consume_join_token("node-media-01", &token, now)
            .unwrap();
        // Single-use token cannot be replayed
        assert!(matches!(
            ctrl.verify_and_consume_join_token("node-media-01", &token, now),
            Err(PairingError::InvalidToken)
        ));
        assert_eq!(node.complete_join().unwrap(), NodeState::JoinedActive);

        // Wi-Fi loss enters RecoveryBle and restoration returns to Ready
        assert_eq!(ctrl.on_wifi_lost(), ControllerState::RecoveryBle);
        assert_eq!(ctrl.on_wifi_restored().unwrap(), ControllerState::Ready);
    }
}
