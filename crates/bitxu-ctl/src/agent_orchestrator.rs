use crate::{execute_os_mcp_tool, ControllerAppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use bitxu_ai::gateway::{ChatCompletionRequest, ChatMessage};
use bitxu_ai::registry::{
    infer_mutating_from_name, RegisteredMcpServer, RegisteredMcpServerPublic, RegisteredMcpTool,
};
use bitxu_core::module::{BitxuModuleManifest, McpRiskLevel};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub(crate) fn os_core_mcp_tool_defs() -> Vec<Value> {
    vec![
        json!({
            "name": "cluster_status",
            "description": "Estat actual del Controlador, nodes, recursos del clúster i mòduls instal·lats.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_nodes",
            "description": "Llista els nodes del clúster (pendents d'aprovació i actius) amb el seu inventari.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "approve_node",
            "description": "Aprova un Node Apilable pendent validant el Control de Requisits.",
            "inputSchema": {
                "type": "object",
                "properties": { "node_id": { "type": "string" } },
                "required": ["node_id"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "check_module_upgrade",
            "description": "Comprova si una nova versió d'un Bitxu Module compleix els requisits de maquinari.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "module_id": { "type": "string" },
                    "target_version": { "type": "string" }
                },
                "required": ["module_id", "target_version"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_workloads",
            "description": "Llista els workloads desplegats al clúster i el backend d'orquestració actiu.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_users",
            "description": "Llista els usuaris del directori d'identitat del sistema Bitxu.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "create_user",
            "description": "Dona d'alta un nou usuari al directori d'identitat local.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "username": { "type": "string" },
                    "email": { "type": "string" },
                    "display_name": { "type": "string" },
                    "role": { "type": "string", "enum": ["admin", "member"] }
                },
                "required": ["username", "email", "display_name"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "check_nodes_health",
            "description": "Comprova en directe l'estat /healthz de tots els nodes del clúster per detectar nodes desmuntats.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "shutdown_node",
            "description": "Desmunta mòduls, DNS i recursos del clúster d'un node i en demana l'apagada de sistema operatiu.",
            "inputSchema": {
                "type": "object",
                "properties": { "node_id": { "type": "string" } },
                "required": ["node_id"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "instance_info",
            "description": "Retorna el perfil d'aquesta Instància Bitxu (home, vps, managed), el seu instance_id i estat autònom o federat.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_peers",
            "description": "Llista les Instàncies Bitxu federades amb aquesta instància i les rutes TunnelProxy exposades.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "add_peer",
            "description": "Federa opcionalment una altra Instància Bitxu (Casa, VPS propi o *.is.bitxu.com).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "label": { "type": "string" },
                    "profile": { "type": "string", "enum": ["home", "vps", "managed"] },
                    "endpoint": { "type": "string" },
                    "tunnel": { "type": "string", "enum": ["direct_https", "wire_guard", "local_loopback"] }
                },
                "required": ["instance_id", "label", "profile", "endpoint", "tunnel"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "evaluate_pack",
            "description": "Avalua amb el Control de Requisits si un Pack Bitxu cap dins del clúster actual.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pack": { "type": "object" },
                    "modules": { "type": "array" }
                },
                "required": ["pack", "modules"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "cluster_metrics",
            "description": "Mètriques en directe de CPU %, RAM, disc usat i recompte de pods agrupat per Namespace i node.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "query_cluster_logs",
            "description": "Consulta logs unificats del clúster (VictoriaLogs + Fluent Bit) filtrables per namespace, pod, nivell i cerca.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "namespace": { "type": "string" },
                    "pod": { "type": "string" },
                    "level": { "type": "string" },
                    "q": { "type": "string" },
                    "limit": { "type": "integer" }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_installed_apps",
            "description": "Llista agregada de les aplicacions pluggables instal·lades amb el seu Namespace, URL, pods i consum.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_marketplace",
            "description": "Llista les aplicacions del Marketplace (oficials + autodescobertes a GitHub via bitxu-mod-*) amb validació Hardware Gate i repositoris de pods.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "q": { "type": "string" },
                    "category": { "type": "string" },
                    "source": { "type": "string" }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "sync_github_marketplace",
            "description": "Executa l'autodescobriment de repositoris GitHub amb nomenclatura bitxu-mod-<id> i topic bitxu-module.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "check_module_updates",
            "description": "Comprova actualitzacions SemVer, changelogs i compatibilitat Hardware Gate per a tots els mòduls instal·lats.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_backup_targets",
            "description": "Llista els destins de còpia de seguretat configurats (Local, Rack S3, S3 Propi, Bitxu Managed S3) amb quotes i estat.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "configure_app_backup",
            "description": "Configura la política de backup per a una app instal·lada o bitxu-core amb destí S3, periodicitat i retenció.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "module_id": { "type": "string" },
                    "enabled": { "type": "boolean" },
                    "target_id": { "type": "string" },
                    "filesystem_name": { "type": "string" },
                    "periodicity": { "type": "string", "enum": ["hourly", "daily", "weekly", "custom"] },
                    "keep_daily": { "type": "integer" },
                    "keep_weekly": { "type": "integer" },
                    "keep_monthly": { "type": "integer" }
                },
                "required": ["module_id", "enabled", "target_id"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "run_app_backup",
            "description": "Executa ara mateix un backup Zero-Knowledge d'una app cap al destí S3 configurat i aplica la retenció.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "module_id": { "type": "string" },
                    "passphrase": { "type": "string" }
                },
                "required": ["module_id", "passphrase"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_mesh_clusters",
            "description": "Llista els clústers remots interconnectats per malla WireGuard sense obrir ports (ex: Oficina <-> Casa) i els sistemes de backup descoberts.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "replicate_app_backups_to_peer",
            "description": "Activa la rèplica automatitzada de backups Zero-Knowledge d'una llista d'apps cap a un clúster parell de la malla i opcionalment llança una rèplica immediata.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "peer_id": { "type": "string" },
                    "apps": { "type": "array", "items": { "type": "string" } },
                    "auto_replicate_enabled": { "type": "boolean" },
                    "schedule_hours": { "type": "integer" },
                    "passphrase": { "type": "string" }
                },
                "required": ["peer_id", "apps"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_registered_mcps",
            "description": "Llista tots els servidors MCP auto-registrats a l'Agent Autònom (OS Core, mòduls instal·lats i clústers de malla) i els darrers anuncis.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "run_agent_diagnosis",
            "description": "Executa una auditoria integral de salut del clúster, nodes, logs d'error i eines health_tool de tots els mòduls MCP registrats.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "fs_list_files",
            "description": "Llista fitxers del Repositori de Fitxers Agèntic (/inbox, /scratch, /shared) per Àmbit.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "zone": { "type": "string", "enum": ["inbox", "scratch", "shared", "all"] },
                    "q": { "type": "string" }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "fs_read_file",
            "description": "Llegeix el contingut d'un fitxer dins /inbox, /scratch o /shared.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "zone": { "type": "string", "enum": ["inbox", "scratch", "shared"] },
                    "path": { "type": "string" }
                },
                "required": ["zone", "path"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "fs_search_files",
            "description": "Cerca fitxers per nom o contingut dins el Repositori de Fitxers Agèntic.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "q": { "type": "string" }
                },
                "required": ["q"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "fs_write_file",
            "description": "Escriu un fitxer de text o base64 a /inbox, /scratch o /shared.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "zone": { "type": "string", "enum": ["inbox", "scratch", "shared"] },
                    "path": { "type": "string" },
                    "content_text": { "type": "string" },
                    "content_base64": { "type": "string" }
                },
                "required": ["zone", "path"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "fs_move_file",
            "description": "Mou o promou un fitxer entre zones (ex: de /inbox o /scratch cap a /shared).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "from_zone": { "type": "string", "enum": ["inbox", "scratch", "shared"] },
                    "from_path": { "type": "string" },
                    "to_zone": { "type": "string", "enum": ["inbox", "scratch", "shared"] },
                    "to_path": { "type": "string" }
                },
                "required": ["from_zone", "from_path", "to_zone", "to_path"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "fs_create_share_link",
            "description": "Genera un enllaç temporal signat HMAC per compartir un fitxer.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "zone": { "type": "string", "enum": ["inbox", "scratch", "shared"] },
                    "path": { "type": "string" },
                    "ttl_secs": { "type": "integer" }
                },
                "required": ["zone", "path"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "fs_delete_file",
            "description": "Esborra un fitxer del Repositori de Fitxers Agèntic (acció destructiva).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "zone": { "type": "string", "enum": ["inbox", "scratch", "shared"] },
                    "path": { "type": "string" }
                },
                "required": ["zone", "path"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_pending_approvals",
            "description": "Llista les accions de l'Agent pendents d'Aprovació Humana.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "search_agent_memory",
            "description": "Cerca memòria episòdica i fitxers indexats de l'Agent Sobirà.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "q": { "type": "string" },
                    "scope": { "type": "string" }
                },
                "required": ["q"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "save_agent_memory",
            "description": "Desa un fet o nota a la memòria unificada de l'Agent Sobirà.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "title": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["title", "content"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_agent_triggers",
            "description": "Llista les regles del Scheduler i l'Event Bus agèntic.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_index_catalog",
            "description": "Consulta el catàleg unificat d'índexs (Llull + RAG BOLT): nom, descripció, component propietari i volumetria (documents, fragments RAG i bytes).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "component_kind": { "type": "string" },
                    "module_id": { "type": "string" },
                    "q": { "type": "string" }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "get_index_catalog_entry",
            "description": "Mostra el detall, volumetria i mostra de documents d'un índex concret del catàleg abans de fer-hi consultes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "index": { "type": "string" }
                },
                "required": ["index"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_storage_providers",
            "description": "Consulta la jerarquia de proveïdors d'emmagatzematge del servidor (disc genèric local, pool del clúster i discos avançats S3/USB que el sobreescriuen).",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "resolve_module_storage",
            "description": "Resol i mostra quin volum POSIX i quin destí de còpia/sincronització S3 corresponen a un mòdul segons la seva política declarada (auto, prefer_advanced_s3, local_primary_s3_backup, local_only).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "module_id": { "type": "string" }
                },
                "required": ["module_id"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "pqc_security_status",
            "description": "Mostra l'estat criptogràfic post-quàntic (NIST FIPS 203 ML-KEM-1024 + FIPS 204 ML-DSA-87), l'empremta SHA-256 pública i la política Zero-Port.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_pqc_tunnels",
            "description": "Llista els túnels sortints post-quàntics actius cap a VPS/tenants (<tenant>.is.bitxu.com) amb època de rotació PSK i zero ports oberts locals.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "global_search",
            "description": "Cerca a l'índex general Llull (bitxu-global) del Controlador tots els fitxers, correus i memòries indexats.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "q": { "type": "string" },
                    "index": { "type": "string" },
                    "mode": { "type": "string", "enum": ["hybrid", "lexical", "semantic"] },
                    "scope": { "type": "string" },
                    "module_id": { "type": "string" },
                    "limit": { "type": "integer" }
                },
                "required": ["q"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "rag_semantic_search",
            "description": "Cerca semàntica (RAG amb NVIDIA BOLT local) dins un índex unificat; mateix nom d'índex que Llull i S3.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "q": { "type": "string" },
                    "index": { "type": "string" },
                    "scope": { "type": "string" },
                    "module_id": { "type": "string" },
                    "limit": { "type": "integer" }
                },
                "required": ["q"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "rag_ask_bolt",
            "description": "Respon una pregunta en llenguatge natural amb RAG híbrid (Llull + semàntic) i NVIDIA BOLT local, citant les fonts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "question": { "type": "string" },
                    "index": { "type": "string" },
                    "mode": { "type": "string", "enum": ["hybrid", "lexical", "semantic"] },
                    "scope": { "type": "string" },
                    "module_id": { "type": "string" },
                    "top_k": { "type": "integer" }
                },
                "required": ["question"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "index_global_document",
            "description": "Indexa un document dins l'índex general Llull (bitxu-global) del Controlador.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "index": { "type": "string" },
                    "title": { "type": "string" },
                    "content": { "type": "string" },
                    "module_id": { "type": "string" },
                    "kind": { "type": "string" },
                    "scope": { "type": "string" }
                },
                "required": ["id", "title", "content"],
                "additionalProperties": false
            }
        }),
    ]
}

fn risk_for_os_tool(name: &str) -> (bool, &'static str) {
    match name {
        "shutdown_node" | "fs_delete_file" => (true, "destructive"),
        "approve_node"
        | "create_user"
        | "add_peer"
        | "configure_app_backup"
        | "run_app_backup"
        | "replicate_app_backups_to_peer"
        | "fs_write_file"
        | "fs_move_file"
        | "fs_create_share_link"
        | "save_agent_memory"
        | "index_global_document" => (true, "write"),
        _ => (false, "read"),
    }
}

pub(crate) fn registered_os_core_tools() -> Vec<RegisteredMcpTool> {
    os_core_mcp_tool_defs()
        .into_iter()
        .filter_map(|v| {
            let name = v.get("name")?.as_str()?.to_string();
            let description = v.get("description")?.as_str()?.to_string();
            let input_schema = v.get("inputSchema")?.clone();
            let (mutating, risk_level) = risk_for_os_tool(&name);
            Some(RegisteredMcpTool {
                name,
                description,
                input_schema,
                mutating,
                risk_level: risk_level.into(),
            })
        })
        .collect()
}

pub(crate) async fn sync_module_mcp_registration(
    state: &ControllerAppState,
    manifest: &BitxuModuleManifest,
    installed: bool,
) {
    let server_id = format!("mod-{}", manifest.id);
    if !installed {
        if let Some(ev) = state.ai.registry.unregister_server(&server_id).await {
            state
                .logs
                .log_system(
                    "bitxu-system",
                    "bitxu-agent-0",
                    "agent",
                    &state.instance_id,
                    "INFO",
                    ev.summary,
                )
                .await;
        }
        return;
    }

    let Some(spec) = manifest.effective_mcp_spec() else {
        return;
    };

    let endpoint = if let Some(r) = manifest.dns_routes.first() {
        let scheme = if r.tls { "https" } else { "http" };
        format!("{scheme}://{}.{}{}", r.subdomain, state.dns_domain, spec.path)
    } else {
        format!("sim://{}{}", server_id, spec.path)
    };
    let status = if endpoint.starts_with("sim://") {
        "simulated".to_string()
    } else {
        "paired".to_string()
    };

    let tools: Vec<RegisteredMcpTool> = spec
        .default_tools
        .iter()
        .map(|t| RegisteredMcpTool {
            name: t.name.clone(),
            description: t.description.clone(),
            input_schema: json!({ "type": "object", "properties": {}, "additionalProperties": true }),
            mutating: t.mutating || matches!(t.risk_level, McpRiskLevel::Write | McpRiskLevel::Destructive),
            risk_level: match t.risk_level {
                McpRiskLevel::Read => "read".into(),
                McpRiskLevel::Write => "write".into(),
                McpRiskLevel::Destructive => "destructive".into(),
            },
        })
        .collect();

    let srv = RegisteredMcpServer {
        server_id: server_id.clone(),
        module_id: Some(manifest.id.clone()),
        name: format!("{} MCP", manifest.name),
        namespace: manifest.namespace.clone(),
        kind: "module".into(),
        endpoint,
        auth_header: Some("X-Bitxu-Mesh-Token".into()),
        auth_token: None,
        capabilities: spec.capabilities,
        health_tool: spec.health_tool,
        tools,
        status,
        source: "paired_on_install".into(),
        registered_at: Utc::now(),
        last_seen_at: Some(Utc::now()),
        last_error: None,
    };

    let ev = state
        .ai
        .registry
        .register_server(srv, "paired_on_install")
        .await;
    state
        .logs
        .log_system(
            "bitxu-system",
            "bitxu-agent-0",
            "agent",
            &state.instance_id,
            "INFO",
            ev.summary,
        )
        .await;
}

pub(crate) async fn handle_get_mcp_registry(State(state): State<ControllerAppState>) -> Json<Value> {
    let servers = state.ai.registry.list_servers().await;
    let announcements = state.ai.registry.list_announcements().await;
    let total_tools: usize = servers.iter().map(|s| s.tools.len()).sum();
    Json(json!({
        "servers": servers,
        "announcements": announcements,
        "total_tools": total_tools,
    }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct AnnounceMcpBody {
    module_id: String,
    name: String,
    #[serde(default)]
    namespace: Option<String>,
    mcp_url: String,
    #[serde(default)]
    capabilities: Vec<String>,
    #[serde(default)]
    health_tool: Option<String>,
    #[serde(default)]
    tools: Vec<RegisteredMcpTool>,
    #[serde(default)]
    auth_header: Option<String>,
    #[serde(default)]
    auth_token: Option<String>,
    #[serde(default)]
    simulated: bool,
}

fn normalize_module_server_id(raw: &str) -> String {
    let s = raw.trim().to_ascii_lowercase();
    if s == "bitxu-os-core" || s.starts_with("mod-") || s.starts_with("peer-") {
        s
    } else {
        format!("mod-{s}")
    }
}

pub(crate) async fn handle_announce_mcp(
    State(state): State<ControllerAppState>,
    Json(body): Json<AnnounceMcpBody>,
) -> Response {
    if body.module_id.trim().is_empty() || body.mcp_url.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal especificar module_id i mcp_url" })),
        )
            .into_response();
    }
    let clean_mod = body.module_id.trim().to_ascii_lowercase();
    let server_id = normalize_module_server_id(&clean_mod);
    let namespace = body
        .namespace
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            if server_id.starts_with("mod-") {
                server_id.clone()
            } else {
                format!("mod-{clean_mod}")
            }
        });
    let ep = body.mcp_url.trim().to_string();
    let is_sim = body.simulated || ep.starts_with("sim://");
    let health_tool = body
        .health_tool
        .filter(|s| !s.trim().is_empty())
        .or_else(|| Some(format!("{}_health", clean_mod.replace('-', "_"))));

    let mut fallback_tools = body.tools;
    if fallback_tools.is_empty() {
        if let Some(ref ht) = health_tool {
            fallback_tools.push(RegisteredMcpTool {
                name: ht.clone(),
                description: format!("Comprova la salut de {}", body.name.trim()),
                input_schema: json!({ "type": "object", "properties": {}, "additionalProperties": true }),
                mutating: false,
                risk_level: "read".into(),
            });
        }
    }

    let mod_id_cat = clean_mod.clone();
    let srv_name_cat = body.name.trim().to_string();
    let srv = RegisteredMcpServer {
        server_id: server_id.clone(),
        module_id: Some(clean_mod),
        name: body.name.trim().to_string(),
        namespace: namespace.clone(),
        kind: "module".into(),
        endpoint: ep.clone(),
        auth_header: body.auth_header,
        auth_token: body.auth_token,
        capabilities: if body.capabilities.is_empty() {
            vec!["health".into()]
        } else {
            body.capabilities
        },
        health_tool,
        tools: fallback_tools,
        status: if is_sim { "simulated".into() } else { "online".into() },
        source: "self_announce".into(),
        registered_at: Utc::now(),
        last_seen_at: Some(Utc::now()),
        last_error: None,
    };

    let mut ev = state
        .ai
        .registry
        .register_server(srv, "self_announce")
        .await;

    let mut final_srv: RegisteredMcpServerPublic = state
        .ai
        .registry
        .get_server(&server_id)
        .await
        .expect("server just registered");

    if !is_sim && (ep.starts_with("http://") || ep.starts_with("https://")) {
        if let Ok(discovered) = state
            .ai
            .registry
            .discover_live_tools(&server_id, &state.http_client)
            .await
        {
            ev.tools_count = discovered.tools.len();
            ev.summary = format!(
                "MCP '{}' ({}) s'ha presentat i autoregistrat amb {} eines en viu ({}).",
                discovered.name, discovered.namespace, discovered.tools.len(), discovered.endpoint
            );
            final_srv = discovered;
        }
    }

    let idx_name_cat = crate::rag::sanitize_index_name(Some(&format!("bitxu-{mod_id_cat}")));
    let index_catalog_entry = {
        let already = state
            .agent_infra
            .inner
            .read()
            .await
            .index_catalog
            .contains_key(&idx_name_cat);
        if already {
            None
        } else {
            let desc = format!(
                "Índex autoregistrat del component '{}' (namespace '{}', capacitats: {}).",
                srv_name_cat,
                namespace,
                final_srv.capabilities.join(", ")
            );
            Some(
                crate::rag::register_index_catalog_entry(
                    &state,
                    crate::rag::RegisterIndexCatalogRequest {
                        index: idx_name_cat,
                        name: srv_name_cat,
                        description: desc,
                        component_kind: Some("module".to_string()),
                        component_id: Some(mod_id_cat.clone()),
                        module_id: Some(mod_id_cat),
                        node_id: None,
                        scope: Some("personal".to_string()),
                        initial_docs: None,
                    },
                )
                .await,
            )
        }
    };

    state
        .logs
        .log_system(
            "bitxu-system",
            "bitxu-agent-0",
            "agent",
            &state.instance_id,
            "INFO",
            ev.summary.clone(),
        )
        .await;

    (
        StatusCode::CREATED,
        Json(json!({
            "server": final_srv,
            "announcement": ev,
            "agent_acknowledged": true,
            "index_catalog": index_catalog_entry,
        })),
    )
        .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct SimulatePairMcpBody {
    #[serde(default)]
    module_id: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    capabilities: Option<Vec<String>>,
    #[serde(default)]
    tools: Option<Vec<RegisteredMcpTool>>,
    #[serde(default)]
    endpoint: Option<String>,
}

pub(crate) async fn handle_simulate_pair_mcp(
    State(state): State<ControllerAppState>,
    Json(body): Json<SimulatePairMcpBody>,
) -> Response {
    let raw_id = body
        .module_id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "domotica-sim".into())
        .trim()
        .to_ascii_lowercase();
    let server_id = normalize_module_server_id(&raw_id);
    let clean_id = server_id.strip_prefix("mod-").unwrap_or(&raw_id).to_string();
    let name = body
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("Servei Simulat {}", clean_id));
    let health_tool = format!("{}_health", clean_id.replace('-', "_"));
    let endpoint = body
        .endpoint
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("sim://{server_id}/mcp"));

    let tools = body.tools.filter(|t| !t.is_empty()).unwrap_or_else(|| {
        vec![
            RegisteredMcpTool {
                name: health_tool.clone(),
                description: format!("Comprova la salut simulada de {name}"),
                input_schema: json!({ "type": "object", "properties": {}, "additionalProperties": true }),
                mutating: false,
                risk_level: "read".into(),
            },
            RegisteredMcpTool {
                name: format!("{}_status", clean_id.replace('-', "_")),
                description: format!("Llista els recursos i estat simulats de {name}"),
                input_schema: json!({ "type": "object", "properties": {}, "additionalProperties": true }),
                mutating: false,
                risk_level: "read".into(),
            },
        ]
    });

    let srv = RegisteredMcpServer {
        server_id: server_id.clone(),
        module_id: Some(clean_id.clone()),
        name: name.clone(),
        namespace: format!("mod-{clean_id}"),
        kind: "simulated_module".into(),
        endpoint,
        auth_header: None,
        auth_token: None,
        capabilities: body
            .capabilities
            .unwrap_or_else(|| vec![clean_id.clone(), "health".into(), "simulation".into()]),
        health_tool: Some(health_tool),
        tools,
        status: "simulated".into(),
        source: "simulated_pair".into(),
        registered_at: Utc::now(),
        last_seen_at: Some(Utc::now()),
        last_error: None,
    };

    let ev = state
        .ai
        .registry
        .register_server(srv, "simulated_pair")
        .await;
    state
        .logs
        .log_system(
            "bitxu-system",
            "bitxu-agent-0",
            "agent",
            &state.instance_id,
            "INFO",
            ev.summary.clone(),
        )
        .await;

    let pub_srv = state.ai.registry.get_server(&server_id).await.unwrap();
    (
        StatusCode::CREATED,
        Json(json!({
            "server": pub_srv,
            "announcement": ev,
            "agent_acknowledged": true,
        })),
    )
        .into_response()
}

pub(crate) async fn handle_discover_mcp_server(
    State(state): State<ControllerAppState>,
    Path(server_id): Path<String>,
) -> Response {
    match state
        .ai
        .registry
        .discover_live_tools(&server_id, &state.http_client)
        .await
    {
        Ok(srv) => (StatusCode::OK, Json(json!({ "server": srv }))).into_response(),
        Err(msg) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": "discovery_failed", "message": msg })),
        )
            .into_response(),
    }
}

pub(crate) async fn handle_unregister_mcp_server(
    State(state): State<ControllerAppState>,
    Path(server_id): Path<String>,
) -> Response {
    if server_id == "bitxu-os-core" {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "No es pot eliminar el servidor MCP natiu del sistema operatiu" })),
        )
            .into_response();
    }
    match state.ai.registry.unregister_server(&server_id).await {
        Some(ev) => {
            let mod_id = server_id.strip_prefix("mod-").unwrap_or(&server_id);
            let purged_indices =
                crate::rag::unregister_and_purge_module_indices(&state, mod_id).await;
            (
                StatusCode::OK,
                Json(json!({
                    "deleted": true,
                    "server_id": server_id,
                    "announcement": ev,
                    "purged_indices": purged_indices,
                })),
            )
                .into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Servidor MCP no trobat" })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct AgentRunRequest {
    instruction: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    max_steps: Option<usize>,
    #[serde(default)]
    auto_approve_writes: Option<bool>,
    #[serde(default)]
    simulate: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
struct AgentToolTraceEntry {
    step: usize,
    server_id: String,
    tool_name: String,
    openai_name: String,
    arguments: Value,
    status: String,
    result: Value,
}

#[derive(Debug, Clone, Serialize)]
struct PendingApprovalEntry {
    id: String,
    server_id: String,
    tool_name: String,
    risk_level: String,
    arguments: Value,
    reason: String,
}

fn sanitize_openai_ident(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn resolve_tool_table(
    servers: &[RegisteredMcpServer],
) -> (
    Vec<Value>,
    BTreeMap<String, (String, RegisteredMcpTool)>,
) {
    let mut openai_tools = Vec::new();
    let mut table = BTreeMap::new();
    for srv in servers {
        let srv_slug = sanitize_openai_ident(&srv.server_id);
        for t in &srv.tools {
            let fn_name = format!("{srv_slug}__{}", sanitize_openai_ident(&t.name));
            openai_tools.push(json!({
                "type": "function",
                "function": {
                    "name": fn_name,
                    "description": format!("[{} / {}] {}", srv.name, srv.namespace, t.description),
                    "parameters": t.input_schema,
                }
            }));
            table.insert(fn_name, (srv.server_id.clone(), t.clone()));
        }
    }
    (openai_tools, table)
}

pub(crate) async fn invoke_registered_mcp_tool(
    state: &ControllerAppState,
    server_id: &str,
    tool_name: &str,
    args: Value,
) -> Result<Value, String> {
    if server_id == "bitxu-os-core" {
        match execute_os_mcp_tool(state, tool_name, args).await {
            Ok(v) => Ok(v),
            Err((_, msg)) => Err(msg),
        }
    } else {
        state
            .ai
            .registry
            .invoke_tool(server_id, tool_name, args, &state.http_client)
            .await
    }
}

pub(crate) async fn handle_agent_run(
    State(state): State<ControllerAppState>,
    Json(body): Json<AgentRunRequest>,
) -> Response {
    let instruction = body.instruction.trim().to_string();
    if instruction.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar una instrucció per a l'Agent" })),
        )
            .into_response();
    }
    let payload = run_agent_instruction_internal(
        &state,
        &instruction,
        body.model.as_deref(),
        body.max_steps,
        body.auto_approve_writes.unwrap_or(false),
        body.simulate.unwrap_or(false),
        "api",
        "personal",
    )
    .await;
    let status = if payload.get("error").and_then(Value::as_str) == Some("llm_gateway_error") {
        StatusCode::BAD_GATEWAY
    } else {
        StatusCode::OK
    };
    (status, Json(payload)).into_response()
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_agent_instruction_internal(
    state: &ControllerAppState,
    instruction: &str,
    model: Option<&str>,
    max_steps_opt: Option<usize>,
    auto_approve: bool,
    simulate: bool,
    source_channel: &str,
    scope: &str,
) -> Value {
    let servers = state.ai.registry.list_servers_raw().await;
    let (openai_tools, tool_table) = resolve_tool_table(&servers);
    let max_steps = max_steps_opt.unwrap_or(6).clamp(1, 12);
    let selected_provider = state.ai.gateway.select_provider(model).await;

    let use_deterministic = simulate
        || selected_provider
            .as_ref()
            .is_none_or(|p| p.endpoint.starts_with("mock://"));

    if use_deterministic {
        let low = instruction.to_ascii_lowercase();
        let mut planned: Vec<(String, RegisteredMcpTool, Value)> = Vec::new();
        for (srv_id, tool) in tool_table.values() {
            let t_low = tool.name.to_ascii_lowercase();
            let s_low = srv_id.to_ascii_lowercase();
            let matched = if (low.contains("apag") || low.contains("shutdown")) && t_low == "shutdown_node" {
                true
            } else if (low.contains("salut") || low.contains("problem") || low.contains("diagnos"))
                && (t_low == "cluster_health" || t_low.ends_with("_health"))
            {
                true
            } else if (low.contains("malla") || low.contains("mesh") || low.contains("clúster"))
                && (t_low == "cluster_status" || t_low == "list_mesh_clusters" || t_low == "list_registered_mcps")
            {
                true
            } else if (low.contains("fitxer") || low.contains("inbox") || low.contains("arxiu"))
                && t_low == "fs_list_files"
            {
                true
            } else if low.contains("aprov") && t_low == "list_pending_approvals" {
                true
            } else if low.contains("memòr") && t_low == "search_agent_memory" {
                true
            } else if (low.contains("catàleg") || low.contains("cataleg") || low.contains("índexs") || low.contains("volumetr"))
                && t_low == "list_index_catalog"
            {
                true
            } else if (low.contains("emmagatzematge") || low.contains("disc") || low.contains("proveïdor") || low.split(|c: char| !c.is_alphanumeric()).any(|w| w == "s3"))
                && t_low == "list_storage_providers"
            {
                true
            } else if (low.contains("quàntic") || low.contains("quantic") || low.contains("pqc"))
                && t_low == "pqc_security_status"
            {
                true
            } else if (low.contains("túnel") || low.contains("tunel") || low.contains("wireguard"))
                && t_low == "list_pqc_tunnels"
            {
                true
            } else if (low.split(|c: char| !c.is_alphanumeric()).any(|w| w == "rag")
                || low.contains("semàn")
                || low.contains("bolt"))
                && t_low == "rag_ask_bolt"
            {
                true
            } else if (low.contains("cerca") || low.contains("llull") || low.contains("índex"))
                && t_low == "global_search"
            {
                true
            } else if low.contains("log") && t_low == "query_cluster_logs" {
                true
            } else if (low.contains("cpu") || low.contains("ram") || low.contains("mètri")) && t_low == "cluster_metrics" {
                true
            } else {
                let short = s_low.strip_prefix("mod-").unwrap_or(&s_low);
                !short.is_empty() && low.contains(short) && !tool.mutating
            };
            if matched {
                let args = if t_low == "shutdown_node" {
                    json!({ "node_id": "node-1" })
                } else if t_low == "fs_list_files" {
                    json!({ "scope": scope })
                } else if t_low == "rag_ask_bolt" {
                    json!({ "question": instruction, "scope": scope })
                } else if t_low == "search_agent_memory" || t_low == "global_search" {
                    json!({ "q": instruction, "scope": scope })
                } else {
                    json!({})
                };
                planned.push((srv_id.clone(), tool.clone(), args));
            }
        }
        if planned.is_empty() {
            if let Some((srv_id, tool)) = tool_table.get("bitxu_os_core__cluster_status") {
                planned.push((srv_id.clone(), tool.clone(), json!({})));
            }
            if let Some((srv_id, tool)) = tool_table.get("bitxu_os_core__list_registered_mcps") {
                planned.push((srv_id.clone(), tool.clone(), json!({})));
            }
        }
        planned.truncate(max_steps);

        let mut trace = Vec::new();
        let mut pending = Vec::new();
        for (idx, (srv_id, tool, args)) in planned.into_iter().enumerate() {
            let needs_approval = (tool.mutating || tool.risk_level != "read") && !auto_approve;
            if needs_approval {
                let reason = "Acció de modificació/destructiva aturada fins a Aprovació Humana".to_string();
                let persisted = state
                    .agent_infra
                    .enqueue_approval(
                        srv_id.clone(),
                        tool.name.clone(),
                        tool.risk_level.clone(),
                        args.clone(),
                        reason.clone(),
                        source_channel.into(),
                        scope.into(),
                    )
                    .await;
                pending.push(PendingApprovalEntry {
                    id: persisted.id.clone(),
                    server_id: srv_id.clone(),
                    tool_name: tool.name.clone(),
                    risk_level: tool.risk_level.clone(),
                    arguments: args.clone(),
                    reason,
                });
                trace.push(AgentToolTraceEntry {
                    step: idx + 1,
                    server_id: srv_id.clone(),
                    tool_name: tool.name.clone(),
                    openai_name: format!("{}__{}", sanitize_openai_ident(&srv_id), sanitize_openai_ident(&tool.name)),
                    arguments: args,
                    status: "pending_approval".into(),
                    result: json!({ "blocked": true, "requires_confirmation": true, "approval_id": persisted.id }),
                });
                continue;
            }
            let out = invoke_registered_mcp_tool(state, &srv_id, &tool.name, args.clone()).await;
            let (status, val) = match out {
                Ok(v) => ("ok".into(), v),
                Err(e) => ("error".into(), json!({ "error": e })),
            };
            trace.push(AgentToolTraceEntry {
                step: idx + 1,
                server_id: srv_id.clone(),
                tool_name: tool.name.clone(),
                openai_name: format!("{}__{}", sanitize_openai_ident(&srv_id), sanitize_openai_ident(&tool.name)),
                arguments: args,
                status,
                result: val,
            });
        }

        let reply = format!(
            "Agent Bitxu ({} servidors MCP registrats) ha executat {} accions sobre '{}'.{}",
            servers.len(),
            trace.iter().filter(|t| t.status == "ok").count(),
            instruction,
            if pending.is_empty() {
                String::new()
            } else {
                format!(" {} accions pendents d'aprovació explícita.", pending.len())
            }
        );

        return json!({
            "reply": reply,
            "mode": "deterministic_local",
            "provider_used": selected_provider.as_ref().map(|p| p.id.as_str()).unwrap_or("bitxu-local-planner"),
            "model": selected_provider.as_ref().map(|p| p.model.as_str()).unwrap_or("local-mcp-planner"),
            "steps": trace.len(),
            "tool_trace": trace,
            "pending_approvals": pending,
            "servers_consulted": servers.iter().map(|s| s.server_id.clone()).collect::<Vec<_>>(),
        });
    }

    // Live OpenAI tool_calls loop (NVIDIA BOLT or any 0-retention OpenAI provider)
    let server_summary: Vec<String> = servers
        .iter()
        .map(|s| format!("{} ({} eines, {})", s.server_id, s.tools.len(), s.status))
        .collect();
    let mut messages = vec![
        ChatMessage::system(format!(
            "Ets l'Agent Autònom de Bitxu OS (àmbit: {scope}, canal: {source_channel}). Pots operar el clúster i tots els mòduls mitjançant les eines MCP registrades: {}. Respon sempre en català basant-te únicament en les dades obtingudes de les eines.",
            server_summary.join(", ")
        )),
        ChatMessage::user(instruction.to_string()),
    ];

    let mut trace = Vec::new();
    let mut pending = Vec::new();
    let mut final_reply = String::new();
    let mut provider_used = String::new();
    let mut model_used = String::new();

    for step in 1..=max_steps {
        let req = ChatCompletionRequest {
            model: model.map(str::to_string),
            messages: messages.clone(),
            tools: if openai_tools.is_empty() {
                None
            } else {
                Some(openai_tools.clone())
            },
            tool_choice: None,
            max_tokens: Some(1024),
            temperature: Some(0.2),
        };
        let rep = match state.ai.gateway.complete_chat(&req).await {
            Ok(r) => r,
            Err(e) => {
                return json!({ "error": "llm_gateway_error", "message": e });
            }
        };
        provider_used = rep.provider_id.clone();
        model_used = rep.model.clone();

        let Some(tc_val) = rep.tool_calls.clone() else {
            final_reply = rep.content;
            break;
        };
        let Some(calls) = tc_val.as_array() else {
            final_reply = rep.content;
            break;
        };
        if calls.is_empty() {
            final_reply = rep.content;
            break;
        }

        messages.push(ChatMessage::assistant_tool_calls(rep.content, tc_val.clone()));
        for call in calls {
            let call_id = call
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("call_1")
                .to_string();
            let fn_name = call
                .pointer("/function/name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let raw_args = call
                .pointer("/function/arguments")
                .and_then(Value::as_str)
                .unwrap_or("{}");
            let parsed_args: Value = serde_json::from_str(raw_args).unwrap_or_else(|_| json!({}));

            let Some((srv_id, tool_spec)) = tool_table.get(&fn_name).cloned() else {
                let err_json = json!({ "error": format!("Eina MCP desconeguda: {fn_name}") });
                messages.push(ChatMessage::tool_result(&call_id, &fn_name, err_json.to_string()));
                continue;
            };

            let needs_approval =
                (tool_spec.mutating || tool_spec.risk_level != "read" || infer_mutating_from_name(&tool_spec.name))
                    && !auto_approve;
            if needs_approval {
                let reason = "Acció mutating/destructiva bloquejada fins a Aprovació Humana".to_string();
                let persisted = state
                    .agent_infra
                    .enqueue_approval(
                        srv_id.clone(),
                        tool_spec.name.clone(),
                        tool_spec.risk_level.clone(),
                        parsed_args.clone(),
                        reason.clone(),
                        source_channel.into(),
                        scope.into(),
                    )
                    .await;
                let p_entry = PendingApprovalEntry {
                    id: persisted.id.clone(),
                    server_id: srv_id.clone(),
                    tool_name: tool_spec.name.clone(),
                    risk_level: tool_spec.risk_level.clone(),
                    arguments: parsed_args.clone(),
                    reason,
                };
                pending.push(p_entry);
                let block_msg = json!({
                    "blocked": true,
                    "requires_confirmation": true,
                    "approval_id": persisted.id,
                    "reason": "Cal confirmació humana (GET/POST /api/agent/approvals)",
                    "tool": tool_spec.name,
                });
                trace.push(AgentToolTraceEntry {
                    step,
                    server_id: srv_id,
                    tool_name: tool_spec.name.clone(),
                    openai_name: fn_name.clone(),
                    arguments: parsed_args,
                    status: "pending_approval".into(),
                    result: block_msg.clone(),
                });
                messages.push(ChatMessage::tool_result(&call_id, &fn_name, block_msg.to_string()));
                continue;
            }

            let out = invoke_registered_mcp_tool(state, &srv_id, &tool_spec.name, parsed_args.clone()).await;
            let (st, res_val) = match out {
                Ok(v) => ("ok".into(), v),
                Err(e) => ("error".into(), json!({ "error": e })),
            };
            trace.push(AgentToolTraceEntry {
                step,
                server_id: srv_id,
                tool_name: tool_spec.name,
                openai_name: fn_name.clone(),
                arguments: parsed_args,
                status: st,
                result: res_val.clone(),
            });
            messages.push(ChatMessage::tool_result(
                &call_id,
                &fn_name,
                serde_json::to_string(&res_val).unwrap_or_default(),
            ));
        }

        if step == max_steps && final_reply.is_empty() {
            final_reply = format!(
                "S'han executat {} passos d'eines MCP amb {}.",
                trace.len(),
                model_used
            );
        }
    }

    json!({
        "reply": final_reply,
        "mode": "llm_tool_loop",
        "provider_used": provider_used,
        "model": model_used,
        "steps": trace.len(),
        "tool_trace": trace,
        "pending_approvals": pending,
        "servers_consulted": servers.iter().map(|s| s.server_id.clone()).collect::<Vec<_>>(),
    })
}

pub(crate) async fn handle_agent_diagnose(State(state): State<ControllerAppState>) -> Json<Value> {
    let os_health = execute_os_mcp_tool(&state, "check_nodes_health", json!({}))
        .await
        .unwrap_or_else(|(_, e)| json!({ "error": e }));
    let metrics = execute_os_mcp_tool(&state, "cluster_metrics", json!({}))
        .await
        .unwrap_or_else(|(_, e)| json!({ "error": e }));
    let err_logs = execute_os_mcp_tool(&state, "query_cluster_logs", json!({ "level": "ERROR", "limit": 20 }))
        .await
        .unwrap_or_else(|(_, e)| json!({ "error": e }));
    let updates = execute_os_mcp_tool(&state, "check_module_updates", json!({}))
        .await
        .unwrap_or_else(|(_, e)| json!({ "error": e }));

    let servers = state.ai.registry.list_servers_raw().await;
    let mut module_checks = Vec::new();
    let mut findings = Vec::new();

    for srv in &servers {
        if srv.server_id == "bitxu-os-core" {
            continue;
        }
        let tool_name = srv
            .health_tool
            .clone()
            .or_else(|| srv.tools.first().map(|t| t.name.clone()))
            .unwrap_or_else(|| "health".into());
        match state
            .ai
            .registry
            .invoke_tool(&srv.server_id, &tool_name, json!({}), &state.http_client)
            .await
        {
            Ok(res) => {
                module_checks.push(json!({
                    "server_id": srv.server_id,
                    "namespace": srv.namespace,
                    "tool": tool_name,
                    "status": "ok",
                    "result": res,
                }));
                findings.push(json!({
                    "severity": "ok",
                    "scope": srv.server_id,
                    "message": format!("MCP '{}' operatiu via '{}'", srv.name, tool_name),
                }));
            }
            Err(err) => {
                module_checks.push(json!({
                    "server_id": srv.server_id,
                    "namespace": srv.namespace,
                    "tool": tool_name,
                    "status": "error",
                    "error": err,
                }));
                findings.push(json!({
                    "severity": "warn",
                    "scope": srv.server_id,
                    "message": format!("MCP '{}' no respon a '{}': {}", srv.name, tool_name, err),
                }));
            }
        }
    }

    let unhealthy_count = findings.iter().filter(|f| f["severity"] != "ok").count();
    let summary = format!(
        "Diagnòstic Agent Bitxu completat: {} servidors MCP revisats ({} alertes).",
        servers.len(),
        unhealthy_count
    );

    Json(json!({
        "status": if unhealthy_count == 0 { "healthy" } else { "degraded" },
        "summary": summary,
        "findings": findings,
        "module_mcps_checked": module_checks,
        "os_snapshot": {
            "nodes_health": os_health,
            "metrics": metrics,
            "recent_errors": err_logs,
            "updates": updates,
        }
    }))
}
