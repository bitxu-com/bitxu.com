use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use bitxu_core::inventory::{Arch, NodeInventory, NodeRole};
use bitxu_core::module::{BitxuModuleManifest, ModuleBackupSpec};
use bitxu_ctl::{build_router, storage::BitxuStore, ControllerAppState};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[derive(Clone, Default)]
struct MockS3Store {
    objects: Arc<Mutex<BTreeMap<String, (Vec<u8>, String)>>>,
    quota_bytes: Arc<Mutex<u64>>,
}

#[derive(Debug, Deserialize)]
struct ListQ {
    #[serde(default)]
    prefix: String,
}

async fn mock_s3_put(
    State(st): State<MockS3Store>,
    Path((bucket, key)): Path<(String, String)>,
    body: Bytes,
) -> Response {
    let full = format!("{bucket}/{}", key.trim_start_matches('/'));
    let limit = *st.quota_bytes.lock().unwrap();
    let mut guard = st.objects.lock().unwrap();
    let used: u64 = guard.values().map(|(b, _)| b.len() as u64).sum();
    let prev = guard.get(&full).map(|(b, _)| b.len() as u64).unwrap_or(0);
    let projected = used.saturating_sub(prev).saturating_add(body.len() as u64);
    if limit > 0 && projected > limit {
        return (
            StatusCode::INSUFFICIENT_STORAGE,
            Json(json!({
                "error": "quota_exceeded",
                "message": "Quota superada al servidor Managed S3",
                "used_bytes": used,
                "quota_bytes": limit,
                "upgrade_endpoint": "/api/billing/checkout",
            })),
        )
            .into_response();
    }
    guard.insert(full, (body.to_vec(), Utc::now().to_rfc3339()));
    (StatusCode::OK, Json(json!({ "ok": true }))).into_response()
}

async fn mock_s3_list(
    State(st): State<MockS3Store>,
    Path(bucket): Path<String>,
    Query(q): Query<ListQ>,
) -> Json<Value> {
    let prefix = format!("{bucket}/{}", q.prefix);
    let guard = st.objects.lock().unwrap();
    let objs: Vec<Value> = guard
        .iter()
        .filter(|(k, _)| k.starts_with(&prefix))
        .map(|(k, (b, ts))| {
            let rel = k.strip_prefix(&format!("{bucket}/")).unwrap_or(k);
            json!({
                "key": rel,
                "size_bytes": b.len(),
                "last_modified": ts,
            })
        })
        .collect();
    Json(json!({ "objects": objs }))
}

async fn mock_s3_del(
    State(st): State<MockS3Store>,
    Path((bucket, key)): Path<(String, String)>,
) -> StatusCode {
    let full = format!("{bucket}/{}", key.trim_start_matches('/'));
    st.objects.lock().unwrap().remove(&full);
    StatusCode::NO_CONTENT
}

async fn mock_managed_me(State(st): State<MockS3Store>) -> Json<Value> {
    let limit = *st.quota_bytes.lock().unwrap();
    let used: u64 = st
        .objects
        .lock()
        .unwrap()
        .values()
        .map(|(b, _)| b.len() as u64)
        .sum();
    Json(json!({
        "instance_id": "ctrl-home",
        "plan_id": if limit < 5000 { "tier-100gb" } else { "tier-500gb" },
        "subscription_status": "active",
        "s3_bucket": "bitxu-ctrl-home",
        "used_bytes": used,
        "quota_bytes": limit,
    }))
}

async fn mock_managed_retention(
    State(st): State<MockS3Store>,
    Json(body): Json<Value>,
) -> Json<Value> {
    let keep = body.get("keep_daily").and_then(Value::as_u64).unwrap_or(7) as usize;
    let mut guard = st.objects.lock().unwrap();
    let mut keys: Vec<String> = guard.keys().cloned().collect();
    keys.sort();
    let mut deleted = 0usize;
    while keys.len() > keep {
        let oldest = keys.remove(0);
        guard.remove(&oldest);
        deleted += 1;
    }
    Json(json!({ "deleted": deleted }))
}

#[tokio::test]
async fn per_app_filesystem_s3_backups_rack_discovery_and_managed_quota_flow() {
    let tmp = std::env::temp_dir().join(format!("bitxu-s3-bk-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);

    // 1. Spawn mock S3 server (Rack/Custom S3) + mock Managed S3 Quota server
    let rack_store = MockS3Store::default();
    let rack_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let rack_addr = rack_listener.local_addr().unwrap();
    let rack_app = Router::new()
        .route("/{bucket}", get(mock_s3_list))
        .route("/{bucket}/{*key}", put(mock_s3_put).delete(mock_s3_del))
        .with_state(rack_store.clone());
    tokio::spawn(async move {
        axum::serve(rack_listener, rack_app).await.unwrap();
    });

    let managed_store = MockS3Store {
        quota_bytes: Arc::new(Mutex::new(350)),
        ..Default::default()
    };
    let mg_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mg_addr = mg_listener.local_addr().unwrap();
    let mg_app = Router::new()
        .route("/api/instances/me", get(mock_managed_me))
        .route(
            "/api/plans",
            get(|| async {
                Json(json!({
                    "plans": [
                        { "id": "tier-100gb", "quota_gb": 100 },
                        { "id": "tier-500gb", "quota_gb": 500 }
                    ]
                }))
            }),
        )
        .route(
            "/api/billing/checkout",
            post(|Json(b): Json<Value>| async move {
                (
                    StatusCode::CREATED,
                    Json(json!({ "plan_id": b["plan_id"], "checkout_url": "https://checkout.stripe.com/c/pay/test" })),
                )
            }),
        )
        .route("/api/retention/apply", post(mock_managed_retention))
        .route("/s3/{bucket}/{*key}", put(mock_s3_put).delete(mock_s3_del))
        .with_state(managed_store.clone());
    tokio::spawn(async move {
        axum::serve(mg_listener, mg_app).await.unwrap();
    });

    // 2. Boot controller backed by BitxuStore::in_memory
    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-home", "bitxu.localhost", None)
        .with_store(store.clone())
        .await
        .unwrap();

    // Register a node so modules pass Hardware Gate
    state
        .register_vps_host(NodeInventory {
            node_id: "node-1".into(),
            hostname: "node-1".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 8192,
            disk_gb: 256.0,
            accelerators: vec![],
        })
        .await;

    let ctl_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl_addr = ctl_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(ctl_listener, build_router(state)).await.unwrap();
    });
    let ctl = format!("http://{ctl_addr}");
    let http = reqwest::Client::new();

    // 3. Install mediateca -> check declared filesystem_name via GET /api/apps
    let med_raw = fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../dev/mock-module-repo/mediateca/v1.0.0/bitxu-module.json"),
    )
    .unwrap();
    let med_manifest: BitxuModuleManifest = serde_json::from_str(&med_raw).unwrap();
    assert_eq!(
        med_manifest.declared_filesystem_name().as_deref(),
        Some("mediateca-media")
    );
    let inst_med = http
        .post(format!("{ctl}/api/modules/install"))
        .json(&json!({ "manifest": med_manifest }))
        .send()
        .await
        .unwrap();
    assert_eq!(inst_med.status(), StatusCode::CREATED);

    let apps: Value = http
        .get(format!("{ctl}/api/apps"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(apps["apps"][0]["filesystem_name"], json!("mediateca-media"));

    // 4. Install bitxu-mod-s3 -> auto-wires rack-s3 target with browser_url
    let s3_raw = include_str!("../../../dev/mock-module-repo/hello-bitxu/v1.0.0/bitxu-module.json");
    let mut s3_manifest: BitxuModuleManifest = serde_json::from_str(s3_raw).unwrap();
    s3_manifest.id = "s3".into();
    s3_manifest.name = "Bitxu S3 Vault".into();
    s3_manifest.namespace = "mod-s3".into();
    s3_manifest.dns_routes[0].subdomain = "s3".into();
    s3_manifest.backup = None;
    let inst_s3 = http
        .post(format!("{ctl}/api/modules/install"))
        .json(&json!({ "manifest": s3_manifest }))
        .send()
        .await
        .unwrap();
    assert_eq!(inst_s3.status(), StatusCode::CREATED);

    let targets_val: Value = http
        .get(format!("{ctl}/api/backups/targets"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let targets = targets_val["targets"].as_array().unwrap();
    let rack_t = targets.iter().find(|t| t["id"] == "rack-s3").unwrap();
    assert_eq!(rack_t["browser_url"], json!("https://s3.bitxu.localhost/ui"));

    // 5. Add Custom S3 target pointing to mock_s3 and run 2 backups with keep_daily=1
    let add_custom = http
        .post(format!("{ctl}/api/backups/targets"))
        .json(&json!({
            "id": "my-s3",
            "name": "El meu S3",
            "kind": "custom_s3",
            "endpoint": format!("http://{rack_addr}"),
            "bucket": "bitxu-backups",
            "prefix": "casa",
            "access_key": "ak-test",
            "secret_key": "sk-test"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(add_custom.status(), StatusCode::CREATED);

    let pol_resp = http
        .put(format!("{ctl}/api/backups/policies/mediateca"))
        .json(&json!({
            "enabled": true,
            "target_id": "my-s3",
            "periodicity": "daily",
            "retention": { "keep_daily": 1, "keep_weekly": 0, "keep_monthly": 0 }
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(pol_resp.status(), StatusCode::OK);
    let pol_json: Value = pol_resp.json().await.unwrap();
    assert_eq!(pol_json["policy"]["filesystem_name"], json!("mediateca-media"));

    for _ in 0..2 {
        let run = http
            .post(format!("{ctl}/api/backups/run/mediateca"))
            .json(&json!({ "passphrase": "sovereign-passphrase" }))
            .send()
            .await
            .unwrap();
        assert_eq!(run.status(), StatusCode::CREATED);
    }
    // Verify ciphertext stored under casa/mediateca/mediateca-media/ and keep_daily=1 pruned first run
    {
        let map = rack_store.objects.lock().unwrap();
        assert_eq!(map.len(), 1);
        let (k, (bytes, _)) = map.iter().next().unwrap();
        assert!(k.starts_with("bitxu-backups/casa/mediateca/mediateca-media/"));
        let txt = String::from_utf8_lossy(bytes);
        assert!(!txt.contains("Mediateca"));
    }

    // 6. Managed S3 hard quota: tight quota -> 507 quota_exceeded -> raise quota -> succeeds!
    let add_mg = http
        .post(format!("{ctl}/api/backups/targets"))
        .json(&json!({
            "id": "bitxu-cloud-s3",
            "name": "Bitxu Cloud S3",
            "kind": "bitxu_managed_s3",
            "endpoint": format!("http://{mg_addr}"),
            "instance_token": "bxb_test_tok",
            "prefix": "cloud"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(add_mg.status(), StatusCode::CREATED);

    http.put(format!("{ctl}/api/backups/policies/mediateca"))
        .json(&json!({
            "enabled": true,
            "target_id": "bitxu-cloud-s3",
            "periodicity": "hourly",
            "retention": { "keep_daily": 3, "keep_weekly": 2, "keep_monthly": 1 }
        }))
        .send()
        .await
        .unwrap();

    let blocked = http
        .post(format!("{ctl}/api/backups/run/mediateca"))
        .json(&json!({ "passphrase": "sovereign-passphrase" }))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::INSUFFICIENT_STORAGE);
    let blocked_json: Value = blocked.json().await.unwrap();
    assert_eq!(blocked_json["error"], json!("quota_exceeded"));

    // Simulate checkout + upgrade unlocking 1 MiB quota
    let co = http
        .post(format!("{ctl}/api/backups/managed/checkout"))
        .json(&json!({ "target_id": "bitxu-cloud-s3", "plan_id": "tier-500gb" }))
        .send()
        .await
        .unwrap();
    assert_eq!(co.status(), StatusCode::CREATED);

    *managed_store.quota_bytes.lock().unwrap() = 1024 * 1024;
    let ok_run = http
        .post(format!("{ctl}/api/backups/run/mediateca"))
        .json(&json!({ "passphrase": "sovereign-passphrase" }))
        .send()
        .await
        .unwrap();
    assert_eq!(ok_run.status(), StatusCode::CREATED);
    let ok_json: Value = ok_run.json().await.unwrap();
    assert!(ok_json["backup"]["target_used_bytes"].as_u64().unwrap() > 0);
    assert_eq!(ok_json["backup"]["target_quota_bytes"], json!(1024 * 1024));

    // 7. MCP tools end-to-end
    let mcp_targets: Value = http
        .post(format!("{ctl}/mcp"))
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": { "name": "list_backup_targets", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(mcp_targets["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("bitxu-cloud-s3"));

    // 8. Verify encrypted persistence in BitxuStore
    assert!(store.get_encrypted_json("backup_targets").await.unwrap().is_some());
    assert!(store.get_kv_json("backup_policies").await.unwrap().is_some());

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn managed_stripe_billing_portal_pdf_invoices_and_backup_only_zero_downtime_e2e() {
    let tmp = std::env::temp_dir().join(format!("bitxu-billing-proxy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let http = reqwest::Client::new();

    // Mock bitxu-backup-service returning billing, portal, PDF invoice, storage-box status, and 402 on S3 PUT
    let mg_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mg_addr = mg_listener.local_addr().unwrap();
    let mg_app = Router::new()
        .route(
            "/api/billing/subscription",
            get(|| async {
                Json(json!({
                    "plan_id": "tier-5tb",
                    "service_role": "backup_only",
                    "subscription_status": "past_due_grace",
                    "pre_billing_anchor_day": 25,
                    "grace_period_days": 5,
                    "storage_box_type": "bx21",
                    "storage_box_location": "hel1",
                    "grace_deadline_at": "2026-12-30T09:00:00Z"
                }))
            }),
        )
        .route(
            "/api/billing/portal",
            post(|Json(b): Json<Value>| async move {
                (
                    StatusCode::CREATED,
                    Json(json!({
                        "mode": "stripe_live",
                        "return_url": b["return_url"],
                        "portal_url": "https://billing.stripe.com/p/session/test_portal"
                    })),
                )
            }),
        )
        .route(
            "/api/billing/invoices",
            get(|| async {
                Json(json!({
                    "invoices": [{
                        "invoice_id": "in_proxy_01",
                        "number": "BITXU-2026-0099",
                        "status": "paid",
                        "amount_paid_cents": 2400,
                        "currency": "eur"
                    }]
                }))
            }),
        )
        .route(
            "/api/billing/invoices/{id}/pdf",
            get(|| async {
                (
                    StatusCode::OK,
                    [("content-type", "application/pdf")],
                    b"%PDF-1.4\n%%EOF\n".to_vec(),
                )
            }),
        )
        .route(
            "/api/storage-box/status",
            get(|| async {
                Json(json!({
                    "provisioned": true,
                    "service_role": "backup_only",
                    "storage_box_type": "bx21",
                    "location": "hel1"
                }))
            }),
        )
        .route(
            "/s3/{bucket}/{*key}",
            put(|| async {
                (
                    StatusCode::PAYMENT_REQUIRED,
                    Json(json!({
                        "error": "subscription_inactive",
                        "service_role": "backup_only",
                        "message": "Storage Box deprovisioned zero-risk"
                    })),
                )
            }),
        );
    tokio::spawn(async move {
        axum::serve(mg_listener, mg_app).await.unwrap();
    });

    let store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("state"))).unwrap());
    let state = ControllerAppState::new("ctrl-billing", "bitxu.localhost", None)
        .with_store(store)
        .await
        .unwrap();
    state
        .register_vps_host(NodeInventory {
            node_id: "node-1".into(),
            hostname: "node-1".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 8192,
            disk_gb: 256.0,
            accelerators: vec![],
        })
        .await;

    let ctl_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ctl = format!("http://{}", ctl_listener.local_addr().unwrap());
    let state_for_check = state.clone();
    tokio::spawn(async move {
        axum::serve(ctl_listener, build_router(state)).await.unwrap();
    });

    // Register BitxuManagedS3 target
    let add = http
        .post(format!("{ctl}/api/backups/targets"))
        .json(&json!({
            "id": "bitxu-managed",
            "name": "Bitxu Backup S3 5 TB",
            "kind": "bitxu_managed_s3",
            "endpoint": format!("http://{mg_addr}"),
            "bucket": "bitxu-laia",
            "instance_token": "bxb_proxy_tok"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(add.status(), StatusCode::CREATED);

    // Backup-Only Invariant: BitxuManagedS3 must NEVER be returned as primary live app storage!
    let providers = bitxu_ctl::storage_resolver::discover_storage_providers(&state_for_check).await;
    assert!(!providers.iter().any(|p| p.id == "bitxu-managed"));
    assert!(bitxu_ctl::storage_resolver::is_external_backup_only_kind(
        bitxu_ctl::backup::BackupTargetKind::BitxuManagedS3
    ));

    // Proxy subscription, portal, invoices, PDF, and storage-box status
    let sub: Value = http
        .get(format!("{ctl}/api/backups/managed/subscription?target_id=bitxu-managed"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(sub["plan_id"], json!("tier-5tb"));
    assert_eq!(sub["service_role"], json!("backup_only"));
    assert_eq!(sub["subscription_status"], json!("past_due_grace"));

    let portal: Value = http
        .post(format!("{ctl}/api/backups/managed/portal"))
        .json(&json!({ "target_id": "bitxu-managed", "return_url": "http://127.0.0.1" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        portal["portal_url"],
        json!("https://billing.stripe.com/p/session/test_portal")
    );

    let invs: Value = http
        .get(format!("{ctl}/api/backups/managed/invoices?target_id=bitxu-managed"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(invs["invoices"][0]["number"], json!("BITXU-2026-0099"));

    let pdf_resp = http
        .get(format!("{ctl}/api/backups/managed/invoices/in_proxy_01/pdf?target_id=bitxu-managed"))
        .send()
        .await
        .unwrap();
    assert_eq!(pdf_resp.status(), StatusCode::OK);
    assert_eq!(
        pdf_resp.headers().get("content-type").unwrap().to_str().unwrap(),
        "application/pdf"
    );
    assert!(pdf_resp.bytes().await.unwrap().starts_with(b"%PDF-"));

    let sb: Value = http
        .get(format!("{ctl}/api/backups/managed/storage-box?target_id=bitxu-managed"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(sb["storage_box_type"], json!("bx21"));

    // Unpaid backup returns 402 with backup-only zero-downtime notice while cluster remains operational
    http.put(format!("{ctl}/api/backups/policies/bitxu-core"))
        .json(&json!({
            "enabled": true,
            "target_id": "bitxu-managed",
            "filesystem_name": "bitxu-core-state",
            "periodicity": "daily",
            "retention": { "keep_daily": 3, "keep_weekly": 1, "keep_monthly": 1 }
        }))
        .send()
        .await
        .unwrap();
    let bk_err = http
        .post(format!("{ctl}/api/backups/run/bitxu-core"))
        .json(&json!({ "passphrase": "sovereign-passphrase" }))
        .send()
        .await
        .unwrap();
    assert_eq!(bk_err.status(), StatusCode::PAYMENT_REQUIRED);
    let bk_err_json: Value = bk_err.json().await.unwrap();
    assert!(bk_err_json["message"]
        .as_str()
        .unwrap()
        .contains("100% operatius"));

    let health = http
        .get(format!("{ctl}/api/cluster/health"))
        .send()
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);

    let _ = fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn multi_site_cluster_mesh_usb_disk_sync_and_bolt_default_llm_e2e() {
    let tmp = std::env::temp_dir().join(format!("bitxu-mesh-bolt-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let http = reqwest::Client::new();

    // 1. Spawn mock Oficina Rack S3 (with /api/disks exposing a 4 TB USB drive), Online Cloud S3, Casa Rack S3, and mock NVIDIA BOLT /v1 OpenAI server.
    let oficina_rack_store = MockS3Store::default();
    let of_rack_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let of_rack_addr = of_rack_listener.local_addr().unwrap();
    let of_rack_app = Router::new()
        .route(
            "/api/disks",
            get(|| async {
                Json(json!({
                    "disks": [{
                        "id": "usb-wd-4tb",
                        "device": "/dev/sda1",
                        "transport": "usb",
                        "size_bytes": 4_000_000_000_000u64,
                        "model": "WD MyBook 4TB",
                        "mount_path": "/var/lib/bitxu/rack-disks/usb-wd-4tb",
                        "published_to_cluster": true,
                        "published_bucket": "bitxu-usb-vault",
                        "storage_class": "bitxu-rack-usb-wd-4tb",
                        "backup_system_id": "rack-s3-usb-wd-4tb"
                    }]
                }))
            }),
        )
        .route("/{bucket}", get(mock_s3_list))
        .route("/{bucket}/{*key}", put(mock_s3_put).delete(mock_s3_del))
        .with_state(oficina_rack_store.clone());
    tokio::spawn(async move {
        axum::serve(of_rack_listener, of_rack_app).await.unwrap();
    });

    let online_s3_store = MockS3Store::default();
    let online_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let online_addr = online_listener.local_addr().unwrap();
    let online_app = Router::new()
        .route("/{bucket}", get(mock_s3_list))
        .route("/{bucket}/{*key}", put(mock_s3_put).delete(mock_s3_del))
        .with_state(online_s3_store.clone());
    tokio::spawn(async move {
        axum::serve(online_listener, online_app).await.unwrap();
    });

    let casa_rack_store = MockS3Store::default();
    let casa_rack_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let casa_rack_addr = casa_rack_listener.local_addr().unwrap();
    let casa_rack_app = Router::new()
        .route("/{bucket}", get(mock_s3_list))
        .route("/{bucket}/{*key}", put(mock_s3_put).delete(mock_s3_del))
        .with_state(casa_rack_store.clone());
    tokio::spawn(async move {
        axum::serve(casa_rack_listener, casa_rack_app).await.unwrap();
    });

    let bolt_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bolt_addr = bolt_listener.local_addr().unwrap();
    let bolt_app = Router::new()
        .route(
            "/models",
            get(|| async {
                Json(json!({ "object": "list", "data": [{ "id": "nemotron-3.5-bolt:e4b", "object": "model" }] }))
            }),
        )
        .route(
            "/chat/completions",
            post(|Json(body): Json<Value>| async move {
                let model = body["model"].as_str().unwrap_or("nemotron-3.5-bolt:e4b");
                let has_tools = body.get("tools").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
                if has_tools {
                    Json(json!({
                        "id": "chatcmpl-bolt-1",
                        "object": "chat.completion",
                        "model": model,
                        "choices": [{
                            "index": 0,
                            "finish_reason": "tool_calls",
                            "message": {
                                "role": "assistant",
                                "content": null,
                                "tool_calls": [{
                                    "id": "call_mesh_1",
                                    "type": "function",
                                    "function": {
                                        "name": "list_mesh_clusters",
                                        "arguments": "{}"
                                    }
                                }]
                            }
                        }]
                    }))
                } else {
                    Json(json!({
                        "id": "chatcmpl-bolt-2",
                        "object": "chat.completion",
                        "model": model,
                        "choices": [{
                            "index": 0,
                            "finish_reason": "stop",
                            "message": { "role": "assistant", "content": "BOLT local cluster OK" }
                        }]
                    }))
                }
            }),
        );
    tokio::spawn(async move {
        axum::serve(bolt_listener, bolt_app).await.unwrap();
    });

    // 2. Boot CASA controller with auth_required=true and its own Rack S3 vault + shared mesh_token.
    let casa_store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("casa-state"))).unwrap());
    let casa_state = ControllerAppState::new("ctrl-casa", "casa.bitxu.home", None)
        .with_auth_required(true)
        .with_store(casa_store)
        .await
        .unwrap();
    let casa_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let casa_addr = casa_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(casa_listener, build_router(casa_state)).await.unwrap();
    });
    let casa_url = format!("http://{casa_addr}");
    http.post(format!("{casa_url}/api/pairing/wifi"))
        .json(&json!({ "ssid": "CasaNet", "password": "secret" }))
        .send()
        .await
        .unwrap();
    let casa_setup: Value = http
        .post(format!("{casa_url}/api/setup/complete"))
        .json(&json!({
            "server_name": "Casa Vault",
            "local_domain": "casa.bitxu.home",
            "admin_username": "eric",
            "admin_password": "casa-password-123"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let casa_jwt = casa_setup["token"].as_str().unwrap().to_string();

    http.post(format!("{casa_url}/api/backups/targets"))
        .bearer_auth(&casa_jwt)
        .json(&json!({
            "id": "rack-s3",
            "name": "Casa Rack S3 USB",
            "kind": "rack_s3",
            "scope": "local",
            "endpoint": format!("http://{casa_rack_addr}"),
            "bucket": "casa-vault",
            "prefix": "casa",
            "quota_bytes": 4_000_000_000_000u64
        }))
        .send()
        .await
        .unwrap();

    // Register shared mesh token on Casa so Oficina authenticates over HTTP without JWT (via X-Bitxu-Mesh-Token).
    let mesh_secret = "wg-mesh-oficina-casa-tok-99";
    let reg_casa_peer = http
        .post(format!("{casa_url}/api/mesh/clusters"))
        .bearer_auth(&casa_jwt)
        .json(&json!({
            "peer_id": "oficina",
            "label": "Oficina Node",
            "location": "Oficina",
            "tunnel_mode": "wireguard_mesh",
            "endpoint": "http://10.66.0.1:8080",
            "mesh_token": mesh_secret,
            "auto_discover_backups": false
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(reg_casa_peer.status(), StatusCode::CREATED);

    // 3. Boot OFICINA controller with Immich (Local USB) and Patron Finance (Online Cloud).
    let of_store = Arc::new(BitxuStore::in_memory(Some(&tmp.join("oficina-state"))).unwrap());
    let of_state = ControllerAppState::new("ctrl-oficina", "oficina.bitxu.home", None)
        .with_store(of_store)
        .await
        .unwrap();
    of_state
        .register_vps_host(NodeInventory {
            node_id: "oficina-node-1".into(),
            hostname: "oficina-node-1".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 8192,
            disk_gb: 500.0,
            accelerators: vec![],
        })
        .await;
    let of_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let of_addr = of_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(of_listener, build_router(of_state)).await.unwrap();
    });
    let of_url = format!("http://{of_addr}");

    let base_raw = include_str!("../../../dev/mock-module-repo/hello-bitxu/v1.0.0/bitxu-module.json");
    let mut immich: BitxuModuleManifest = serde_json::from_str(base_raw).unwrap();
    immich.id = "immich".into();
    immich.name = "Immich Fotos".into();
    immich.namespace = "mod-immich".into();
    immich.dns_routes[0].subdomain = "fotos".into();
    immich.backup = Some(ModuleBackupSpec {
        filesystem_name: "immich-photos".into(),
        paths: vec!["/upload".into()],
        supports_online_snapshot: true,
        default_enabled: true,
    });
    assert_eq!(
        http.post(format!("{of_url}/api/modules/install"))
            .json(&json!({ "manifest": immich }))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::CREATED
    );

    let mut finance: BitxuModuleManifest = serde_json::from_str(base_raw).unwrap();
    finance.id = "patron-finance".into();
    finance.name = "Gestio Economica".into();
    finance.namespace = "mod-patron-finance".into();
    finance.dns_routes[0].subdomain = "finance".into();
    finance.backup = Some(ModuleBackupSpec {
        filesystem_name: "finance-ledger".into(),
        paths: vec!["/ledger".into()],
        supports_online_snapshot: true,
        default_enabled: true,
    });
    assert_eq!(
        http.post(format!("{of_url}/api/modules/install"))
            .json(&json!({ "manifest": finance }))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::CREATED
    );

    // 4. Sync Rack USB disk controller + register Online cloud target in unified backup systems list
    let sync_disks = http
        .post(format!("{of_url}/api/backups/rack-s3/sync-disks"))
        .json(&json!({ "endpoint": format!("http://{of_rack_addr}") }))
        .send()
        .await
        .unwrap();
    assert_eq!(sync_disks.status(), StatusCode::OK);
    let sync_json: Value = sync_disks.json().await.unwrap();
    assert_eq!(sync_json["synced"][0]["id"], json!("rack-s3-usb-wd-4tb"));
    assert_eq!(sync_json["synced"][0]["scope"], json!("local"));
    assert_eq!(sync_json["synced"][0]["disk_meta"]["transport"], json!("usb"));

    assert_eq!(
        http.post(format!("{of_url}/api/backups/systems"))
            .json(&json!({
                "id": "online-cloud",
                "name": "Núvol Online Xifrat",
                "kind": "custom_s3",
                "scope": "online",
                "endpoint": format!("http://{online_addr}"),
                "bucket": "oficina-online",
                "prefix": "oficina"
            }))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::CREATED
    );

    // 5. Connect Oficina -> Casa over WireGuard mesh (no open router ports) and configure automated replication ONLY for Immich
    let link_resp = http
        .post(format!("{of_url}/api/mesh/clusters"))
        .json(&json!({
            "peer_id": "casa",
            "label": "Casa Backup Vault",
            "location": "Casa",
            "tunnel_mode": "wireguard_mesh",
            "endpoint": casa_url,
            "mesh_token": mesh_secret,
            "auto_discover_backups": true,
            "auto_replicate_apps": ["immich"]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(link_resp.status(), StatusCode::CREATED);
    let link_json: Value = link_resp.json().await.unwrap();
    assert_eq!(link_json["cluster"]["no_public_ports"], json!(true));
    assert!(!link_json["cluster"]["discovered_backup_systems"]
        .as_array()
        .unwrap()
        .is_empty());

    // Route Immich -> Local USB Disk (and auto-replicate to Casa), Finance -> Online Cloud only!
    http.put(format!("{of_url}/api/backups/policies/immich"))
        .json(&json!({
            "enabled": true,
            "target_id": "rack-s3-usb-wd-4tb",
            "periodicity": "daily",
            "replica_target_ids": ["peer-casa"],
            "auto_replicate": true
        }))
        .send()
        .await
        .unwrap();
    http.put(format!("{of_url}/api/backups/policies/patron-finance"))
        .json(&json!({
            "enabled": true,
            "target_id": "online-cloud",
            "periodicity": "daily"
        }))
        .send()
        .await
        .unwrap();

    // Execute both backups on Oficina
    let immich_run: Value = http
        .post(format!("{of_url}/api/backups/run/immich"))
        .json(&json!({ "passphrase": "sovereign-passphrase" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(immich_run["backup"]["target_id"], json!("rack-s3-usb-wd-4tb"));
    assert_eq!(immich_run["backup"]["replicated_to"], json!(["peer-casa"]));

    let fin_run: Value = http
        .post(format!("{of_url}/api/backups/run/patron-finance"))
        .json(&json!({ "passphrase": "sovereign-passphrase" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(fin_run["backup"]["target_id"], json!("online-cloud"));
    assert_eq!(fin_run["backup"]["replicated_to"], json!([]));

    // Assert strict placement isolation:
    assert!(oficina_rack_store.objects.lock().unwrap().keys().any(|k| k.contains("immich-photos")));
    assert!(!oficina_rack_store.objects.lock().unwrap().keys().any(|k| k.contains("finance-ledger")));
    assert!(online_s3_store.objects.lock().unwrap().keys().any(|k| k.contains("finance-ledger")));
    assert!(!online_s3_store.objects.lock().unwrap().keys().any(|k| k.contains("immich-photos")));

    // Casa received encrypted Immich replica and wrote it to Casa's Rack S3 bucket!
    let casa_rx: Value = http
        .get(format!("{casa_url}/api/mesh/backups/list"))
        .header("X-Bitxu-Mesh-Token", mesh_secret)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let rx_arr = casa_rx["replicas"].as_array().unwrap();
    assert_eq!(rx_arr.len(), 1);
    assert_eq!(rx_arr[0]["module_id"], json!("immich"));
    assert_eq!(rx_arr[0]["filesystem_name"], json!("immich-photos"));
    assert!(casa_rack_store
        .objects
        .lock()
        .unwrap()
        .keys()
        .any(|k| k.starts_with("casa-vault/mesh-replicas/") && k.contains("immich-photos")));

    // 6. Test embedded Controller NVIDIA BOLT preset, OpenAI /v1/models & /v1/chat/completions tool_calls, Patro blueprint, and federated MCP!
    let bolt_preset = http
        .post(format!("{of_url}/api/llm/providers/bolt-preset"))
        .json(&json!({ "variant": "e4b", "endpoint": format!("http://{bolt_addr}") }))
        .send()
        .await
        .unwrap();
    assert_eq!(bolt_preset.status(), StatusCode::CREATED);

    let models: Value = http
        .get(format!("{of_url}/v1/models"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(models["object"], json!("list"));
    assert!(models["data"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["id"] == json!("nemotron-3.5-bolt:e4b")));

    let completion: Value = http
        .post(format!("{of_url}/v1/chat/completions"))
        .json(&json!({
            "model": "nemotron-3.5-bolt:e4b",
            "messages": [{ "role": "user", "content": "Llista els clústers connectats" }],
            "tools": [{ "type": "function", "function": { "name": "list_mesh_clusters", "parameters": { "type": "object" } } }]
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        completion["choices"][0]["message"]["tool_calls"][0]["function"]["name"],
        json!("list_mesh_clusters")
    );

    let blueprint: Value = http
        .get(format!("{of_url}/api/agent/multi-cluster-blueprint"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(blueprint["controller_llm"]["bolt_active"], json!(true));
    assert_eq!(blueprint["controller_llm"]["context_window"], json!(65536));
    assert_eq!(blueprint["controller_llm"]["memory_limit_mb"], json!(6144));
    assert_eq!(blueprint["mcp_federation"].as_array().unwrap().len(), 2);

    // Federated MCP call using X-Bitxu-Mesh-Token against auth_required Casa controller!
    let casa_mcp: Value = http
        .post(format!("{casa_url}/mcp"))
        .header("X-Bitxu-Mesh-Token", mesh_secret)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "tools/call",
            "params": { "name": "list_mesh_clusters", "arguments": {} }
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(casa_mcp["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("received_replicas_count"));

    let _ = fs::remove_dir_all(&tmp);
}
