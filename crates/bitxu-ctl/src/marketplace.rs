use crate::catalog;
use bitxu_core::module::{
    expected_github_repo_name, is_valid_bitxu_github_repo, BitxuModuleManifest,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::env;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredGithubModule {
    pub repo_full_name: String,
    pub repo_name: String,
    pub default_branch: String,
    pub stars: u64,
    pub html_url: String,
    pub discovered_at: DateTime<Utc>,
    pub manifest: BitxuModuleManifest,
}

#[derive(Debug, Clone, Serialize)]
pub struct RejectedRepoRecord {
    pub repo_full_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GithubSyncReport {
    pub synced_at: DateTime<Utc>,
    pub query: &'static str,
    pub discovered_count: usize,
    pub imported: Vec<DiscoveredGithubModule>,
    pub rejected: Vec<RejectedRepoRecord>,
}

#[derive(Clone)]
pub struct MarketplaceState {
    github_api_base: Arc<RwLock<String>>,
    github_raw_base: Arc<RwLock<String>>,
    github_token: Option<String>,
    discovered: Arc<RwLock<BTreeMap<String, DiscoveredGithubModule>>>,
    last_sync: Arc<RwLock<Option<DateTime<Utc>>>>,
}

impl Default for MarketplaceState {
    fn default() -> Self {
        Self::from_env()
    }
}

impl MarketplaceState {
    pub fn from_env() -> Self {
        let api_base = env::var("BITXU_GITHUB_API_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "https://api.github.com".into());
        let raw_base = env::var("BITXU_GITHUB_RAW_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "https://raw.githubusercontent.com".into());
        let token = env::var("BITXU_GITHUB_TOKEN")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Self {
            github_api_base: Arc::new(RwLock::new(api_base)),
            github_raw_base: Arc::new(RwLock::new(raw_base)),
            github_token: token,
            discovered: Arc::new(RwLock::new(BTreeMap::new())),
            last_sync: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn set_endpoints(&self, api_base: impl Into<String>, raw_base: impl Into<String>) {
        *self.github_api_base.write().await = api_base.into().trim_end_matches('/').to_string();
        *self.github_raw_base.write().await = raw_base.into().trim_end_matches('/').to_string();
    }

    pub async fn raw_base(&self) -> String {
        self.github_raw_base.read().await.clone()
    }

    pub async fn clear(&self) {
        self.discovered.write().await.clear();
        *self.last_sync.write().await = None;
    }

    pub async fn list_discovered(&self) -> Vec<DiscoveredGithubModule> {
        self.discovered.read().await.values().cloned().collect()
    }

    pub async fn last_sync_at(&self) -> Option<DateTime<Utc>> {
        *self.last_sync.read().await
    }

    pub async fn find_module(&self, id: &str) -> Option<BitxuModuleManifest> {
        if let Some(gh) = self.discovered.read().await.get(id) {
            return Some(gh.manifest.clone());
        }
        catalog::find_catalog_module(id)
    }

    pub async fn export_snapshot(&self) -> Value {
        json!({
            "discovered": self.list_discovered().await,
            "last_sync": *self.last_sync.read().await,
        })
    }

    pub async fn import_snapshot(&self, val: &Value) -> Result<(), String> {
        if let Some(items) = val.get("discovered").and_then(Value::as_array) {
            let mut guard = self.discovered.write().await;
            for item in items {
                if let Ok(rec) = serde_json::from_value::<DiscoveredGithubModule>(item.clone()) {
                    guard.insert(rec.manifest.id.clone(), rec);
                }
            }
        }
        if let Some(ts) = val.get("last_sync").and_then(Value::as_str) {
            if let Ok(dt) = DateTime::parse_from_rfc3339(ts) {
                *self.last_sync.write().await = Some(dt.with_timezone(&Utc));
            }
        }
        Ok(())
    }

    fn apply_github_headers(&self, mut req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        req = req
            .header("User-Agent", "bitxu-ctl-marketplace/0.1")
            .header("Accept", "application/vnd.github+json");
        if let Some(ref tok) = self.github_token {
            req = req.bearer_auth(tok);
        }
        req
    }

    async fn fetch_and_validate_manifest(
        &self,
        http: &reqwest::Client,
        raw_base: &str,
        full_name: &str,
        repo_name: &str,
        branch: &str,
    ) -> Result<BitxuModuleManifest, String> {
        if !is_valid_bitxu_github_repo(repo_name) {
            return Err(format!(
                "El nom del repositori '{repo_name}' no compleix la convenció 'bitxu-mod-<id>'"
            ));
        }

        let manifest_url = format!("{raw_base}/{full_name}/{branch}/bitxu-module.json");
        let resp = http
            .get(&manifest_url)
            .header("User-Agent", "bitxu-ctl-marketplace/0.1")
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .map_err(|e| format!("Error llegint '{manifest_url}': {e}"))?;

        if !resp.status().is_success() {
            return Err(format!(
                "No s'ha trobat bitxu-module.json a '{full_name}' (HTTP {})",
                resp.status()
            ));
        }

        let manifest: BitxuModuleManifest = resp
            .json()
            .await
            .map_err(|e| format!("bitxu-module.json invàlid a '{full_name}': {e}"))?;

        if let Err(reasons) = manifest.validate() {
            return Err(format!(
                "Manifest invàlid a '{full_name}': {}",
                reasons.join("; ")
            ));
        }

        let expected = expected_github_repo_name(&manifest.id);
        if repo_name != expected {
            return Err(format!(
                "El repositori '{repo_name}' ha de coincidir amb '{expected}' pel mòdul '{}'",
                manifest.id
            ));
        }

        Ok(manifest)
    }

    pub async fn import_repo(
        &self,
        http: &reqwest::Client,
        full_name: &str,
        branch_override: Option<&str>,
    ) -> Result<DiscoveredGithubModule, String> {
        let clean_full = full_name.trim().trim_matches('/');
        let parts: Vec<&str> = clean_full.split('/').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return Err("Cal indicar el repositori amb format 'owner/bitxu-mod-<id>'".into());
        }
        let repo_name = parts[1];
        if !is_valid_bitxu_github_repo(repo_name) {
            return Err(format!(
                "El repositori '{clean_full}' no segueix l'estàndard n8n/Bitxu 'owner/bitxu-mod-<id>'"
            ));
        }

        let api_base = self.github_api_base.read().await.clone();
        let raw_base = self.github_raw_base.read().await.clone();

        let mut default_branch = branch_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("main")
            .to_string();
        let mut stars = 0u64;
        let mut html_url = format!("https://github.com/{clean_full}");

        let meta_url = format!("{api_base}/repos/{clean_full}");
        if let Ok(resp) = self
            .apply_github_headers(http.get(&meta_url))
            .timeout(Duration::from_secs(3))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(meta) = resp.json::<Value>().await {
                    if branch_override.is_none() {
                        if let Some(b) = meta["default_branch"].as_str() {
                            default_branch = b.to_string();
                        }
                    }
                    stars = meta["stargazers_count"].as_u64().unwrap_or(0);
                    if let Some(u) = meta["html_url"].as_str() {
                        html_url = u.to_string();
                    }
                }
            }
        }

        let manifest = self
            .fetch_and_validate_manifest(http, &raw_base, clean_full, repo_name, &default_branch)
            .await?;

        let record = DiscoveredGithubModule {
            repo_full_name: clean_full.to_string(),
            repo_name: repo_name.to_string(),
            default_branch,
            stars,
            html_url,
            discovered_at: Utc::now(),
            manifest: manifest.clone(),
        };
        self.discovered
            .write()
            .await
            .insert(manifest.id, record.clone());
        Ok(record)
    }

    pub async fn sync_github(&self, http: &reqwest::Client) -> Result<GithubSyncReport, String> {
        const QUERY: &str = "bitxu-mod- in:name topic:bitxu-module";
        let api_base = self.github_api_base.read().await.clone();
        let raw_base = self.github_raw_base.read().await.clone();
        let search_url = format!("{api_base}/search/repositories");

        let resp = self
            .apply_github_headers(http.get(&search_url).query(&[
                ("q", QUERY),
                ("sort", "updated"),
                ("per_page", "30"),
            ]))
            .timeout(Duration::from_secs(6))
            .send()
            .await
            .map_err(|e| format!("Error consultant GitHub Search API: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let detail = resp.text().await.unwrap_or_default();
            return Err(format!("GitHub API HTTP {status}: {detail}"));
        }

        let body: Value = resp
            .json()
            .await
            .map_err(|e| format!("JSON invàlid de GitHub Search API: {e}"))?;
        let items = body["items"].as_array().cloned().unwrap_or_default();

        let mut imported = Vec::new();
        let mut rejected = Vec::new();
        for item in items {
            let repo_full_name = item["full_name"].as_str().unwrap_or("").to_string();
            let repo_name = item["name"].as_str().unwrap_or("").to_string();
            let default_branch = item["default_branch"].as_str().unwrap_or("main").to_string();
            let stars = item["stargazers_count"].as_u64().unwrap_or(0);
            let html_url = item["html_url"]
                .as_str()
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("https://github.com/{repo_full_name}"));

            match self
                .fetch_and_validate_manifest(
                    http,
                    &raw_base,
                    &repo_full_name,
                    &repo_name,
                    &default_branch,
                )
                .await
            {
                Ok(manifest) => {
                    let rec = DiscoveredGithubModule {
                        repo_full_name,
                        repo_name,
                        default_branch,
                        stars,
                        html_url,
                        discovered_at: Utc::now(),
                        manifest: manifest.clone(),
                    };
                    self.discovered
                        .write()
                        .await
                        .insert(manifest.id, rec.clone());
                    imported.push(rec);
                }
                Err(reason) => {
                    rejected.push(RejectedRepoRecord {
                        repo_full_name,
                        reason,
                    });
                }
            }
        }

        let now = Utc::now();
        *self.last_sync.write().await = Some(now);
        Ok(GithubSyncReport {
            synced_at: now,
            query: QUERY,
            discovered_count: imported.len(),
            imported,
            rejected,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Json, Router};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn autodiscovers_n8n_style_bitxu_mod_repos_and_rejects_invalid_ones() {
        let valid_manifest = json!({
            "schema_version": "1.2",
            "id": "notes",
            "name": "Bitxu Notes",
            "description": "Notes sobiranes lleugeres per al servidor base",
            "version": "1.0.0",
            "vendor": "Acme OSS",
            "namespace": "mod-notes",
            "github_repo": "acme/bitxu-mod-notes",
            "repo_url": "https://raw.githubusercontent.com/acme/bitxu-mod-notes/main",
            "changelog_url": "https://raw.githubusercontent.com/acme/bitxu-mod-notes/main/CHANGELOG.md",
            "hardware_requirements": {
                "min_cpu_cores": 0.25,
                "min_ram_mb": 64,
                "min_disk_gb": 0.5,
                "supported_arches": ["arm64", "amd64"],
                "placement": "base_server"
            },
            "chart": {
                "reference": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            },
            "pods": [
                {
                    "name": "notes-web",
                    "role": "server",
                    "image": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
                    "repo_url": "https://github.com/acme/bitxu-mod-notes",
                    "update_channel": "stable"
                }
            ],
            "dns_routes": [
                { "subdomain": "notes", "service_name": "notes-web", "port": 8080, "tls": true }
            ],
            "setup_wizard": {
                "enabled": true,
                "path": "/setup",
                "ready_probe": "/healthz",
                "completion_endpoint": "/api/setup/status"
            },
            "marketplace": {
                "summary": "Notes markdown al teu servidor base",
                "tags": ["base-server", "notes"]
            }
        });

        let app = Router::new()
            .route(
                "/search/repositories",
                get(|| async {
                    Json(json!({
                        "items": [
                            {
                                "name": "bitxu-mod-notes",
                                "full_name": "acme/bitxu-mod-notes",
                                "default_branch": "main",
                                "stargazers_count": 42,
                                "html_url": "https://github.com/acme/bitxu-mod-notes"
                            },
                            {
                                "name": "random-bitxu-helper",
                                "full_name": "other/random-bitxu-helper",
                                "default_branch": "main",
                                "stargazers_count": 5,
                                "html_url": "https://github.com/other/random-bitxu-helper"
                            },
                            {
                                "name": "bitxu-mod-broken",
                                "full_name": "acme/bitxu-mod-broken",
                                "default_branch": "main",
                                "stargazers_count": 1,
                                "html_url": "https://github.com/acme/bitxu-mod-broken"
                            }
                        ]
                    }))
                }),
            )
            .route(
                "/acme/bitxu-mod-notes/main/bitxu-module.json",
                get(move || {
                    let body = valid_manifest.clone();
                    async move { Json(body) }
                }),
            )
            .route(
                "/acme/bitxu-mod-broken/main/bitxu-module.json",
                get(|| async { Json(json!({ "id": "wrong-id" })) }),
            );

        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(l, app).await;
        });

        let mp = MarketplaceState::default();
        let base = format!("http://{addr}");
        mp.set_endpoints(&base, &base).await;

        let report = mp.sync_github(&reqwest::Client::new()).await.unwrap();
        assert_eq!(report.discovered_count, 1);
        assert_eq!(report.imported[0].manifest.id, "notes");
        assert_eq!(report.rejected.len(), 2);
        assert!(mp.find_module("notes").await.is_some());
    }
}
