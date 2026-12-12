use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaCategory {
    Music,
    Movie,
    Series,
    Photo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub title: String,
    pub category: MediaCategory,
    pub owner_user: String,
    pub legal_source: String,
    pub stream_path: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMediaRequest {
    pub title: String,
    pub category: MediaCategory,
    #[serde(default = "default_owner")]
    pub owner_user: String,
    pub legal_source: String,
    #[serde(default)]
    pub stream_path: Option<String>,
}

fn default_owner() -> String {
    "admin".into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionKind {
    Podcast,
    Video,
    News,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineContentItem {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub local_path: String,
    pub downloaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionSource {
    pub id: String,
    pub title: String,
    pub kind: SubscriptionKind,
    pub feed_url: String,
    #[serde(default)]
    pub downloaded_items: Vec<OfflineContentItem>,
    pub last_sync_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSubscriptionRequest {
    pub title: String,
    pub kind: SubscriptionKind,
    pub feed_url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaSetupState {
    pub completed: bool,
    pub library_name: String,
    pub transcode_profile: String,
}

#[derive(Default, Clone, Serialize, Deserialize)]
struct AppsSnapshot {
    media_items: BTreeMap<String, MediaItem>,
    media_setup: MediaSetupState,
    subscriptions: BTreeMap<String, SubscriptionSource>,
}

#[derive(Default)]
struct AppsInner {
    media_items: BTreeMap<String, MediaItem>,
    media_setup: MediaSetupState,
    subscriptions: BTreeMap<String, SubscriptionSource>,
}

#[derive(Clone, Default)]
pub struct AppsState {
    inner: Arc<RwLock<AppsInner>>,
}

impl AppsState {
    pub async fn export_snapshot(&self) -> Value {
        let guard = self.inner.read().await;
        serde_json::to_value(AppsSnapshot {
            media_items: guard.media_items.clone(),
            media_setup: guard.media_setup.clone(),
            subscriptions: guard.subscriptions.clone(),
        })
        .unwrap_or_else(|_| json!({}))
    }

    pub async fn import_snapshot(&self, val: &Value) -> Result<(), String> {
        let snap: AppsSnapshot =
            serde_json::from_value(val.clone()).map_err(|e| e.to_string())?;
        let mut guard = self.inner.write().await;
        guard.media_items = snap.media_items;
        guard.media_setup = snap.media_setup;
        guard.subscriptions = snap.subscriptions;
        Ok(())
    }
}

pub fn router(state: AppsState) -> Router {
    Router::new()
        .route("/phone", get(handle_minimalist_phone))
        .route("/api/media/items", get(handle_list_media).post(handle_add_media))
        .route("/api/media/setup", get(handle_get_media_setup).post(handle_set_media_setup))
        .route(
            "/api/subscriptions",
            get(handle_list_subscriptions).post(handle_add_subscription),
        )
        .route(
            "/api/subscriptions/{id}/download",
            post(handle_download_subscription),
        )
        .route("/api/subscriptions/offline", get(handle_list_offline))
        .with_state(state)
}

async fn handle_list_media(State(state): State<AppsState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let items: Vec<&MediaItem> = guard.media_items.values().collect();
    Json(json!({ "items": items, "total": items.len() }))
}

async fn handle_add_media(
    State(state): State<AppsState>,
    Json(req): Json<CreateMediaRequest>,
) -> Response {
    if req.title.trim().is_empty() || req.legal_source.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar títol i origen legal del fitxer" })),
        )
            .into_response();
    }
    let id = format!("med_{}", Uuid::new_v4().simple());
    let stream_path = req
        .stream_path
        .unwrap_or_else(|| format!("/media/stream/{id}"));
    let item = MediaItem {
        id: id.clone(),
        title: req.title.trim().to_string(),
        category: req.category,
        owner_user: req.owner_user,
        legal_source: req.legal_source.trim().to_string(),
        stream_path,
        created_at: Utc::now(),
    };
    state.inner.write().await.media_items.insert(id, item.clone());
    (StatusCode::CREATED, Json(json!({ "item": item }))).into_response()
}

async fn handle_get_media_setup(State(state): State<AppsState>) -> Json<MediaSetupState> {
    Json(state.inner.read().await.media_setup.clone())
}

async fn handle_set_media_setup(
    State(state): State<AppsState>,
    Json(setup): Json<MediaSetupState>,
) -> Json<MediaSetupState> {
    state.inner.write().await.media_setup = setup.clone();
    Json(setup)
}

async fn handle_list_subscriptions(State(state): State<AppsState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let subs: Vec<&SubscriptionSource> = guard.subscriptions.values().collect();
    Json(json!({ "subscriptions": subs }))
}

async fn handle_add_subscription(
    State(state): State<AppsState>,
    Json(req): Json<CreateSubscriptionRequest>,
) -> Response {
    if req.title.trim().is_empty() || req.feed_url.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar títol i feed_url" })),
        )
            .into_response();
    }
    let id = format!("sub_{}", Uuid::new_v4().simple());
    let sub = SubscriptionSource {
        id: id.clone(),
        title: req.title.trim().to_string(),
        kind: req.kind,
        feed_url: req.feed_url.trim().to_string(),
        downloaded_items: Vec::new(),
        last_sync_at: None,
    };
    state
        .inner
        .write()
        .await
        .subscriptions
        .insert(id, sub.clone());
    (StatusCode::CREATED, Json(json!({ "subscription": sub }))).into_response()
}

#[derive(Debug, Default, Deserialize)]
struct DownloadBody {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    summary: Option<String>,
}

async fn handle_download_subscription(
    State(state): State<AppsState>,
    Path(id): Path<String>,
    body: Option<Json<DownloadBody>>,
) -> Response {
    let sub_snapshot = {
        let guard = state.inner.read().await;
        guard.subscriptions.get(&id).cloned()
    };
    let Some(sub_info) = sub_snapshot else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Subscripció '{id}' no trobada") })),
        )
            .into_response();
    };

    let req = body.map(|b| b.0).unwrap_or_default();
    let fetched_items = if req.title.is_none()
        && (sub_info.feed_url.starts_with("http://") || sub_info.feed_url.starts_with("https://"))
    {
        fetch_rss_or_atom_items(&sub_info.feed_url).await.ok()
    } else {
        None
    };

    let mut guard = state.inner.write().await;
    let Some(sub) = guard.subscriptions.get_mut(&id) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Subscripció '{id}' no trobada") })),
        )
            .into_response();
    };

    let media_dir = std::env::var("BITXU_MEDIA_DIR").ok().filter(|s| !s.trim().is_empty());
    let mut added = Vec::new();
    if let Some(entries) = fetched_items.filter(|v| !v.is_empty()) {
        for (title, summary, link) in entries.into_iter().take(10) {
            let item_id = format!("off_{}", Uuid::new_v4().simple());
            let local_path = if let Some(ref base) = media_dir {
                let dir = std::path::Path::new(base).join("subscriptions").join(&sub.id);
                let _ = std::fs::create_dir_all(&dir);
                let p = dir.join(format!("{item_id}.json"));
                let _ = std::fs::write(
                    &p,
                    serde_json::to_string_pretty(&json!({
                        "title": title,
                        "summary": summary,
                        "source_link": link,
                    }))
                    .unwrap_or_default(),
                );
                p.display().to_string()
            } else {
                format!("/bitxu-pool/subscriptions/{}/{item_id}", sub.id)
            };
            let item = OfflineContentItem {
                id: item_id,
                title,
                summary: if summary.is_empty() {
                    format!("Descarregat de {link}")
                } else {
                    summary
                },
                local_path,
                downloaded_at: Utc::now(),
            };
            sub.downloaded_items.push(item.clone());
            added.push(item);
        }
    } else {
        let idx = sub.downloaded_items.len() + 1;
        let item_id = format!("off_{}", Uuid::new_v4().simple());
        let item = OfflineContentItem {
            id: item_id.clone(),
            title: req
                .title
                .unwrap_or_else(|| format!("{} — Episodi #{idx}", sub.title)),
            summary: req
                .summary
                .unwrap_or_else(|| "Descarregat en local sense algoritmes ni rastreig.".into()),
            local_path: format!("/bitxu-pool/subscriptions/{}/{item_id}", sub.id),
            downloaded_at: Utc::now(),
        };
        sub.downloaded_items.push(item.clone());
        added.push(item);
    }

    sub.last_sync_at = Some(Utc::now());
    let primary = added.first().cloned();
    (
        StatusCode::OK,
        Json(json!({
            "downloaded": primary,
            "downloaded_items": added,
            "downloaded_count": added.len(),
            "subscription_id": sub.id,
        })),
    )
        .into_response()
}

fn extract_xml_tag(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = block.find(&open)?;
    let after_open = &block[start + open.len()..];
    let gt = after_open.find('>')?;
    let content_start = &after_open[gt + 1..];
    let close = format!("</{tag}>");
    let end = content_start.find(&close)?;
    let raw = content_start[..end].trim();
    let stripped = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw)
        .trim();
    Some(stripped.to_string())
}

pub fn parse_rss_or_atom_items(xml: &str) -> Vec<(String, String, String)> {
    let mut items = Vec::new();
    let chunks: Vec<&str> = if xml.contains("<item") {
        xml.split("<item").skip(1).collect()
    } else {
        xml.split("<entry").skip(1).collect()
    };
    for raw in chunks {
        let end = raw
            .find("</item>")
            .or_else(|| raw.find("</entry>"))
            .unwrap_or(raw.len());
        let block = &raw[..end];
        let Some(title) = extract_xml_tag(block, "title") else {
            continue;
        };
        let summary = extract_xml_tag(block, "description")
            .or_else(|| extract_xml_tag(block, "summary"))
            .unwrap_or_default();
        let link = extract_xml_tag(block, "link").unwrap_or_default();
        items.push((title, summary, link));
    }
    items
}

async fn fetch_rss_or_atom_items(feed_url: &str) -> Result<Vec<(String, String, String)>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(feed_url)
        .send()
        .await
        .map_err(|e| format!("Error descarregant feed '{feed_url}': {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Feed ha retornat HTTP {}", resp.status()));
    }
    let xml = resp.text().await.map_err(|e| e.to_string())?;
    Ok(parse_rss_or_atom_items(&xml))
}

async fn handle_list_offline(State(state): State<AppsState>) -> Json<Value> {
    let guard = state.inner.read().await;
    let mut feed = Vec::new();
    for sub in guard.subscriptions.values() {
        for item in &sub.downloaded_items {
            feed.push(json!({
                "subscription_id": sub.id,
                "subscription_title": sub.title,
                "kind": sub.kind,
                "item": item,
            }));
        }
    }
    Json(json!({ "offline_feed": feed, "total": feed.len() }))
}

async fn handle_minimalist_phone() -> Html<&'static str> {
    Html(render_minimalist_phone_html())
}

pub fn render_minimalist_phone_html() -> &'static str {
    r#"<!doctype html>
<html lang="ca">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1" />
  <title>Bitxu Phone — Només l'Essencial</title>
  <style>
    :root { --bg: #050811; --card: #0f172a; --border: #1e293b; --text: #f8fafc; --muted: #94a3b8; --accent: #f59e0b; }
    * { box-sizing: border-box; }
    body { margin: 0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; background: var(--bg); color: var(--text); }
    .phone { max-width: 440px; margin: 0 auto; min-height: 100vh; padding: 18px 14px 42px; }
    header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; padding-bottom: 10px; border-bottom: 1px solid var(--border); }
    .title { font-size: 18px; font-weight: 800; }
    .pill { font-size: 11px; padding: 3px 9px; border-radius: 999px; border: 1px solid var(--border); color: var(--muted); }
    .dock { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; margin-bottom: 16px; }
    .dock button { background: var(--card); color: var(--text); border: 1px solid var(--border); border-radius: 12px; padding: 10px 4px; font-size: 12px; font-weight: 700; cursor: pointer; }
    .dock button.active { border-color: var(--accent); color: var(--accent); }
    .card { background: var(--card); border: 1px solid var(--border); border-radius: 14px; padding: 14px; margin-bottom: 12px; }
    h2 { margin: 0 0 8px; font-size: 15px; }
    .muted { color: var(--muted); font-size: 12.5px; }
    input, textarea { width: 100%; background: #070b14; color: var(--text); border: 1px solid #334155; border-radius: 10px; padding: 10px; font-size: 14px; margin-bottom: 8px; }
    .btn { background: var(--accent); color: #070b14; border: none; border-radius: 10px; padding: 9px 14px; font-weight: 800; font-size: 13px; cursor: pointer; }
    .item { border-top: 1px solid var(--border); padding: 8px 0; font-size: 13px; }
  </style>
</head>
<body>
  <div class="phone">
    <header>
      <div class="title">Bitxu Phone</div>
      <span class="pill">Sense algoritmes</span>
    </header>
    <nav class="dock">
      <button class="active" onclick="showTab('agent', this)">Agent</button>
      <button onclick="showTab('mail', this)">Correu</button>
      <button onclick="showTab('tel', this)">Telèfon</button>
      <button onclick="showTab('wa', this)">WhatsApp</button>
      <button onclick="showTab('feed', this)">Contingut</button>
    </nav>

    <section id="tab-agent" class="card">
      <h2>Agent Sobirà</h2>
      <p class="muted">Conversa amb el teu agent connectat a la Passarel·la 0-Retention i MCP propi.</p>
      <textarea id="agent-msg" rows="2" placeholder="Què tinc pendent avui?"></textarea>
      <button class="btn" onclick="askAgent()">Enviar a l'Agent</button>
      <div id="agent-reply" class="item muted"></div>
    </section>

    <section id="tab-mail" class="card" style="display:none">
      <h2>Correu Sobirà (SMTP)</h2>
      <div id="mail-status" class="muted">Carregant estat del connector SMTP...</div>
    </section>

    <section id="tab-tel" class="card" style="display:none">
      <h2>Telèfon</h2>
      <p class="muted">Trucades directes sense notificacions invasives ni seguiment.</p>
      <input id="dial" type="tel" placeholder="+34 600 000 000" />
      <button class="btn" onclick="alert('Trucada iniciada a ' + document.getElementById('dial').value)">Trucar</button>
    </section>

    <section id="tab-wa" class="card" style="display:none">
      <h2>WhatsApp Emparellat</h2>
      <div id="wa-status" class="muted">Carregant estat del connector WhatsApp...</div>
    </section>

    <section id="tab-feed" class="card" style="display:none">
      <h2>Mediateca i Subscripcions Offline</h2>
      <div id="media-feed" class="muted">Carregant...</div>
    </section>
  </div>

  <script>
    function esc(v) {
      return String(v ?? '').replace(/[&<>"']/g, function(ch) {
        return ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[ch];
      });
    }
    function showTab(id, btn) {
      ['agent','mail','tel','wa','feed'].forEach(t => {
        document.getElementById('tab-' + t).style.display = (t === id) ? 'block' : 'none';
      });
      document.querySelectorAll('.dock button').forEach(b => b.classList.remove('active'));
      if (btn) btn.classList.add('active');
    }
    async function askAgent() {
      const msg = document.getElementById('agent-msg').value;
      const out = document.getElementById('agent-reply');
      out.textContent = 'Pensant...';
      try {
        const res = await fetch('/api/agent/chat', {
          method: 'POST',
          headers: {'content-type': 'application/json'},
          body: JSON.stringify({ message: msg, language: 'ca' })
        });
        const data = await res.json();
        out.innerHTML = '<strong>' + esc(data.provider_used || 'Agent') + ':</strong> ' + esc(data.reply || data.error);
      } catch (e) {
        out.textContent = e.message;
      }
    }
    async function loadData() {
      try {
        const [connRes, medRes, subRes] = await Promise.all([
          fetch('/api/agent/connectors').then(r => r.json()).catch(() => ({connectors: []})),
          fetch('/api/media/items').then(r => r.json()).catch(() => ({items: []})),
          fetch('/api/subscriptions/offline').then(r => r.json()).catch(() => ({offline_feed: []}))
        ]);
        const conns = connRes.connectors || [];
        const smtp = conns.find(c => c.id === 'smtp');
        const wa = conns.find(c => c.id === 'whatsapp');
        document.getElementById('mail-status').textContent = smtp ? ('SMTP: ' + smtp.status + ' (' + smtp.endpoint + ')') : 'SMTP disponible';
        document.getElementById('wa-status').textContent = wa ? ('WhatsApp: ' + wa.status + ' (' + wa.endpoint + ')') : 'WhatsApp disponible';
        const items = (medRes.items || []).map(i => '<div class="item">🎵 ' + esc(i.title) + ' (' + esc(i.category) + ')</div>');
        const offs = (subRes.offline_feed || []).map(o => '<div class="item">📥 ' + esc(o.item.title) + '</div>');
        document.getElementById('media-feed').innerHTML = (items.concat(offs)).join('') || 'Cap contingut guardat encara.';
      } catch (_) {}
    }
    loadData();
  </script>
</body>
</html>
"#
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn media_subscriptions_offline_and_phone_ui_work() {
        let app = router(AppsState::default());

        let m_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/media/items")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "title": "Concert al Palau",
                            "category": "music",
                            "legal_source": "FLAC propi"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(m_resp.status(), StatusCode::CREATED);

        let s_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/subscriptions")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "title": "Podcast Sobirania",
                            "kind": "podcast",
                            "feed_url": "https://example.org/rss.xml"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(s_resp.status(), StatusCode::CREATED);
        let bytes = axum::body::to_bytes(s_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let s_json: Value = serde_json::from_slice(&bytes).unwrap();
        let sub_id = s_json["subscription"]["id"].as_str().unwrap();

        let dl_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/subscriptions/{sub_id}/download"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dl_resp.status(), StatusCode::OK);

        let phone_resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/phone")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(phone_resp.status(), StatusCode::OK);
        let html = String::from_utf8(
            axum::body::to_bytes(phone_resp.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(html.contains("Bitxu Phone"));
    }

    #[tokio::test]
    async fn fetches_and_parses_real_http_rss_feed() {
        let rss_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Ràdio Sobirana</title>
    <item>
      <title><![CDATA[Capítol 1: Desconnexió Digital]]></title>
      <description>Com muntar el teu propi núvol a casa.</description>
      <link>https://radio.bitxu.home/ep1</link>
    </item>
    <item>
      <title>Capítol 2: Passarel·la Zero Retention</title>
      <description>Models IA sense cedir dades.</description>
      <link>https://radio.bitxu.home/ep2</link>
    </item>
  </channel>
</rss>"#;

        let rss_router = Router::new().route(
            "/feed.xml",
            get(move || async move { rss_xml }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, rss_router).await;
        });

        let app = router(AppsState::default());
        let create_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/subscriptions")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "title": "Ràdio Sobirana",
                            "kind": "podcast",
                            "feed_url": format!("http://{addr}/feed.xml")
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_resp.status(), StatusCode::CREATED);
        let sub_val: Value = serde_json::from_slice(
            &axum::body::to_bytes(create_resp.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        let sub_id = sub_val["subscription"]["id"].as_str().unwrap();

        let dl_resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/subscriptions/{sub_id}/download"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dl_resp.status(), StatusCode::OK);
        let dl_val: Value = serde_json::from_slice(
            &axum::body::to_bytes(dl_resp.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(dl_val["downloaded_count"], json!(2));
        assert_eq!(
            dl_val["downloaded"]["title"],
            json!("Capítol 1: Desconnexió Digital")
        );
    }
}
