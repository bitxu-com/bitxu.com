use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredMcpTool {
    pub name: String,
    pub description: String,
    #[serde(default = "default_tool_schema")]
    pub input_schema: Value,
    #[serde(default)]
    pub mutating: bool,
    #[serde(default = "default_risk")]
    pub risk_level: String,
}

fn default_tool_schema() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": true })
}

fn default_risk() -> String {
    "read".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredMcpServer {
    pub server_id: String,
    #[serde(default)]
    pub module_id: Option<String>,
    pub name: String,
    pub namespace: String,
    pub kind: String,
    pub endpoint: String,
    #[serde(default)]
    pub auth_header: Option<String>,
    #[serde(default)]
    pub auth_token: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub health_tool: Option<String>,
    #[serde(default)]
    pub tools: Vec<RegisteredMcpTool>,
    pub status: String,
    pub source: String,
    pub registered_at: DateTime<Utc>,
    #[serde(default)]
    pub last_seen_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredMcpServerPublic {
    pub server_id: String,
    pub module_id: Option<String>,
    pub name: String,
    pub namespace: String,
    pub kind: String,
    pub endpoint: String,
    pub auth_header: Option<String>,
    pub has_auth_token: bool,
    pub capabilities: Vec<String>,
    pub health_tool: Option<String>,
    pub tools: Vec<RegisteredMcpTool>,
    pub status: String,
    pub source: String,
    pub registered_at: DateTime<Utc>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl From<&RegisteredMcpServer> for RegisteredMcpServerPublic {
    fn from(s: &RegisteredMcpServer) -> Self {
        Self {
            server_id: s.server_id.clone(),
            module_id: s.module_id.clone(),
            name: s.name.clone(),
            namespace: s.namespace.clone(),
            kind: s.kind.clone(),
            endpoint: s.endpoint.clone(),
            auth_header: s.auth_header.clone(),
            has_auth_token: s.auth_token.as_ref().is_some_and(|t| !t.trim().is_empty()),
            capabilities: s.capabilities.clone(),
            health_tool: s.health_tool.clone(),
            tools: s.tools.clone(),
            status: s.status.clone(),
            source: s.source.clone(),
            registered_at: s.registered_at,
            last_seen_at: s.last_seen_at,
            last_error: s.last_error.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpAnnouncementEvent {
    pub event_id: String,
    pub server_id: String,
    pub name: String,
    pub action: String,
    pub tools_count: usize,
    pub summary: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone)]
struct McpRegistryInner {
    servers: BTreeMap<String, RegisteredMcpServer>,
    announcements: Vec<McpAnnouncementEvent>,
}

impl Default for McpRegistryInner {
    fn default() -> Self {
        let now = Utc::now();
        let mut servers = BTreeMap::new();
        servers.insert(
            "bitxu-os-core".into(),
            RegisteredMcpServer {
                server_id: "bitxu-os-core".into(),
                module_id: None,
                name: "Bitxu OS Control Plane MCP".into(),
                namespace: "bitxu-system".into(),
                kind: "os_core".into(),
                endpoint: "http://127.0.0.1:8080/mcp".into(),
                auth_header: Some("Authorization".into()),
                auth_token: None,
                capabilities: vec![
                    "cluster".into(),
                    "nodes".into(),
                    "observability".into(),
                    "backups".into(),
                    "mesh".into(),
                    "identity".into(),
                    "agent".into(),
                ],
                health_tool: Some("cluster_health".into()),
                tools: Vec::new(),
                status: "online".into(),
                source: "system".into(),
                registered_at: now,
                last_seen_at: Some(now),
                last_error: None,
            },
        );
        Self {
            servers,
            announcements: vec![McpAnnouncementEvent {
                event_id: format!("mcp_ev_{}", Uuid::new_v4().simple()),
                server_id: "bitxu-os-core".into(),
                name: "Bitxu OS Control Plane MCP".into(),
                action: "boot_registered".into(),
                tools_count: 0,
                summary: "El servidor MCP natiu del sistema operatiu (bitxu-os-core) s'ha registrat davant l'Agent Autònom.".into(),
                timestamp: now,
            }],
        }
    }
}

#[derive(Clone, Default)]
pub struct McpRegistry {
    inner: Arc<RwLock<McpRegistryInner>>,
}

impl McpRegistry {
    pub fn try_init_os_core_tools(&self, tools: Vec<RegisteredMcpTool>) {
        if let Ok(mut guard) = self.inner.try_write() {
            let count = tools.len();
            if let Some(core) = guard.servers.get_mut("bitxu-os-core") {
                core.tools = tools;
                core.last_seen_at = Some(Utc::now());
                core.status = "online".into();
            }
            if let Some(first) = guard.announcements.iter_mut().find(|a| a.server_id == "bitxu-os-core") {
                first.tools_count = count;
            }
        }
    }

    pub async fn set_os_core_tools(&self, tools: Vec<RegisteredMcpTool>) {
        let mut guard = self.inner.write().await;
        let count = tools.len();
        if let Some(core) = guard.servers.get_mut("bitxu-os-core") {
            core.tools = tools;
            core.last_seen_at = Some(Utc::now());
            core.status = "online".into();
        }
        if let Some(first) = guard.announcements.iter_mut().find(|a| a.server_id == "bitxu-os-core") {
            first.tools_count = count;
        }
    }

    pub async fn register_server(
        &self,
        mut server: RegisteredMcpServer,
        action: &str,
    ) -> McpAnnouncementEvent {
        let now = Utc::now();
        if server.registered_at.timestamp() == 0 {
            server.registered_at = now;
        }
        if server.last_seen_at.is_none() {
            server.last_seen_at = Some(now);
        }
        let tools_count = server.tools.len();
        let ev = McpAnnouncementEvent {
            event_id: format!("mcp_ev_{}", Uuid::new_v4().simple()),
            server_id: server.server_id.clone(),
            name: server.name.clone(),
            action: action.to_string(),
            tools_count,
            summary: format!(
                "MCP '{}' [{}] ({}) registrat a l'Agent amb {} eines ({})",
                server.name,
                server.server_id,
                server.namespace,
                tools_count,
                server.endpoint
            ),
            timestamp: now,
        };
        let mut guard = self.inner.write().await;
        guard.servers.insert(server.server_id.clone(), server);
        guard.announcements.insert(0, ev.clone());
        guard.announcements.truncate(100);
        ev
    }

    pub async fn unregister_server(&self, server_id: &str) -> Option<McpAnnouncementEvent> {
        if server_id == "bitxu-os-core" {
            return None;
        }
        let mut guard = self.inner.write().await;
        let removed = guard.servers.remove(server_id)?;
        let ev = McpAnnouncementEvent {
            event_id: format!("mcp_ev_{}", Uuid::new_v4().simple()),
            server_id: removed.server_id.clone(),
            name: removed.name.clone(),
            action: "unregistered".into(),
            tools_count: removed.tools.len(),
            summary: format!(
                "MCP '{}' [{}] desregistrat de l'Agent en desinstal·lar-se.",
                removed.name, removed.server_id
            ),
            timestamp: Utc::now(),
        };
        guard.announcements.insert(0, ev.clone());
        guard.announcements.truncate(100);
        Some(ev)
    }

    pub async fn list_servers(&self) -> Vec<RegisteredMcpServerPublic> {
        self.inner
            .read()
            .await
            .servers
            .values()
            .map(RegisteredMcpServerPublic::from)
            .collect()
    }

    pub async fn list_servers_raw(&self) -> Vec<RegisteredMcpServer> {
        self.inner.read().await.servers.values().cloned().collect()
    }

    pub async fn get_server(&self, server_id: &str) -> Option<RegisteredMcpServerPublic> {
        self.inner
            .read()
            .await
            .servers
            .get(server_id)
            .map(RegisteredMcpServerPublic::from)
    }

    pub async fn list_announcements(&self) -> Vec<McpAnnouncementEvent> {
        self.inner.read().await.announcements.clone()
    }

    pub async fn discover_live_tools(
        &self,
        server_id: &str,
        http: &reqwest::Client,
    ) -> Result<RegisteredMcpServerPublic, String> {
        let srv = {
            let guard = self.inner.read().await;
            guard
                .servers
                .get(server_id)
                .cloned()
                .ok_or_else(|| format!("Servidor MCP '{server_id}' no registrat"))?
        };
        if srv.endpoint.starts_with("sim://") || srv.status == "simulated" {
            let mut guard = self.inner.write().await;
            if let Some(entry) = guard.servers.get_mut(server_id) {
                entry.last_seen_at = Some(Utc::now());
                entry.status = "simulated".into();
                entry.last_error = None;
                return Ok(RegisteredMcpServerPublic::from(&*entry));
            }
        }

        let mut req = http
            .post(&srv.endpoint)
            .timeout(std::time::Duration::from_secs(4))
            .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }));
        req = apply_auth_header(req, srv.auth_header.as_deref(), srv.auth_token.as_deref());

        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                let mut guard = self.inner.write().await;
                if let Some(entry) = guard.servers.get_mut(server_id) {
                    entry.status = "unreachable".into();
                    entry.last_error = Some(e.to_string());
                }
                return Err(format!("No s'ha pogut connectar amb '{server_id}': {e}"));
            }
        };

        if !resp.status().is_success() {
            let st = resp.status();
            let mut guard = self.inner.write().await;
            if let Some(entry) = guard.servers.get_mut(server_id) {
                entry.status = "unreachable".into();
                entry.last_error = Some(format!("HTTP {st}"));
            }
            return Err(format!("'{server_id}' tools/list HTTP {st}"));
        }

        let val: Value = resp
            .json()
            .await
            .map_err(|e| format!("JSON invàlid de tools/list: {e}"))?;
        let raw_tools = val
            .pointer("/result/tools")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| "Resposta tools/list sense result.tools".to_string())?;

        let parsed_tools: Vec<RegisteredMcpTool> = raw_tools
            .into_iter()
            .filter_map(|t| {
                let name = t.get("name").and_then(Value::as_str)?.to_string();
                let description = t
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let input_schema = t
                    .get("inputSchema")
                    .cloned()
                    .unwrap_or_else(default_tool_schema);
                let mutating = t
                    .get("annotations")
                    .and_then(|a| a.get("readOnlyHint"))
                    .and_then(Value::as_bool)
                    .map(|ro| !ro)
                    .or_else(|| t.get("mutating").and_then(Value::as_bool))
                    .unwrap_or_else(|| infer_mutating_from_name(&name));
                let risk_level = t
                    .get("risk_level")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        if mutating {
                            "write".into()
                        } else {
                            "read".into()
                        }
                    });
                Some(RegisteredMcpTool {
                    name,
                    description,
                    input_schema,
                    mutating,
                    risk_level,
                })
            })
            .collect();

        let now = Utc::now();
        let mut guard = self.inner.write().await;
        let (pub_view, ev) = {
            let entry = guard.servers.get_mut(server_id).unwrap();
            entry.tools = parsed_tools;
            entry.status = "online".into();
            entry.last_seen_at = Some(now);
            entry.last_error = None;
            let ev = McpAnnouncementEvent {
                event_id: format!("mcp_ev_{}", Uuid::new_v4().simple()),
                server_id: entry.server_id.clone(),
                name: entry.name.clone(),
                action: "discovered".into(),
                tools_count: entry.tools.len(),
                summary: format!(
                    "Descobriment en viu de '{}' completat: {} eines MCP disponibles.",
                    entry.name,
                    entry.tools.len()
                ),
                timestamp: now,
            };
            (RegisteredMcpServerPublic::from(&*entry), ev)
        };
        guard.announcements.insert(0, ev);
        guard.announcements.truncate(100);
        Ok(pub_view)
    }

    pub async fn invoke_tool(
        &self,
        server_id: &str,
        tool_name: &str,
        arguments: Value,
        http: &reqwest::Client,
    ) -> Result<Value, String> {
        let srv = {
            let guard = self.inner.read().await;
            guard
                .servers
                .get(server_id)
                .cloned()
                .ok_or_else(|| format!("Servidor MCP '{server_id}' no trobat al registre"))?
        };
        if srv.endpoint.starts_with("sim://") || srv.status == "simulated" {
            return Ok(json!({
                "simulated": true,
                "server_id": srv.server_id,
                "namespace": srv.namespace,
                "tool": tool_name,
                "status": "healthy",
                "arguments_echo": arguments,
                "summary": format!(
                    "Execució simulada correcta de '{tool_name}' sobre '{}' ({})",
                    srv.name, srv.endpoint
                ),
                "checked_at": Utc::now().to_rfc3339(),
            }));
        }

        let mut req = http
            .post(&srv.endpoint)
            .timeout(std::time::Duration::from_secs(8))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "name": tool_name,
                    "arguments": arguments,
                }
            }));
        req = apply_auth_header(req, srv.auth_header.as_deref(), srv.auth_token.as_deref());

        let resp = req
            .send()
            .await
            .map_err(|e| format!("Error invocant '{tool_name}' a '{}': {e}", srv.endpoint))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(format!("MCP '{server_id}/{tool_name}' HTTP {st}: {txt}"));
        }
        let val: Value = resp
            .json()
            .await
            .map_err(|e| format!("Resposta JSON invàlida de MCP '{server_id}': {e}"))?;
        if let Some(err) = val.get("error") {
            return Err(format!("Error JSON-RPC a '{server_id}/{tool_name}': {err}"));
        }
        Ok(val.get("result").cloned().unwrap_or(val))
    }

    pub async fn export_snapshot(&self) -> Value {
        let guard = self.inner.read().await;
        json!({
            "servers": guard.servers.values().cloned().collect::<Vec<_>>(),
            "announcements": guard.announcements,
        })
    }

    pub async fn import_snapshot(&self, val: &Value) -> Result<(), String> {
        let servers_list: Vec<RegisteredMcpServer> = val
            .get("servers")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let announcements: Vec<McpAnnouncementEvent> = val
            .get("announcements")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let mut guard = self.inner.write().await;
        for srv in servers_list {
            // Preserve dynamically initialized os_core tools if snapshot lacks them
            if srv.server_id == "bitxu-os-core" {
                if let Some(existing) = guard.servers.get("bitxu-os-core") {
                    if srv.tools.is_empty() && !existing.tools.is_empty() {
                        continue;
                    }
                }
            }
            guard.servers.insert(srv.server_id.clone(), srv);
        }
        if !announcements.is_empty() {
            guard.announcements = announcements;
            guard.announcements.truncate(100);
        }
        Ok(())
    }
}

fn apply_auth_header(
    req: reqwest::RequestBuilder,
    header_name: Option<&str>,
    token: Option<&str>,
) -> reqwest::RequestBuilder {
    let Some(tok) = token.map(str::trim).filter(|s| !s.is_empty()) else {
        return req;
    };
    match header_name.unwrap_or("Authorization") {
        h if h.eq_ignore_ascii_case("Authorization") => req.bearer_auth(tok),
        custom => req.header(custom, tok),
    }
}

pub fn infer_mutating_from_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("create_")
        || n.starts_with("add_")
        || n.starts_with("update_")
        || n.starts_with("apply_")
        || n.starts_with("delete_")
        || n.starts_with("remove_")
        || n.starts_with("shutdown_")
        || n.starts_with("install_")
        || n.starts_with("configure_")
        || n.starts_with("replicate_")
        || n.starts_with("sync_")
        || n.starts_with("provision_")
        || n.starts_with("approve_")
        || n.starts_with("run_app_backup")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::post, Json, Router};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn registers_discovers_masks_secrets_and_invokes_live_and_simulated_mcps() {
        let reg = McpRegistry::default();
        assert_eq!(reg.list_servers().await.len(), 1);

        // Simulated pairing
        reg.register_server(
            RegisteredMcpServer {
                server_id: "mod-immich".into(),
                module_id: Some("immich".into()),
                name: "Immich Fotos".into(),
                namespace: "mod-immich".into(),
                kind: "module".into(),
                endpoint: "sim://mod-immich/mcp".into(),
                auth_header: None,
                auth_token: None,
                capabilities: vec!["photos".into()],
                health_tool: Some("immich_health".into()),
                tools: vec![RegisteredMcpTool {
                    name: "immich_health".into(),
                    description: "Salut".into(),
                    input_schema: default_tool_schema(),
                    mutating: false,
                    risk_level: "read".into(),
                }],
                status: "simulated".into(),
                source: "simulated_pair".into(),
                registered_at: Utc::now(),
                last_seen_at: None,
                last_error: None,
            },
            "simulated_pair",
        )
        .await;

        let sim_res = reg
            .invoke_tool("mod-immich", "immich_health", json!({}), &reqwest::Client::new())
            .await
            .unwrap();
        assert_eq!(sim_res["simulated"], json!(true));
        assert_eq!(sim_res["status"], json!("healthy"));

        // Live HTTP MCP server
        let app = Router::new().route(
            "/mcp",
            post(|Json(body): Json<Value>| async move {
                match body["method"].as_str().unwrap_or("") {
                    "tools/list" => Json(json!({
                        "jsonrpc": "2.0",
                        "id": body["id"],
                        "result": {
                            "tools": [{
                                "name": "live_ping",
                                "description": "Live health tool",
                                "inputSchema": { "type": "object" },
                                "annotations": { "readOnlyHint": true }
                            }]
                        }
                    })),
                    "tools/call" => Json(json!({
                        "jsonrpc": "2.0",
                        "id": body["id"],
                        "result": { "content": [{ "type": "text", "text": "pong-live" }] }
                    })),
                    _ => Json(json!({ "jsonrpc": "2.0", "id": body["id"], "error": { "code": -32601 } })),
                }
            }),
        );
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(l, app).await.unwrap();
        });

        reg.register_server(
            RegisteredMcpServer {
                server_id: "mod-live".into(),
                module_id: Some("live".into()),
                name: "Live Service".into(),
                namespace: "mod-live".into(),
                kind: "module".into(),
                endpoint: format!("http://{addr}/mcp"),
                auth_header: Some("X-Bitxu-Mesh-Token".into()),
                auth_token: Some("super-secret-token".into()),
                capabilities: vec!["live".into()],
                health_tool: Some("live_ping".into()),
                tools: vec![],
                status: "online".into(),
                source: "self_announce".into(),
                registered_at: Utc::now(),
                last_seen_at: None,
                last_error: None,
            },
            "announced",
        )
        .await;

        let http = reqwest::Client::new();
        let disc = reg.discover_live_tools("mod-live", &http).await.unwrap();
        assert!(disc.has_auth_token);
        assert_eq!(disc.tools.len(), 1);
        assert_eq!(disc.tools[0].name, "live_ping");

        // Snapshot hides nothing internally but public JSON never contains auth_token
        let pub_json = serde_json::to_string(&reg.list_servers().await).unwrap();
        assert!(!pub_json.contains("super-secret-token"));

        let call = reg.invoke_tool("mod-live", "live_ping", json!({}), &http).await.unwrap();
        assert_eq!(call["content"][0]["text"], json!("pong-live"));
    }
}
