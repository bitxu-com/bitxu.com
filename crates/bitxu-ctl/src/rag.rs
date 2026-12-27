//! Cerca híbrida unificada: Llull (lèxic) + RAG semàntic amb NVIDIA BOLT local.
//!
//! Nomenclatura única d'índex: el mateix nom (`bitxu-global`, `bitxu-s3`, ...) s'usa
//! alhora a Llull (`/v1/{index}/*`), al magatzem vectorial (`rag_chunks.index`) i al
//! mirall local, de manera que cap consulta creua resultats entre índexs.

use crate::agent_infra::{self, GlobalIndexDoc};
use crate::ControllerAppState;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use bitxu_ai::gateway::{ChatCompletionRequest, ChatMessage};
use bitxu_core::module::BitxuModuleManifest;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const DEFAULT_SEARCH_INDEX: &str = "bitxu-global";
pub const CATALOG_META_INDEX: &str = "bitxu-catalog";
const RRF_K: f64 = 60.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexCatalogEntry {
    pub index: String,
    pub name: String,
    pub description: String,
    pub component_kind: String,
    pub component_id: String,
    #[serde(default)]
    pub module_id: Option<String>,
    #[serde(default)]
    pub node_id: Option<String>,
    #[serde(default = "default_scope_string")]
    pub scope: String,
    #[serde(default = "default_pipeline_string")]
    pub pipeline: String,
    #[serde(default = "default_true_flag")]
    pub auto_managed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn default_scope_string() -> String {
    "personal".to_string()
}
fn default_pipeline_string() -> String {
    "llull+bolt_rag".to_string()
}
fn default_true_flag() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct InitialCatalogDoc {
    pub id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RegisterIndexCatalogRequest {
    pub index: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub component_kind: Option<String>,
    #[serde(default)]
    pub component_id: Option<String>,
    #[serde(default)]
    pub module_id: Option<String>,
    #[serde(default)]
    pub node_id: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub initial_docs: Option<Vec<InitialCatalogDoc>>,
}

pub fn default_index_catalog() -> BTreeMap<String, IndexCatalogEntry> {
    let now = Utc::now();
    let mut map = BTreeMap::new();
    map.insert(
        DEFAULT_SEARCH_INDEX.to_string(),
        IndexCatalogEntry {
            index: DEFAULT_SEARCH_INDEX.to_string(),
            name: "Índex General Bitxu".to_string(),
            description: "Índex general unificat del Controlador (fitxers agèntics, memòria i documents transversals).".to_string(),
            component_kind: "system".to_string(),
            component_id: "bitxu-os-core".to_string(),
            module_id: None,
            node_id: None,
            scope: "personal".to_string(),
            pipeline: "llull+bolt_rag".to_string(),
            auto_managed: true,
            created_at: now,
            updated_at: now,
        },
    );
    map
}

pub fn default_index_string() -> String {
    DEFAULT_SEARCH_INDEX.to_string()
}

/// Normalitza un nom d'índex: minúscules `[a-z0-9-]`, màxim 63 caràcters.
pub fn sanitize_index_name(raw: Option<&str>) -> String {
    let clean = |s: &str| -> String {
        let mapped: String = s
            .trim()
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_lowercase() || c.is_ascii_digit() { c } else { '-' })
            .collect();
        let parts: Vec<&str> = mapped.split('-').filter(|p| !p.is_empty()).collect();
        let joined = parts.join("-");
        joined.chars().take(63).collect::<String>().trim_matches('-').to_string()
    };
    if let Some(r) = raw {
        let c = clean(r);
        if !c.is_empty() {
            return c;
        }
    }
    for key in ["BITXU_SEARCH_INDEX", "BITXU_LLULL_INDEX"] {
        if let Ok(v) = std::env::var(key) {
            let c = clean(&v);
            if !c.is_empty() {
                return c;
            }
        }
    }
    DEFAULT_SEARCH_INDEX.to_string()
}

pub fn composite_doc_key(index: &str, doc_id: &str) -> String {
    format!("{index}::{doc_id}")
}

pub fn chunk_text(title: &str, content: &str, max_chars: usize, overlap: usize) -> Vec<String> {
    let t = title.trim();
    let body = content.trim();
    let full = if t.is_empty() || body.contains(t) {
        body.to_string()
    } else {
        format!("{t}\n{body}")
    };
    let chars: Vec<char> = full.chars().collect();
    if chars.len() <= max_chars {
        return if full.is_empty() { Vec::new() } else { vec![full] };
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let mut end = (start + max_chars).min(chars.len());
        if end < chars.len() {
            if let Some(p) = (start + max_chars / 2..end)
                .rev()
                .find(|&i| chars[i] == '\n' || chars[i] == ' ')
            {
                end = p + 1;
            }
        }
        let piece: String = chars[start..end].iter().collect();
        let piece = piece.trim().to_string();
        if !piece.is_empty() {
            out.push(piece);
        }
        if end >= chars.len() {
            break;
        }
        start = end.saturating_sub(overlap).max(start + 1);
    }
    out
}

pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagChunkRecord {
    pub chunk_id: String,
    pub index: String,
    pub doc_id: String,
    pub chunk_index: usize,
    pub title: String,
    pub content: String,
    pub module_id: String,
    pub kind: String,
    pub scope: String,
    #[serde(default)]
    pub zone: String,
    #[serde(default)]
    pub path: String,
    pub embedding: Vec<f32>,
    pub embed_model: String,
    pub embed_backend: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct RagQueryRequest {
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub index: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub module_id: Option<String>,
    #[serde(default)]
    pub top_k: Option<usize>,
    #[serde(default)]
    pub mode: Option<String>,
}

pub async fn upsert_document_rag(
    state: &ControllerAppState,
    doc: &GlobalIndexDoc,
) -> (usize, String, String) {
    let chunks = chunk_text(&doc.title, &doc.content, 600, 100);
    {
        let mut g = state.agent_infra.inner.write().await;
        g.rag_chunks
            .retain(|_, c| !(c.index == doc.index && c.doc_id == doc.id));
    }
    if chunks.is_empty() {
        let model = state.ai.gateway.resolve_bolt_embed_model(None);
        return (0, model, "nvidia_bolt_local_fallback".into());
    }
    let emb = state.ai.gateway.embed_texts_bolt(&chunks, None).await;
    let now = Utc::now();
    let mut g = state.agent_infra.inner.write().await;
    for (i, (text, vec)) in chunks.iter().zip(emb.vectors.iter()).enumerate() {
        let chunk_id = format!("{}::{}#c{}", doc.index, doc.id, i);
        g.rag_chunks.insert(
            chunk_id.clone(),
            RagChunkRecord {
                chunk_id,
                index: doc.index.clone(),
                doc_id: doc.id.clone(),
                chunk_index: i,
                title: doc.title.clone(),
                content: text.clone(),
                module_id: doc.module_id.clone(),
                kind: doc.kind.clone(),
                scope: doc.scope.clone(),
                zone: doc.zone.clone(),
                path: doc.path.clone(),
                embedding: vec.clone(),
                embed_model: emb.model.clone(),
                embed_backend: emb.backend.clone(),
                updated_at: now,
            },
        );
    }
    (chunks.len(), emb.model, emb.backend)
}

pub async fn delete_document_rag(state: &ControllerAppState, index: &str, doc_id: &str) -> usize {
    let mut g = state.agent_infra.inner.write().await;
    let before = g.rag_chunks.len();
    g.rag_chunks
        .retain(|_, c| !(c.index == index && c.doc_id == doc_id));
    before - g.rag_chunks.len()
}

fn snippet_of(text: &str) -> String {
    text.chars().take(240).collect()
}

pub async fn semantic_search_index(
    state: &ControllerAppState,
    index: &str,
    query: &str,
    scope: Option<&str>,
    module_id: Option<&str>,
    limit: usize,
) -> Value {
    let q = query.trim();
    if q.is_empty() {
        return json!({ "hits": [] });
    }
    let emb = state
        .ai
        .gateway
        .embed_texts_bolt(&[q.to_string()], None)
        .await;
    let qv = emb.vectors.first().cloned().unwrap_or_default();
    let scope_norm = scope
        .filter(|s| !s.trim().is_empty())
        .map(agent_infra::sanitize_scope);
    let mod_norm = module_id
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_ascii_lowercase());

    let g = state.agent_infra.inner.read().await;
    let mut best: BTreeMap<String, (f32, &RagChunkRecord)> = BTreeMap::new();
    for c in g.rag_chunks.values().filter(|c| c.index == index) {
        if scope_norm.as_deref().is_some_and(|sc| c.scope != sc) {
            continue;
        }
        if mod_norm
            .as_deref()
            .is_some_and(|m| !c.module_id.eq_ignore_ascii_case(m))
        {
            continue;
        }
        let s = cosine_similarity(&qv, &c.embedding);
        if s < 0.05 {
            continue;
        }
        let e = best.entry(c.doc_id.clone()).or_insert((s, c));
        if s > e.0 {
            *e = (s, c);
        }
    }
    let mut ranked: Vec<(f32, &RagChunkRecord)> = best.into_values().collect();
    ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let hits: Vec<Value> = ranked
        .into_iter()
        .take(limit.clamp(1, 50))
        .map(|(s, c)| {
            json!({
                "id": c.doc_id,
                "index": c.index,
                "score": s,
                "semantic_score": s,
                "chunk_id": c.chunk_id,
                "snippet": snippet_of(&c.content),
                "fields": {
                    "title": c.title,
                    "content": c.content,
                    "module_id": c.module_id,
                    "kind": c.kind,
                    "scope": c.scope,
                    "zone": c.zone,
                    "path": c.path,
                    "index": c.index,
                }
            })
        })
        .collect();
    json!({ "hits": hits, "embed_backend": emb.backend, "embed_model": emb.model })
}

pub fn fuse_hybrid_rrf(
    index: &str,
    lexical_hits: Vec<Value>,
    semantic_hits: Vec<Value>,
    limit: usize,
) -> Vec<Value> {
    struct Acc {
        id: String,
        lex_rank: Option<usize>,
        sem_rank: Option<usize>,
        lex_score: f64,
        sem_score: f64,
        fields: Value,
        snippet: Option<String>,
        chunk_id: Option<String>,
    }
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Acc> = BTreeMap::new();
    for (i, h) in lexical_hits.iter().enumerate() {
        let id = h["id"].as_str().unwrap_or_default().to_string();
        if id.is_empty() {
            continue;
        }
        order.push(id.clone());
        map.insert(
            id.clone(),
            Acc {
                id,
                lex_rank: Some(i),
                sem_rank: None,
                lex_score: h["score"].as_f64().unwrap_or(0.0),
                sem_score: 0.0,
                fields: h.get("fields").cloned().unwrap_or(Value::Null),
                snippet: None,
                chunk_id: None,
            },
        );
    }
    for (i, h) in semantic_hits.iter().enumerate() {
        let id = h["id"].as_str().unwrap_or_default().to_string();
        if id.is_empty() {
            continue;
        }
        let sem_score = h["semantic_score"].as_f64().or(h["score"].as_f64()).unwrap_or(0.0);
        let snippet = h["snippet"].as_str().map(str::to_string);
        let chunk_id = h["chunk_id"].as_str().map(str::to_string);
        if let Some(a) = map.get_mut(&id) {
            a.sem_rank = Some(i);
            a.sem_score = sem_score;
            a.snippet = snippet;
            a.chunk_id = chunk_id;
        } else {
            order.push(id.clone());
            map.insert(
                id.clone(),
                Acc {
                    id,
                    lex_rank: None,
                    sem_rank: Some(i),
                    lex_score: 0.0,
                    sem_score,
                    fields: h.get("fields").cloned().unwrap_or(Value::Null),
                    snippet,
                    chunk_id,
                },
            );
        }
    }
    let mut scored: Vec<(f64, Value)> = Vec::new();
    for id in order {
        let Some(a) = map.get(&id) else { continue };
        let mut rrf = 0.0;
        let mut matched = Vec::new();
        if let Some(r) = a.lex_rank {
            rrf += 1.1 / (RRF_K + r as f64 + 1.0);
            matched.push("llull");
        }
        if let Some(r) = a.sem_rank {
            rrf += 1.0 / (RRF_K + r as f64 + 1.0);
            matched.push("bolt_rag");
        }
        scored.push((
            rrf,
            json!({
                "id": a.id,
                "index": index,
                "score": rrf,
                "lexical_score": a.lex_score,
                "semantic_score": a.sem_score,
                "matched_by": matched,
                "snippet": a.snippet,
                "chunk_id": a.chunk_id,
                "fields": a.fields,
            }),
        ));
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored
        .into_iter()
        .take(limit.clamp(1, 50))
        .map(|(_, v)| v)
        .collect()
}

pub async fn rag_query_with_bolt(state: &ControllerAppState, req: RagQueryRequest) -> Value {
    let index = sanitize_index_name(req.index.as_deref());
    let mode = req.mode.clone().unwrap_or_else(|| "hybrid".into());
    let top_k = req.top_k.unwrap_or(5).clamp(1, 20);
    let res = agent_infra::search_unified_internal(
        state,
        &req.question,
        Some(&index),
        Some(&mode),
        req.scope.as_deref(),
        req.module_id.as_deref(),
        top_k,
    )
    .await;
    let hits: Vec<Value> = res["hits"].as_array().cloned().unwrap_or_default();
    let citations: Vec<Value> = hits
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let text = h["snippet"]
                .as_str()
                .map(str::to_string)
                .or_else(|| h["fields"]["content"].as_str().map(snippet_of))
                .unwrap_or_default();
            json!({
                "ref": i + 1,
                "id": h["id"],
                "title": h["fields"]["title"],
                "module_id": h["fields"]["module_id"],
                "snippet": text,
                "score": h["score"],
                "matched_by": h["matched_by"],
            })
        })
        .collect();

    let context: String = citations
        .iter()
        .map(|c| {
            format!(
                "[{}] {} — {}",
                c["ref"],
                c["title"].as_str().unwrap_or(""),
                c["snippet"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let chat_req = ChatCompletionRequest {
        model: None,
        messages: vec![
            ChatMessage::system(
                "Ets l'Agent Sobirà de Bitxu. Respon en català, de forma concisa, \
                 basant-te NOMÉS en les fonts numerades i citant-les amb [n]. \
                 Si no hi ha prou informació, digues-ho.",
            ),
            ChatMessage::user(format!("Fonts:\n{context}\n\nPregunta: {}", req.question)),
        ],
        tools: None,
        tool_choice: None,
        max_tokens: Some(512),
        temperature: Some(0.2),
    };

    let (answer, provider_id, model) = match state.ai.gateway.complete_chat_bolt_only(&chat_req).await
    {
        Ok(rep) => (rep.content, rep.provider_id, rep.model),
        Err(_) => {
            let body = if citations.is_empty() {
                "No he trobat cap font rellevant a l'índex.".to_string()
            } else {
                let lines: Vec<String> = citations
                    .iter()
                    .map(|c| {
                        format!(
                            "- {} [{}]",
                            c["snippet"].as_str().unwrap_or(""),
                            c["ref"]
                        )
                    })
                    .collect();
                format!("Resum extractiu de les fonts trobades:\n{}", lines.join("\n"))
            };
            (
                body,
                "nvidia-bolt-local-fallback".to_string(),
                "nemotron-3.5-bolt:e4b".to_string(),
            )
        }
    };

    json!({
        "question": req.question,
        "index": index,
        "mode": mode,
        "answer": answer,
        "bolt_only": true,
        "provider_id": provider_id,
        "model": model,
        "citations": citations,
        "lexical_engine": res["engine"],
        "lexical_hits": res["lexical_hits_count"],
        "semantic_hits": res["semantic_hits_count"],
    })
}

pub async fn register_index_catalog_entry(
    state: &ControllerAppState,
    req: RegisterIndexCatalogRequest,
) -> Value {
    let idx = sanitize_index_name(Some(&req.index));
    let now = Utc::now();
    let component_kind = req
        .component_kind
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "custom".to_string());
    let component_id = req
        .component_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| idx.clone());
    let scope = agent_infra::sanitize_scope(req.scope.as_deref().unwrap_or("personal"));
    let name = if req.name.trim().is_empty() {
        idx.clone()
    } else {
        req.name.trim().to_string()
    };
    let description = req.description.trim().to_string();

    let entry = {
        let mut g = state.agent_infra.inner.write().await;
        let created_at = g
            .index_catalog
            .get(&idx)
            .map(|prev| prev.created_at)
            .unwrap_or(now);
        let rec = IndexCatalogEntry {
            index: idx.clone(),
            name: name.clone(),
            description: description.clone(),
            component_kind: component_kind.clone(),
            component_id: component_id.clone(),
            module_id: req
                .module_id
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            node_id: req
                .node_id
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            scope: scope.clone(),
            pipeline: "llull+bolt_rag".to_string(),
            auto_managed: true,
            created_at,
            updated_at: now,
        };
        g.index_catalog.insert(idx.clone(), rec.clone());
        rec
    };

    if idx != CATALOG_META_INDEX {
        let meta_doc = GlobalIndexDoc {
            id: format!("catalog:{idx}"),
            index: CATALOG_META_INDEX.to_string(),
            title: format!("{name} ({idx})"),
            content: format!(
                "Índex {idx} — {name} [{component_kind} / {component_id}]: {description}"
            ),
            module_id: entry
                .module_id
                .clone()
                .unwrap_or_else(|| "bitxu-os-core".to_string()),
            kind: "index_catalog_entry".to_string(),
            scope: scope.clone(),
            zone: String::new(),
            path: idx.clone(),
            updated_at: now,
        };
        let _ = agent_infra::index_global_doc_internal(state, meta_doc).await;
    }

    let mut initial_docs_indexed = 0usize;
    if let Some(docs) = req.initial_docs {
        for d in docs {
            if d.id.trim().is_empty() {
                continue;
            }
            let gdoc = GlobalIndexDoc {
                id: d.id.trim().to_string(),
                index: idx.clone(),
                title: d.title,
                content: d.content,
                module_id: entry
                    .module_id
                    .clone()
                    .unwrap_or_else(|| component_id.clone()),
                kind: d.kind.unwrap_or_else(|| "document".to_string()),
                scope: agent_infra::sanitize_scope(d.scope.as_deref().unwrap_or(&scope)),
                zone: String::new(),
                path: d.path.unwrap_or_default(),
                updated_at: Utc::now(),
            };
            let _ = agent_infra::index_global_doc_internal(state, gdoc).await;
            initial_docs_indexed += 1;
        }
    }

    json!({
        "ok": true,
        "entry": entry,
        "initial_docs_indexed": initial_docs_indexed,
    })
}

pub async fn register_module_in_catalog(
    state: &ControllerAppState,
    manifest: &BitxuModuleManifest,
    target_node_id: &str,
) -> Value {
    let idx = sanitize_index_name(Some(&format!("bitxu-{}", manifest.id)));
    let cat_suffix = manifest
        .category
        .as_ref()
        .map(|c| format!(" Categoria: {c:?}."))
        .unwrap_or_default();
    let desc_raw = manifest.description.as_deref().unwrap_or("").trim();
    let description = format!(
        "{} (namespace '{}', v{}).{}",
        if desc_raw.is_empty() { manifest.name.as_str() } else { desc_raw },
        manifest.namespace,
        manifest.version,
        cat_suffix
    );
    let res = register_index_catalog_entry(
        state,
        RegisterIndexCatalogRequest {
            index: idx.clone(),
            name: manifest.name.clone(),
            description,
            component_kind: Some("module".to_string()),
            component_id: Some(manifest.id.clone()),
            module_id: Some(manifest.id.clone()),
            node_id: Some(target_node_id.to_string()),
            scope: Some("personal".to_string()),
            initial_docs: Some(vec![InitialCatalogDoc {
                id: format!("module:{}:manifest", manifest.id),
                title: manifest.name.clone(),
                content: format!(
                    "{} ({}) — {}",
                    manifest.name,
                    manifest.version,
                    if desc_raw.is_empty() { manifest.name.as_str() } else { desc_raw }
                ),
                kind: Some("module_overview".to_string()),
                path: Some(manifest.namespace.clone()),
                scope: Some("personal".to_string()),
            }]),
        },
    )
    .await;

    if manifest.id == "s3" {
        if let Ok(s3_url) = std::env::var("BITXU_S3_AGENT_URL") {
            let trimmed = s3_url.trim().trim_end_matches('/');
            if !trimmed.is_empty() {
                let _ = state
                    .http_client
                    .post(format!("{trimmed}/api/index/reindex"))
                    .timeout(std::time::Duration::from_secs(3))
                    .send()
                    .await;
            }
        }
    }

    res
}

pub async fn unregister_and_purge_index(
    state: &ControllerAppState,
    raw_index: &str,
    purge: bool,
) -> Value {
    let idx = sanitize_index_name(Some(raw_index));
    if idx == DEFAULT_SEARCH_INDEX || idx == CATALOG_META_INDEX {
        return json!({
            "ok": false,
            "index": idx,
            "error": "No es pot eliminar un índex del sistema protegit"
        });
    }

    let removed_entry = state.agent_infra.inner.write().await.index_catalog.remove(&idx);
    let mut purged_docs = 0usize;
    let mut purged_llull_docs = 0usize;
    let mut purged_rag_chunks = 0usize;

    if purge {
        let doc_ids: BTreeSet<String> = {
            let g = state.agent_infra.inner.read().await;
            let mut ids: BTreeSet<String> = g
                .global_index
                .values()
                .filter(|d| d.index == idx)
                .map(|d| d.id.clone())
                .collect();
            for c in g.rag_chunks.values().filter(|c| c.index == idx) {
                ids.insert(c.doc_id.clone());
            }
            ids
        };
        for doc_id in doc_ids {
            let r = agent_infra::delete_global_doc_internal(state, Some(&idx), &doc_id).await;
            purged_docs += 1;
            if r["pushed_to_llull"].as_bool() == Some(true) {
                purged_llull_docs += 1;
            }
            purged_rag_chunks += r["rag_chunks_deleted"].as_u64().unwrap_or(0) as usize;
        }
        // Safety sweep for any orphan chunk in this index
        let mut g = state.agent_infra.inner.write().await;
        let before = g.rag_chunks.len();
        g.rag_chunks.retain(|_, c| c.index != idx);
        purged_rag_chunks += before - g.rag_chunks.len();
        g.global_index.retain(|_, d| d.index != idx);
    }

    let _ = agent_infra::delete_global_doc_internal(
        state,
        Some(CATALOG_META_INDEX),
        &format!("catalog:{idx}"),
    )
    .await;

    json!({
        "ok": true,
        "index": idx,
        "removed_from_catalog": removed_entry.is_some(),
        "purged": purge,
        "purged_docs": purged_docs,
        "purged_llull_docs": purged_llull_docs,
        "purged_rag_chunks": purged_rag_chunks,
    })
}

pub async fn unregister_and_purge_module_indices(
    state: &ControllerAppState,
    module_id: &str,
) -> Vec<Value> {
    let default_mod_idx = sanitize_index_name(Some(&format!("bitxu-{module_id}")));
    let mut to_remove: BTreeSet<String> = {
        let g = state.agent_infra.inner.read().await;
        g.index_catalog
            .values()
            .filter(|e| e.module_id.as_deref() == Some(module_id) || e.index == default_mod_idx)
            .map(|e| e.index.clone())
            .collect()
    };
    if default_mod_idx != DEFAULT_SEARCH_INDEX && default_mod_idx != CATALOG_META_INDEX {
        let has_docs = {
            let g = state.agent_infra.inner.read().await;
            g.global_index.values().any(|d| d.index == default_mod_idx)
                || g.rag_chunks.values().any(|c| c.index == default_mod_idx)
        };
        if has_docs {
            to_remove.insert(default_mod_idx);
        }
    }
    let mut out = Vec::new();
    for idx in to_remove {
        out.push(unregister_and_purge_index(state, &idx, true).await);
    }
    out
}

pub async fn unregister_and_purge_node_indices(
    state: &ControllerAppState,
    node_id: &str,
) -> Vec<Value> {
    let to_remove: Vec<String> = {
        let g = state.agent_infra.inner.read().await;
        g.index_catalog
            .values()
            .filter(|e| e.node_id.as_deref() == Some(node_id))
            .map(|e| e.index.clone())
            .collect()
    };
    let mut out = Vec::new();
    for idx in to_remove {
        out.push(unregister_and_purge_index(state, &idx, true).await);
    }
    out
}

async fn fetch_llull_index_counts(state: &ControllerAppState) -> BTreeMap<String, i64> {
    let mut counts = BTreeMap::new();
    if let Some((base, _idx, tok)) = agent_infra::resolve_llull_target(state).await {
        let mut req = state.http_client.get(format!("{base}/v1/indices"));
        if let Some(t) = tok {
            req = req.bearer_auth(t);
        }
        if let Ok(resp) = req.send().await {
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(obj) = val["indices"].as_object() {
                    for (name, info) in obj {
                        if let Some(docs) = info["docs"].as_i64() {
                            counts.insert(name.clone(), docs);
                        }
                    }
                }
            }
        }
    }
    counts
}

pub async fn build_index_catalog(
    state: &ControllerAppState,
    component_kind: Option<&str>,
    module_id: Option<&str>,
    q: Option<&str>,
) -> Value {
    #[derive(Default)]
    struct Vol {
        llull_docs: Option<i64>,
        local_docs: usize,
        rag_docs: BTreeSet<String>,
        rag_chunks: usize,
        doc_bytes: usize,
        rag_bytes: usize,
        last_indexed_at: Option<DateTime<Utc>>,
    }
    let llull_counts = fetch_llull_index_counts(state).await;
    let mut vols: BTreeMap<String, Vol> = BTreeMap::new();
    for (name, docs) in llull_counts {
        vols.entry(name).or_default().llull_docs = Some(docs);
    }

    let catalog_snap: BTreeMap<String, IndexCatalogEntry> = {
        let g = state.agent_infra.inner.read().await;
        for d in g.global_index.values() {
            let v = vols.entry(d.index.clone()).or_default();
            v.local_docs += 1;
            v.doc_bytes += d.title.len() + d.content.len();
            if v.last_indexed_at.is_none_or(|prev| d.updated_at > prev) {
                v.last_indexed_at = Some(d.updated_at);
            }
        }
        for c in g.rag_chunks.values() {
            let v = vols.entry(c.index.clone()).or_default();
            v.rag_docs.insert(c.doc_id.clone());
            v.rag_chunks += 1;
            v.rag_bytes += c.content.len();
            if v.last_indexed_at.is_none_or(|prev| c.updated_at > prev) {
                v.last_indexed_at = Some(c.updated_at);
            }
        }
        g.index_catalog.clone()
    };

    let mut all_names: BTreeSet<String> = catalog_snap.keys().cloned().collect();
    for (name, v) in &vols {
        let docs = (v.llull_docs.unwrap_or(0).max(0) as usize)
            .max(v.local_docs)
            .max(v.rag_docs.len());
        if docs > 0 && name != CATALOG_META_INDEX {
            all_names.insert(name.clone());
        }
    }

    let kind_filter = component_kind
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    let mod_filter = module_id
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    let q_filter = q
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    let mut entries = Vec::new();
    let mut total_documents = 0usize;
    let mut total_rag_chunks = 0usize;
    let mut total_bytes = 0usize;

    for name in all_names {
        let v = vols.remove(&name).unwrap_or_default();
        let rag_docs_n = v.rag_docs.len();
        let llull_n = v.llull_docs.unwrap_or(0).max(0) as usize;
        let documents_indexed = llull_n.max(v.local_docs).max(rag_docs_n);
        let bytes = if v.doc_bytes > 0 { v.doc_bytes } else { v.rag_bytes };

        let (entry_name, description, c_kind, c_id, m_id, n_id, scope, pipeline, status, auto_managed, created_at, updated_at) =
            if let Some(meta) = catalog_snap.get(&name) {
                (
                    meta.name.clone(),
                    meta.description.clone(),
                    meta.component_kind.clone(),
                    meta.component_id.clone(),
                    meta.module_id.clone(),
                    meta.node_id.clone(),
                    meta.scope.clone(),
                    meta.pipeline.clone(),
                    "active".to_string(),
                    meta.auto_managed,
                    Some(meta.created_at),
                    Some(meta.updated_at),
                )
            } else {
                (
                    name.clone(),
                    "Índex descobert automàticament al pipeline Llull/RAG.".to_string(),
                    "discovered".to_string(),
                    name.clone(),
                    None,
                    None,
                    "personal".to_string(),
                    "llull+bolt_rag".to_string(),
                    "discovered".to_string(),
                    false,
                    None,
                    v.last_indexed_at,
                )
            };

        if let Some(ref kf) = kind_filter {
            if c_kind.to_ascii_lowercase() != *kf {
                continue;
            }
        }
        if let Some(ref mf) = mod_filter {
            if m_id.as_deref().map(|s| s.to_ascii_lowercase()).as_deref() != Some(mf.as_str()) {
                continue;
            }
        }
        if let Some(ref qf) = q_filter {
            let hay = format!("{name} {entry_name} {description} {c_id}").to_ascii_lowercase();
            if !hay.contains(qf) {
                continue;
            }
        }

        total_documents += documents_indexed;
        total_rag_chunks += v.rag_chunks;
        total_bytes += bytes;

        entries.push(json!({
            "index": name,
            "name": entry_name,
            "description": description,
            "component_kind": c_kind,
            "component_id": c_id,
            "module_id": m_id,
            "node_id": n_id,
            "scope": scope,
            "pipeline": pipeline,
            "status": status,
            "auto_managed": auto_managed,
            "documents_indexed": documents_indexed,
            "llull_docs": v.llull_docs,
            "local_docs": v.local_docs,
            "rag_docs": rag_docs_n,
            "rag_chunks": v.rag_chunks,
            "total_bytes": bytes,
            "last_indexed_at": v.last_indexed_at,
            "created_at": created_at,
            "updated_at": updated_at,
        }));
    }

    json!({
        "default_index": sanitize_index_name(None),
        "catalog_meta_index": CATALOG_META_INDEX,
        "pipeline": "llull+bolt_rag",
        "bolt_only": true,
        "total_indices": entries.len(),
        "total_documents": total_documents,
        "total_rag_chunks": total_rag_chunks,
        "total_bytes": total_bytes,
        "indices": entries,
    })
}

pub async fn get_index_catalog_entry_detail(
    state: &ControllerAppState,
    raw_index: &str,
) -> Option<Value> {
    let idx = sanitize_index_name(Some(raw_index));
    let catalog = build_index_catalog(state, None, None, None).await;
    let mut entry = catalog["indices"]
        .as_array()?
        .iter()
        .find(|e| e["index"].as_str() == Some(idx.as_str()))
        .cloned()?;

    let sample_docs: Vec<Value> = {
        let g = state.agent_infra.inner.read().await;
        g.global_index
            .values()
            .filter(|d| d.index == idx)
            .take(10)
            .map(|d| {
                json!({
                    "id": d.id,
                    "title": d.title,
                    "kind": d.kind,
                    "scope": d.scope,
                })
            })
            .collect()
    };
    entry["sample_docs"] = Value::Array(sample_docs);
    Some(entry)
}

pub async fn list_unified_indices(state: &ControllerAppState) -> Value {
    let catalog = build_index_catalog(state, None, None, None).await;
    json!({
        "default_index": catalog["default_index"],
        "indices": catalog["indices"],
    })
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct CatalogFilterQuery {
    #[serde(default)]
    component_kind: Option<String>,
    #[serde(default)]
    module_id: Option<String>,
    #[serde(default)]
    q: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct DeleteCatalogQuery {
    #[serde(default = "default_true_flag")]
    purge: bool,
}

pub(crate) async fn handle_get_index_catalog(
    State(state): State<ControllerAppState>,
    Query(q): Query<CatalogFilterQuery>,
) -> Json<Value> {
    Json(
        build_index_catalog(
            &state,
            q.component_kind.as_deref(),
            q.module_id.as_deref(),
            q.q.as_deref(),
        )
        .await,
    )
}

pub(crate) async fn handle_get_index_catalog_entry(
    State(state): State<ControllerAppState>,
    Path(index): Path<String>,
) -> Response {
    match get_index_catalog_entry_detail(&state, &index).await {
        Some(entry) => (StatusCode::OK, Json(entry)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Índex '{index}' no trobat al catàleg") })),
        )
            .into_response(),
    }
}

pub(crate) async fn handle_register_index_catalog(
    State(state): State<ControllerAppState>,
    Json(body): Json<RegisterIndexCatalogRequest>,
) -> Response {
    if body.index.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar 'index'" })),
        )
            .into_response();
    }
    let res = register_index_catalog_entry(&state, body).await;
    (StatusCode::CREATED, Json(res)).into_response()
}

pub(crate) async fn handle_delete_index_catalog(
    State(state): State<ControllerAppState>,
    Path(index): Path<String>,
    Query(q): Query<DeleteCatalogQuery>,
) -> Response {
    let res = unregister_and_purge_index(&state, &index, q.purge).await;
    if res["ok"].as_bool() == Some(true) {
        (StatusCode::OK, Json(res)).into_response()
    } else {
        (StatusCode::CONFLICT, Json(res)).into_response()
    }
}

pub async fn reindex_rag_from_docs(state: &ControllerAppState, index_filter: Option<&str>) -> Value {
    let filter = index_filter
        .filter(|s| !s.trim().is_empty())
        .map(|s| sanitize_index_name(Some(s)));
    let docs: Vec<GlobalIndexDoc> = {
        let g = state.agent_infra.inner.read().await;
        g.global_index
            .values()
            .filter(|d| filter.as_deref().is_none_or(|f| d.index == f))
            .cloned()
            .collect()
    };
    let mut chunks = 0usize;
    for d in &docs {
        chunks += upsert_document_rag(state, d).await.0;
    }
    json!({ "ok": true, "index": filter, "documents": docs.len(), "chunks": chunks, "bolt_only": true })
}

pub(crate) async fn handle_list_search_indices(State(state): State<ControllerAppState>) -> Json<Value> {
    Json(list_unified_indices(&state).await)
}

pub(crate) async fn handle_rag_status(State(state): State<ControllerAppState>) -> Json<Value> {
    let (chunks, docs, models) = {
        let g = state.agent_infra.inner.read().await;
        let docs: BTreeSet<String> = g
            .rag_chunks
            .values()
            .map(|c| format!("{}::{}", c.index, c.doc_id))
            .collect();
        let models: BTreeSet<String> = g.rag_chunks.values().map(|c| c.embed_model.clone()).collect();
        (g.rag_chunks.len(), docs.len(), models)
    };
    let bolt = state.ai.gateway.select_bolt_provider().await;
    Json(json!({
        "bolt_only": true,
        "bolt_provider": bolt.as_ref().map(|p| p.id.clone()),
        "bolt_model": bolt.as_ref().map(|p| p.model.clone()),
        "embed_model": state.ai.gateway.resolve_bolt_embed_model(None),
        "embed_models_in_store": models,
        "rag_chunks": chunks,
        "rag_docs": docs,
        "vector_store": "pgvector",
        "default_index": sanitize_index_name(None),
    }))
}

pub(crate) async fn handle_rag_query(
    State(state): State<ControllerAppState>,
    Json(req): Json<RagQueryRequest>,
) -> Response {
    if req.question.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar 'question'" })),
        )
            .into_response();
    }
    (StatusCode::OK, Json(rag_query_with_bolt(&state, req).await)).into_response()
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct RagReindexBody {
    #[serde(default)]
    index: Option<String>,
}

pub(crate) async fn handle_rag_reindex(
    State(state): State<ControllerAppState>,
    body: Option<Json<RagReindexBody>>,
) -> Json<Value> {
    let idx = body.and_then(|b| b.0.index);
    Json(reindex_rag_from_docs(&state, idx.as_deref()).await)
}
