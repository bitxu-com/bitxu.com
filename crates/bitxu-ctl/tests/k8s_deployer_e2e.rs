use axum::{
    extract::Path,
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, patch, post, put},
    Json, Router,
};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::BitxuModuleManifest;
use bitxu_core::pairing::{NodeRegistrationRequest, NodeState};
use bitxu_ctl::deployer::K8sApiDeployer;
use bitxu_ctl::{build_router, ControllerAppState};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[derive(Clone, Default)]
struct FakeK8sState {
    objects: Arc<Mutex<BTreeMap<String, Value>>>,
    requests: Arc<Mutex<Vec<(String, String, Value)>>>,
}

fn check_bearer(headers: &HeaderMap) -> bool {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        == Some("Bearer test-token")
}

async fn record_and_create(
    state: FakeK8sState,
    headers: HeaderMap,
    path: String,
    ns: String,
    body: Value,
) -> impl IntoResponse {
    if !check_bearer(&headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    state
        .requests
        .lock()
        .await
        .push(("POST".into(), path, body.clone()));
    let kind = body["kind"].as_str().unwrap_or("Unknown");
    let name = body["metadata"]["name"].as_str().unwrap_or("unknown");
    let key = format!("{kind}/{ns}/{name}");
    let mut objs = state.objects.lock().await;
    if objs.contains_key(&key) {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "kind": "Status", "status": "Failure", "reason": "AlreadyExists" })),
        )
            .into_response();
    }
    objs.insert(key, body.clone());
    (StatusCode::CREATED, Json(body)).into_response()
}

async fn record_and_put(
    state: FakeK8sState,
    headers: HeaderMap,
    path: String,
    ns: String,
    name: String,
    body: Value,
) -> impl IntoResponse {
    if !check_bearer(&headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    state
        .requests
        .lock()
        .await
        .push(("PUT".into(), path, body.clone()));
    let kind = body["kind"].as_str().unwrap_or("Unknown");
    let key = format!("{kind}/{ns}/{name}");
    state.objects.lock().await.insert(key, body.clone());
    (StatusCode::OK, Json(body)).into_response()
}

async fn record_and_delete(
    state: FakeK8sState,
    headers: HeaderMap,
    path: String,
    key: String,
) -> impl IntoResponse {
    if !check_bearer(&headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    state
        .requests
        .lock()
        .await
        .push(("DELETE".into(), path, json!({})));
    state.objects.lock().await.remove(&key);
    (StatusCode::OK, Json(json!({ "status": "Success" }))).into_response()
}

async fn spawn_fake_k8s() -> (String, FakeK8sState) {
    let state = FakeK8sState::default();
    let app = Router::new()
        .route(
            "/api/v1/namespaces",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Json(body): Json<Value>| {
                    record_and_create(s.clone(), headers, "/api/v1/namespaces".into(), "".into(), body)
                }
            }),
        )
        .route(
            "/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Path(ns): Path<String>, Json(body): Json<Value>| {
                    let path = format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies");
                    record_and_create(s.clone(), headers, path, ns, body)
                }
            }),
        )
        .route(
            "/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies/{name}",
            put({
                let s = state.clone();
                move |headers: HeaderMap,
                      Path((ns, name)): Path<(String, String)>,
                      Json(body): Json<Value>| {
                    let path =
                        format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies/{name}");
                    record_and_put(s.clone(), headers, path, ns, name, body)
                }
            })
            .delete({
                let s = state.clone();
                move |headers: HeaderMap, Path((ns, name)): Path<(String, String)>| {
                    let path =
                        format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies/{name}");
                    record_and_delete(
                        s.clone(),
                        headers,
                        path,
                        format!("NetworkPolicy/{ns}/{name}"),
                    )
                }
            }),
        )
        .route(
            "/api/v1/namespaces/{ns}/persistentvolumeclaims",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Path(ns): Path<String>, Json(body): Json<Value>| {
                    let path = format!("/api/v1/namespaces/{ns}/persistentvolumeclaims");
                    record_and_create(s.clone(), headers, path, ns, body)
                }
            }),
        )
        .route(
            "/apis/apps/v1/namespaces/{ns}/deployments",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Path(ns): Path<String>, Json(body): Json<Value>| {
                    let path = format!("/apis/apps/v1/namespaces/{ns}/deployments");
                    record_and_create(s.clone(), headers, path, ns, body)
                }
            }),
        )
        .route(
            "/apis/apps/v1/namespaces/{ns}/deployments/{name}",
            put({
                let s = state.clone();
                move |headers: HeaderMap,
                      Path((ns, name)): Path<(String, String)>,
                      Json(body): Json<Value>| {
                    let path = format!("/apis/apps/v1/namespaces/{ns}/deployments/{name}");
                    record_and_put(s.clone(), headers, path, ns, name, body)
                }
            })
            .delete({
                let s = state.clone();
                move |headers: HeaderMap, Path((ns, name)): Path<(String, String)>| {
                    let path = format!("/apis/apps/v1/namespaces/{ns}/deployments/{name}");
                    record_and_delete(s.clone(), headers, path, format!("Deployment/{ns}/{name}"))
                }
            }),
        )
        .route(
            "/api/v1/namespaces/{ns}/services",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Path(ns): Path<String>, Json(body): Json<Value>| {
                    let path = format!("/api/v1/namespaces/{ns}/services");
                    record_and_create(s.clone(), headers, path, ns, body)
                }
            }),
        )
        .route(
            "/api/v1/namespaces/{ns}/services/{name}",
            put({
                let s = state.clone();
                move |headers: HeaderMap,
                      Path((ns, name)): Path<(String, String)>,
                      Json(body): Json<Value>| {
                    let path = format!("/api/v1/namespaces/{ns}/services/{name}");
                    record_and_put(s.clone(), headers, path, ns, name, body)
                }
            })
            .delete({
                let s = state.clone();
                move |headers: HeaderMap, Path((ns, name)): Path<(String, String)>| {
                    let path = format!("/api/v1/namespaces/{ns}/services/{name}");
                    record_and_delete(s.clone(), headers, path, format!("Service/{ns}/{name}"))
                }
            }),
        )
        .route(
            "/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses",
            post({
                let s = state.clone();
                move |headers: HeaderMap, Path(ns): Path<String>, Json(body): Json<Value>| {
                    let path = format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses");
                    record_and_create(s.clone(), headers, path, ns, body)
                }
            }),
        )
        .route(
            "/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{name}",
            put({
                let s = state.clone();
                move |headers: HeaderMap,
                      Path((ns, name)): Path<(String, String)>,
                      Json(body): Json<Value>| {
                    let path = format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{name}");
                    record_and_put(s.clone(), headers, path, ns, name, body)
                }
            })
            .delete({
                let s = state.clone();
                move |headers: HeaderMap, Path((ns, name)): Path<(String, String)>| {
                    let path = format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{name}");
                    record_and_delete(s.clone(), headers, path, format!("Ingress/{ns}/{name}"))
                }
            }),
        )
        .route(
            "/api/v1/nodes/{name}",
            patch({
                let s = state.clone();
                move |headers: HeaderMap, Path(name): Path<String>, Json(body): Json<Value>| {
                    let s = s.clone();
                    async move {
                        if !check_bearer(&headers) {
                            return StatusCode::UNAUTHORIZED.into_response();
                        }
                        let path = format!("/api/v1/nodes/{name}");
                        s.requests.lock().await.push(("PATCH".into(), path, body.clone()));
                        (StatusCode::OK, Json(body)).into_response()
                    }
                }
            })
            .delete({
                let s = state.clone();
                move |headers: HeaderMap, Path(name): Path<String>| {
                    let path = format!("/api/v1/nodes/{name}");
                    record_and_delete(s.clone(), headers, path, format!("Node//{name}"))
                }
            }),
        )
        .route(
            "/api/v1/namespaces/{ns}",
            delete({
                let s = state.clone();
                move |headers: HeaderMap, Path(ns): Path<String>| {
                    let path = format!("/api/v1/namespaces/{ns}");
                    record_and_delete(s.clone(), headers, path, format!("Namespace//{ns}"))
                }
            }),
        );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("http://{addr}"), state)
}

fn mock_repo_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dev/mock-module-repo")
}

async fn spawn_mock_repo() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");
    let repo_root = mock_repo_dir();

    let app = Router::new()
        .route(
            "/hello-bitxu/index.json",
            get({
                let root = repo_root.clone();
                move || {
                    let root = root.clone();
                    async move {
                        let raw =
                            std::fs::read_to_string(root.join("hello-bitxu/index.json")).unwrap();
                        let val: Value = serde_json::from_str(&raw).unwrap();
                        Json(val)
                    }
                }
            }),
        )
        .route(
            "/hello-bitxu/{ver}/bitxu-module.json",
            get({
                let root = repo_root.clone();
                let base_url = base_url.clone();
                move |Path(ver): Path<String>| {
                    let root = root.clone();
                    let base_url = base_url.clone();
                    async move {
                        let path = root.join(format!("hello-bitxu/{ver}/bitxu-module.json"));
                        match std::fs::read_to_string(path) {
                            Ok(raw) => {
                                let rewritten = raw.replace("http://127.0.0.1:18090", &base_url);
                                let val: Value = serde_json::from_str(&rewritten).unwrap();
                                Json(val).into_response()
                            }
                            Err(_) => StatusCode::NOT_FOUND.into_response(),
                        }
                    }
                }
            }),
        );

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    base_url
}

#[tokio::test]
async fn deploys_labels_upgrades_and_protects_k8s_cluster_via_rest_api() {
    let (k8s_url, k8s_state) = spawn_fake_k8s().await;
    let mock_repo_url = spawn_mock_repo().await;
    let client = reqwest::Client::new();

    let raw_v1 =
        std::fs::read_to_string(mock_repo_dir().join("hello-bitxu/v1.0.0/bitxu-module.json"))
            .unwrap();
    let mut manifest_v1: BitxuModuleManifest = serde_json::from_str(&raw_v1).unwrap();
    manifest_v1.repo_url = format!("{mock_repo_url}/hello-bitxu");

    let deployer = Arc::new(K8sApiDeployer::with_plain_http(
        k8s_url,
        Some("test-token".into()),
    ));
    let state = ControllerAppState::with_deployer("ctrl-home", "bitxu.localhost", None, deployer);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, build_router(state)).await.unwrap();
    });
    let ctl_url = format!("http://{ctl_addr}");

    // 1. Provision Wi-Fi and register orange-pi-media carrying hello-bitxu v1.0.0
    client
        .post(format!("{ctl_url}/api/pairing/wifi"))
        .json(&json!({ "ssid": "CasaBitxu", "password": "secret" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    client
        .post(format!("{ctl_url}/api/nodes/register"))
        .json(&NodeRegistrationRequest {
            inventory: NodeInventory {
                node_id: "orange-pi-media".into(),
                hostname: "orange-pi-media".into(),
                role: NodeRole::StackableNode,
                arch: Arch::Arm64,
                cpu_cores: 4.0,
                ram_mb: 4096,
                disk_gb: 500.0,
                accelerators: vec![],
            },
            bundled_module: Some(manifest_v1),
            health_url: None,
        })
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // 2. Approve node -> K8sApiDeployer labels node and creates 6 K8s objects
    let app_resp = client
        .post(format!("{ctl_url}/api/nodes/orange-pi-media/approve"))
        .send()
        .await
        .unwrap();
    assert_eq!(app_resp.status(), StatusCode::OK);
    let app_json: Value = app_resp.json().await.unwrap();
    assert_eq!(app_json["state"], json!(NodeState::JoinedActive));

    {
        let reqs = k8s_state.requests.lock().await;
        assert!(reqs.iter().any(|(m, p, b)| {
            m == "PATCH"
                && p == "/api/v1/nodes/orange-pi-media"
                && b["metadata"]["labels"]["bitxu.com/arch"] == json!("arm64")
                && b["metadata"]["labels"]["bitxu.com/ram-mb"] == json!("4096")
        }));
        assert!(reqs
            .iter()
            .any(|(m, p, _)| m == "POST" && p == "/api/v1/namespaces"));
        assert!(reqs.iter().any(|(m, p, b)| {
            m == "POST"
                && p == "/api/v1/namespaces/mod-hello-bitxu/persistentvolumeclaims"
                && b["spec"]["storageClassName"] == json!("bitxu-pool")
        }));
        assert!(reqs.iter().any(|(m, p, b)| {
            m == "POST"
                && p == "/apis/apps/v1/namespaces/mod-hello-bitxu/deployments"
                && b["metadata"]["labels"]["app.kubernetes.io/version"] == json!("1.0.0")
                && b["spec"]["template"]["spec"]["containers"][0]["readinessProbe"]["httpGet"]
                    ["path"]
                    == json!("/healthz")
        }));
        assert!(reqs.iter().any(|(m, p, b)| {
            m == "POST"
                && p == "/apis/networking.k8s.io/v1/namespaces/mod-hello-bitxu/ingresses"
                && b["spec"]["rules"][0]["host"] == json!("hello.bitxu.localhost")
        }));
    }

    // 3. Compatible upgrade to v1.1.0 -> exercises POST 409 Conflict -> PUT update path!
    let upg_ok = client
        .post(format!("{ctl_url}/api/modules/hello-bitxu/upgrade"))
        .json(&json!({ "target_version": "1.1.0" }))
        .send()
        .await
        .unwrap();
    assert_eq!(upg_ok.status(), StatusCode::OK);
    let upg_ok_json: Value = upg_ok.json().await.unwrap();
    assert_eq!(upg_ok_json["workload"]["version"], json!("1.1.0"));
    assert_eq!(upg_ok_json["workload"]["backend"], json!("k8s-api"));

    {
        let reqs = k8s_state.requests.lock().await;
        assert!(reqs.iter().any(|(m, p, b)| {
            m == "PUT"
                && p == "/apis/apps/v1/namespaces/mod-hello-bitxu/deployments/hello-bitxu"
                && b["metadata"]["labels"]["app.kubernetes.io/version"] == json!("1.1.0")
        }));
    }

    let workloads_json: Value = client
        .get(format!("{ctl_url}/api/cluster/workloads"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(workloads_json["backend"], json!("k8s-api"));
    assert_eq!(workloads_json["workloads"][0]["version"], json!("1.1.0"));

    // MCP list_workloads reflects v1.1.0 & k8s-api backend
    let mcp_w: Value = client
        .post(format!("{ctl_url}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": { "name": "list_workloads", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mcp_txt = mcp_w["result"]["content"][0]["text"].as_str().unwrap();
    assert!(mcp_txt.contains("k8s-api"));
    assert!(mcp_txt.contains("1.1.0"));

    // 4. Incompatible upgrade to v2.0.0 (64 GB RAM) -> 422 and ZERO additional K8s calls!
    let k8s_calls_before_blocked = k8s_state.requests.lock().await.len();
    let upg_blocked = client
        .post(format!("{ctl_url}/api/modules/hello-bitxu/upgrade"))
        .json(&json!({ "target_version": "2.0.0" }))
        .send()
        .await
        .unwrap();
    assert_eq!(upg_blocked.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let blocked_json: Value = upg_blocked.json().await.unwrap();
    assert_eq!(blocked_json["error"], json!("hardware_gate_blocked"));
    assert_eq!(k8s_state.requests.lock().await.len(), k8s_calls_before_blocked);

    // 5. Graceful shutdown unmounts K8s module + namespace, cordons & deletes K8s node, frees RAM
    let shut_resp = client
        .post(format!("{ctl_url}/api/nodes/orange-pi-media/shutdown"))
        .send()
        .await
        .unwrap();
    assert_eq!(shut_resp.status(), StatusCode::OK);
    let shut_json: Value = shut_resp.json().await.unwrap();
    assert_eq!(shut_json["state"], json!(NodeState::Shutdown));
    assert_eq!(shut_json["cluster_summary"]["total_ram_mb"], json!(2048));
    assert_eq!(shut_json["cluster_summary"]["modules_installed"], json!(0));

    let reqs = k8s_state.requests.lock().await;
    assert!(reqs.iter().any(|(m, p, _)| {
        m == "DELETE" && p == "/apis/apps/v1/namespaces/mod-hello-bitxu/deployments/hello-bitxu"
    }));
    assert!(reqs
        .iter()
        .any(|(m, p, _)| m == "DELETE" && p == "/api/v1/namespaces/mod-hello-bitxu"));
    assert!(reqs.iter().any(|(m, p, b)| {
        m == "PATCH"
            && p == "/api/v1/nodes/orange-pi-media"
            && b["spec"]["unschedulable"] == json!(true)
    }));
    assert!(reqs
        .iter()
        .any(|(m, p, _)| m == "DELETE" && p == "/api/v1/nodes/orange-pi-media"));
}
