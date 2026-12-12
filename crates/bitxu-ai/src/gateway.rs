use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    LocalCluster,
    CloudZeroRetention,
    CloudStandard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProviderInput {
    pub id: String,
    pub name: String,
    pub kind: ProviderKind,
    pub model: String,
    pub endpoint: String,
    pub api_key: String,
    #[serde(default = "default_priority")]
    pub priority: u32,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_priority() -> u32 {
    10
}
fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProviderPublic {
    pub id: String,
    pub name: String,
    pub kind: ProviderKind,
    pub model: String,
    pub endpoint: String,
    pub api_key_masked: String,
    pub zero_retention: bool,
    pub priority: u32,
    pub enabled: bool,
}

impl LlmProviderInput {
    pub fn is_zero_retention(&self) -> bool {
        matches!(
            self.kind,
            ProviderKind::LocalCluster | ProviderKind::CloudZeroRetention
        )
    }

    pub fn to_public(&self) -> LlmProviderPublic {
        let masked = if self.api_key.len() <= 6 {
            "***".into()
        } else {
            format!(
                "{}***{}",
                &self.api_key[..3],
                &self.api_key[self.api_key.len() - 3..]
            )
        };
        LlmProviderPublic {
            id: self.id.clone(),
            name: self.name.clone(),
            kind: self.kind,
            model: self.model.clone(),
            endpoint: self.endpoint.clone(),
            api_key_masked: masked,
            zero_retention: self.is_zero_retention(),
            priority: self.priority,
            enabled: self.enabled,
        }
    }
}

#[derive(Default)]
struct GatewayInner {
    allow_non_zero_retention: bool,
    providers: BTreeMap<String, LlmProviderInput>,
}

#[derive(Clone, Default)]
pub struct LlmGateway {
    inner: Arc<RwLock<GatewayInner>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatCompletionRequest {
    #[serde(default)]
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayReply {
    pub provider_id: String,
    pub model: String,
    pub zero_retention: bool,
    pub content: String,
}

impl LlmGateway {
    pub async fn export_state(&self) -> (bool, Vec<LlmProviderInput>) {
        let guard = self.inner.read().await;
        (
            guard.allow_non_zero_retention,
            guard.providers.values().cloned().collect(),
        )
    }

    pub async fn import_state(
        &self,
        allow_non_zero_retention: bool,
        providers: Vec<LlmProviderInput>,
    ) {
        let mut guard = self.inner.write().await;
        guard.allow_non_zero_retention = allow_non_zero_retention;
        guard.providers.clear();
        for p in providers {
            guard.providers.insert(p.id.clone(), p);
        }
    }

    pub async fn set_allow_non_zero_retention(&self, allow: bool) {
        self.inner.write().await.allow_non_zero_retention = allow;
    }

    pub async fn register_provider(&self, input: LlmProviderInput) -> Result<LlmProviderPublic, String> {
        if input.id.trim().is_empty() || input.model.trim().is_empty() || input.endpoint.trim().is_empty() {
            return Err("Cal indicar id, model i endpoint del proveïdor LLM".into());
        }
        let mut guard = self.inner.write().await;
        if input.kind == ProviderKind::CloudStandard && !guard.allow_non_zero_retention {
            return Err(
                "Proveïdor CloudStandard rebutjat: Bitxu prioritza proveïdors 0-retention o locals"
                    .into(),
            );
        }
        let pub_view = input.to_public();
        guard.providers.insert(input.id.clone(), input);
        Ok(pub_view)
    }

    pub async fn list_providers(&self) -> Vec<LlmProviderPublic> {
        let guard = self.inner.read().await;
        let mut list: Vec<LlmProviderPublic> = guard.providers.values().map(|p| p.to_public()).collect();
        list.sort_by_key(|p| {
            let tier = match p.kind {
                ProviderKind::LocalCluster => 0,
                ProviderKind::CloudZeroRetention => 1,
                ProviderKind::CloudStandard => 2,
            };
            (tier, p.priority)
        });
        list
    }

    pub async fn select_provider(&self, requested_model: Option<&str>) -> Option<LlmProviderInput> {
        let guard = self.inner.read().await;
        let mut candidates: Vec<LlmProviderInput> = guard
            .providers
            .values()
            .filter(|p| p.enabled)
            .filter(|p| guard.allow_non_zero_retention || p.is_zero_retention())
            .filter(|p| requested_model.map(|m| p.model == m).unwrap_or(true))
            .cloned()
            .collect();
        candidates.sort_by_key(|p| {
            let tier = match p.kind {
                ProviderKind::LocalCluster => 0,
                ProviderKind::CloudZeroRetention => 1,
                ProviderKind::CloudStandard => 2,
            };
            (tier, p.priority)
        });
        candidates.into_iter().next()
    }

    pub async fn complete_chat(&self, req: &ChatCompletionRequest) -> Result<GatewayReply, String> {
        let Some(provider) = self.select_provider(req.model.as_deref()).await else {
            return Err("Cap proveïdor LLM 0-retention o local configurat i actiu".into());
        };
        let last_user = req
            .messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.as_str())
            .unwrap_or("Hola");

        let content = if provider.endpoint.starts_with("mock://") {
            format!(
                "[{} | {}] Resposta sobirana rebuda per a: {}",
                provider.name, provider.model, last_user
            )
        } else {
            let client = reqwest::Client::new();
            let resp = client
                .post(format!(
                    "{}/chat/completions",
                    provider.endpoint.trim_end_matches('/')
                ))
                .bearer_auth(&provider.api_key)
                .json(&json!({
                    "model": provider.model,
                    "messages": req.messages,
                }))
                .send()
                .await
                .map_err(|e| format!("Error cridant LLM '{}': {e}", provider.id))?;
            let val: Value = resp
                .json()
                .await
                .map_err(|e| format!("Resposta LLM invàlida: {e}"))?;
            val["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("Resposta buida")
                .to_string()
        };

        let zero_retention = provider.is_zero_retention();
        Ok(GatewayReply {
            provider_id: provider.id,
            model: provider.model,
            zero_retention,
            content,
        })
    }
}

pub fn router(gateway: LlmGateway) -> Router {
    Router::new()
        .route(
            "/api/llm/providers",
            get(handle_list_providers).post(handle_add_provider),
        )
        .route("/api/llm/providers/{id}", delete(handle_delete_provider))
        .route("/v1/models", get(handle_v1_models))
        .route("/v1/chat/completions", post(handle_chat_completions))
        .with_state(gateway)
}

async fn handle_list_providers(State(gw): State<LlmGateway>) -> Json<Value> {
    let providers = gw.list_providers().await;
    Json(json!({ "providers": providers }))
}

async fn handle_add_provider(
    State(gw): State<LlmGateway>,
    Json(input): Json<LlmProviderInput>,
) -> Response {
    match gw.register_provider(input).await {
        Ok(p) => (StatusCode::CREATED, Json(json!({ "provider": p }))).into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": e }))).into_response(),
    }
}

async fn handle_delete_provider(
    State(gw): State<LlmGateway>,
    Path(id): Path<String>,
) -> Response {
    let removed = gw.inner.write().await.providers.remove(&id);
    if removed.is_some() {
        StatusCode::NO_CONTENT.into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Proveïdor '{id}' no trobat") })),
        )
            .into_response()
    }
}

async fn handle_v1_models(State(gw): State<LlmGateway>) -> Json<Value> {
    let list: Vec<Value> = gw
        .list_providers()
        .await
        .into_iter()
        .map(|p| json!({ "id": p.model, "object": "model", "owned_by": p.id }))
        .collect();
    Json(json!({ "object": "list", "data": list }))
}

async fn handle_chat_completions(
    State(gw): State<LlmGateway>,
    Json(req): Json<ChatCompletionRequest>,
) -> Response {
    match gw.complete_chat(&req).await {
        Ok(rep) => (
            StatusCode::OK,
            Json(json!({
                "id": "bitxu-chat-1",
                "object": "chat.completion",
                "model": rep.model,
                "provider_id": rep.provider_id,
                "zero_retention": rep.zero_retention,
                "choices": [{
                    "index": 0,
                    "message": { "role": "assistant", "content": rep.content },
                    "finish_reason": "stop"
                }]
            })),
        )
            .into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": e }))).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn enforces_zero_retention_priority_and_masks_keys() {
        let gw = LlmGateway::default();
        // Standard cloud provider rejected by default
        assert!(gw
            .register_provider(LlmProviderInput {
                id: "std".into(),
                name: "Standard".into(),
                kind: ProviderKind::CloudStandard,
                model: "gpt-std".into(),
                endpoint: "mock://std".into(),
                api_key: "sk-standard-123456".into(),
                priority: 1,
                enabled: true,
            })
            .await
            .is_err());

        let pub_zr = gw
            .register_provider(LlmProviderInput {
                id: "zr-cloud".into(),
                name: "ZeroRetention Cloud".into(),
                kind: ProviderKind::CloudZeroRetention,
                model: "qwen-zr".into(),
                endpoint: "mock://zr".into(),
                api_key: "sk-secret-987654".into(),
                priority: 5,
                enabled: true,
            })
            .await
            .unwrap();
        assert!(pub_zr.zero_retention);
        assert!(!pub_zr.api_key_masked.contains("secret"));

        // LocalCluster always wins priority over CloudZeroRetention
        gw.register_provider(LlmProviderInput {
            id: "local-npu".into(),
            name: "Local Cluster LLM".into(),
            kind: ProviderKind::LocalCluster,
            model: "llama-local".into(),
            endpoint: "mock://local".into(),
            api_key: "local".into(),
            priority: 99,
            enabled: true,
        })
        .await
        .unwrap();

        let reply = gw
            .complete_chat(&ChatCompletionRequest {
                model: None,
                messages: vec![ChatMessage {
                    role: "user".into(),
                    content: "Estat del clúster?".into(),
                }],
            })
            .await
            .unwrap();
        assert_eq!(reply.provider_id, "local-npu");
        assert!(reply.zero_retention);
    }
}
