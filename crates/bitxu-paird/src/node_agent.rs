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
