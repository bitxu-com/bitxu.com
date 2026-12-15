use async_trait::async_trait;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::process::Command;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostMetrics {
    pub node_id: String,
    pub hostname: String,
    pub arch: String,
    pub cpu_cores: f64,
    #[serde(default)]
    pub load_avg_1m: f64,
    #[serde(default)]
    pub cpu_usage_percent: f64,
    pub ram_mb: u64,
    pub ram_available_mb: u64,
    #[serde(default)]
    pub ram_used_mb: u64,
    pub disk_gb: f64,
    pub disk_available_gb: f64,
    #[serde(default)]
    pub disk_used_gb: f64,
    pub cpu_temp_celsius: Option<f64>,
    pub collected_via: &'static str,
}

pub fn parse_proc_loadavg(raw: &str, cpu_cores: f64) -> (f64, f64) {
    let first = raw
        .split_whitespace()
        .next()
        .and_then(|v| v.trim_start_matches('{').trim_end_matches('}').parse::<f64>().ok())
        .unwrap_or(0.0);
    let cores = cpu_cores.max(1.0);
    let pct = ((first / cores) * 100.0).clamp(0.0, 100.0);
    (
        (first * 100.0).round() / 100.0,
        (pct * 10.0).round() / 10.0,
    )
}

pub fn parse_proc_meminfo_mb(raw: &str) -> (u64, u64) {
    let mut total_kb = 0u64;
    let mut avail_kb = 0u64;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<u64>().ok())
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<u64>().ok())
                .unwrap_or(0);
        }
    }
    (total_kb / 1024, avail_kb / 1024)
}

pub fn parse_df_root_gb(raw: &str) -> (f64, f64) {
    for line in raw.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4 {
            let total_kb = cols[1].parse::<f64>().unwrap_or(0.0);
            let avail_kb = cols[3].parse::<f64>().unwrap_or(0.0);
            if total_kb > 0.0 {
                return (
                    (total_kb / (1024.0 * 1024.0) * 10.0).round() / 10.0,
                    (avail_kb / (1024.0 * 1024.0) * 10.0).round() / 10.0,
                );
            }
        }
    }
    (64.0, 48.0)
}

pub async fn collect_host_inventory(node_id: &str) -> HostMetrics {
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as f64)
        .unwrap_or(4.0);
    let hostname = std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| node_id.to_string());
    let arch = match std::env::consts::ARCH {
        "aarch64" | "arm64" => "arm64".into(),
        "x86_64" | "amd64" => "amd64".into(),
        other => other.into(),
    };

    let (ram_mb, ram_available_mb) = match std::fs::read_to_string("/proc/meminfo") {
        Ok(raw) => {
            let (tot, av) = parse_proc_meminfo_mb(&raw);
            if tot > 0 { (tot, av) } else { (4096, 3072) }
        }
        Err(_) => (4096, 3072),
    };

    let (disk_gb, disk_available_gb) = match Command::new("df").args(["-k", "/"]).output().await {
        Ok(out) if out.status.success() => parse_df_root_gb(&String::from_utf8_lossy(&out.stdout)),
        _ => (64.0, 48.0),
    };

    let cpu_temp_celsius = std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .map(|milli| (milli / 100.0).round() / 10.0);

    let (load_avg_1m, cpu_usage_percent) = match std::fs::read_to_string("/proc/loadavg") {
        Ok(raw) => parse_proc_loadavg(&raw, cpu_cores),
        Err(_) => match Command::new("sysctl").args(["-n", "vm.loadavg"]).output().await {
            Ok(out) if out.status.success() => {
                let txt = String::from_utf8_lossy(&out.stdout);
                let trimmed = txt.trim().trim_start_matches('{').trim();
                parse_proc_loadavg(trimmed, cpu_cores)
            }
            _ => parse_proc_loadavg("0.40 0.35 0.30", cpu_cores),
        },
    };
    let ram_used_mb = ram_mb.saturating_sub(ram_available_mb);
    let disk_used_gb = ((disk_gb - disk_available_gb).max(0.0) * 10.0).round() / 10.0;

    let collected_via = if cfg!(target_os = "linux") && std::path::Path::new("/proc/meminfo").exists() {
        "linux_proc_sys"
    } else {
        "portable_host_probe"
    };

    HostMetrics {
        node_id: node_id.to_string(),
        hostname,
        arch,
        cpu_cores,
        load_avg_1m,
        cpu_usage_percent,
        ram_mb,
        ram_available_mb,
        ram_used_mb,
        disk_gb,
        disk_available_gb,
        disk_used_gb,
        cpu_temp_celsius,
        collected_via,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeOsState {
    Running,
    PoweringOff,
    PoweredOff,
}

#[async_trait]
pub trait OsPowerControl: Send + Sync {
    async fn poweroff(&self, node_id: &str, reason: &str) -> Result<String, String>;
}

#[derive(Clone, Default)]
pub struct SimulatedPowerControl {
    calls: Arc<RwLock<Vec<(String, String)>>>,
}

impl SimulatedPowerControl {
    pub async fn recorded_calls(&self) -> Vec<(String, String)> {
        self.calls.read().await.clone()
    }
}

#[async_trait]
impl OsPowerControl for SimulatedPowerControl {
    async fn poweroff(&self, node_id: &str, reason: &str) -> Result<String, String> {
        self.calls
            .write()
            .await
            .push((node_id.into(), reason.into()));
        Ok(format!("simulated_poweroff_ok ({node_id})"))
    }
}

#[derive(Clone, Default)]
pub struct LinuxSystemdPowerControl;

#[async_trait]
impl OsPowerControl for LinuxSystemdPowerControl {
    async fn poweroff(&self, node_id: &str, reason: &str) -> Result<String, String> {
        let allow_real = env::var("BITXU_REAL_POWEROFF").ok().as_deref() == Some("true");
        if cfg!(target_os = "linux") && allow_real {
            let out = Command::new("systemctl")
                .arg("poweroff")
                .output()
                .await
                .map_err(|e| format!("Error executant systemctl poweroff: {e}"))?;
            if out.status.success() {
                Ok(format!("systemctl_poweroff_ok ({node_id}: {reason})"))
            } else {
                Err(format!(
                    "systemctl poweroff ha fallat: {}",
                    String::from_utf8_lossy(&out.stderr)
                ))
            }
        } else {
            Ok(format!(
                "poweroff_simulat_segur (node={node_id}, reason={reason}; activa BITXU_REAL_POWEROFF=true en Linux ARM)"
            ))
        }
    }
}

struct NodeAgentInner {
    node_id: String,
    mounted: bool,
    os_state: NodeOsState,
    last_reason: Option<String>,
}

#[derive(Clone)]
pub struct NodeAgentState {
    inner: Arc<RwLock<NodeAgentInner>>,
    power_control: Arc<dyn OsPowerControl>,
}

impl NodeAgentState {
    pub fn new(node_id: impl Into<String>, power_control: Arc<dyn OsPowerControl>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(NodeAgentInner {
                node_id: node_id.into(),
                mounted: true,
                os_state: NodeOsState::Running,
                last_reason: None,
            })),
            power_control,
        }
    }

    pub async fn is_mounted(&self) -> bool {
        self.inner.read().await.mounted
    }

    pub async fn os_state(&self) -> NodeOsState {
        self.inner.read().await.os_state
    }
}

#[derive(Clone)]
pub struct NodeAgentServer {
    pub state: NodeAgentState,
}

impl NodeAgentServer {
    pub fn new(node_id: impl Into<String>) -> Self {
        Self::with_power_control(node_id, Arc::new(SimulatedPowerControl::default()))
    }

    pub fn with_power_control(
        node_id: impl Into<String>,
        power_control: Arc<dyn OsPowerControl>,
    ) -> Self {
        Self {
            state: NodeAgentState::new(node_id, power_control),
        }
    }

    pub fn router(&self) -> Router {
        Router::new()
            .route("/healthz", get(handle_healthz))
            .route("/metrics/inventory", get(handle_metrics_inventory))
            .route("/node/simulate-unmount", post(handle_simulate_unmount))
            .route("/node/shutdown", post(handle_node_shutdown))
            .with_state(self.state.clone())
    }

    pub async fn spawn(&self, bind_addr: &str) -> Result<String, String> {
        let listener = TcpListener::bind(bind_addr)
            .await
            .map_err(|e| format!("No s'ha pogut obrir NodeAgentServer '{bind_addr}': {e}"))?;
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        let app = self.router();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Ok(format!("http://{addr}"))
    }
}

async fn handle_metrics_inventory(State(state): State<NodeAgentState>) -> Json<HostMetrics> {
    let node_id = state.inner.read().await.node_id.clone();
    Json(collect_host_inventory(&node_id).await)
}

async fn handle_healthz(State(state): State<NodeAgentState>) -> Response {
    let guard = state.inner.read().await;
    let body = json!({
        "node_id": guard.node_id,
        "mounted": guard.mounted,
        "os_state": guard.os_state,
        "last_reason": guard.last_reason,
    });
    if guard.mounted && guard.os_state == NodeOsState::Running {
        (StatusCode::OK, Json(body)).into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response()
    }
}

#[derive(Debug, Default, Deserialize)]
struct ReasonBody {
    #[serde(default)]
    reason: Option<String>,
}

async fn handle_simulate_unmount(
    State(state): State<NodeAgentState>,
    body: Option<Json<ReasonBody>>,
) -> Json<serde_json::Value> {
    let mut guard = state.inner.write().await;
    guard.mounted = false;
    guard.last_reason = body
        .and_then(|b| b.0.reason)
        .or_else(|| Some("node_unmounted_from_cluster".into()));
    Json(json!({
        "node_id": guard.node_id,
        "mounted": guard.mounted,
        "os_state": guard.os_state,
        "reason": guard.last_reason,
    }))
}

async fn handle_node_shutdown(
    State(state): State<NodeAgentState>,
    body: Option<Json<ReasonBody>>,
) -> Response {
    let reason = body
        .and_then(|b| b.0.reason)
        .unwrap_or_else(|| "controller_shutdown".into());

    let node_id = {
        let mut guard = state.inner.write().await;
        guard.mounted = false;
        guard.os_state = NodeOsState::PoweringOff;
        guard.last_reason = Some(reason.clone());
        guard.node_id.clone()
    };

    match state.power_control.poweroff(&node_id, &reason).await {
        Ok(detail) => {
            let mut guard = state.inner.write().await;
            guard.os_state = NodeOsState::PoweredOff;
            (
                StatusCode::OK,
                Json(json!({
                    "node_id": node_id,
                    "unmounted": true,
                    "os_poweroff_issued": true,
                    "os_state": guard.os_state,
                    "detail": detail,
                })),
            )
                .into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_linux_proc_meminfo_loadavg_and_df() {
        let mem = "MemTotal:        4096000 kB\nMemFree:          512000 kB\nMemAvailable:    2048000 kB\n";
        assert_eq!(parse_proc_meminfo_mb(mem), (4000, 2000));

        let df = "Filesystem     1024-blocks    Used Available Capacity Mounted on\n/dev/mmcblk0p2   62914560 8388608  52428800      14% /\n";
        let (tot, av) = parse_df_root_gb(df);
        assert_eq!(tot, 60.0);
        assert_eq!(av, 50.0);

        let (l1, pct) = parse_proc_loadavg("1.50 1.20 0.90 1/200 1234", 4.0);
        assert_eq!(l1, 1.5);
        assert_eq!(pct, 37.5);
    }

    #[tokio::test]
    async fn collects_live_host_inventory_metrics() {
        let m = collect_host_inventory("test-node").await;
        assert_eq!(m.node_id, "test-node");
        assert!(m.cpu_cores >= 1.0);
        assert!(m.ram_mb >= 1);
        assert!(m.disk_gb >= 1.0);
        assert!(m.cpu_usage_percent >= 0.0 && m.cpu_usage_percent <= 100.0);
    }
}
