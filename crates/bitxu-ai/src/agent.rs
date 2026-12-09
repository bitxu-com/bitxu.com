use crate::gateway::{ChatCompletionRequest, ChatMessage};
use crate::AiState;
use axum::{
    extract::State,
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
}

#[derive(Clone)]
pub struct SovereignAgentState {
    connectors: Arc<RwLock<BTreeMap<String, AgentConnector>>>,
}

impl Default for SovereignAgentState {
    fn default() -> Self {
        let mut map = BTreeMap::new();
        for (id, kind, status, endpoint) in [
            ("patron_mcp", "data_model_mcp", "paired", "http://127.0.0.1:3100/mcp"),
            ("llull_search", "search_engine", "paired", "http://llull.bitxu.home"),
            ("web_search", "web_search", "paired", "https://search.bitxu.home"),
            ("smtp", "email_smtp", "paired", "smtp://mail.bitxu.home:587"),
            ("telegram", "messaging", "unpaired", "tg://bot.bitxu.home"),
            ("whatsapp", "messaging", "paired", "wa://bridge.bitxu.home"),
        ] {
            map.insert(
                id.into(),
                AgentConnector {
                    id: id.into(),
                    kind: kind.into(),
                    status: status.into(),
                    endpoint: endpoint.into(),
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
        .route("/api/agent/chat", post(handle_agent_chat))
        .route("/api/agent/voice-turn", post(handle_agent_voice_turn))
        .with_state(state)
}

async fn handle_list_connectors(State(state): State<AiState>) -> Json<Value> {
    let guard = state.agent.connectors.read().await;
    let list: Vec<&AgentConnector> = guard.values().collect();
    Json(json!({ "connectors": list }))
}

async fn handle_upsert_connector(
    State(state): State<AiState>,
    Json(conn): Json<AgentConnector>,
) -> Json<Value> {
    state
        .agent
        .connectors
        .write()
        .await
        .insert(conn.id.clone(), conn.clone());
    Json(json!({ "connector": conn }))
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
}

fn default_lang() -> String {
    "ca".into()
}

async fn run_agent_turn(state: AiState, body: AgentTurnBody) -> Response {
    let text = body
        .message
        .or(body.transcript)
        .unwrap_or_else(|| "Hola Bitxu".into());

    let paired_connectors: Vec<String> = state
        .agent
        .connectors
        .read()
        .await
        .values()
        .filter(|c| c.status == "paired")
        .map(|c| c.id.clone())
        .collect();

    let system_prompt = format!(
        "Ets l'Agent Sobirà de Bitxu (idioma: {}). Connectors actius: {}.",
        body.language,
        paired_connectors.join(", ")
    );
    let req = ChatCompletionRequest {
        model: body.model,
        messages: vec![
            ChatMessage {
                role: "system".into(),
                content: system_prompt,
            },
            ChatMessage {
                role: "user".into(),
                content: text,
            },
        ],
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
