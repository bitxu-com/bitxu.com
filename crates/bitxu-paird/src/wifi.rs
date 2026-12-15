use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::process::Command;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WifiNetworkInfo {
    pub ssid: String,
    pub signal: u8,
    pub security: String,
    pub active: bool,
}

#[async_trait]
pub trait WifiConfigurator: Send + Sync {
    fn backend_name(&self) -> &'static str;
    async fn scan_networks(&self) -> Result<Vec<WifiNetworkInfo>, String>;
    async fn connect(&self, ssid: &str, password: &str) -> Result<String, String>;
    async fn connection_state(&self) -> Result<Option<String>, String>;
    async fn current_ssid(&self) -> Option<String> {
        self.connection_state().await.ok().flatten()
    }
    async fn disconnect(&self) -> Result<(), String>;
}

/// Split `nmcli -t` colon-delimited output while respecting `\\:` escaped colons inside SSIDs.
pub fn split_nmcli_terse_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == ':' {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    fields.push(current);
    fields
}

/// Parse lines from `nmcli -t -f ACTIVE,SSID,SIGNAL,SECURITY device wifi list`.
pub fn parse_nmcli_wifi_list(output: &str) -> Vec<WifiNetworkInfo> {
    let mut out = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let fields = split_nmcli_terse_fields(trimmed);
        if fields.len() < 4 {
            continue;
        }
        let active = fields[0].eq_ignore_ascii_case("yes") || fields[0] == "*";
        let ssid = fields[1].trim().to_string();
        if ssid.is_empty() {
            continue;
        }
        let signal = fields[2].trim().parse::<u8>().unwrap_or(0);
        let security = fields[3].trim().to_string();
        out.push(WifiNetworkInfo {
            ssid,
            signal,
            security,
            active,
        });
    }
    out
}

#[derive(Clone, Default)]
pub struct NetworkManagerWifiConfigurator;

#[async_trait]
impl WifiConfigurator for NetworkManagerWifiConfigurator {
    fn backend_name(&self) -> &'static str {
        "networkmanager_nmcli"
    }

    async fn scan_networks(&self) -> Result<Vec<WifiNetworkInfo>, String> {
        let out = Command::new("nmcli")
            .args([
                "-t",
                "-f",
                "ACTIVE,SSID,SIGNAL,SECURITY",
                "device",
                "wifi",
                "list",
            ])
            .output()
            .await
            .map_err(|e| format!("Error executant nmcli scan: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "nmcli wifi list ha fallat: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(parse_nmcli_wifi_list(&String::from_utf8_lossy(&out.stdout)))
    }

    async fn connect(&self, ssid: &str, password: &str) -> Result<String, String> {
        if ssid.trim().is_empty() {
            return Err("L'SSID Wi-Fi no pot ser buit".into());
        }
        let mut cmd = Command::new("nmcli");
        cmd.args(["device", "wifi", "connect", ssid]);
        if !password.is_empty() {
            cmd.args(["password", password]);
        }
        let out = cmd
            .output()
            .await
            .map_err(|e| format!("Error executant nmcli connect: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            Err(format!(
                "No s'ha pogut connectar a Wi-Fi '{}': {}",
                ssid,
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }

    async fn connection_state(&self) -> Result<Option<String>, String> {
        let out = Command::new("nmcli")
            .args(["-t", "-f", "ACTIVE,SSID", "device", "wifi"])
            .output()
            .await
            .map_err(|e| format!("Error consultant estat Wi-Fi nmcli: {e}"))?;
        if !out.status.success() {
            return Ok(None);
        }
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let fields = split_nmcli_terse_fields(line);
            if fields.len() >= 2 && (fields[0].eq_ignore_ascii_case("yes") || fields[0] == "*") {
                return Ok(Some(fields[1].clone()));
            }
        }
        Ok(None)
    }

    async fn disconnect(&self) -> Result<(), String> {
        let out = Command::new("nmcli")
            .args(["device", "disconnect", "wlan0"])
            .output()
            .await
            .map_err(|e| format!("Error desconnectant Wi-Fi: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

#[derive(Clone, Default)]
pub struct SimulatedWifiConfigurator {
    active_ssid: Arc<RwLock<Option<String>>>,
}

#[async_trait]
impl WifiConfigurator for SimulatedWifiConfigurator {
    fn backend_name(&self) -> &'static str {
        "simulated_wifi"
    }

    async fn scan_networks(&self) -> Result<Vec<WifiNetworkInfo>, String> {
        let active = self.active_ssid.read().await.clone();
        Ok(vec![
            WifiNetworkInfo {
                ssid: "CasaBitxu-5G".into(),
                signal: 88,
                security: "WPA2".into(),
                active: active.as_deref() == Some("CasaBitxu-5G"),
            },
            WifiNetworkInfo {
                ssid: "BitxuOficina-WiFi".into(),
                signal: 72,
                security: "WPA2 WPA3".into(),
                active: active.as_deref() == Some("BitxuOficina-WiFi"),
            },
        ])
    }

    async fn connect(&self, ssid: &str, password: &str) -> Result<String, String> {
        if ssid.trim().is_empty() || password == "WRONG_PASSWORD" {
            return Err("Credencials Wi-Fi rebutjades pel configurador simulat".into());
        }
        *self.active_ssid.write().await = Some(ssid.to_string());
        Ok(format!("Simulat connectat a {ssid}"))
    }

    async fn connection_state(&self) -> Result<Option<String>, String> {
        Ok(self.active_ssid.read().await.clone())
    }

    async fn disconnect(&self) -> Result<(), String> {
        *self.active_ssid.write().await = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nmcli_terse_output_including_escaped_colons() {
        let sample = "yes:Casa\\:Bitxu-5G:92:WPA2\nno:Oficina:64:WPA2 WPA3\n::40:WPA2\n";
        let nets = parse_nmcli_wifi_list(sample);
        assert_eq!(nets.len(), 2);
        assert_eq!(nets[0].ssid, "Casa:Bitxu-5G");
        assert!(nets[0].active);
        assert_eq!(nets[0].signal, 92);
        assert!(!nets[1].active);
        assert_eq!(nets[1].ssid, "Oficina");
    }

    #[tokio::test]
    async fn simulated_wifi_configurator_connects_and_disconnects() {
        let cfg = SimulatedWifiConfigurator::default();
        assert!(cfg.connect("CasaBitxu-5G", "WRONG_PASSWORD").await.is_err());
        cfg.connect("CasaBitxu-5G", "sobirania-segura").await.unwrap();
        assert_eq!(
            cfg.connection_state().await.unwrap().as_deref(),
            Some("CasaBitxu-5G")
        );
        let list = cfg.scan_networks().await.unwrap();
        assert!(list.iter().any(|n| n.ssid == "CasaBitxu-5G" && n.active));
        cfg.disconnect().await.unwrap();
        assert_eq!(cfg.connection_state().await.unwrap(), None);
    }
}
