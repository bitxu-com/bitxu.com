use bitxu_core::module::BitxuModuleManifest;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::env;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

const MAX_LOG_ENTRIES: usize = 2000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterLogEntry {
    pub timestamp: DateTime<Utc>,
    pub namespace: String,
    pub pod: String,
    pub container: String,
    pub node: String,
    pub level: String,
    pub message: String,
    pub source: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LogQuery {
    #[serde(default)]
    pub namespace: Option<String>,
    #[serde(default)]
    pub pod: Option<String>,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogQueryResult {
    pub backend: String,
    pub engine: &'static str,
    pub victorialogs_url: Option<String>,
    pub total: usize,
    pub logs: Vec<ClusterLogEntry>,
}

#[derive(Clone)]
pub struct ClusterLogStore {
    victorialogs_url: Option<String>,
    entries: Arc<RwLock<VecDeque<ClusterLogEntry>>>,
}

impl Default for ClusterLogStore {
    fn default() -> Self {
        Self::new(None)
    }
}

fn default_boot_logs() -> VecDeque<ClusterLogEntry> {
    let now = Utc::now();
    VecDeque::from([
        ClusterLogEntry {
            timestamp: now,
            namespace: "bitxu-system".into(),
            pod: "bitxu-ctl-0".into(),
            container: "bitxu-ctl".into(),
            node: "controller".into(),
            level: "INFO".into(),
            message: "Control Plane base iniciat (infraestructura, identitat, DNS i gestor de Packs)"
                .into(),
            source: "system-boot".into(),
        },
        ClusterLogEntry {
            timestamp: now,
            namespace: "bitxu-system".into(),
            pod: "victorialogs-0".into(),
            container: "victorialogs".into(),
            node: "controller".into(),
            level: "INFO".into(),
            message: "VictoriaLogs (Apache 2.0) preparat a :9428 amb límit 128MiB i retenció 7d"
                .into(),
            source: "system-boot".into(),
        },
        ClusterLogEntry {
            timestamp: now,
            namespace: "bitxu-system".into(),
            pod: "fluent-bit-ctrl".into(),
            container: "fluent-bit".into(),
            node: "controller".into(),
            level: "INFO".into(),
            message: "Fluent Bit DaemonSet recollint /var/log/pods/*/*/*.log cap a bitxu-system"
                .into(),
            source: "system-boot".into(),
        },
        ClusterLogEntry {
            timestamp: now,
            namespace: "longhorn-system".into(),
            pod: "longhorn-manager-0".into(),
            container: "longhorn-manager".into(),
            node: "controller".into(),
            level: "INFO".into(),
            message: "StorageClass bitxu-pool i bitxu-local preparades".into(),
            source: "system-boot".into(),
        },
    ])
}

impl ClusterLogStore {
    pub fn from_env() -> Self {
        let url = env::var("BITXU_VICTORIALOGS_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());
        Self::new(url)
    }

    pub fn new(victorialogs_url: Option<String>) -> Self {
        Self {
            victorialogs_url,
            entries: Arc::new(RwLock::new(default_boot_logs())),
        }
    }

    pub fn victorialogs_url(&self) -> Option<&str> {
        self.victorialogs_url.as_deref()
    }

    pub async fn clear_and_reseed(&self) {
        let mut guard = self.entries.write().await;
        *guard = default_boot_logs();
    }

    pub async fn push(&self, entry: ClusterLogEntry) {
        let mut guard = self.entries.write().await;
        if guard.len() >= MAX_LOG_ENTRIES {
            guard.pop_front();
        }
        guard.push_back(entry);
    }

    pub async fn log_system(
        &self,
        namespace: &str,
        pod: &str,
        container: &str,
        node: &str,
        level: &str,
        message: impl Into<String>,
    ) {
        self.push(ClusterLogEntry {
            timestamp: Utc::now(),
            namespace: namespace.to_string(),
            pod: pod.to_string(),
            container: container.to_string(),
            node: node.to_string(),
            level: level.to_uppercase(),
            message: message.into(),
            source: "bitxu-ctl".into(),
        })
        .await;
    }

    pub async fn emit_module_lifecycle(
        &self,
        manifest: &BitxuModuleManifest,
        node_id: &str,
        action: &str,
    ) {
        if !manifest.pods.is_empty() {
            for pod in &manifest.pods {
                let pod_name = format!("{}-0", pod.name);
                self.log_system(
                    &manifest.namespace,
                    &pod_name,
                    &pod.role,
                    node_id,
                    "INFO",
                    format!(
                        "[{}] Estat '{action}' completat per '{}' v{} (repo: {})",
                        pod.role, manifest.id, manifest.version, pod.repo_url
                    ),
                )
                .await;
            }
            return;
        }

        let pod_names: Vec<(&str, &str)> = match manifest.id.as_str() {
            "immich" => vec![
                ("immich-server-0", "server"),
                ("immich-machine-learning-0", "ml"),
                ("immich-postgres-0", "postgres"),
                ("immich-redis-0", "redis"),
            ],
            "nextcloud-office" => vec![
                ("nextcloud-web-0", "nextcloud"),
                ("collabora-online-0", "collabora"),
                ("nextcloud-postgres-0", "postgres"),
            ],
            "patron-core" => vec![
                ("patron-runtime-0", "patron"),
                ("patron-postgres-0", "postgres"),
            ],
            _ => vec![],
        };

        if pod_names.is_empty() {
            let pod = format!("{}-web-0", manifest.id);
            self.log_system(
                &manifest.namespace,
                &pod,
                &manifest.id,
                node_id,
                "INFO",
                format!(
                    "Mòdul '{}' v{} {action} dins el namespace '{}' al node '{}'",
                    manifest.id, manifest.version, manifest.namespace, node_id
                ),
            )
            .await;
        } else {
            for (pod, container) in pod_names {
                self.log_system(
                    &manifest.namespace,
                    pod,
                    container,
                    node_id,
                    "INFO",
                    format!(
                        "[{container}] Estat '{action}' completat per '{}' v{} al namespace '{}'",
                        manifest.id, manifest.version, manifest.namespace
                    ),
                )
                .await;
            }
        }
    }

    pub async fn query(&self, http: &reqwest::Client, q: &LogQuery) -> LogQueryResult {
        let limit = q.limit.unwrap_or(100).clamp(1, 500);
        if let Some(ref vl_base) = self.victorialogs_url {
            if let Ok(mut logs) = self.query_victorialogs(http, vl_base, q, limit).await {
                logs.truncate(limit);
                return LogQueryResult {
                    backend: "victorialogs".into(),
                    engine: "VictoriaLogs + Fluent Bit",
                    victorialogs_url: Some(vl_base.clone()),
                    total: logs.len(),
                    logs,
                };
            }
        }

        let guard = self.entries.read().await;
        let ns_filter = q.namespace.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let pod_filter = q.pod.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let node_filter = q.node.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let lvl_filter = q
            .level
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"));
        let txt_filter = q
            .q
            .as_deref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let logs: Vec<ClusterLogEntry> = guard
            .iter()
            .rev()
            .filter(|e| ns_filter.is_none_or(|f| e.namespace == f))
            .filter(|e| pod_filter.is_none_or(|f| e.pod.contains(f)))
            .filter(|e| node_filter.is_none_or(|f| e.node == f))
            .filter(|e| lvl_filter.is_none_or(|f| e.level.eq_ignore_ascii_case(f)))
            .filter(|e| {
                txt_filter.as_ref().is_none_or(|needle| {
                    e.message.to_lowercase().contains(needle)
                        || e.pod.to_lowercase().contains(needle)
                        || e.namespace.to_lowercase().contains(needle)
                })
            })
            .take(limit)
            .cloned()
            .collect();

        LogQueryResult {
            backend: "local-ring-buffer".into(),
            engine: "VictoriaLogs + Fluent Bit (ring-buffer local)",
            victorialogs_url: self.victorialogs_url.clone(),
            total: logs.len(),
            logs,
        }
    }

    async fn query_victorialogs(
        &self,
        http: &reqwest::Client,
        base_url: &str,
        q: &LogQuery,
        limit: usize,
    ) -> Result<Vec<ClusterLogEntry>, String> {
        let mut terms = Vec::new();
        if let Some(ref ns) = q.namespace.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            terms.push(format!("kubernetes.namespace_name:={}", json_quote(ns)));
        }
        if let Some(ref pod) = q.pod.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            terms.push(format!("kubernetes.pod_name:~{}", json_quote(pod)));
        }
        if let Some(ref node) = q.node.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            terms.push(format!("kubernetes.host:={}", json_quote(node)));
        }
        if let Some(ref lvl) = q
            .level
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        {
            terms.push(json_quote(&lvl.to_uppercase()));
        }
        if let Some(ref kw) = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            terms.push(json_quote(kw));
        }
        let logsql = if terms.is_empty() {
            "*".to_string()
        } else {
            terms.join(" AND ")
        };

        let endpoint = format!("{base_url}/select/logsql/query");
        let resp = http
            .get(&endpoint)
            .query(&[("query", logsql), ("limit", limit.to_string())])
            .timeout(Duration::from_secs(2))
            .send()
            .await
            .map_err(|e| format!("VictoriaLogs unreachable: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("VictoriaLogs HTTP {}", resp.status()));
        }
        let raw = resp.text().await.map_err(|e| e.to_string())?;
        Ok(parse_victorialogs_ndjson(&raw))
    }
}

fn json_quote(val: &str) -> String {
    serde_json::to_string(val).unwrap_or_else(|_| "\"\"".into())
}

pub fn parse_victorialogs_ndjson(raw: &str) -> Vec<ClusterLogEntry> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let ts = v["_time"]
            .as_str()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);
        let message = v["_msg"]
            .as_str()
            .or_else(|| v["log"].as_str())
            .unwrap_or("")
            .to_string();
        let namespace = v["kubernetes.namespace_name"]
            .as_str()
            .or_else(|| v["namespace"].as_str())
            .unwrap_or("bitxu-system")
            .to_string();
        let pod = v["kubernetes.pod_name"]
            .as_str()
            .or_else(|| v["pod"].as_str())
            .unwrap_or("unknown-pod")
            .to_string();
        let container = v["kubernetes.container_name"]
            .as_str()
            .or_else(|| v["container"].as_str())
            .unwrap_or("app")
            .to_string();
        let node = v["kubernetes.host"]
            .as_str()
            .or_else(|| v["node"].as_str())
            .unwrap_or("controller")
            .to_string();
        let upper = message.to_uppercase();
        let level = v["level"]
            .as_str()
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| {
                if upper.contains("ERROR") || upper.contains("FATAL") || upper.contains("PANIC") {
                    "ERROR".into()
                } else if upper.contains("WARN") {
                    "WARN".into()
                } else {
                    "INFO".into()
                }
            });
        out.push(ClusterLogEntry {
            timestamp: ts,
            namespace,
            pod,
            container,
            node,
            level,
            message,
            source: "victorialogs".into(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Router};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn filters_ring_buffer_and_parses_victorialogs_ndjson() {
        let store = ClusterLogStore::default();
        store
            .log_system("mod-immich", "immich-server-0", "server", "rpi-01", "WARN", "Disk at 80%")
            .await;

        let http = reqwest::Client::new();
        let res = store
            .query(
                &http,
                &LogQuery {
                    namespace: Some("mod-immich".into()),
                    level: Some("WARN".into()),
                    ..Default::default()
                },
            )
            .await;
        assert_eq!(res.backend, "local-ring-buffer");
        assert_eq!(res.total, 1);
        assert_eq!(res.logs[0].pod, "immich-server-0");

        let ndjson = concat!(
            r#"{"_time":"2026-12-12T08:30:00Z","_msg":"ERROR failed smtp dial","kubernetes.namespace_name":"mod-stalwart-mail","kubernetes.pod_name":"stalwart-mail-0","kubernetes.container_name":"stalwart","kubernetes.host":"opi-01"}"#,
            "\n",
            r#"{"_time":"2026-12-12T08:30:01Z","_msg":"Server listening on :9428","kubernetes.namespace_name":"bitxu-system","kubernetes.pod_name":"victorialogs-0","kubernetes.container_name":"victorialogs","kubernetes.host":"opi-01"}"#,
            "\n"
        );
        let parsed = parse_victorialogs_ndjson(ndjson);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].level, "ERROR");
        assert_eq!(parsed[0].namespace, "mod-stalwart-mail");

        let app = Router::new().route(
            "/select/logsql/query",
            get(move || {
                let payload = ndjson.to_string();
                async move { payload }
            }),
        );
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(l, app).await;
        });

        let vl_store = ClusterLogStore::new(Some(format!("http://{addr}")));
        let vl_res = vl_store.query(&http, &LogQuery::default()).await;
        assert_eq!(vl_res.backend, "victorialogs");
        assert_eq!(vl_res.total, 2);
    }
}
