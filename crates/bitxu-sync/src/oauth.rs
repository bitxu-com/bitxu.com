use crate::SyncState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthClientRecord {
    pub client_id: String,
    pub client_name: String,
    pub client_secret_sha256: String,
    pub allowed_scopes: Vec<String>,
    pub allowed_microapps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OAuthClaims {
    sub: String,
    iss: String,
    scope: String,
    allowed_microapps: Vec<String>,
    iat: i64,
    exp: i64,
}

fn hash_secret(secret: &str) -> String {
    let digest = Sha256::digest(secret.as_bytes());
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn sign_oauth_jwt(secret: &[u8], claims: &OAuthClaims) -> Result<String, String> {
    let header_b64 = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"at+jwt"}"#);
    let payload_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims).map_err(|e| e.to_string())?);
    let signing_input = format!("{header_b64}.{payload_b64}");
    let mut mac = HmacSha256::new_from_slice(secret).map_err(|e| e.to_string())?;
    mac.update(signing_input.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{signing_input}.{sig_b64}"))
}

fn verify_oauth_jwt(secret: &[u8], token: &str) -> Result<OAuthClaims, String> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err("Token OAuth malformat".into());
    }
    let signing_input = format!("{}.{}", parts[0], parts[1]);
    let sig = URL_SAFE_NO_PAD
        .decode(parts[2].as_bytes())
        .map_err(|_| "Signatura invàlida".to_string())?;
    let mut mac = HmacSha256::new_from_slice(secret).map_err(|e| e.to_string())?;
    mac.update(signing_input.as_bytes());
    mac.verify_slice(&sig).map_err(|_| "Signatura invàlida".to_string())?;

    let payload = URL_SAFE_NO_PAD
        .decode(parts[1].as_bytes())
        .map_err(|_| "Payload invàlid".to_string())?;
    let claims: OAuthClaims = serde_json::from_slice(&payload).map_err(|e| e.to_string())?;
    if claims.exp <= Utc::now().timestamp() {
        return Err("Token caducat".into());
    }
    Ok(claims)
}

pub fn router(state: SyncState) -> Router {
    Router::new()
        .route(
            "/.well-known/oauth-authorization-server",
            get(handle_discovery),
        )
        .route("/oauth/clients", post(handle_register_client))
        .route("/oauth/token", post(handle_issue_token))
        .route("/oauth/introspect", post(handle_introspect))
        .with_state(state)
}

async fn handle_discovery(State(state): State<SyncState>) -> Json<Value> {
    let issuer = std::env::var("BITXU_PUBLIC_ISSUER")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "https://is.bitxu.com".into());
    let instance_id = state.inner.read().await.coordinator.local_instance_id().to_string();
    Json(json!({
        "issuer": issuer,
        "instance_id": instance_id,
        "token_endpoint": format!("{issuer}/oauth/token"),
        "introspection_endpoint": format!("{issuer}/oauth/introspect"),
        "registration_endpoint": format!("{issuer}/oauth/clients"),
        "grant_types_supported": ["authorization_code", "client_credentials"],
        "code_challenge_methods_supported": ["S256"],
        "scopes_supported": ["mcp:tools", "bitxu:read", "bitxu:write"],
        "response_types_supported": ["code"],
        "token_endpoint_auth_methods_supported": ["client_secret_post", "none"],
    }))
}

#[derive(Debug, Deserialize)]
struct RegisterClientBody {
    client_name: String,
    #[serde(default)]
    allowed_scopes: Vec<String>,
    #[serde(default)]
    allowed_microapps: Vec<String>,
}

async fn handle_register_client(
    State(state): State<SyncState>,
    Json(body): Json<RegisterClientBody>,
) -> Response {
    if body.client_name.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "client_name requerit" })),
        )
            .into_response();
    }
    let client_id = format!("bx_cli_{}", uuid::Uuid::new_v4().simple());
    let client_secret = format!("bx_sec_{}", uuid::Uuid::new_v4().simple());
    let allowed_scopes = if body.allowed_scopes.is_empty() {
        vec!["mcp:tools".into(), "bitxu:read".into()]
    } else {
        body.allowed_scopes
    };
    let rec = OAuthClientRecord {
        client_id: client_id.clone(),
        client_name: body.client_name.trim().to_string(),
        client_secret_sha256: hash_secret(&client_secret),
        allowed_scopes: allowed_scopes.clone(),
        allowed_microapps: body.allowed_microapps.clone(),
    };
    state
        .inner
        .write()
        .await
        .oauth_clients
        .insert(client_id.clone(), rec);
    (
        StatusCode::CREATED,
        Json(json!({
            "client_id": client_id,
            "client_secret": client_secret,
            "client_name": body.client_name,
            "allowed_scopes": allowed_scopes,
            "allowed_microapps": body.allowed_microapps,
        })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct TokenRequestBody {
    grant_type: String,
    client_id: String,
    client_secret: String,
    #[serde(default)]
    scope: Option<String>,
}

async fn handle_issue_token(
    State(state): State<SyncState>,
    Json(body): Json<TokenRequestBody>,
) -> Response {
    if body.grant_type != "client_credentials" && body.grant_type != "authorization_code" {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "unsupported_grant_type" })),
        )
            .into_response();
    }
    let guard = state.inner.read().await;
    let Some(client) = guard.oauth_clients.get(&body.client_id).cloned() else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid_client" })),
        )
            .into_response();
    };
    if hash_secret(&body.client_secret) != client.client_secret_sha256 {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid_client_secret" })),
        )
            .into_response();
    }

    let requested: Vec<String> = body
        .scope
        .as_deref()
        .map(|s| s.split_whitespace().map(str::to_string).collect())
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| client.allowed_scopes.clone());
    for sc in &requested {
        if !client.allowed_scopes.contains(sc) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "invalid_scope", "rejected_scope": sc })),
            )
                .into_response();
        }
    }

    let now = Utc::now().timestamp();
    let claims = OAuthClaims {
        sub: client.client_id,
        iss: "https://is.bitxu.com".into(),
        scope: requested.join(" "),
        allowed_microapps: client.allowed_microapps,
        iat: now,
        exp: now + 3600,
    };
    let secret = guard.oauth_signing_secret.clone();
    drop(guard);

    match sign_oauth_jwt(&secret, &claims) {
        Ok(access_token) => (
            StatusCode::OK,
            Json(json!({
                "access_token": access_token,
                "token_type": "Bearer",
                "expires_in": 3600,
                "scope": claims.scope,
                "allowed_microapps": claims.allowed_microapps,
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct IntrospectBody {
    token: String,
    #[serde(default)]
    required_scope: Option<String>,
    #[serde(default)]
    required_microapp: Option<String>,
}

async fn handle_introspect(
    State(state): State<SyncState>,
    Json(body): Json<IntrospectBody>,
) -> Json<Value> {
    let secret = state.inner.read().await.oauth_signing_secret.clone();
    match verify_oauth_jwt(&secret, &body.token) {
        Ok(claims) => {
            let scopes: Vec<&str> = claims.scope.split_whitespace().collect();
            let scope_ok = body
                .required_scope
                .as_deref()
                .map(|req| scopes.contains(&req))
                .unwrap_or(true);
            let app_ok = body
                .required_microapp
                .as_deref()
                .map(|app| {
                    claims.allowed_microapps.is_empty()
                        || claims.allowed_microapps.iter().any(|m| m == app || m == "*")
                })
                .unwrap_or(true);
            Json(json!({
                "active": scope_ok && app_ok,
                "sub": claims.sub,
                "scope": claims.scope,
                "allowed_microapps": claims.allowed_microapps,
                "exp": claims.exp,
            }))
        }
        Err(reason) => Json(json!({ "active": false, "reason": reason })),
    }
}
