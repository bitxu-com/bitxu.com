use crate::inventory::{Arch, ClusterInventory};
use crate::module::{
    evaluate_hardware_gate, BitxuModuleManifest, HardwareGateDecision, SemVer,
};
use crate::sync::DeploymentProfile;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackTargetAudience {
    Home,
    Smb,
    HybridArchitecture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdentityProfile {
    #[serde(rename = "identity-lite")]
    IdentityLite,
    #[serde(rename = "identity-enterprise")]
    IdentityEnterprise,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackModuleRef {
    pub id: String,
    pub version: String,
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateHardwareRequirements {
    pub min_cpu_cores: f64,
    pub min_ram_mb: u64,
    pub min_disk_gb: f64,
    pub supported_arches: Vec<Arch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BitxuPackManifest {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub target_audience: PackTargetAudience,
    pub recommended_profiles: Vec<DeploymentProfile>,
    pub identity_profile: IdentityProfile,
    pub replaces: Vec<String>,
    pub modules: Vec<PackModuleRef>,
    pub aggregate_hardware_requirements: AggregateHardwareRequirements,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackModulePlacement {
    pub module_id: String,
    pub version: String,
    pub target_node_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum PackGateDecision {
    Allowed {
        plan: Vec<PackModulePlacement>,
        total_min_cpu_cores: f64,
        total_min_ram_mb: u64,
        total_min_disk_gb: f64,
    },
    Blocked {
        reasons: Vec<String>,
    },
}

impl BitxuPackManifest {
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        if self.schema_version != "1.0" {
            errs.push(format!(
                "schema_version '{}' invàlida al Pack (esperat '1.0')",
                self.schema_version
            ));
        }
        if !self.id.starts_with("pack-") || self.id.len() < 7 || self.id.len() > 41 {
            errs.push(format!("id de Pack invàlid: '{}'", self.id));
        }
        if self.name.trim().is_empty() || self.tagline.trim().is_empty() {
            errs.push("name i tagline del Pack no poden ser buits".into());
        }
        if self.recommended_profiles.is_empty() {
            errs.push("recommended_profiles no pot ser buit".into());
        }
        if self.modules.is_empty() {
            errs.push("El Pack ha d'incloure almenys un mòdul".into());
        }
        for m in &self.modules {
            if let Err(e) = SemVer::parse(&m.version) {
                errs.push(format!("Mòdul '{}' dins Pack {}: {}", m.id, self.id, e));
            }
        }
        if self.aggregate_hardware_requirements.min_cpu_cores <= 0.0
            || self.aggregate_hardware_requirements.min_ram_mb < 64
            || self.aggregate_hardware_requirements.min_disk_gb < 1.0
            || self.aggregate_hardware_requirements.supported_arches.is_empty()
        {
            errs.push("aggregate_hardware_requirements invàlids".into());
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

pub fn evaluate_pack_hardware_gate(
    pack: &BitxuPackManifest,
    resolved_modules: &BTreeMap<String, BitxuModuleManifest>,
    cluster: &ClusterInventory,
    profile: DeploymentProfile,
) -> PackGateDecision {
    if let Err(reasons) = pack.validate() {
        return PackGateDecision::Blocked { reasons };
    }
    if cluster.nodes.is_empty() {
        return PackGateDecision::Blocked {
            reasons: vec!["El clúster no té cap node actiu registrat".into()],
        };
    }

    let mut reasons = Vec::new();
    let mut plan = Vec::new();
    let mut sum_cpu = 0.0_f64;
    let mut sum_ram = 0_u64;
    let mut sum_disk = 0.0_f64;

    for mod_ref in &pack.modules {
        if mod_ref.optional {
            continue;
        }
        let Some(manifest) = resolved_modules.get(&mod_ref.id) else {
            reasons.push(format!(
                "Falta el manifest del mòdul obligatori '{}' (v{}) per al Pack '{}'",
                mod_ref.id, mod_ref.version, pack.id
            ));
            continue;
        };
        if manifest.version != mod_ref.version {
            reasons.push(format!(
                "Versió incompatible per '{}': el Pack requereix v{} però s'ha resolt v{}",
                mod_ref.id, mod_ref.version, manifest.version
            ));
        }
        if !manifest.supports_profile(profile) {
            reasons.push(format!(
                "El mòdul '{}' no suporta el perfil de desplegament '{}'",
                manifest.id,
                profile.as_str()
            ));
        }

        match evaluate_hardware_gate(manifest, cluster, None) {
            HardwareGateDecision::Allowed { target_node_id } => {
                sum_cpu += manifest.hardware_requirements.min_cpu_cores;
                sum_ram += manifest.hardware_requirements.min_ram_mb;
                sum_disk += manifest.hardware_requirements.min_disk_gb;
                plan.push(PackModulePlacement {
                    module_id: manifest.id.clone(),
                    version: manifest.version.clone(),
                    target_node_id,
                });
            }
            HardwareGateDecision::Blocked { reasons: mod_reasons } => {
                for r in mod_reasons {
                    reasons.push(format!("[{}] {}", manifest.id, r));
                }
            }
        }
    }

    let req_cpu = sum_cpu.max(pack.aggregate_hardware_requirements.min_cpu_cores);
    let req_ram = sum_ram.max(pack.aggregate_hardware_requirements.min_ram_mb);
    let req_disk = sum_disk.max(pack.aggregate_hardware_requirements.min_disk_gb);

    if cluster.total_cpu_cores() + f64::EPSILON < req_cpu {
        reasons.push(format!(
            "CPU agregada insuficient per '{}': calen {:.2} cores i el clúster suma {:.2}",
            pack.id,
            req_cpu,
            cluster.total_cpu_cores()
        ));
    }
    if cluster.total_ram_mb() < req_ram {
        reasons.push(format!(
            "RAM agregada insuficient per '{}': calen {} MB i el clúster suma {} MB",
            pack.id,
            req_ram,
            cluster.total_ram_mb()
        ));
    }
    if cluster.total_disk_gb() + f64::EPSILON < req_disk {
        reasons.push(format!(
            "Disc agregat insuficient per '{}': calen {:.1} GB i el clúster suma {:.1} GB",
            pack.id,
            req_disk,
            cluster.total_disk_gb()
        ));
    }

    if reasons.is_empty() {
        PackGateDecision::Allowed {
            plan,
            total_min_cpu_cores: req_cpu,
            total_min_ram_mb: req_ram,
            total_min_disk_gb: req_disk,
        }
    } else {
        PackGateDecision::Blocked { reasons }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{NodeInventory, NodeRole};
    use crate::module::{
        ChartSpec, DnsRoute, HardwareRequirements, Placement, SetupWizardSpec,
    };

    fn mk_module(
        id: &str,
        cpu: f64,
        ram: u64,
        disk: f64,
        profiles: Vec<DeploymentProfile>,
    ) -> BitxuModuleManifest {
        BitxuModuleManifest {
            schema_version: "1.1".into(),
            id: id.into(),
            name: id.into(),
            description: None,
            version: "1.0.0".into(),
            vendor: "Bitxu".into(),
            namespace: format!("mod-{id}"),
            repo_url: format!("http://127.0.0.1:18090/{id}"),
            changelog_url: format!("http://127.0.0.1:18090/{id}/CHANGELOG.md"),
            hardware_requirements: HardwareRequirements {
                min_cpu_cores: cpu,
                min_ram_mb: ram,
                min_disk_gb: disk,
                supported_arches: vec![Arch::Arm64, Arch::Amd64],
                required_accelerators: vec![],
                placement: Placement::ClusterPool,
            },
            chart: ChartSpec {
                reference: format!("oci://registry.bitxu.local/modules/{id}:1.0.0"),
                sha256: "a".repeat(64),
            },
            dns_routes: vec![DnsRoute {
                subdomain: id.into(),
                service_name: format!("{id}-web"),
                port: 8080,
                tls: true,
            }],
            setup_wizard: SetupWizardSpec {
                enabled: true,
                path: "/".into(),
                ready_probe: "/healthz".into(),
                completion_endpoint: "/api/health".into(),
                ephemeral_pod: false,
                image: None,
                subdomain: None,
                port: None,
                webhook_callback: None,
            },
            identity: None,
            storage: None,
            provides_mcp: Some(false),
            mcp: None,
            supported_profiles: profiles,
            exposure_policy: None,
            state_model: None,
            category: None,
            github_repo: None,
            pods: vec![],
            marketplace: None,
            replaces: vec![],
            backup: None,
        }
    }

    #[test]
    fn pack_pime_blocked_on_4gb_home_and_allowed_on_vps_amd64() {
        let mut modules = BTreeMap::new();
        modules.insert(
            "authentik".into(),
            mk_module(
                "authentik",
                1.5,
                2048,
                10.0,
                vec![DeploymentProfile::Vps, DeploymentProfile::Managed],
            ),
        );
        modules.insert(
            "nextcloud-office".into(),
            mk_module("nextcloud-office", 1.5, 1536, 50.0, vec![]),
        );
        modules.insert(
            "stalwart-mail".into(),
            mk_module("stalwart-mail", 0.5, 256, 20.0, vec![]),
        );

        let pack = BitxuPackManifest {
            schema_version: "1.0".into(),
            id: "pack-pime".into(),
            name: "Pack Professional / Pime".into(),
            tagline: "Empresa sobirana".into(),
            description: "Oficina, correu i SSO".into(),
            target_audience: PackTargetAudience::Smb,
            recommended_profiles: vec![DeploymentProfile::Vps, DeploymentProfile::Managed],
            identity_profile: IdentityProfile::IdentityEnterprise,
            replaces: vec!["Google Workspace".into()],
            modules: vec![
                PackModuleRef {
                    id: "authentik".into(),
                    version: "1.0.0".into(),
                    optional: false,
                },
                PackModuleRef {
                    id: "nextcloud-office".into(),
                    version: "1.0.0".into(),
                    optional: false,
                },
                PackModuleRef {
                    id: "stalwart-mail".into(),
                    version: "1.0.0".into(),
                    optional: false,
                },
            ],
            aggregate_hardware_requirements: AggregateHardwareRequirements {
                min_cpu_cores: 4.0,
                min_ram_mb: 4096,
                min_disk_gb: 80.0,
                supported_arches: vec![Arch::Arm64, Arch::Amd64],
            },
        };

        // 4 GB Home ARM64 -> Blocked (RAM + profile)
        let mut home_cluster = ClusterInventory::default();
        home_cluster.add_node(NodeInventory {
            node_id: "opi-4gb".into(),
            hostname: "opi-home".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 128.0,
            accelerators: vec![],
        });
        match evaluate_pack_hardware_gate(&pack, &modules, &home_cluster, DeploymentProfile::Home) {
            PackGateDecision::Blocked { reasons } => {
                assert!(reasons.iter().any(|r| r.contains("no suporta el perfil")));
            }
            other => panic!("Esperava bloqueig en perfil Home 4GB, rebut: {other:?}"),
        }

        // 8 GB / 160 GB amd64 VPS -> Allowed
        let mut vps_cluster = ClusterInventory::default();
        vps_cluster.add_node(NodeInventory {
            node_id: "vps-hetzner-01".into(),
            hostname: "bitxu-vps".into(),
            role: NodeRole::Controller,
            arch: Arch::Amd64,
            cpu_cores: 4.0,
            ram_mb: 8192,
            disk_gb: 160.0,
            accelerators: vec![],
        });
        match evaluate_pack_hardware_gate(&pack, &modules, &vps_cluster, DeploymentProfile::Vps) {
            PackGateDecision::Allowed { plan, .. } => {
                assert_eq!(plan.len(), 3);
            }
            other => panic!("Esperava Pack Pime permès a VPS 8GB, rebut: {other:?}"),
        }
    }

    #[test]
    fn pack_llar_allowed_on_arm64_home_cluster() {
        let mut modules = BTreeMap::new();
        modules.insert("immich".into(), mk_module("immich", 1.5, 1536, 50.0, vec![]));
        modules.insert(
            "vaultwarden".into(),
            mk_module("vaultwarden", 0.25, 128, 2.0, vec![]),
        );

        let pack = BitxuPackManifest {
            schema_version: "1.0".into(),
            id: "pack-llar".into(),
            name: "Pack Llar".into(),
            tagline: "Llar sobirana".into(),
            description: "Fotos i contrasenyes".into(),
            target_audience: PackTargetAudience::Home,
            recommended_profiles: vec![DeploymentProfile::Home],
            identity_profile: IdentityProfile::IdentityLite,
            replaces: vec!["Google Photos".into(), "1Password".into()],
            modules: vec![
                PackModuleRef {
                    id: "immich".into(),
                    version: "1.0.0".into(),
                    optional: false,
                },
                PackModuleRef {
                    id: "vaultwarden".into(),
                    version: "1.0.0".into(),
                    optional: false,
                },
            ],
            aggregate_hardware_requirements: AggregateHardwareRequirements {
                min_cpu_cores: 2.0,
                min_ram_mb: 2048,
                min_disk_gb: 60.0,
                supported_arches: vec![Arch::Arm64, Arch::Amd64],
            },
        };

        let mut home_cluster = ClusterInventory::default();
        home_cluster.add_node(NodeInventory {
            node_id: "ctrl-arm".into(),
            hostname: "opi".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 128.0,
            accelerators: vec![],
        });

        match evaluate_pack_hardware_gate(&pack, &modules, &home_cluster, DeploymentProfile::Home) {
            PackGateDecision::Allowed { plan, .. } => assert_eq!(plan.len(), 2),
            other => panic!("Esperava Pack Llar permès a ARM64 Home, rebut: {other:?}"),
        }
    }
}
