pub mod ble;
pub mod lan;
pub mod node_agent;
pub mod wifi;

use async_trait::async_trait;
use axum::{
    extract::{Path, Request, State},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use bitxu_core::pairing::{PairingAdvertisement, PairingEnvelope, PairingError, PairingTransport};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::env;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Default)]
struct BrokerState {
    ads: BTreeMap<String, PairingAdvertisement>,
    mailboxes: HashMap<String, VecDeque<PairingEnvelope>>,
}

#[derive(Clone, Default)]
pub struct VirtualBleBroker {
    state: Arc<RwLock<BrokerState>>,
}

impl VirtualBleBroker {
    pub fn router(self) -> Router {
        Router::new()
            .route("/healthz", get(|| async { StatusCode::OK }))
            .route("/ble/advertise", post(handle_advertise))
            .route("/ble/advertise/{peer_id}", delete(handle_unadvertise))
            .route("/ble/scan", get(handle_scan))
            .route("/ble/send/{peer_id}", post(handle_send))
            .route("/ble/recv/{peer_id}", get(handle_recv))
            .layer(middleware::from_fn(cors_middleware))
            .with_state(self)
    }
}

async fn cors_middleware(req: Request, next: Next) -> Response {
    let mut response = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    let headers = response.headers_mut();
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type, Authorization, X-Bitxu-Claim-Token"),
    );
    response
}

async fn handle_advertise(
    State(broker): State<VirtualBleBroker>,
    Json(ad): Json<PairingAdvertisement>,
) -> StatusCode {
    let mut guard = broker.state.write().await;
    guard.ads.insert(ad.peer_id.clone(), ad);
    StatusCode::NO_CONTENT
}

async fn handle_unadvertise(
    State(broker): State<VirtualBleBroker>,
    Path(peer_id): Path<String>,
) -> StatusCode {
    let mut guard = broker.state.write().await;
    guard.ads.remove(&peer_id);
    StatusCode::NO_CONTENT
}

async fn handle_scan(State(broker): State<VirtualBleBroker>) -> Json<Vec<PairingAdvertisement>> {
    let guard = broker.state.read().await;
    Json(guard.ads.values().cloned().collect())
}

async fn handle_send(
    State(broker): State<VirtualBleBroker>,
    Path(peer_id): Path<String>,
    Json(envelope): Json<PairingEnvelope>,
) -> StatusCode {
    let mut guard = broker.state.write().await;
    guard
        .mailboxes
        .entry(peer_id)
        .or_default()
        .push_back(envelope);
    StatusCode::ACCEPTED
}

async fn handle_recv(
    State(broker): State<VirtualBleBroker>,
    Path(peer_id): Path<String>,
) -> Json<Vec<PairingEnvelope>> {
    let mut guard = broker.state.write().await;
    let msgs = guard
        .mailboxes
        .get_mut(&peer_id)
        .map(|q| q.drain(..).collect())
        .unwrap_or_default();
    Json(msgs)
}

#[derive(Clone)]
pub struct VirtualBleTransport {
    base_url: String,
    client: reqwest::Client,
}

impl VirtualBleTransport {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn unadvertise(&self, peer_id: &str) -> Result<(), PairingError> {
        let resp = self
            .client
            .delete(format!("{}/ble/advertise/{peer_id}", self.base_url))
            .send()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(PairingError::Transport(format!(
                "unadvertise ha retornat estat {}",
                resp.status()
            )));
        }
        Ok(())
    }
}

#[async_trait]
impl PairingTransport for VirtualBleTransport {
    async fn advertise(&self, ad: PairingAdvertisement) -> Result<(), PairingError> {
        let resp = self
            .client
            .post(format!("{}/ble/advertise", self.base_url))
            .json(&ad)
            .send()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(PairingError::Transport(format!(
                "advertise ha retornat estat {}",
                resp.status()
            )));
        }
        Ok(())
    }

    async fn discover(&self) -> Result<Vec<PairingAdvertisement>, PairingError> {
        let resp = self
            .client
            .get(format!("{}/ble/scan", self.base_url))
            .send()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        resp.json::<Vec<PairingAdvertisement>>()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))
    }

    async fn send_to(
        &self,
        target_peer_id: &str,
        envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        let resp = self
            .client
            .post(format!("{}/ble/send/{target_peer_id}", self.base_url))
            .json(&envelope)
            .send()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(PairingError::Transport(format!(
                "send_to ha retornat estat {}",
                resp.status()
            )));
        }
        Ok(())
    }

    async fn recv(&self, peer_id: &str) -> Result<Vec<PairingEnvelope>, PairingError> {
        let resp = self
            .client
            .get(format!("{}/ble/recv/{peer_id}", self.base_url))
            .send()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        resp.json::<Vec<PairingEnvelope>>()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))
    }
}

pub async fn build_pairing_transport_from_env(
    peer_id: &str,
) -> Result<Arc<dyn PairingTransport>, PairingError> {
    let kind = env::var("BITXU_PAIR_TRANSPORT").unwrap_or_else(|_| "virtual_ble".into());
    match kind.as_str() {
        "ble" => {
            let adapter = env::var("BITXU_BLE_ADAPTER").unwrap_or_else(|_| "hci0".into());
            Ok(Arc::new(ble::BleTransport::new(adapter)))
        }
        "lan" => {
            let udp_bind = env::var("BITXU_LAN_UDP_BIND").unwrap_or_else(|_| "0.0.0.0:45123".into());
            let target =
                env::var("BITXU_LAN_DISCOVER_TARGET").unwrap_or_else(|_| "255.255.255.255:45123".into());
            let http_bind = env::var("BITXU_LAN_HTTP_BIND").unwrap_or_else(|_| "0.0.0.0:0".into());
            let tx = lan::LanDiscoveryTransport::bind(peer_id, &udp_bind, target, &http_bind).await?;
            Ok(Arc::new(tx))
        }
        _ => {
            let broker_url =
                env::var("BITXU_VIRTUAL_BLE_URL").unwrap_or_else(|_| "http://127.0.0.1:8095".into());
            Ok(Arc::new(VirtualBleTransport::new(broker_url)))
        }
    }
}
