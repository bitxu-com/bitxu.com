use crate::InstalledModuleRecord;
use bitxu_core::inventory::ClusterInventory;
use bitxu_core::module::{
    evaluate_hardware_gate, BitxuModuleManifest, HardwareGateDecision, ModulePodSpec, SemVer,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct VersionAvailability {
    pub version: String,
    pub hardware_gate_allowed: bool,
    pub blocked_reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModuleUpdateReport {
    pub module_id: String,
    pub name: String,
    pub namespace: String,
    pub current_version: String,
    pub latest_version: String,
    pub best_compatible_version: Option<String>,
    pub update_available: bool,
    pub can_apply_update: bool,
    pub hardware_gate_allowed: bool,
    pub blocked_reasons: Vec<String>,
    pub target_node_id: String,
    pub changelog_url: String,
    pub changelog_excerpt: Option<String>,
    pub pods: Vec<ModulePodSpec>,
    pub checked_source: String,
    pub available_versions: Vec<VersionAvailability>,
}

#[derive(Debug, Deserialize)]
struct RepoIndex {
    versions: BTreeMap<String, RepoVersionEntry>,
}

#[derive(Debug, Deserialize)]
struct RepoVersionEntry {
    manifest: String,
}

fn resolve_local_module_dir(module_id: &str) -> Option<PathBuf> {
    let candidates = [
        env::var("BITXU_CATALOG_DIR")
            .ok()
            .map(|s| PathBuf::from(s.trim()).join(module_id)),
        Some(Path::new("dev/mock-module-repo").join(module_id)),
        Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../dev/mock-module-repo")
                .join(module_id),
        ),
    ];
    candidates.into_iter().flatten().find(|p| p.is_dir())
}

async fn load_versions_from_http(
    http: &reqwest::Client,
    repo_url: &str,
) -> Option<(Vec<BitxuModuleManifest>, Option<String>)> {
    let base = repo_url.trim_end_matches('/');
    if !base.starts_with("http://") && !base.starts_with("https://") {
        return None;
    }
    let idx_url = format!("{base}/index.json");
    let resp = http
        .get(&idx_url)
        .timeout(Duration::from_millis(1500))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let idx = resp.json::<RepoIndex>().await.ok()?;
    let mut manifests = Vec::new();
    for entry in idx.versions.values() {
        let m_url = format!("{base}/{}", entry.manifest.trim_start_matches('/'));
        if let Ok(m_resp) = http
            .get(&m_url)
            .timeout(Duration::from_millis(1500))
            .send()
            .await
        {
            if m_resp.status().is_success() {
                if let Ok(m) = m_resp.json::<BitxuModuleManifest>().await {
                    manifests.push(m);
                }
            }
        }
    }
    let changelog = http
        .get(format!("{base}/CHANGELOG.md"))
        .timeout(Duration::from_millis(1200))
        .send()
        .await
        .ok()
        .filter(|r| r.status().is_success());
    let changelog_txt = match changelog {
        Some(r) => r.text().await.ok(),
        None => None,
    };
    Some((manifests, changelog_txt))
}

fn load_versions_from_local_repo(module_id: &str) -> Option<(Vec<BitxuModuleManifest>, Option<String>)> {
    let dir = resolve_local_module_dir(module_id)?;
    let idx_raw = std::fs::read_to_string(dir.join("index.json")).ok()?;
    let idx: RepoIndex = serde_json::from_str(&idx_raw).ok()?;
    let mut manifests = Vec::new();
    for entry in idx.versions.values() {
        let m_path = dir.join(entry.manifest.trim_start_matches('/'));
        if let Ok(raw) = std::fs::read_to_string(&m_path) {
            if let Ok(m) = serde_json::from_str::<BitxuModuleManifest>(&raw) {
                manifests.push(m);
            }
        }
    }
    let changelog_txt = std::fs::read_to_string(dir.join("CHANGELOG.md")).ok();
    Some((manifests, changelog_txt))
}

async fn gather_candidates(
    http: &reqwest::Client,
    github_raw_base: &str,
    current: &BitxuModuleManifest,
) -> (Vec<BitxuModuleManifest>, Option<String>, &'static str) {
    if let Some((manifests, cl)) = load_versions_from_http(http, &current.repo_url).await {
        if !manifests.is_empty() {
            return (manifests, cl, "remote_repo");
        }
    }

    if let Some(ref gh_repo) = current.github_repo {
        let gh_url = format!("{}/{}/main/bitxu-module.json", github_raw_base.trim_end_matches('/'), gh_repo);
        if let Ok(resp) = http
            .get(&gh_url)
            .timeout(Duration::from_millis(1500))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(m) = resp.json::<BitxuModuleManifest>().await {
                    let cl_url = format!(
                        "{}/{}/main/CHANGELOG.md",
                        github_raw_base.trim_end_matches('/'),
                        gh_repo
                    );
                    let cl = match http
                        .get(&cl_url)
                        .timeout(Duration::from_millis(1200))
                        .send()
                        .await
                    {
                        Ok(r) if r.status().is_success() => r.text().await.ok(),
                        _ => None,
                    };
                    return (vec![m], cl, "github_raw");
                }
            }
        }
    }

    if let Some((manifests, cl)) = load_versions_from_local_repo(&current.id) {
        if !manifests.is_empty() {
            return (manifests, cl, "local_catalog");
        }
    }

    (vec![current.clone()], None, "installed_only")
}

fn truncate_changelog(raw: Option<String>) -> Option<String> {
    raw.map(|s| {
        let trimmed: Vec<&str> = s.lines().take(8).collect();
        trimmed.join("\n")
    })
    .filter(|s| !s.trim().is_empty())
}

pub async fn check_single_module_update(
    http: &reqwest::Client,
    github_raw_base: &str,
    rec: &InstalledModuleRecord,
    cluster: &ClusterInventory,
) -> ModuleUpdateReport {
    let cur = &rec.manifest;
    let cur_sem = SemVer::parse(&cur.version).ok();
    let (candidates, changelog_raw, source) =
        gather_candidates(http, github_raw_base, cur).await;

    let mut newer: Vec<(SemVer, BitxuModuleManifest)> = candidates
        .into_iter()
        .filter(|m| m.id == cur.id)
        .filter_map(|m| {
            let sv = SemVer::parse(&m.version).ok()?;
            if let Some(ref c) = cur_sem {
                if &sv > c {
                    Some((sv, m))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();
    newer.sort_by(|a, b| b.0.cmp(&a.0));

    let mut available_versions = Vec::new();
    let mut best_compatible: Option<String> = None;
    let mut latest_version = cur.version.clone();
    let mut latest_allowed = true;
    let mut latest_reasons = Vec::new();

    for (idx, (_sv, cand)) in newer.iter().enumerate() {
        let gate = evaluate_hardware_gate(cand, cluster, Some(&rec.target_node_id));
        let (allowed, reasons) = match gate {
            HardwareGateDecision::Allowed { .. } => (true, Vec::new()),
            HardwareGateDecision::Blocked { reasons } => (false, reasons),
        };
        if idx == 0 {
            latest_version = cand.version.clone();
            latest_allowed = allowed;
            latest_reasons = reasons.clone();
        }
        if allowed && best_compatible.is_none() {
            best_compatible = Some(cand.version.clone());
        }
        available_versions.push(VersionAvailability {
            version: cand.version.clone(),
            hardware_gate_allowed: allowed,
            blocked_reasons: reasons,
        });
    }

    let update_available = !newer.is_empty();
    let can_apply_update = best_compatible.is_some();

    ModuleUpdateReport {
        module_id: cur.id.clone(),
        name: cur.name.clone(),
        namespace: cur.namespace.clone(),
        current_version: cur.version.clone(),
        latest_version,
        best_compatible_version: best_compatible,
        update_available,
        can_apply_update,
        hardware_gate_allowed: latest_allowed,
        blocked_reasons: latest_reasons,
        target_node_id: rec.target_node_id.clone(),
        changelog_url: cur.changelog_url.clone(),
        changelog_excerpt: truncate_changelog(changelog_raw),
        pods: cur.pods.clone(),
        checked_source: source.into(),
        available_versions,
    }
}

pub async fn resolve_update_candidate_manifest(
    http: &reqwest::Client,
    github_raw_base: &str,
    rec: &InstalledModuleRecord,
    cluster: &ClusterInventory,
    requested_version: Option<&str>,
) -> Result<BitxuModuleManifest, (axum::http::StatusCode, serde_json::Value)> {
    use axum::http::StatusCode;
    use serde_json::json;

    let cur_sem = SemVer::parse(&rec.manifest.version).map_err(|e| {
        (StatusCode::UNPROCESSABLE_ENTITY, json!({ "error": e }))
    })?;
    let (candidates, _, _) =
        gather_candidates(http, github_raw_base, &rec.manifest).await;

    let mut newer: Vec<(SemVer, BitxuModuleManifest)> = candidates
        .into_iter()
        .filter(|m| m.id == rec.manifest.id)
        .filter_map(|m| {
            let sv = SemVer::parse(&m.version).ok()?;
            if sv > cur_sem { Some((sv, m)) } else { None }
        })
        .collect();
    newer.sort_by(|a, b| b.0.cmp(&a.0));

    if let Some(target_ver) = requested_version.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some((_sv, found)) = newer.into_iter().find(|(_, m)| m.version == target_ver) {
            return Ok(found);
        }
        return Err((
            StatusCode::NOT_FOUND,
            json!({
                "error": format!("No s'ha trobat cap actualització '{}'", target_ver),
                "current_version": rec.manifest.version,
            }),
        ));
    }

    if newer.is_empty() {
        return Err((
            StatusCode::CONFLICT,
            json!({
                "error": "already_up_to_date",
                "current_version": rec.manifest.version,
            }),
        ));
    }

    // Prefer highest compatible version; if none fit hardware, return the latest so caller gets 422 hardware_gate_blocked
    for (_sv, cand) in &newer {
        if matches!(
            evaluate_hardware_gate(cand, cluster, Some(&rec.target_node_id)),
            HardwareGateDecision::Allowed { .. }
        ) {
            return Ok(cand.clone());
        }
    }

    Ok(newer.into_iter().next().unwrap().1)
}
