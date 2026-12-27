//! Cerca híbrida unificada: Llull (lèxic) + RAG semàntic amb NVIDIA BOLT local.
//!
//! Nomenclatura única d'índex: el mateix nom (`bitxu-global`, `bitxu-s3`, ...) s'usa
//! alhora a Llull (`/v1/{index}/*`), al magatzem vectorial (`rag_chunks.index`) i al
//! mirall local, de manera que cap consulta creua resultats entre índexs.

use crate::agent_infra::{self, GlobalIndexDoc};
use crate::ControllerAppState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use bitxu_ai::gateway::{ChatCompletionRequest, ChatMessage};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const DEFAULT_SEARCH_INDEX: &str = "bitxu-global";
const RRF_K: f64 = 60.0;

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

pub async fn list_unified_indices(state: &ControllerAppState) -> Value {
    #[derive(Default)]
    struct Row {
        llull_docs: Option<i64>,
        local_docs: usize,
        rag_docs: BTreeSet<String>,
        rag_chunks: usize,
    }
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    if let Some((base, _idx, tok)) = agent_infra::resolve_llull_target(state).await {
        let mut req = state.http_client.get(format!("{base}/v1/indices"));
        if let Some(t) = tok {
            req = req.bearer_auth(t);
        }
        if let Ok(resp) = req.send().await {
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(obj) = val["indices"].as_object() {
                    for (name, info) in obj {
                        rows.entry(name.clone()).or_default().llull_docs = info["docs"].as_i64();
                    }
                }
            }
        }
    }
    {
        let g = state.agent_infra.inner.read().await;
        for d in g.global_index.values() {
            rows.entry(d.index.clone()).or_default().local_docs += 1;
        }
        for c in g.rag_chunks.values() {
            let r = rows.entry(c.index.clone()).or_default();
            r.rag_docs.insert(c.doc_id.clone());
            r.rag_chunks += 1;
        }
    }
    let indices: Vec<Value> = rows
        .into_iter()
        .map(|(name, r)| {
            json!({
                "index": name,
                "llull_docs": r.llull_docs,
                "local_docs": r.local_docs,
                "rag_docs": r.rag_docs.len(),
                "rag_chunks": r.rag_chunks,
            })
        })
        .collect();
    json!({ "default_index": sanitize_index_name(None), "indices": indices })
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
