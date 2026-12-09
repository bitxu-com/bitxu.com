use axum::{
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use bitxu_ctl::identity::{CreateUserRequest, IdentityDirectory, LldapDirectory};
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[derive(Default, Clone)]
struct FakeLldapState {
    users: Arc<Mutex<Vec<Value>>>,
}

async fn spawn_fake_lldap() -> String {
    let state = FakeLldapState {
        users: Arc::new(Mutex::new(vec![json!({
            "id": "admin",
            "email": "admin@bitxu.home",
            "displayName": "Admin",
            "groups": [{ "displayName": "lldap_admin" }]
        })])),
    };

    let app = Router::new()
        .route(
            "/auth/simple/login",
            post(|Json(body): Json<Value>| async move {
                if body["username"] == json!("admin") && body["password"] == json!("dev-pass") {
                    (StatusCode::OK, Json(json!({ "token": "lldap-jwt-demo" }))).into_response()
                } else {
                    StatusCode::UNAUTHORIZED.into_response()
                }
            }),
        )
        .route(
            "/api/graphql",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Json(body): Json<Value>| {
                    let s = s.clone();
                    async move {
                        let auth = headers
                            .get(header::AUTHORIZATION)
                            .and_then(|v| v.to_str().ok());
                        if auth != Some("Bearer lldap-jwt-demo") {
                            return StatusCode::UNAUTHORIZED.into_response();
                        }
                        let q = body["query"].as_str().unwrap_or("");
                        if q.contains("createUser") {
                            let u = &body["variables"]["user"];
                            let created = json!({
                                "id": u["id"],
                                "email": u["email"],
                                "displayName": u["displayName"],
                                "groups": []
                            });
                            s.users.lock().await.push(created.clone());
                            Json(json!({ "data": { "createUser": created } })).into_response()
                        } else if q.contains("deleteUser") {
                            let target = body["variables"]["userId"].as_str().unwrap_or("");
                            s.users
                                .lock()
                                .await
                                .retain(|u| u["id"].as_str() != Some(target));
                            Json(json!({ "data": { "deleteUser": { "ok": true } } })).into_response()
                        } else {
                            let list = s.users.lock().await.clone();
                            Json(json!({ "data": { "users": list } })).into_response()
                        }
                    }
                }
            }),
        );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn embedded_ui_health_diagnostics_users_and_mcp_work_end_to_end() {
    let state = ControllerAppState::new("ctrl-home", "bitxu.localhost", None);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, build_router(state)).await.unwrap();
    });
    let base = format!("http://{addr}");
    let client = reqwest::Client::new();

    // 1. Embedded UI serves valid HTML without external CDNs
    let ui_resp = client.get(&base).send().await.unwrap();
    assert_eq!(ui_resp.status(), StatusCode::OK);
    let html = ui_resp.text().await.unwrap();
    assert!(html.contains("Bitxu Control"));
    assert!(!html.contains("https://cdn"));

    // 2. Health check starts degraded while unprovisioned, turns healthy on Wi-Fi, degraded on loss, healthy on restore
    let h1: Value = client
        .get(format!("{base}/api/cluster/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(h1["status"], json!("degraded"));

    client
        .post(format!("{base}/api/pairing/wifi"))
        .json(&json!({ "ssid": "CasaBitxu", "password": "secret" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let h2: Value = client
        .get(format!("{base}/api/cluster/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(h2["status"], json!("healthy"));

    client
        .post(format!("{base}/api/pairing/wifi-loss"))
        .send()
        .await
        .unwrap();
    let h3: Value = client
        .get(format!("{base}/api/cluster/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(h3["status"], json!("degraded"));

    let rest_resp = client
        .post(format!("{base}/api/pairing/wifi-restore"))
        .send()
        .await
        .unwrap();
    assert_eq!(rest_resp.status(), StatusCode::OK);
    let h4: Value = client
        .get(format!("{base}/api/cluster/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(h4["status"], json!("healthy"));

    // 3. Users REST CRUD & MCP tools (list_users / create_user)
    let u_create = client
        .post(format!("{base}/api/users"))
        .json(&json!({
            "username": "laia",
            "email": "laia@bitxu.home",
            "display_name": "Laia Puig",
            "role": "member"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(u_create.status(), StatusCode::CREATED);

    let mcp_u: Value = client
        .post(format!("{base}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": {
                "name": "create_user",
                "arguments": {
                    "username": "marc",
                    "email": "marc@bitxu.home",
                    "display_name": "Marc Soler",
                    "role": "member"
                }
            }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_u["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("marc@bitxu.home"));

    let del_resp = client
        .delete(format!("{base}/api/users/laia"))
        .send()
        .await
        .unwrap();
    assert_eq!(del_resp.status(), StatusCode::NO_CONTENT);

    let list_u: Value = client
        .get(format!("{base}/api/users"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let usernames: Vec<&str> = list_u["users"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["username"].as_str().unwrap())
        .collect();
    assert_eq!(usernames, vec!["admin", "marc"]);
}

#[tokio::test]
async fn lldap_directory_graphql_client_authenticates_and_manages_users() {
    let lldap_url = spawn_fake_lldap().await;
    let dir = LldapDirectory::new(lldap_url, "admin", "dev-pass");

    let initial = dir.list_users().await.unwrap();
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0].role, "admin");

    let created = dir
        .create_user(CreateUserRequest {
            username: "nuria".into(),
            email: "nuria@bitxu.home".into(),
            display_name: "Núria Vila".into(),
            role: "member".into(),
            modules: vec![],
            password: None,
        })
        .await
        .unwrap();
    assert_eq!(created.id, "nuria");

    let after = dir.list_users().await.unwrap();
    assert_eq!(after.len(), 2);

    dir.delete_user("nuria").await.unwrap();
    assert_eq!(dir.list_users().await.unwrap().len(), 1);
}
