use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::pairing::{NodeRegistrationRequest, PairingAdvertisement, PairingEnvelope};
use bitxu_paird::build_pairing_transport_from_env;
use bitxu_paird::node_agent::{
    collect_host_inventory, LinuxSystemdPowerControl, NodeAgentServer,
};
use bitxu_paird::wifi::{
    NetworkManagerWifiConfigurator, SimulatedWifiConfigurator, WifiConfigurator,
};
use bitxu_paird::VirtualBleBroker;
use chrono::Utc;
use serde_json::json;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::process::Command;
use tracing_subscriber::EnvFilter;

fn resolve_paird_state_dir() -> Option<PathBuf> {
    if let Ok(raw) = env::var("BITXU_STATE_DIR") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    if cfg!(target_os = "linux") {
        Some(PathBuf::from("/var/lib/bitxu/state"))
    } else {
        None
    }
}

fn wifi_sentinel_path(state_dir: &Path) -> PathBuf {
    state_dir.join("wifi-provisioned.done.json")
}

fn has_controller_provisioned_sentinel(state_dir: &Path) -> bool {
    wifi_sentinel_path(state_dir).is_file() || state_dir.join("server-bootstrap.done.json").is_file()
}

fn write_wifi_provisioned_sentinel(state_dir: &Path, peer_id: &str, ssid: &str) {
    let _ = std::fs::create_dir_all(state_dir);
    let path = wifi_sentinel_path(state_dir);
    let tmp = path.with_extension("json.tmp");
    let body = json!({
        "peer_id": peer_id,
        "ssid": ssid,
        "provisioned_at": Utc::now().to_rfc3339(),
    });
    if let Ok(raw) = serde_json::to_string_pretty(&body) {
        if std::fs::write(&tmp, raw).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

fn build_wifi_configurator() -> Arc<dyn WifiConfigurator> {
    let simulated = env::var("BITXU_WIFI_SIMULATED")
        .ok()
        .map(|v| v == "true" || v == "1")
        .unwrap_or(!cfg!(target_os = "linux"));
    if simulated {
        Arc::new(SimulatedWifiConfigurator::default())
    } else {
        Arc::new(NetworkManagerWifiConfigurator)
    }
}

async fn run_controller_daemon(peer_id: &str, ctl_url: &str) -> Result<(), String> {
    let tx = build_pairing_transport_from_env(peer_id)
        .await
        .map_err(|e| e.to_string())?;
    let wifi = build_wifi_configurator();
    let http = reqwest::Client::new();
    let state_dir = resolve_paird_state_dir();
    let mut pending_claim: Option<(String, Option<String>, Option<String>)> = None;

    tracing::info!(
        %peer_id,
        %ctl_url,
        wifi_backend = wifi.backend_name(),
        state_dir = ?state_dir,
        "bitxu-paird controller daemon arrencat"
    );

    loop {
        if let Some(ref dir) = state_dir {
            if has_controller_provisioned_sentinel(dir) {
                if let Some(active_ssid) = wifi.current_ssid().await {
                    tracing::debug!(
                        %peer_id,
                        %active_ssid,
                        "Controlador ja provisionat i Wi-Fi activa; s'omet l'anunci UNPROVISIONED_BLE"
                    );
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    continue;
                }
            }
        }

        if let Err(err) = tx
            .advertise(PairingAdvertisement {
                peer_id: peer_id.into(),
                role: "controller".into(),
                state: "UNPROVISIONED_BLE".into(),
                transport_mode: env::var("BITXU_PAIR_TRANSPORT").unwrap_or_else(|_| "ble".into()),
            })
            .await
        {
            tracing::warn!(%err, "Error anunciant BLE/LAN del controlador; reintentant en 3s");
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            continue;
        }

        if let Ok(msgs) = tx.recv(peer_id).await {
            for msg in msgs {
                match msg {
                    PairingEnvelope::BootstrapClaim {
                        claim_token,
                        timezone,
                        locale,
                    } => {
                        pending_claim = Some((claim_token, timezone, locale));
                    }
                    PairingEnvelope::WifiProvision(creds) => {
                        match wifi.connect(&creds.ssid, &creds.password).await {
                            Ok(msg_ok) => {
                                if let Some(ref dir) = state_dir {
                                    write_wifi_provisioned_sentinel(dir, peer_id, &creds.ssid);
                                }
                                let _ = tx
                                    .send_to(
                                        "bitxu-mobile-app",
                                        PairingEnvelope::WifiAck {
                                            ok: true,
                                            message: msg_ok,
                                        },
                                    )
                                    .await;
                                let m = collect_host_inventory(peer_id).await;
                                let (claim_tok, tz, loc) = pending_claim
                                    .take()
                                    .map(|(c, t, l)| (Some(c), t, l))
                                    .unwrap_or((None, None, None));
                                let _ = http
                                    .post(format!("{ctl_url}/api/pairing/wifi"))
                                    .json(&json!({
                                        "ssid": creds.ssid,
                                        "password": creds.password,
                                        "claim_token": claim_tok,
                                        "timezone": tz,
                                        "locale": loc,
                                        "controller_inventory": NodeInventory {
                                            node_id: peer_id.into(),
                                            hostname: m.hostname,
                                            role: NodeRole::Controller,
                                            arch: if m.arch == "amd64" { Arch::Amd64 } else { Arch::Arm64 },
                                            cpu_cores: m.cpu_cores,
                                            ram_mb: m.ram_mb,
                                            disk_gb: m.disk_gb,
                                            accelerators: vec![],
                                        }
                                    }))
                                    .send()
                                    .await;
                            }
                            Err(err) => {
                                let _ = tx
                                    .send_to(
                                        "bitxu-mobile-app",
                                        PairingEnvelope::WifiAck {
                                            ok: false,
                                            message: err,
                                        },
                                    )
                                    .await;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    }
}

async fn run_node_daemon(peer_id: &str, agent_port: u16) -> Result<(), String> {
    let agent = NodeAgentServer::with_power_control(peer_id, Arc::new(LinuxSystemdPowerControl));
    let health_url = agent.spawn(&format!("0.0.0.0:{agent_port}")).await?;
    let tx = build_pairing_transport_from_env(peer_id)
        .await
        .map_err(|e| e.to_string())?;
    let wifi = build_wifi_configurator();
    let http = reqwest::Client::new();

    tracing::info!(%peer_id, %health_url, "bitxu-paird node daemon arrencat");

    loop {
        let ads = tx.discover().await.unwrap_or_default();
        if let Some(ctrl) = ads.iter().find(|a| a.role == "controller") {
            let m = collect_host_inventory(peer_id).await;
            let _ = tx
                .send_to(
                    &ctrl.peer_id,
                    PairingEnvelope::NodeRegister(NodeRegistrationRequest {
                        inventory: NodeInventory {
                            node_id: peer_id.into(),
                            hostname: m.hostname,
                            role: NodeRole::StackableNode,
                            arch: if m.arch == "amd64" {
                                Arch::Amd64
                            } else {
                                Arch::Arm64
                            },
                            cpu_cores: m.cpu_cores,
                            ram_mb: m.ram_mb,
                            disk_gb: m.disk_gb,
                            accelerators: vec![],
                        },
                        bundled_module: None,
                        health_url: Some(health_url.clone()),
                    }),
                )
                .await;
        }

        if let Ok(msgs) = tx.recv(peer_id).await {
            for msg in msgs {
                if let PairingEnvelope::NodeApproval(grant) = msg {
                    if let Some(ref creds) = grant.wifi {
                        let _ = wifi.connect(&creds.ssid, &creds.password).await;
                    }
                    let _ = http
                        .post(format!("{}/api/nodes/register", grant.controller_endpoint))
                        .send()
                        .await;
                    if env::var("BITXU_REAL_K3S_JOIN").ok().as_deref() == Some("true")
                        && cfg!(target_os = "linux")
                    {
                        let _ = Command::new("sh")
                            .args([
                                "-c",
                                "curl -sfL https://get.k3s.io | K3S_URL=\"$0\" K3S_TOKEN=\"$1\" sh -",
                                &grant.controller_endpoint,
                                &grant.join_token,
                            ])
                            .output()
                            .await;
                    }
                    tracing::info!(%peer_id, endpoint = %grant.controller_endpoint, "Node aprovat i llest");
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let role = env::var("BITXU_PAIR_ROLE")
        .or_else(|_| env::var("BITXU_PAIR_MODE"))
        .unwrap_or_else(|_| "broker".into());
    let peer_id = env::var("BITXU_NODE_ID").unwrap_or_else(|_| "bitxu-node-01".into());
    let ctl_url =
        env::var("BITXU_CTL_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".into());
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8095);

    match role.as_str() {
        "controller" => {
            if let Err(e) = run_controller_daemon(&peer_id, &ctl_url).await {
                tracing::error!(%e, "Error al dimoni controlador bitxu-paird");
                std::process::exit(1);
            }
        }
        "node" => {
            if let Err(e) = run_node_daemon(&peer_id, port).await {
                tracing::error!(%e, "Error al dimoni node bitxu-paird");
                std::process::exit(1);
            }
        }
        _ => {
            let addr = format!("0.0.0.0:{port}");
            let listener = tokio::net::TcpListener::bind(&addr)
                .await
                .expect("No s'ha pogut obrir el port del broker VirtualBLE");
            tracing::info!("bitxu-paird VirtualBLE broker escoltant a {addr}");
            axum::serve(listener, VirtualBleBroker::default().router())
                .await
                .expect("Error servint VirtualBLE broker");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_provision_sentinel_prevents_repeated_ble_onboarding_advertise() {
        let dir = std::env::temp_dir().join(format!("bitxu-paird-sentinel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!has_controller_provisioned_sentinel(&dir));
        write_wifi_provisioned_sentinel(&dir, "orange-pi-4-pro", "CasaBitxu-5G");
        assert!(has_controller_provisioned_sentinel(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
