use crate::connectors::execute_connector;
use crate::gateway::{ChatCompletionRequest, ChatMessage};
use crate::AiState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConnector {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub endpoint: String,
    #[serde(default)]
    pub auth_token: Option<String>,
}

#[derive(Clone)]
pub struct SovereignAgentState {
    connectors: Arc<RwLock<BTreeMap<String, AgentConnector>>>,
}

impl SovereignAgentState {
    pub async fn export_connectors(&self) -> Vec<AgentConnector> {
        self.connectors.read().await.values().cloned().collect()
    }

    pub async fn import_connectors(&self, items: Vec<AgentConnector>) {
        let mut guard = self.connectors.write().await;
        for c in items {
            guard.insert(c.id.clone(), c);
        }
    }

    pub async fn set_connector_status(
        &self,
        id: &str,
        status: &str,
        endpoint: Option<String>,
    ) -> bool {
        let mut guard = self.connectors.write().await;
        if let Some(conn) = guard.get_mut(id) {
            conn.status = status.to_string();
            if let Some(ep) = endpoint {
                conn.endpoint = ep;
            }
            true
        } else {
            false
        }
    }
}

impl Default for SovereignAgentState {
    fn default() -> Self {
        let mut map = BTreeMap::new();
        for (id, kind, status, endpoint) in [
            ("patron_mcp", "data_model_mcp", "unpaired", "http://patron.bitxu.home/mcp"),
            ("llull_search", "search_engine", "unpaired", "http://llull.bitxu.home"),
            ("web_search", "web_search", "unpaired", "https://search.bitxu.home"),
            ("smtp", "email_smtp", "unpaired", "smtp://mail.bitxu.home:587"),
            ("telegram", "messaging", "unpaired", "tg://bot.bitxu.home"),
            ("whatsapp", "messaging", "unpaired", "wa://bridge.bitxu.home"),
        ] {
            map.insert(
                id.into(),
                AgentConnector {
                    id: id.into(),
                    kind: kind.into(),
                    status: status.into(),
                    endpoint: endpoint.into(),
                    auth_token: None,
                },
            );
        }
        Self {
            connectors: Arc::new(RwLock::new(map)),
        }
    }
}

    pub fn router(state: AiState) -> Router {
    Router::new()
        .route(
            "/api/agent/connectors",
            get(handle_list_connectors).post(handle_upsert_connector),
        )
        .route(
            "/api/agent/connectors/{id}/invoke",
            post(handle_invoke_connector),
        )
        .route("/api/agent/chat", post(handle_agent_chat))
        .route("/api/agent/voice-turn", post(handle_agent_voice_turn))
        .with_state(state)
}

async fn handle_list_connectors(State(state): State<AiState>) -> Json<Value> {
    let guard = state.agent.connectors.read().await;
    let list: Vec<Value> = guard
        .values()
        .map(|c| {
            json!({
                "id": c.id,
                "kind": c.kind,
                "status": c.status,
                "endpoint": c.endpoint,
                "has_auth_token": c.auth_token.is_some(),
            })
        })
        .collect();
    Json(json!({ "connectors": list }))
}

async fn handle_upsert_connector(
    State(state): State<AiState>,
    Json(conn): Json<AgentConnector>,
) -> Json<Value> {
    let mut sanitized = conn.clone();
    if sanitized.auth_token.is_some() {
        sanitized.auth_token = Some("***".into());
    }
    state
        .agent
        .connectors
        .write()
        .await
        .insert(conn.id.clone(), conn);
    Json(json!({ "connector": sanitized }))
}

async fn handle_invoke_connector(
    State(state): State<AiState>,
    Path(id): Path<String>,
    body: Option<Json<Value>>,
) -> Response {
    let conn = {
        let guard = state.agent.connectors.read().await;
        guard.get(&id).cloned()
    };
    let Some(connector) = conn else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Connector '{id}' no trobat") })),
        )
            .into_response();
    };
    let args = body.map(|b| b.0).unwrap_or_else(|| json!({}));
    match execute_connector(&connector, &args).await {
        Ok(res) => (StatusCode::OK, Json(json!({ "connector_id": id, "result": res }))).into_response(),
        Err(err) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": err }))).into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct AgentTurnBody {
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    transcript: Option<String>,
    #[serde(default = "default_lang")]
    language: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    use_live_connectors: bool,
}

fn default_lang() -> String {
    "ca".into()
}

async fn run_agent_turn(state: AiState, body: AgentTurnBody) -> Response {
    let text = body
        .message
        .or(body.transcript)
        .unwrap_or_else(|| "Hola Bitxu".into());

    let paired_conns: Vec<AgentConnector> = state
        .agent
        .connectors
        .read()
        .await
        .values()
        .filter(|c| c.status == "paired")
        .cloned()
        .collect();
    let paired_connectors: Vec<String> = paired_conns.iter().map(|c| c.id.clone()).collect();

    let mut live_context = Vec::new();
    let mut connectors_executed = Vec::new();
    if body.use_live_connectors {
        for c in &paired_conns {
            if c.endpoint.starts_with("http://") || c.endpoint.starts_with("https://") {
                let args = match c.kind.as_str() {
                    "search_engine" | "web_search" => json!({ "query": text }),
                    "data_model_mcp" | "mcp" => json!({ "method": "tools/list" }),
                    _ => continue,
                };
                if let Ok(res) = execute_connector(c, &args).await {
                    connectors_executed.push(c.id.clone());
                    live_context.push(format!("[{}]: {}", c.id, res));
                }
            }
        }
    }

    let extra_ctx = if live_context.is_empty() {
        String::new()
    } else {
        format!(" Context real recollit: {}", live_context.join(" | "))
    };
    let system_prompt = format!(
        "Ets l'Agent Sobirà de Bitxu (idioma: {}). Connectors actius: {}.{}",
        body.language,
        paired_connectors.join(", "),
        extra_ctx
    );
    let req = ChatCompletionRequest {
        model: body.model,
        messages: vec![
            ChatMessage::system(system_prompt),
            ChatMessage::user(text),
        ],
        tools: None,
        tool_choice: None,
        max_tokens: None,
        temperature: None,
    };

    match state.gateway.complete_chat(&req).await {
        Ok(rep) => (
            StatusCode::OK,
            Json(json!({
                "reply": rep.content,
                "tts_ready_text": rep.content,
                "provider_used": rep.provider_id,
                "model": rep.model,
                "zero_retention": rep.zero_retention,
                "language": body.language,
                "connectors_used": paired_connectors,
                "connectors_executed": connectors_executed,
            })),
        )
            .into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": e }))).into_response(),
    }
}

async fn handle_agent_chat(
    State(state): State<AiState>,
    Json(body): Json<AgentTurnBody>,
) -> Response {
    run_agent_turn(state, body).await
}

async fn handle_agent_voice_turn(
    State(state): State<AiState>,
    Json(body): Json<AgentTurnBody>,
) -> Response {
    run_agent_turn(state, body).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::{LlmProviderInput, ProviderKind};
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn voice_turn_uses_zero_retention_gateway_and_paired_connectors() {
        let state = AiState::default();
        // Tots els connectors neixen com 'unpaired' fins que s'instal·la el mòdul o s'emparellen.
        let initial = state.agent.export_connectors().await;
        assert_eq!(initial.len(), 6);
        assert!(initial.iter().all(|c| c.status == "unpaired"));

        assert!(
            state
                .agent
                .set_connector_status("patron_mcp", "paired", Some("http://127.0.0.1:3100/mcp".into()))
                .await
        );

        state
            .gateway
            .register_provider(LlmProviderInput {
                id: "zr-test".into(),
                name: "ZeroRetention".into(),
                kind: ProviderKind::CloudZeroRetention,
                model: "bitxu-zr".into(),
                endpoint: "mock://zr".into(),
                api_key: "sk-test-123456".into(),
                priority: 1,
                enabled: true,
            })
            .await
            .unwrap();

        let app = crate::router(state);
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/agent/voice-turn")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "transcript": "Llegeix els correus nous", "language": "ca" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let val: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(val["zero_retention"], json!(true));
        assert_eq!(val["language"], json!("ca"));
        assert!(val["connectors_used"]
            .as_array()
            .unwrap()
            .contains(&json!("patron_mcp")));
    }
}
