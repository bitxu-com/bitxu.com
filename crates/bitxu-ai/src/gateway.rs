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
    #[serde(default)]
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Value>,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
            tool_call_id: None,
            name: None,
            tool_calls: None,
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
            tool_call_id: None,
            name: None,
            tool_calls: None,
        }
    }

    pub fn assistant_tool_calls(content: impl Into<String>, tool_calls: Value) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
            tool_call_id: None,
            name: None,
            tool_calls: Some(tool_calls),
        }
    }

    pub fn tool_result(
        tool_call_id: impl Into<String>,
        name: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            role: "tool".into(),
            content: content.into(),
            tool_call_id: Some(tool_call_id.into()),
            name: Some(name.into()),
            tool_calls: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionRequest {
    #[serde(default)]
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub tools: Option<Vec<Value>>,
    #[serde(default)]
    pub tool_choice: Option<Value>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayReply {
    pub provider_id: String,
    pub model: String,
    pub zero_retention: bool,
    pub content: String,
    #[serde(default)]
    pub tool_calls: Option<Value>,
    #[serde(default = "default_stop")]
    pub finish_reason: String,
}

fn default_stop() -> String {
    "stop".into()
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

    pub async fn seed_bolt_from_env(&self) {
        let Ok(ep) = std::env::var("BITXU_BOLT_ENDPOINT") else {
            return;
        };
        if ep.trim().is_empty() {
            return;
        }
        let model = std::env::var("BITXU_BOLT_MODEL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "nemotron-3.5-bolt:e4b".into());
        let api_key = std::env::var("BITXU_BOLT_API_KEY")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "bitxu-local-bolt".into());
        let _ = self
            .register_provider(LlmProviderInput {
                id: "nvidia-bolt".into(),
                name: "NVIDIA BOLT (Cluster Default)".into(),
                kind: ProviderKind::LocalCluster,
                model,
                endpoint: ep.trim().to_string(),
                api_key,
                priority: 1,
                enabled: true,
            })
            .await;
    }

    pub async fn complete_chat(&self, req: &ChatCompletionRequest) -> Result<GatewayReply, String> {
        let Some(provider) = self.select_provider(req.model.as_deref()).await else {
            return Err("Cap proveïdor LLM 0-retention o local configurat i actiu".into());
        };
        self.run_provider(provider, req).await
    }

    async fn run_provider(
        &self,
        provider: LlmProviderInput,
        req: &ChatCompletionRequest,
    ) -> Result<GatewayReply, String> {
        let last_user = req
            .messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.as_str())
            .unwrap_or("Hola");

        let (content, tool_calls, finish_reason) = if provider.endpoint.starts_with("mock://") {
            (
                format!(
                    "[{} | {}] Resposta sobirana rebuda per a: {}",
                    provider.name, provider.model, last_user
                ),
                None,
                "stop".into(),
            )
        } else {
            let client = reqwest::Client::new();
            let mut payload = json!({
                "model": provider.model,
                "messages": req.messages,
            });
            if let Some(ref tools) = req.tools {
                payload["tools"] = json!(tools);
            }
            if let Some(ref tc) = req.tool_choice {
                payload["tool_choice"] = tc.clone();
            }
            if let Some(mt) = req.max_tokens {
                payload["max_tokens"] = json!(mt);
            }
            if let Some(temp) = req.temperature {
                payload["temperature"] = json!(temp);
            }
            let resp = client
                .post(format!(
                    "{}/chat/completions",
                    provider.endpoint.trim_end_matches('/')
                ))
                .bearer_auth(&provider.api_key)
                .json(&payload)
                .send()
                .await
                .map_err(|e| format!("Error cridant LLM '{}': {e}", provider.id))?;
            let val: Value = resp
                .json()
                .await
                .map_err(|e| format!("Resposta LLM invàlida: {e}"))?;
            let msg = &val["choices"][0]["message"];
            let c = msg["content"].as_str().unwrap_or("").to_string();
            let tc = msg.get("tool_calls").cloned().filter(|v| !v.is_null());
            let fr = val["choices"][0]["finish_reason"]
                .as_str()
                .unwrap_or(if tc.is_some() { "tool_calls" } else { "stop" })
                .to_string();
            (c, tc, fr)
        };

        let zero_retention = provider.is_zero_retention();
        Ok(GatewayReply {
            provider_id: provider.id,
            model: provider.model,
            zero_retention,
            content,
            tool_calls,
            finish_reason,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmbeddingInput {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingRequest {
    pub input: EmbeddingInput,
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EmbedBatchResult {
    pub vectors: Vec<Vec<f32>>,
    pub model: String,
    pub provider_id: String,
    pub backend: String,
    pub dims: usize,
    pub bolt_only: bool,
}

pub const LOCAL_EMBED_DIMS: usize = 384;
const CONCEPT_DIMS: usize = 32;

const CONCEPT_CLUSTERS: &[&[&str]] = &[
    &["solar", "plaqu", "fotovolt", "renov", "energi", "kw", "panel", "placa", "sol"],
    &["llum", "electr", "kwh", "consum", "corrent", "potenci", "luz"],
    &["factur", "rebut", "import", "pagar", "pago", "eur", "despes", "gasto", "pressup", "cobra"],
    &["fibra", "internet", "telefon", "router", "wifi", "gbps", "mbps", "conne"],
    &["contracte", "contrato", "acord", "clausul", "legal", "signatur"],
    &["backup", "copia", "disc", "usb", "s3", "fitxer", "archiv", "document"],
    &["correu", "mail", "missatge", "mensaj", "telegram", "whatsapp", "email"],
    &["reunio", "reunion", "meeting", "equip", "oficin", "agenda", "cita", "trobada"],
    &["gas", "calefac", "hivern", "caldera", "escalf"],
];

fn fold_text(text: &str) -> String {
    text.chars()
        .filter(|c| *c != '·')
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

impl LlmGateway {
    pub async fn select_bolt_provider(&self) -> Option<LlmProviderInput> {
        let guard = self.inner.read().await;
        let mut c: Vec<LlmProviderInput> = guard
            .providers
            .values()
            .filter(|p| p.enabled && p.kind == ProviderKind::LocalCluster)
            .cloned()
            .collect();
        c.sort_by_key(|p| (p.id != "nvidia-bolt", p.priority));
        c.into_iter().next()
    }

    pub fn resolve_bolt_embed_model(&self, requested: Option<&str>) -> String {
        requested
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                std::env::var("BITXU_BOLT_EMBED_MODEL")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or_else(|| "nomic-embed-text".into())
    }

    pub fn deterministic_local_embedding(text: &str, dims: usize) -> Vec<f32> {
        let dims = dims.max(CONCEPT_DIMS + 16);
        let hashed = dims - CONCEPT_DIMS;
        let mut v = vec![0f32; dims];
        let folded = fold_text(text);
        let tokens: Vec<&str> = folded
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty())
            .collect();
        for tok in tokens {
            v[CONCEPT_DIMS + (fnv1a(tok) as usize % hashed)] += 1.0;
            let padded = format!("^{tok}$");
            let chars: Vec<char> = padded.chars().collect();
            for n in [3usize, 4] {
                if chars.len() >= n {
                    for w in chars.windows(n) {
                        let g: String = w.iter().collect();
                        v[CONCEPT_DIMS + (fnv1a(&g) as usize % hashed)] += 0.3;
                    }
                }
            }
            for (ci, cluster) in CONCEPT_CLUSTERS.iter().enumerate() {
                if cluster
                    .iter()
                    .any(|kw| tok.starts_with(kw) || (kw.len() >= 2 && tok.ends_with(kw)))
                {
                    v[ci % CONCEPT_DIMS] += 2.5;
                }
            }
        }
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for x in v.iter_mut() {
                *x /= norm;
            }
        }
        v
    }

    pub async fn embed_texts_bolt(
        &self,
        inputs: &[String],
        requested_model: Option<&str>,
    ) -> EmbedBatchResult {
        let model = self.resolve_bolt_embed_model(requested_model);
        let provider = self.select_bolt_provider().await;
        let provider_id = provider
            .as_ref()
            .map(|p| p.id.clone())
            .unwrap_or_else(|| "nvidia-bolt".into());

        if let Some(p) = provider.as_ref().filter(|p| !p.endpoint.starts_with("mock://")) {
            let resp = reqwest::Client::new()
                .post(format!("{}/embeddings", p.endpoint.trim_end_matches('/')))
                .bearer_auth(&p.api_key)
                .timeout(std::time::Duration::from_secs(5))
                .json(&json!({ "model": model, "input": inputs }))
                .send()
                .await;
            if let Ok(r) = resp {
                if r.status().is_success() {
                    if let Ok(val) = r.json::<Value>().await {
                        let vectors: Vec<Vec<f32>> = val["data"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .map(|d| {
                                        d["embedding"]
                                            .as_array()
                                            .map(|e| {
                                                e.iter()
                                                    .filter_map(|x| x.as_f64().map(|f| f as f32))
                                                    .collect::<Vec<f32>>()
                                            })
                                            .unwrap_or_default()
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        if vectors.len() == inputs.len() && vectors.iter().all(|v| !v.is_empty()) {
                            let dims = vectors[0].len();
                            return EmbedBatchResult {
                                vectors,
                                model,
                                provider_id,
                                backend: "nvidia_bolt_live".into(),
                                dims,
                                bolt_only: true,
                            };
                        }
                    }
                }
            }
        }

        let vectors: Vec<Vec<f32>> = inputs
            .iter()
            .map(|t| Self::deterministic_local_embedding(t, LOCAL_EMBED_DIMS))
            .collect();
        EmbedBatchResult {
            vectors,
            model,
            provider_id,
            backend: "nvidia_bolt_local_fallback".into(),
            dims: LOCAL_EMBED_DIMS,
            bolt_only: true,
        }
    }

    pub async fn complete_chat_bolt_only(
        &self,
        req: &ChatCompletionRequest,
    ) -> Result<GatewayReply, String> {
        let Some(provider) = self.select_bolt_provider().await else {
            return Err("Cap proveïdor local NVIDIA BOLT actiu (LocalCluster requerit)".into());
        };
        self.run_provider(provider, req).await
    }
}

async fn handle_embeddings(
    State(gw): State<LlmGateway>,
    Json(req): Json<EmbeddingRequest>,
) -> Response {
    let inputs: Vec<String> = match req.input {
        EmbeddingInput::Single(s) => vec![s],
        EmbeddingInput::Multiple(v) => v,
    };
    let res = gw.embed_texts_bolt(&inputs, req.model.as_deref()).await;
    let data: Vec<Value> = res
        .vectors
        .iter()
        .enumerate()
        .map(|(i, e)| json!({ "object": "embedding", "index": i, "embedding": e }))
        .collect();
    (
        StatusCode::OK,
        Json(json!({
            "object": "list",
            "data": data,
            "model": res.model,
            "provider_id": res.provider_id,
            "backend": res.backend,
            "dims": res.dims,
            "bolt_only": res.bolt_only,
        })),
    )
        .into_response()
}

pub fn router(gateway: LlmGateway) -> Router {
    Router::new()
        .route("/v1/embeddings", post(handle_embeddings))
        .route(
            "/api/llm/providers",
            get(handle_list_providers).post(handle_add_provider),
        )
        .route("/api/llm/providers/bolt-preset", post(handle_bolt_preset))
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

#[derive(Debug, Default, Deserialize)]
struct BoltPresetBody {
    #[serde(default)]
    variant: Option<String>,
    #[serde(default)]
    endpoint: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    context_window: Option<u32>,
}

async fn handle_bolt_preset(
    State(gw): State<LlmGateway>,
    Json(body): Json<BoltPresetBody>,
) -> Response {
    let variant = body.variant.as_deref().unwrap_or("e4b");
    let is_74b = variant == "74b" || variant == "74b-a9b";
    let ctx = body
        .context_window
        .unwrap_or(if is_74b { 131072 } else { 65536 })
        .clamp(8192, 131072);
    let model = body.model.unwrap_or_else(|| {
        if is_74b {
            "nemotron-3.5-bolt:74b-a9b".into()
        } else {
            "nemotron-3.5-bolt:e4b".into()
        }
    });
    let endpoint = body
        .endpoint
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "http://bolt.bitxu.home:11434/v1".into());
    let api_key = body
        .api_key
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "bitxu-local-bolt".into());
    let input = LlmProviderInput {
        id: "nvidia-bolt".into(),
        name: "NVIDIA BOLT (Cluster Default)".into(),
        kind: ProviderKind::LocalCluster,
        model,
        endpoint,
        api_key,
        priority: 1,
        enabled: true,
    };
    match gw.register_provider(input).await {
        Ok(p) => (
            StatusCode::CREATED,
            Json(json!({
                "provider": p,
                "context_window": ctx,
                "kv_cache_type": "q8_0",
                "quantization": if is_74b { "Q4_K_M" } else { "UD-Q3_K_XL" },
                "max_memory_mb": if is_74b { 24576 } else { 6144 },
                "openai_endpoints": {
                    "models": "/v1/models",
                    "chat_completions": "/v1/chat/completions"
                }
            })),
        )
            .into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": e }))).into_response(),
    }
}

async fn handle_chat_completions(
    State(gw): State<LlmGateway>,
    Json(req): Json<ChatCompletionRequest>,
) -> Response {
    match gw.complete_chat(&req).await {
        Ok(rep) => {
            let mut message = json!({ "role": "assistant", "content": rep.content });
            if let Some(tc) = rep.tool_calls {
                message["tool_calls"] = tc;
            }
            (
                StatusCode::OK,
                Json(json!({
                    "id": "bitxu-chat-1",
                    "object": "chat.completion",
                    "model": rep.model,
                    "provider_id": rep.provider_id,
                    "zero_retention": rep.zero_retention,
                    "choices": [{
                        "index": 0,
                        "message": message,
                        "finish_reason": rep.finish_reason
                    }]
                })),
            )
                .into_response()
        }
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
                messages: vec![ChatMessage::user("Estat del clúster?")],
                tools: None,
                tool_choice: None,
                max_tokens: None,
                temperature: None,
            })
            .await
            .unwrap();
        assert_eq!(reply.provider_id, "local-npu");
        assert!(reply.zero_retention);

        // Register NVIDIA BOLT preset with priority 1 (takes precedence as LocalCluster default)
        let app = router(gw.clone());
        use axum::body::Body;
        use axum::http::Request;
        use tower::ServiceExt;
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/llm/providers/bolt-preset")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "variant": "e4b", "endpoint": "mock://bolt" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
        let bolt_rep = gw
            .complete_chat(&ChatCompletionRequest {
                model: None,
                messages: vec![ChatMessage::user("Multi-cluster status")],
                tools: None,
                tool_choice: None,
                max_tokens: None,
                temperature: None,
            })
            .await
            .unwrap();
        assert_eq!(bolt_rep.provider_id, "nvidia-bolt");
        assert_eq!(bolt_rep.model, "nemotron-3.5-bolt:e4b");
    }

    fn cos(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }

    #[tokio::test]
    async fn bolt_only_embeddings_and_chat_never_use_cloud() {
        let gw = LlmGateway::default();
        gw.register_provider(LlmProviderInput {
            id: "zr-cloud".into(),
            name: "ZR".into(),
            kind: ProviderKind::CloudZeroRetention,
            model: "qwen-zr".into(),
            endpoint: "mock://zr".into(),
            api_key: "sk-secret-987654".into(),
            priority: 1,
            enabled: true,
        })
        .await
        .unwrap();

        let req = ChatCompletionRequest {
            model: None,
            messages: vec![ChatMessage::user("hola")],
            tools: None,
            tool_choice: None,
            max_tokens: None,
            temperature: None,
        };
        assert!(gw.complete_chat_bolt_only(&req).await.is_err());

        let inputs = vec![
            "Instal·lació plaques solars 6kW".to_string(),
            "Factura fibra 1Gbps".to_string(),
            "energia renovable".to_string(),
        ];
        let res = gw.embed_texts_bolt(&inputs, None).await;
        assert!(res.bolt_only);
        assert_eq!(res.provider_id, "nvidia-bolt");
        assert_eq!(res.dims, LOCAL_EMBED_DIMS);
        for v in &res.vectors {
            let n: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            assert!((n - 1.0).abs() < 1e-3);
        }
        assert!(cos(&res.vectors[2], &res.vectors[0]) > cos(&res.vectors[2], &res.vectors[1]));

        gw.register_provider(LlmProviderInput {
            id: "nvidia-bolt".into(),
            name: "BOLT".into(),
            kind: ProviderKind::LocalCluster,
            model: "nemotron-3.5-bolt:e4b".into(),
            endpoint: "mock://bolt".into(),
            api_key: "k".into(),
            priority: 50,
            enabled: true,
        })
        .await
        .unwrap();
        let rep = gw.complete_chat_bolt_only(&req).await.unwrap();
        assert_eq!(rep.provider_id, "nvidia-bolt");
    }
}
