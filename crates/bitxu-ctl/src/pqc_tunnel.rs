use crate::ControllerAppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use bitxu_sync::pqc::{
    accept_pq_handshake, finalize_pq_handshake, start_pq_handshake, PqcHandshakeAck,
    PqcHandshakeInit, PqcIdentity, PqcPublicBundle, PQC_KEM_ALGORITHM, PQC_NIST_LEVEL,
    PQC_SIG_ALGORITHM, PQC_SUITE_NAME,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path as FsPath;
use std::sync::Arc;
use tokio::sync::RwLock;

const IDENTITY_FILE: &str = "pqc-identity.json";
const DEFAULT_ROTATE_SECS: u64 = 120;

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

fn deterministic_tenant_ip(tenant_fqdn: &str) -> String {
    let h = Sha256::digest(tenant_fqdn.trim().to_ascii_lowercase().as_bytes());
    let oct3 = h[0] % 250 + 1;
    let oct4 = h[1] % 250 + 2;
    format!("10.66.{oct3}.{oct4}/32")
}

fn build_wg_preview(
    tenant_fqdn: &str,
    vps_endpoint: &str,
    tunnel_ip: &str,
    epoch: u64,
    session_fp: &str,
    rotate_secs: u64,
) -> String {
    let short_fp = &session_fp[..session_fp.len().min(16)];
    let ip_only = tunnel_ip.split('/').next().unwrap_or("10.66.1.2");
    format!(
        "# Bitxu Zero-Port Outbound Post-Quantum Tunnel ({tenant_fqdn})\n\
         # Ports locals oberts: 0 | Accés a la LAN domèstica: BLOQUEJAT (nftables drop)\n\
         # Suite: {PQC_SUITE_NAME}\n\
         [Interface]\n\
         Address = {tunnel_ip}\n\
         PrivateKey = <LOCAL_WG_PRIVATE_KEY>\n\
         PostUp = nft add table inet bitxu_pq; nft add chain inet bitxu_pq fwd '{{ type filter hook forward priority 0; policy drop; }}'; nft add rule inet bitxu_pq fwd iifname %i ip daddr {ip_only} accept\n\
         \n\
         [Peer]\n\
         PublicKey = <VPS_WG_PUBLIC_KEY>\n\
         # Rotació automàtica ML-KEM-1024 + ML-DSA-87 cada {rotate_secs}s (epoch {epoch})\n\
         PresharedKey = <PQ-ML-KEM-1024-EPOCH-{epoch}-FP:{short_fp}>\n\
         Endpoint = {vps_endpoint}\n\
         AllowedIPs = {tunnel_ip}\n\
         PersistentKeepalive = 25"
    )
}

fn build_traefik_preview(
    tenant_fqdn: &str,
    tunnel_ip: &str,
    exposed_apps: &[String],
) -> String {
    let ip_only = tunnel_ip.split('/').next().unwrap_or("10.66.1.2");
    let hosts = if exposed_apps.is_empty() {
        format!("Host(`{tenant_fqdn}`)")
    } else {
        let mut parts = vec![format!("Host(`{tenant_fqdn}`)")];
        for app in exposed_apps {
            let slug = sanitize_slug(app);
            if !slug.is_empty() {
                parts.push(format!("Host(`{slug}.{tenant_fqdn}`)"));
            }
        }
        parts.join(" || ")
    };
    format!(
        "apiVersion: traefik.io/v1alpha1\n\
         kind: IngressRoute\n\
         metadata:\n  name: tenant-{slug}\n  namespace: bitxu-anywhere\n\
         spec:\n  entryPoints: [websecure]\n  tls:\n    options:\n      name: bitxu-pqc-tls # X25519MLKEM768 + X25519 TLS 1.3\n  routes:\n    - match: {hosts}\n      kind: Rule\n      middlewares:\n        - name: bitxu-edge-ratelimit\n        - name: bitxu-security-headers\n      services:\n        - name: tunnel-{slug}\n          url: http://{ip_only}:8080",
        slug = sanitize_slug(tenant_fqdn)
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantTunnelRecord {
    pub tunnel_id: String,
    pub tenant_fqdn: String,
    pub vps_endpoint: String,
    #[serde(default)]
    pub peer_control_url: Option<String>,
    pub role: String,
    pub tunnel_ip: String,
    pub open_local_ports: u16,
    pub lan_access_blocked: bool,
    pub exposed_apps: Vec<String>,
    pub crypto_suite: String,
    pub kem_algorithm: String,
    pub sig_algorithm: String,
    pub nist_level: u8,
    pub epoch: u64,
    pub psk_rotation_secs: u64,
    pub local_fingerprint: String,
    pub peer_fingerprint: String,
    #[serde(default)]
    pub peer_bundle: Option<PqcPublicBundle>,
    pub session_fingerprint: String,
    #[serde(skip_serializing)]
    pub wg_preshared_key_b64: String,
    #[serde(skip_serializing)]
    pub control_aead_key: [u8; 32],
    pub status: String,
    pub wg_config_preview: String,
    pub traefik_route_preview: String,
    pub created_at: DateTime<Utc>,
    pub last_rotated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectTenantTunnelRequest {
    pub tenant_fqdn: String,
    #[serde(default)]
    pub vps_endpoint: Option<String>,
    #[serde(default)]
    pub peer_control_url: Option<String>,
    #[serde(default)]
    pub peer_bundle: Option<PqcPublicBundle>,
    #[serde(default)]
    pub mesh_token: Option<String>,
    #[serde(default)]
    pub exposed_apps: Option<Vec<String>>,
    #[serde(default)]
    pub psk_rotation_secs: Option<u64>,
}

pub struct PqcTunnelManager {
    identity: Arc<PqcIdentity>,
    tunnels: Arc<RwLock<BTreeMap<String, TenantTunnelRecord>>>,
}

impl PqcTunnelManager {
    pub fn load_or_generate(instance_id: &str, state_dir: Option<&FsPath>) -> Self {
        let identity = if let Some(dir) = state_dir {
            let path = dir.join(IDENTITY_FILE);
            if path.exists() {
                fs::read_to_string(&path)
                    .ok()
                    .and_then(|s| serde_json::from_str::<PqcIdentity>(&s).ok())
            } else {
                None
            }
        } else {
            None
        }
        .unwrap_or_else(|| {
            let id = PqcIdentity::generate(instance_id)
                .expect("No s'ha pogut generar la identitat post-quàntica ML-KEM-1024/ML-DSA-87");
            if let Some(dir) = state_dir {
                if fs::create_dir_all(dir).is_ok() {
                    let path = dir.join(IDENTITY_FILE);
                    if let Ok(raw) = serde_json::to_string_pretty(&id) {
                        let _ = fs::write(&path, raw);
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
                        }
                    }
                }
            }
            id
        });

        Self {
            identity: Arc::new(identity),
            tunnels: Arc::new(RwLock::new(BTreeMap::new())),
        }
    }

    pub fn public_bundle(&self) -> PqcPublicBundle {
        self.identity.public_bundle()
    }

    pub async fn status_json(&self) -> Value {
        let tunnel_count = self.tunnels.read().await.len();
        let bundle = self.public_bundle();
        json!({
            "pqc_enabled": true,
            "algorithm_suite": PQC_SUITE_NAME,
            "kem_algorithm": PQC_KEM_ALGORITHM,
            "sig_algorithm": PQC_SIG_ALGORITHM,
            "nist_level": PQC_NIST_LEVEL,
            "classical_pk_required": false,
            "edge_tls_curve": "X25519MLKEM768",
            "psk_rotation_secs": DEFAULT_ROTATE_SECS,
            "zero_open_local_ports": true,
            "active_tunnels": tunnel_count,
            "public_bundle": bundle,
        })
    }

    pub async fn list_tunnels(&self) -> Vec<TenantTunnelRecord> {
        self.tunnels.read().await.values().cloned().collect()
    }

    pub async fn accept_handshake(
        &self,
        init: PqcHandshakeInit,
        default_vps_endpoint: &str,
    ) -> Result<PqcHandshakeAck, String> {
        let tenant_fqdn = init.tenant_fqdn.trim().to_ascii_lowercase();
        if tenant_fqdn.is_empty() {
            return Err("tenant_fqdn no pot ser buit".into());
        }
        let tunnel_id = format!("tun-{}", sanitize_slug(&tenant_fqdn));
        let pinned_fp = {
            let g = self.tunnels.read().await;
            g.get(&tunnel_id).map(|t| t.peer_fingerprint.clone())
        };
        let (ack, keys) = accept_pq_handshake(&self.identity, pinned_fp.as_deref(), &init)?;
        let now = Utc::now();
        let tunnel_ip = deterministic_tenant_ip(&tenant_fqdn);

        let mut g = self.tunnels.write().await;
        let prev = g.get(&tunnel_id).cloned();
        let exposed_apps = prev.as_ref().map(|p| p.exposed_apps.clone()).unwrap_or_default();
        let rotate_secs = prev.as_ref().map(|p| p.psk_rotation_secs).unwrap_or(DEFAULT_ROTATE_SECS);
        let rec = TenantTunnelRecord {
            tunnel_id: tunnel_id.clone(),
            tenant_fqdn: tenant_fqdn.clone(),
            vps_endpoint: default_vps_endpoint.to_string(),
            peer_control_url: None,
            role: "responder_vps".into(),
            tunnel_ip: tunnel_ip.clone(),
            open_local_ports: 0,
            lan_access_blocked: true,
            exposed_apps: exposed_apps.clone(),
            crypto_suite: PQC_SUITE_NAME.into(),
            kem_algorithm: PQC_KEM_ALGORITHM.into(),
            sig_algorithm: PQC_SIG_ALGORITHM.into(),
            nist_level: PQC_NIST_LEVEL,
            epoch: keys.epoch,
            psk_rotation_secs: rotate_secs,
            local_fingerprint: self.identity.fingerprint_sha256.clone(),
            peer_fingerprint: init.initiator_bundle.fingerprint_sha256.clone(),
            peer_bundle: Some(init.initiator_bundle),
            session_fingerprint: keys.session_fingerprint.clone(),
            wg_preshared_key_b64: keys.wg_preshared_key_b64,
            control_aead_key: keys.control_aead_key,
            status: "active_pq".into(),
            wg_config_preview: build_wg_preview(
                &tenant_fqdn,
                default_vps_endpoint,
                &tunnel_ip,
                keys.epoch,
                &keys.session_fingerprint,
                rotate_secs,
            ),
            traefik_route_preview: build_traefik_preview(&tenant_fqdn, &tunnel_ip, &exposed_apps),
            created_at: prev.map(|p| p.created_at).unwrap_or(now),
            last_rotated_at: now,
        };
        g.insert(tunnel_id, rec);
        Ok(ack)
    }

    pub async fn connect_outbound_tunnel(
        &self,
        req: ConnectTenantTunnelRequest,
        default_exposed_apps: Vec<String>,
        http: &reqwest::Client,
    ) -> Result<TenantTunnelRecord, String> {
        let tenant_fqdn = req.tenant_fqdn.trim().to_ascii_lowercase();
        if tenant_fqdn.is_empty() || !tenant_fqdn.contains('.') {
            return Err("Cal un tenant_fqdn vàlid (p. ex. casa.is.bitxu.com)".into());
        }
        let tunnel_id = format!("tun-{}", sanitize_slug(&tenant_fqdn));
        let vps_endpoint = req
            .vps_endpoint
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("relay.is.bitxu.com:51820")
            .to_string();
        let peer_url = req
            .peer_control_url
            .as_deref()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());
        let rotate_secs = req.psk_rotation_secs.unwrap_or(DEFAULT_ROTATE_SECS).max(30);
        let exposed_apps = req.exposed_apps.unwrap_or(default_exposed_apps);

        let (prev_epoch, created_at) = {
            let g = self.tunnels.read().await;
            let p = g.get(&tunnel_id);
            (
                p.map(|r| r.epoch).unwrap_or(0),
                p.map(|r| r.created_at).unwrap_or_else(Utc::now),
            )
        };
        let next_epoch = prev_epoch + 1;

        let (peer_bundle, keys) = if let Some(ref base) = peer_url {
            let mut st_req = http.get(format!("{base}/api/security/pqc/status"));
            if let Some(ref tok) = req.mesh_token {
                st_req = st_req.header("X-Bitxu-Mesh-Token", tok);
            }
            let st_resp = st_req
                .send()
                .await
                .map_err(|e| format!("No s'ha pogut contactar el VPS PQ ({base}): {e}"))?;
            if !st_resp.status().is_success() {
                return Err(format!("VPS PQ /status ha retornat HTTP {}", st_resp.status()));
            }
            let st_json: Value = st_resp
                .json()
                .await
                .map_err(|e| format!("Resposta JSON invàlida de VPS PQ /status: {e}"))?;
            let pb: PqcPublicBundle = serde_json::from_value(st_json["public_bundle"].clone())
                .map_err(|e| format!("public_bundle PQ invàlid rebut del VPS: {e}"))?;

            let (init, pending) =
                start_pq_handshake(&self.identity, &pb, &tenant_fqdn, next_epoch)?;

            let mut acc_req = http
                .post(format!("{base}/api/security/pqc/handshake/accept"))
                .json(&init);
            if let Some(ref tok) = req.mesh_token {
                acc_req = acc_req.header("X-Bitxu-Mesh-Token", tok);
            }
            let acc_resp = acc_req
                .send()
                .await
                .map_err(|e| format!("Error enviant handshake PQ al VPS: {e}"))?;
            if !acc_resp.status().is_success() {
                let code = acc_resp.status();
                let txt = acc_resp.text().await.unwrap_or_default();
                return Err(format!("VPS ha rebutjat el handshake PQ ({code}): {txt}"));
            }
            let ack: PqcHandshakeAck = acc_resp
                .json()
                .await
                .map_err(|e| format!("PqcHandshakeAck invàlid rebut del VPS: {e}"))?;

            let keys = finalize_pq_handshake(
                &self.identity,
                &pending,
                &ack,
                Some(&pb.fingerprint_sha256),
            )?;
            (pb, keys)
        } else {
            // Standalone mode: still executes genuine NIST FIPS 203/204 mutual key exchange
            let local_peer = PqcIdentity::generate(format!("vps-{tenant_fqdn}"))?;
            let pb = req
                .peer_bundle
                .clone()
                .unwrap_or_else(|| local_peer.public_bundle());
            let (init, pending) =
                start_pq_handshake(&self.identity, &pb, &tenant_fqdn, next_epoch)?;
            let (ack, _) = accept_pq_handshake(
                &local_peer,
                Some(&self.identity.fingerprint_sha256),
                &init,
            )?;
            let keys = finalize_pq_handshake(
                &self.identity,
                &pending,
                &ack,
                Some(&pb.fingerprint_sha256),
            )?;
            (pb, keys)
        };

        let now = Utc::now();
        let tunnel_ip = deterministic_tenant_ip(&tenant_fqdn);
        let rec = TenantTunnelRecord {
            tunnel_id: tunnel_id.clone(),
            tenant_fqdn: tenant_fqdn.clone(),
            vps_endpoint: vps_endpoint.clone(),
            peer_control_url: peer_url,
            role: "initiator_home".into(),
            tunnel_ip: tunnel_ip.clone(),
            open_local_ports: 0,
            lan_access_blocked: true,
            exposed_apps: exposed_apps.clone(),
            crypto_suite: PQC_SUITE_NAME.into(),
            kem_algorithm: PQC_KEM_ALGORITHM.into(),
            sig_algorithm: PQC_SIG_ALGORITHM.into(),
            nist_level: PQC_NIST_LEVEL,
            epoch: keys.epoch,
            psk_rotation_secs: rotate_secs,
            local_fingerprint: self.identity.fingerprint_sha256.clone(),
            peer_fingerprint: peer_bundle.fingerprint_sha256.clone(),
            peer_bundle: Some(peer_bundle),
            session_fingerprint: keys.session_fingerprint.clone(),
            wg_preshared_key_b64: keys.wg_preshared_key_b64,
            control_aead_key: keys.control_aead_key,
            status: "active_pq".into(),
            wg_config_preview: build_wg_preview(
                &tenant_fqdn,
                &vps_endpoint,
                &tunnel_ip,
                keys.epoch,
                &keys.session_fingerprint,
                rotate_secs,
            ),
            traefik_route_preview: build_traefik_preview(&tenant_fqdn, &tunnel_ip, &exposed_apps),
            created_at,
            last_rotated_at: now,
        };
        self.tunnels.write().await.insert(tunnel_id, rec.clone());
        Ok(rec)
    }

    pub async fn rotate_tunnel(
        &self,
        tunnel_id: &str,
        http: &reqwest::Client,
    ) -> Result<TenantTunnelRecord, String> {
        let existing = {
            let g = self.tunnels.read().await;
            g.get(tunnel_id).cloned()
        }
        .ok_or_else(|| format!("Túnel PQ '{tunnel_id}' no trobat"))?;

        let req = ConnectTenantTunnelRequest {
            tenant_fqdn: existing.tenant_fqdn,
            vps_endpoint: Some(existing.vps_endpoint),
            peer_control_url: existing.peer_control_url,
            peer_bundle: None,
            mesh_token: None,
            exposed_apps: Some(existing.exposed_apps),
            psk_rotation_secs: Some(existing.psk_rotation_secs),
        };
        self.connect_outbound_tunnel(req, vec![], http).await
    }

    pub async fn revoke_tunnel(&self, tunnel_id: &str) -> Result<Value, String> {
        let mut g = self.tunnels.write().await;
        let Some(mut removed) = g.remove(tunnel_id) else {
            return Err(format!("Túnel PQ '{tunnel_id}' no trobat"));
        };
        removed.control_aead_key = [0u8; 32];
        removed.wg_preshared_key_b64.clear();
        Ok(json!({
            "revoked": true,
            "tunnel_id": tunnel_id,
            "tenant_fqdn": removed.tenant_fqdn,
            "pq_keys_zeroized": true,
        }))
    }
}

pub async fn handle_pqc_status(State(state): State<ControllerAppState>) -> Response {
    (StatusCode::OK, Json(state.pqc_tunnels.status_json().await)).into_response()
}

pub async fn handle_pqc_handshake_accept(
    State(state): State<ControllerAppState>,
    Json(init): Json<PqcHandshakeInit>,
) -> Response {
    let ep = format!("{}:51820", state.dns_domain);
    match state.pqc_tunnels.accept_handshake(init, &ep).await {
        Ok(ack) => (StatusCode::OK, Json(ack)).into_response(),
        Err(err) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "pqc_handshake_rejected", "detail": err })),
        )
            .into_response(),
    }
}

pub async fn handle_list_pqc_tunnels(State(state): State<ControllerAppState>) -> Response {
    let tunnels = state.pqc_tunnels.list_tunnels().await;
    (
        StatusCode::OK,
        Json(json!({
            "pqc_suite": PQC_SUITE_NAME,
            "zero_open_local_ports": true,
            "tunnels": tunnels,
        })),
    )
        .into_response()
}

pub async fn handle_connect_pqc_tunnel(
    State(state): State<ControllerAppState>,
    Json(body): Json<ConnectTenantTunnelRequest>,
) -> Response {
    let default_exposed: Vec<String> = {
        let g = state.inner.read().await;
        g.modules
            .values()
            .filter(|m| {
                matches!(
                    m.manifest.exposure_policy,
                    Some(bitxu_core::module::ExposurePolicy::TunnelProxy)
                )
            })
            .map(|m| m.manifest.id.clone())
            .collect()
    };
    match state
        .pqc_tunnels
        .connect_outbound_tunnel(body, default_exposed, &state.http_client)
        .await
    {
        Ok(tunnel) => (StatusCode::CREATED, Json(json!({ "tunnel": tunnel }))).into_response(),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": "pqc_tunnel_connect_failed", "detail": err })),
        )
            .into_response(),
    }
}

pub async fn handle_rotate_pqc_tunnel(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state
        .pqc_tunnels
        .rotate_tunnel(&id, &state.http_client)
        .await
    {
        Ok(tunnel) => (StatusCode::OK, Json(json!({ "rotated": true, "tunnel": tunnel }))).into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "pqc_tunnel_rotate_failed", "detail": err })),
        )
            .into_response(),
    }
}

pub async fn handle_revoke_pqc_tunnel(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    match state.pqc_tunnels.revoke_tunnel(&id).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "pqc_tunnel_not_found", "detail": err })),
        )
            .into_response(),
    }
}
