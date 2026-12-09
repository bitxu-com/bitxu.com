use async_trait::async_trait;
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use bitxu_core::pairing::{PairingAdvertisement, PairingEnvelope, PairingError, PairingTransport};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::RwLock;

const DISCOVER_MAGIC: &[u8] = b"BITXU_DISCOVER_V1";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LanBeacon {
    ad: PairingAdvertisement,
    http_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LanWireMessage {
    from_peer_id: String,
    reply_http_url: String,
    envelope: PairingEnvelope,
}

#[derive(Default)]
struct LanInner {
    local_ad: Option<PairingAdvertisement>,
    peer_urls: BTreeMap<String, String>,
    mailboxes: HashMap<String, VecDeque<PairingEnvelope>>,
}

#[derive(Clone)]
pub struct LanDiscoveryTransport {
    peer_id: String,
    discovery_target: String,
    udp_local_addr: SocketAddr,
    http_base_url: String,
    client: reqwest::Client,
    inner: Arc<RwLock<LanInner>>,
}

impl LanDiscoveryTransport {
    pub async fn bind(
        peer_id: impl Into<String>,
        udp_bind: &str,
        discovery_target: impl Into<String>,
        http_bind: &str,
    ) -> Result<Self, PairingError> {
        let peer_id = peer_id.into();
        let discovery_target = discovery_target.into();

        let http_listener = TcpListener::bind(http_bind)
            .await
            .map_err(|e| PairingError::Transport(format!("Error obrint HTTP LAN '{http_bind}': {e}")))?;
        let http_addr = http_listener
            .local_addr()
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        let http_base_url = format!("http://{http_addr}");

        let udp_socket = UdpSocket::bind(udp_bind)
            .await
            .map_err(|e| PairingError::Transport(format!("Error obrint UDP LAN '{udp_bind}': {e}")))?;
        let _ = udp_socket.set_broadcast(true);
        let udp_local_addr = udp_socket
            .local_addr()
            .map_err(|e| PairingError::Transport(e.to_string()))?;

        let inner = Arc::new(RwLock::new(LanInner::default()));
        let app = Router::new()
            .route("/pair/envelope", post(handle_lan_envelope))
            .with_state(inner.clone());

        tokio::spawn(async move {
            let _ = axum::serve(http_listener, app).await;
        });

        let udp_arc = Arc::new(udp_socket);
        let responder_udp = udp_arc.clone();
        let responder_inner = inner.clone();
        let responder_http_url = http_base_url.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            while let Ok((len, src)) = responder_udp.recv_from(&mut buf).await {
                if &buf[..len] == DISCOVER_MAGIC {
                    if let Some(ad) = responder_inner.read().await.local_ad.clone() {
                        let beacon = LanBeacon {
                            ad,
                            http_url: responder_http_url.clone(),
                        };
                        if let Ok(bytes) = serde_json::to_vec(&beacon) {
                            let _ = responder_udp.send_to(&bytes, src).await;
                        }
                    }
                }
            }
        });

        Ok(Self {
            peer_id,
            discovery_target,
            udp_local_addr,
            http_base_url,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            inner,
        })
    }

    pub fn udp_local_addr(&self) -> SocketAddr {
        self.udp_local_addr
    }

    pub fn http_base_url(&self) -> &str {
        &self.http_base_url
    }
}

async fn handle_lan_envelope(
    State(inner): State<Arc<RwLock<LanInner>>>,
    Json(msg): Json<LanWireMessage>,
) -> StatusCode {
    let mut guard = inner.write().await;
    guard
        .peer_urls
        .insert(msg.from_peer_id.clone(), msg.reply_http_url);
    guard
        .mailboxes
        .entry(msg.from_peer_id)
        .or_default()
        .push_back(msg.envelope);
    StatusCode::ACCEPTED
}

#[async_trait]
impl PairingTransport for LanDiscoveryTransport {
    async fn advertise(&self, ad: PairingAdvertisement) -> Result<(), PairingError> {
        {
            let mut guard = self.inner.write().await;
            guard.local_ad = Some(ad.clone());
        }
        let beacon = LanBeacon {
            ad,
            http_url: self.http_base_url.clone(),
        };
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0").await {
            let _ = sock.set_broadcast(true);
            if let Ok(bytes) = serde_json::to_vec(&beacon) {
                let _ = sock.send_to(&bytes, &self.discovery_target).await;
            }
        }
        Ok(())
    }

    async fn discover(&self) -> Result<Vec<PairingAdvertisement>, PairingError> {
        let bind_addr = if self.discovery_target.starts_with("127.0.0.1:") {
            "127.0.0.1:0"
        } else {
            "0.0.0.0:0"
        };
        let sock = UdpSocket::bind(bind_addr)
            .await
            .map_err(|e| PairingError::Transport(format!("Error obrint socket discover UDP: {e}")))?;
        let _ = sock.set_broadcast(true);
        sock.send_to(DISCOVER_MAGIC, &self.discovery_target)
            .await
            .map_err(|e| {
                PairingError::Transport(format!(
                    "Error enviant BITXU_DISCOVER_V1 a '{}': {e}",
                    self.discovery_target
                ))
            })?;

        let mut found = BTreeMap::new();
        let mut urls = BTreeMap::new();
        let mut buf = [0u8; 4096];
        let deadline = tokio::time::Instant::now() + Duration::from_millis(180);

        loop {
            let now = tokio::time::Instant::now();
            if now >= deadline {
                break;
            }
            let remaining = deadline - now;
            match tokio::time::timeout(remaining, sock.recv_from(&mut buf)).await {
                Ok(Ok((len, _))) => {
                    if let Ok(beacon) = serde_json::from_slice::<LanBeacon>(&buf[..len]) {
                        urls.insert(beacon.ad.peer_id.clone(), beacon.http_url);
                        found.insert(beacon.ad.peer_id.clone(), beacon.ad);
                    }
                }
                _ => break,
            }
        }

        if !urls.is_empty() {
            let mut guard = self.inner.write().await;
            for (k, v) in urls {
                guard.peer_urls.insert(k, v);
            }
        }

        Ok(found.into_values().collect())
    }

    async fn send_to(
        &self,
        target_peer_id: &str,
        envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        let target_url = {
            let guard = self.inner.read().await;
            guard.peer_urls.get(target_peer_id).cloned()
        };
        let Some(base) = target_url else {
            return Err(PairingError::Transport(format!(
                "No es coneix l'endpoint HTTP LAN per a '{target_peer_id}' (executa discover() abans)"
            )));
        };

        let wire = LanWireMessage {
            from_peer_id: self.peer_id.clone(),
            reply_http_url: self.http_base_url.clone(),
            envelope,
        };
        let resp = self
            .client
            .post(format!("{}/pair/envelope", base.trim_end_matches('/')))
            .json(&wire)
            .send()
            .await
            .map_err(|e| PairingError::Transport(format!("Error enviant missatge LAN HTTP: {e}")))?;
        if !resp.status().is_success() {
            return Err(PairingError::Transport(format!(
                "LAN HTTP send_to ha retornat {}",
                resp.status()
            )));
        }
        Ok(())
    }

    async fn recv(&self, _peer_id: &str) -> Result<Vec<PairingEnvelope>, PairingError> {
        let mut guard = self.inner.write().await;
        let mut all = Vec::new();
        for queue in guard.mailboxes.values_mut() {
            all.extend(queue.drain(..));
        }
        Ok(all)
    }
}
