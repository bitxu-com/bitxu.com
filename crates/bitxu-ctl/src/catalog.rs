use bitxu_core::module::BitxuModuleManifest;
use bitxu_core::pack::BitxuPackManifest;
use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

const EMBEDDED_MODULES: &[&str] = &[
    include_str!("../../../dev/mock-module-repo/immich/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/jellyfin/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/navidrome/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/kiosko/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/vaultwarden/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/nextcloud-office/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/stalwart-mail/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/n8n/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/authentik/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/patron-core/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/llull-search/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/wireguard-mesh/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/llm-local/v1.0.0/bitxu-module.json"),
    include_str!("../../../dev/mock-module-repo/hello-bitxu/v1.0.0/bitxu-module.json"),
];

const EMBEDDED_PACKS: &[&str] = &[
    include_str!("../../../dev/mock-module-repo/packs/pack-llar.json"),
    include_str!("../../../dev/mock-module-repo/packs/pack-pime.json"),
    include_str!("../../../dev/mock-module-repo/packs/pack-arquitectura.json"),
];

fn resolve_catalog_dir() -> Option<PathBuf> {
    if let Ok(dir) = env::var("BITXU_CATALOG_DIR") {
        let p = PathBuf::from(dir.trim());
        if p.is_dir() {
            return Some(p);
        }
    }
    let cwd_repo = Path::new("dev/mock-module-repo");
    if cwd_repo.is_dir() {
        return Some(cwd_repo.to_path_buf());
    }
    let manifest_rel = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dev/mock-module-repo");
    if manifest_rel.is_dir() {
        return Some(manifest_rel);
    }
    None
}

pub fn load_catalog_modules() -> Vec<BitxuModuleManifest> {
    let mut by_id: BTreeMap<String, BitxuModuleManifest> = BTreeMap::new();
    for raw in EMBEDDED_MODULES {
        if let Ok(m) = serde_json::from_str::<BitxuModuleManifest>(raw) {
            by_id.insert(m.id.clone(), m);
        }
    }

    if let Some(dir) = resolve_catalog_dir() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() || path.file_name().and_then(|s| s.to_str()) == Some("packs") {
                    continue;
                }
                let v1 = path.join("v1.0.0/bitxu-module.json");
                if let Ok(raw) = std::fs::read_to_string(&v1) {
                    if let Ok(m) = serde_json::from_str::<BitxuModuleManifest>(&raw) {
                        by_id.insert(m.id.clone(), m);
                    }
                }
            }
        }
    }

    by_id.into_values().collect()
}

pub fn find_catalog_module(id: &str) -> Option<BitxuModuleManifest> {
    load_catalog_modules().into_iter().find(|m| m.id == id)
}

pub fn load_catalog_packs() -> Vec<BitxuPackManifest> {
    let mut by_id: BTreeMap<String, BitxuPackManifest> = BTreeMap::new();
    for raw in EMBEDDED_PACKS {
        if let Ok(p) = serde_json::from_str::<BitxuPackManifest>(raw) {
            by_id.insert(p.id.clone(), p);
        }
    }

    if let Some(dir) = resolve_catalog_dir() {
        let packs_dir = dir.join("packs");
        if let Ok(entries) = std::fs::read_dir(&packs_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if name.starts_with("pack-") && name.ends_with(".json") {
                    if let Ok(raw) = std::fs::read_to_string(&path) {
                        if let Ok(p) = serde_json::from_str::<BitxuPackManifest>(&raw) {
                            by_id.insert(p.id.clone(), p);
                        }
                    }
                }
            }
        }
    }

    by_id.into_values().collect()
}
