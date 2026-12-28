use crate::backup::{BackupTargetKind, BackupTargetView, UpsertAppBackupPolicyRequest};
use crate::deployer::DeployOptions;
use crate::ControllerAppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use bitxu_core::inventory::StorageClass;
use bitxu_core::module::{BitxuModuleManifest, StoragePolicy};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageProviderInfo {
    pub id: String,
    pub name: String,
    /// Hierarchy tier: "advanced_s3_synced" > "cluster_pool" > "generic_local".
    pub tier: String,
    pub priority: u32,
    pub storage_class: String,
    pub posix_mountable: bool,
    pub s3_synced: bool,
    pub indexed_in_catalog: bool,
    #[serde(default)]
    pub catalog_index: Option<String>,
    #[serde(default)]
    pub backup_target_id: Option<String>,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub bucket: Option<String>,
    #[serde(default)]
    pub capacity_gb: Option<u64>,
    pub overrides_generic: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedVolumeBinding {
    pub volume_name: String,
    pub mount_path: String,
    pub filesystem_name: String,
    pub declared_storage_class: String,
    pub declared_policy: StoragePolicy,
    pub resolved_provider_id: String,
    pub resolved_tier: String,
    pub resolved_storage_class: String,
    pub overrode_generic: bool,
    #[serde(default)]
    pub backup_sync_target_id: Option<String>,
    #[serde(default)]
    pub backup_sync_target_kind: Option<String>,
    pub backup_sync_s3_enabled: bool,
    #[serde(default)]
    pub s3_endpoint: Option<String>,
    #[serde(default)]
    pub s3_bucket: Option<String>,
    #[serde(default)]
    pub catalog_index: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedModuleStorage {
    pub module_id: String,
    pub volumes: Vec<ResolvedVolumeBinding>,
    #[serde(default)]
    pub primary_provider_id: Option<String>,
    #[serde(default)]
    pub primary_storage_class: Option<String>,
    #[serde(default)]
    pub backup_target_id: Option<String>,
    pub backup_policy_applied: bool,
    pub s3_network_authorized: bool,
    pub resolved_at: DateTime<Utc>,
}

fn target_kind_str(kind: BackupTargetKind) -> &'static str {
    match kind {
        BackupTargetKind::RackS3 => "rack_s3",
        BackupTargetKind::BitxuManagedS3 => "bitxu_managed_s3",
        BackupTargetKind::CustomS3 => "custom_s3",
        BackupTargetKind::PeerCluster => "peer_cluster",
        BackupTargetKind::LocalDir => "local_dir",
    }
}

fn is_s3_target_kind(kind: BackupTargetKind) -> bool {
    matches!(
        kind,
        BackupTargetKind::RackS3 | BackupTargetKind::BitxuManagedS3 | BackupTargetKind::CustomS3
    )
}

/// External paid S3 targets (`BitxuManagedS3` / Hetzner Storage Box) are strictly
/// backup-only: they are never mounted as primary live POSIX storage for applications,
/// so an unpaid or canceled subscription never causes app downtime.
pub fn is_external_backup_only_kind(kind: BackupTargetKind) -> bool {
    matches!(kind, BackupTargetKind::BitxuManagedS3)
}

fn backup_target_score(t: &BackupTargetView) -> u32 {
    match t.kind {
        BackupTargetKind::RackS3 if t.disk_meta.is_some() => 500,
        BackupTargetKind::RackS3 => 450,
        BackupTargetKind::BitxuManagedS3 => 400,
        BackupTargetKind::CustomS3 => 350,
        BackupTargetKind::PeerCluster => 250,
        BackupTargetKind::LocalDir => 100,
    }
}

/// Ensures live `bitxu-mod-s3` (from `BITXU_S3_AGENT_URL` or installed `s3` module) is synced
/// into `state.backups` if no `RackS3` target is registered yet.
/// Best-effort: ignores network errors so offline tests/clusters keep working seamlessly.
pub async fn ensure_live_s3_targets_synced(state: &ControllerAppState) {
    let existing = state.backups.list_targets().await;
    if existing.iter().any(|t| t.kind == BackupTargetKind::RackS3) {
        return;
    }
    let ep_opt = std::env::var("BITXU_S3_AGENT_URL")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty());
    let Some(ep) = ep_opt else {
        return;
    };
    state
        .backups
        .sync_rack_s3_target(true, Some(ep.clone()), Some(format!("{ep}/ui")))
        .await;
    let _ = state.backups.sync_rack_s3_disks(&ep, &state.http_client).await;
}

/// Discovers all available storage providers sorted from highest tier to generic fallback:
/// - Tier 1 (`advanced_s3_synced`): published USB/SATA/NVMe disks on `bitxu-mod-s3` (priority 110)
///   and `rack-s3` vault / installed `s3` module (priority 100)
/// - Tier 2 (`cluster_pool`): Longhorn `bitxu-pool` (priority 50)
/// - Tier 3 (`generic_local`): local-path `bitxu-local` (priority 10, always present)
pub async fn discover_storage_providers(state: &ControllerAppState) -> Vec<StorageProviderInfo> {
    let targets = state.backups.list_targets().await;
    let s3_module_installed = {
        let g = state.inner.read().await;
        g.modules.contains_key("s3")
    };

    let mut providers: Vec<StorageProviderInfo> = Vec::new();
    let mut saw_advanced_s3 = false;

    for t in &targets {
        if is_external_backup_only_kind(t.kind) || t.kind != BackupTargetKind::RackS3 {
            continue;
        }
        saw_advanced_s3 = true;
        if let Some(ref dm) = t.disk_meta {
            let sc = dm
                .cluster_storage_class
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| format!("bitxu-disk-{}", dm.disk_id));
            let gb = (dm.capacity_bytes / (1024 * 1024 * 1024)).max(1);
            providers.push(StorageProviderInfo {
                id: t.id.clone(),
                name: t.name.clone(),
                tier: "advanced_s3_synced".into(),
                priority: 110,
                storage_class: sc,
                posix_mountable: true,
                s3_synced: true,
                indexed_in_catalog: true,
                catalog_index: Some(format!("bitxu-disk-{}", dm.disk_id)),
                backup_target_id: Some(t.id.clone()),
                endpoint: t.endpoint.clone(),
                bucket: t.bucket.clone(),
                capacity_gb: Some(gb),
                overrides_generic: true,
                active: true,
            });
        } else {
            providers.push(StorageProviderInfo {
                id: t.id.clone(),
                name: t.name.clone(),
                tier: "advanced_s3_synced".into(),
                priority: 100,
                storage_class: "bitxu-s3-synced".into(),
                posix_mountable: true,
                s3_synced: true,
                indexed_in_catalog: true,
                catalog_index: Some("bitxu-s3".into()),
                backup_target_id: Some(t.id.clone()),
                endpoint: t.endpoint.clone(),
                bucket: t.bucket.clone(),
                capacity_gb: t.quota_bytes.map(|b| (b / (1024 * 1024 * 1024)).max(1)),
                overrides_generic: true,
                active: true,
            });
        }
    }

    if !saw_advanced_s3 && s3_module_installed {
        let ep = std::env::var("BITXU_S3_AGENT_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());
        providers.push(StorageProviderInfo {
            id: "rack-s3".into(),
            name: "Bitxu S3 Vault (Rack)".into(),
            tier: "advanced_s3_synced".into(),
            priority: 100,
            storage_class: "bitxu-s3-synced".into(),
            posix_mountable: true,
            s3_synced: true,
            indexed_in_catalog: true,
            catalog_index: Some("bitxu-s3".into()),
            backup_target_id: None,
            endpoint: ep,
            bucket: Some("bitxu-backups".into()),
            capacity_gb: None,
            overrides_generic: true,
            active: true,
        });
    }

    providers.push(StorageProviderInfo {
        id: "bitxu-pool".into(),
        name: "Pool Replicat del Clúster (Longhorn)".into(),
        tier: "cluster_pool".into(),
        priority: 50,
        storage_class: "bitxu-pool".into(),
        posix_mountable: true,
        s3_synced: false,
        indexed_in_catalog: false,
        catalog_index: None,
        backup_target_id: None,
        endpoint: None,
        bucket: None,
        capacity_gb: None,
        overrides_generic: false,
        active: true,
    });

    providers.push(StorageProviderInfo {
        id: "bitxu-local".into(),
        name: "Disc Genèric Local del Servidor (local-path)".into(),
        tier: "generic_local".into(),
        priority: 10,
        storage_class: "bitxu-local".into(),
        posix_mountable: true,
        s3_synced: false,
        indexed_in_catalog: false,
        catalog_index: None,
        backup_target_id: Some("local-default".into()),
        endpoint: None,
        bucket: None,
        capacity_gb: None,
        overrides_generic: false,
        active: true,
    });

    providers.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
    providers
}

/// Selects the optimal backup/sync target:
/// `RackS3 (published disk)` > `RackS3 (vault)` > `BitxuManagedS3` > `CustomS3` > `PeerCluster` > `LocalDir`.
pub async fn select_best_backup_target(
    state: &ControllerAppState,
) -> Option<(String, String, bool, Option<String>, Option<String>)> {
    let mut targets = state.backups.list_targets().await;
    if targets.is_empty() {
        return None;
    }
    targets.sort_by(|a, b| {
        backup_target_score(b)
            .cmp(&backup_target_score(a))
            .then_with(|| a.id.cmp(&b.id))
    });
    let best = targets.into_iter().next()?;
    let is_s3 = is_s3_target_kind(best.kind);
    Some((
        best.id,
        target_kind_str(best.kind).into(),
        is_s3,
        best.endpoint,
        best.bucket,
    ))
}

/// Resolves every storage volume of a module according to its declared `storage_policy`
/// and the live provider hierarchy.
pub async fn resolve_module_storage(
    state: &ControllerAppState,
    manifest: &BitxuModuleManifest,
) -> ResolvedModuleStorage {
    let providers = discover_storage_providers(state).await;
    let best_backup = select_best_backup_target(state).await;
    let local_backup_fallback = state
        .backups
        .list_targets()
        .await
        .into_iter()
        .find(|t| t.kind == BackupTargetKind::LocalDir);

    let best_advanced = providers.iter().find(|p| p.tier == "advanced_s3_synced");
    let pool_provider = providers
        .iter()
        .find(|p| p.id == "bitxu-pool")
        .expect("bitxu-pool always present");
    let local_provider = providers
        .iter()
        .find(|p| p.id == "bitxu-local")
        .expect("bitxu-local always present");

    let vols = manifest
        .storage
        .as_ref()
        .map(|s| s.volumes.as_slice())
        .unwrap_or(&[]);

    let mut bindings = Vec::with_capacity(vols.len());
    for vol in vols {
        let policy = vol.effective_policy();
        let fs_name = vol
            .filesystem_name
            .clone()
            .or_else(|| manifest.backup.as_ref().map(|b| b.filesystem_name.clone()))
            .unwrap_or_else(|| format!("{}-{}", manifest.id, vol.name));
        let wants_backup = vol.backupable.unwrap_or(true)
            || manifest
                .backup
                .as_ref()
                .map(|b| b.default_enabled)
                .unwrap_or(false);

        let binding = match policy {
            StoragePolicy::LocalOnly => {
                let (bk_id, bk_kind) = if wants_backup {
                    match &local_backup_fallback {
                        Some(t) => (Some(t.id.clone()), Some(target_kind_str(t.kind).into())),
                        None => (None, None),
                    }
                } else {
                    (None, None)
                };
                ResolvedVolumeBinding {
                    volume_name: vol.name.clone(),
                    mount_path: vol.mount_path.clone(),
                    filesystem_name: fs_name,
                    declared_storage_class: vol.storage_class.as_str().into(),
                    declared_policy: policy,
                    resolved_provider_id: local_provider.id.clone(),
                    resolved_tier: local_provider.tier.clone(),
                    resolved_storage_class: local_provider.storage_class.clone(),
                    overrode_generic: false,
                    backup_sync_target_id: bk_id,
                    backup_sync_target_kind: bk_kind,
                    backup_sync_s3_enabled: false,
                    s3_endpoint: None,
                    s3_bucket: None,
                    catalog_index: None,
                    reason: "Política local_only: el volum es manté estrictament al disc genèric local (bitxu-local).".into(),
                }
            }
            StoragePolicy::LocalPrimaryS3Backup => {
                let primary = if vol.storage_class == StorageClass::BitxuPool {
                    pool_provider
                } else {
                    local_provider
                };
                let (bk_id, bk_kind, bk_is_s3, bk_ep, bk_bucket) = match &best_backup {
                    Some((id, kind, is_s3, ep, bucket)) => (
                        Some(id.clone()),
                        Some(kind.clone()),
                        *is_s3,
                        if *is_s3 { ep.clone() } else { None },
                        if *is_s3 { bucket.clone() } else { None },
                    ),
                    None => (None, None, false, None, None),
                };
                let catalog_idx = if bk_is_s3 {
                    best_advanced.and_then(|p| p.catalog_index.clone())
                } else {
                    None
                };
                let reason = match (&bk_id, bk_is_s3) {
                    (Some(tid), true) => format!(
                        "Política local_primary_s3_backup: FS POSIX actiu a la targeta local ({}) amb sincronització/backup automàtic cap a S3 avançat ({tid}).",
                        primary.storage_class
                    ),
                    (Some(tid), false) => format!(
                        "Política local_primary_s3_backup: FS POSIX actiu a la targeta local ({}); sense S3 avançat disponible, còpies cap al destí genèric ({tid}).",
                        primary.storage_class
                    ),
                    (None, _) => format!(
                        "Política local_primary_s3_backup: FS POSIX actiu a la targeta local ({}); cap destí de còpia registrat.",
                        primary.storage_class
                    ),
                };
                ResolvedVolumeBinding {
                    volume_name: vol.name.clone(),
                    mount_path: vol.mount_path.clone(),
                    filesystem_name: fs_name,
                    declared_storage_class: vol.storage_class.as_str().into(),
                    declared_policy: policy,
                    resolved_provider_id: primary.id.clone(),
                    resolved_tier: primary.tier.clone(),
                    resolved_storage_class: primary.storage_class.clone(),
                    overrode_generic: false,
                    backup_sync_target_id: bk_id,
                    backup_sync_target_kind: bk_kind,
                    backup_sync_s3_enabled: bk_is_s3,
                    s3_endpoint: bk_ep,
                    s3_bucket: bk_bucket,
                    catalog_index: catalog_idx,
                    reason,
                }
            }
            StoragePolicy::PreferAdvancedS3 | StoragePolicy::Auto => {
                let (bk_id, bk_kind, bk_is_s3, bk_ep, bk_bucket) = if wants_backup {
                    match &best_backup {
                        Some((id, kind, is_s3, ep, bucket)) => (
                            Some(id.clone()),
                            Some(kind.clone()),
                            *is_s3,
                            if *is_s3 { ep.clone() } else { None },
                            if *is_s3 { bucket.clone() } else { None },
                        ),
                        None => (None, None, false, None, None),
                    }
                } else {
                    (None, None, false, None, None)
                };

                if let Some(adv) = best_advanced.filter(|_| manifest.id != "s3") {
                    ResolvedVolumeBinding {
                        volume_name: vol.name.clone(),
                        mount_path: vol.mount_path.clone(),
                        filesystem_name: fs_name,
                        declared_storage_class: vol.storage_class.as_str().into(),
                        declared_policy: policy,
                        resolved_provider_id: adv.id.clone(),
                        resolved_tier: adv.tier.clone(),
                        resolved_storage_class: adv.storage_class.clone(),
                        overrode_generic: true,
                        backup_sync_target_id: bk_id.or_else(|| adv.backup_target_id.clone()),
                        backup_sync_target_kind: bk_kind.or_else(|| Some("rack_s3".into())),
                        backup_sync_s3_enabled: bk_is_s3 || adv.s3_synced,
                        s3_endpoint: bk_ep.or_else(|| adv.endpoint.clone()),
                        s3_bucket: bk_bucket.or_else(|| adv.bucket.clone()),
                        catalog_index: adv.catalog_index.clone(),
                        reason: format!(
                            "Política {}: proveïdor avançat sincronitzat '{}' ({}) sobreescriu el disc genèric ({}).",
                            policy.as_str(),
                            adv.id,
                            adv.storage_class,
                            vol.storage_class.as_str()
                        ),
                    }
                } else {
                    let fallback = if vol.storage_class == StorageClass::BitxuPool {
                        pool_provider
                    } else {
                        local_provider
                    };
                    ResolvedVolumeBinding {
                        volume_name: vol.name.clone(),
                        mount_path: vol.mount_path.clone(),
                        filesystem_name: fs_name,
                        declared_storage_class: vol.storage_class.as_str().into(),
                        declared_policy: policy,
                        resolved_provider_id: fallback.id.clone(),
                        resolved_tier: fallback.tier.clone(),
                        resolved_storage_class: fallback.storage_class.clone(),
                        overrode_generic: false,
                        backup_sync_target_id: bk_id,
                        backup_sync_target_kind: bk_kind,
                        backup_sync_s3_enabled: bk_is_s3,
                        s3_endpoint: bk_ep,
                        s3_bucket: bk_bucket,
                        catalog_index: None,
                        reason: format!(
                            "Política {}: sense S3 avançat disponible; fallback al proveïdor genèric ({}).",
                            policy.as_str(),
                            fallback.storage_class
                        ),
                    }
                }
            }
        };
        bindings.push(binding);
    }

    let primary_provider_id = bindings.first().map(|v| v.resolved_provider_id.clone());
    let primary_storage_class = bindings.first().map(|v| v.resolved_storage_class.clone());
    let backup_target_id = bindings
        .iter()
        .find(|v| v.declared_policy == StoragePolicy::LocalPrimaryS3Backup && v.backup_sync_target_id.is_some())
        .or_else(|| bindings.iter().find(|v| v.backup_sync_target_id.is_some()))
        .and_then(|v| v.backup_sync_target_id.clone());
    let s3_network_authorized = bindings
        .iter()
        .any(|v| v.overrode_generic || v.backup_sync_s3_enabled);

    ResolvedModuleStorage {
        module_id: manifest.id.clone(),
        volumes: bindings,
        primary_provider_id,
        primary_storage_class,
        backup_target_id,
        backup_policy_applied: false,
        s3_network_authorized,
        resolved_at: Utc::now(),
    }
}

/// Wires the resolved backup/sync policy into `state.backups`.
/// On initial install (`force_update == false`), preserves any user-customized policy.
/// On explicit rebind (`force_update == true`), upgrades the target to the best available provider.
pub async fn apply_resolved_backup_policy(
    state: &ControllerAppState,
    manifest: &BitxuModuleManifest,
    resolved: &mut ResolvedModuleStorage,
    force_update: bool,
) {
    let target_vol = resolved
        .volumes
        .iter()
        .find(|v| v.declared_policy == StoragePolicy::LocalPrimaryS3Backup && v.backup_sync_target_id.is_some())
        .or_else(|| {
            if manifest.backup.as_ref().is_some_and(|b| b.default_enabled) {
                resolved.volumes.iter().find(|v| v.backup_sync_target_id.is_some())
            } else {
                None
            }
        });
    let Some(vol) = target_vol else {
        return;
    };
    let Some(ref target_id) = vol.backup_sync_target_id else {
        return;
    };

    let existing = state
        .backups
        .list_policies()
        .await
        .into_iter()
        .find(|p| p.module_id == manifest.id);
    if existing.is_some() && !force_update {
        resolved.backup_policy_applied = true;
        resolved.backup_target_id = existing.map(|p| p.target_id);
        return;
    }

    let req = UpsertAppBackupPolicyRequest {
        enabled: true,
        target_id: target_id.clone(),
        filesystem_name: Some(vol.filesystem_name.clone()),
        periodicity: existing.as_ref().map(|p| p.periodicity),
        schedule_hours: existing.as_ref().map(|p| p.schedule_hours),
        retention: existing.as_ref().map(|p| p.retention.clone()),
        replica_target_ids: existing.as_ref().map(|p| p.replica_target_ids.clone()),
        auto_replicate: existing.as_ref().map(|p| p.auto_replicate),
    };

    match state
        .backups
        .upsert_policy(
            manifest.id.clone(),
            manifest.name.clone(),
            vol.filesystem_name.clone(),
            req,
        )
        .await
    {
        Ok(_) => {
            resolved.backup_policy_applied = true;
            resolved.backup_target_id = Some(target_id.clone());
        }
        Err(_) => {
            resolved.backup_policy_applied = false;
        }
    }
}

/// Populates `DeployOptions` PVC storage class overrides, Zero-Trust S3 NetworkPolicy flag,
/// and runtime `BITXU_STORAGE_*` env vars from a resolved module storage binding.
pub fn populate_deploy_options(opts: &mut DeployOptions, resolved: &ResolvedModuleStorage) {
    for vol in &resolved.volumes {
        opts.volume_storage_class_overrides
            .insert(vol.volume_name.clone(), vol.resolved_storage_class.clone());
    }
    opts.storage_s3_authorized = resolved.s3_network_authorized;

    if let Some(first) = resolved.volumes.first() {
        opts.extra_env
            .push(("BITXU_STORAGE_PROVIDER".into(), first.resolved_provider_id.clone()));
        opts.extra_env
            .push(("BITXU_STORAGE_TIER".into(), first.resolved_tier.clone()));
        opts.extra_env
            .push(("BITXU_STORAGE_CLASS".into(), first.resolved_storage_class.clone()));
        opts.extra_env
            .push(("BITXU_STORAGE_POLICY".into(), first.declared_policy.as_str().into()));
        if let Some(ref tid) = resolved.backup_target_id.as_ref().or(first.backup_sync_target_id.as_ref()) {
            opts.extra_env
                .push(("BITXU_STORAGE_BACKUP_TARGET".into(), (*tid).clone()));
        }
        if let Some(ref ep) = first.s3_endpoint {
            opts.extra_env
                .push(("BITXU_STORAGE_S3_ENDPOINT".into(), ep.clone()));
        }
        if let Some(ref b) = first.s3_bucket {
            opts.extra_env
                .push(("BITXU_STORAGE_S3_BUCKET".into(), b.clone()));
        }
        if let Some(ref idx) = first.catalog_index {
            opts.extra_env
                .push(("BITXU_STORAGE_CATALOG_INDEX".into(), idx.clone()));
        }
    }
}

pub async fn build_providers_payload(state: &ControllerAppState) -> serde_json::Value {
    let providers = discover_storage_providers(state).await;
    let advanced_s3_available = providers.iter().any(|p| p.tier == "advanced_s3_synced");
    let preferred_provider_id = providers.first().map(|p| p.id.clone());
    json!({
        "preferred_provider_id": preferred_provider_id,
        "advanced_s3_available": advanced_s3_available,
        "generic_fallback_id": "bitxu-local",
        "providers": providers,
    })
}

pub async fn handle_list_storage_providers(State(state): State<ControllerAppState>) -> Response {
    ensure_live_s3_targets_synced(&state).await;
    (StatusCode::OK, Json(build_providers_payload(&state).await)).into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct ResolveStorageRequest {
    #[serde(default)]
    pub module_id: Option<String>,
    #[serde(default)]
    pub manifest: Option<BitxuModuleManifest>,
}

pub async fn handle_resolve_module_storage(
    State(state): State<ControllerAppState>,
    Json(body): Json<ResolveStorageRequest>,
) -> Response {
    let manifest = if let Some(m) = body.manifest {
        m
    } else if let Some(ref id) = body.module_id {
        let trimmed = id.trim();
        let installed = {
            let g = state.inner.read().await;
            g.modules.get(trimmed).map(|r| r.manifest.clone())
        };
        if let Some(m) = installed {
            m
        } else if let Some(m) = state.marketplace.find_module(trimmed).await {
            m
        } else {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": format!("Mòdul '{trimmed}' no trobat") })),
            )
                .into_response();
        }
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Cal indicar 'module_id' o 'manifest'" })),
        )
            .into_response();
    };

    ensure_live_s3_targets_synced(&state).await;
    let resolved = resolve_module_storage(&state, &manifest).await;
    (StatusCode::OK, Json(resolved)).into_response()
}

pub async fn handle_list_storage_bindings(State(state): State<ControllerAppState>) -> Response {
    let bindings = state.agent_infra.list_storage_bindings().await;
    (StatusCode::OK, Json(json!({ "bindings": bindings }))).into_response()
}

pub async fn handle_rebind_module_storage(
    State(state): State<ControllerAppState>,
    Path(id): Path<String>,
) -> Response {
    let existing = {
        let g = state.inner.read().await;
        g.modules.get(&id).cloned()
    };
    let Some(rec) = existing else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("El mòdul '{id}' no està instal·lat") })),
        )
            .into_response();
    };

    ensure_live_s3_targets_synced(&state).await;
    let mut resolved = resolve_module_storage(&state, &rec.manifest).await;
    apply_resolved_backup_policy(&state, &rec.manifest, &mut resolved, true).await;

    let mut deploy_opts = DeployOptions {
        skip_onboarding_pod: rec.onboarding_completed || !rec.onboarding_pod_active,
        ..DeployOptions::default()
    };
    populate_deploy_options(&mut deploy_opts, &resolved);
    let workload = state
        .deployer
        .upgrade_module_with_options(
            &rec.manifest,
            &rec.target_node_id,
            &state.dns_domain,
            &deploy_opts,
        )
        .await;
    if let Ok(w) = workload {
        let mut g = state.inner.write().await;
        g.workloads.insert(id.clone(), w);
    }

    state
        .agent_infra
        .upsert_storage_binding(resolved.clone())
        .await;

    (
        StatusCode::OK,
        Json(json!({
            "rebound": true,
            "storage_binding": resolved,
        })),
    )
        .into_response()
}
