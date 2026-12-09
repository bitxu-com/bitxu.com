use crate::inventory::{Arch, ClusterInventory, NodeInventory, StorageClass};
use crate::sync::DeploymentProfile;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposurePolicy {
    LocalOnly,
    TunnelProxy,
    PublicIngress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateModel {
    SingleInstance,
    PatronSyncLog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleCategory {
    Identity,
    Media,
    Files,
    Mail,
    Subscriptions,
    Security,
    Automation,
    Agentic,
    Mesh,
    Ai,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    DedicatedNode,
    ClusterPool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareRequirements {
    pub min_cpu_cores: f64,
    pub min_ram_mb: u64,
    pub min_disk_gb: f64,
    pub supported_arches: Vec<Arch>,
    #[serde(default)]
    pub required_accelerators: Vec<String>,
    pub placement: Placement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartSpec {
    pub reference: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DnsRoute {
    pub subdomain: String,
    pub service_name: String,
    pub port: u16,
    pub tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupWizardSpec {
    pub enabled: bool,
    pub path: String,
    pub ready_probe: String,
    pub completion_endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentitySpec {
    pub needs_sso: bool,
    #[serde(default)]
    pub oidc_client: Option<String>,
    #[serde(default)]
    pub ldap_groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageVolumeSpec {
    pub name: String,
    pub storage_class: StorageClass,
    pub size_gb: f64,
    pub mount_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageSpec {
    pub volumes: Vec<StorageVolumeSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BitxuModuleManifest {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub version: String,
    pub vendor: String,
    pub namespace: String,
    pub repo_url: String,
    pub changelog_url: String,
    pub hardware_requirements: HardwareRequirements,
    pub chart: ChartSpec,
    pub dns_routes: Vec<DnsRoute>,
    pub setup_wizard: SetupWizardSpec,
    #[serde(default)]
    pub identity: Option<IdentitySpec>,
    #[serde(default)]
    pub storage: Option<StorageSpec>,
    #[serde(default)]
    pub provides_mcp: Option<bool>,
    #[serde(default)]
    pub supported_profiles: Vec<DeploymentProfile>,
    #[serde(default)]
    pub exposure_policy: Option<ExposurePolicy>,
    #[serde(default)]
    pub state_model: Option<StateModel>,
    #[serde(default)]
    pub category: Option<ModuleCategory>,
    #[serde(default)]
    pub replaces: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let core_and_build = raw.split('+').next().unwrap_or(raw);
        let mut parts = core_and_build.splitn(2, '-');
        let core = parts.next().unwrap_or("");
        let pre = parts.next().map(str::to_string);
        if let Some(ref p) = pre {
            if p.is_empty()
                || !p
                    .split('.')
                    .all(|seg| !seg.is_empty() && seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            {
                return Err(format!("Pre-release SemVer invàlida a '{raw}'"));
            }
        }
        let nums: Vec<&str> = core.split('.').collect();
        if nums.len() != 3 {
            return Err(format!("Versió '{raw}' no segueix MAJOR.MINOR.PATCH"));
        }
        for seg in &nums {
            if seg.is_empty() || !seg.chars().all(|c| c.is_ascii_digit()) {
                return Err(format!("Component numèric SemVer invàlid a '{raw}'"));
            }
            if seg.len() > 1 && seg.starts_with('0') {
                return Err(format!("Zero inicial prohibit a SemVer '{raw}'"));
            }
        }
        Ok(Self {
            major: nums[0].parse().map_err(|e| format!("{e}"))?,
            minor: nums[1].parse().map_err(|e| format!("{e}"))?,
            patch: nums[2].parse().map_err(|e| format!("{e}"))?,
            pre,
        })
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn is_valid_slug(s: &str, min_len: usize, max_len: usize) -> bool {
    if s.len() < min_len || s.len() > max_len {
        return false;
    }
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_valid_subdomain(s: &str) -> bool {
    if s.is_empty() || s.len() > 63 || s.starts_with('-') || s.ends_with('-') {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl BitxuModuleManifest {
    pub fn supports_profile(&self, profile: DeploymentProfile) -> bool {
        self.supported_profiles.is_empty() || self.supported_profiles.contains(&profile)
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        if self.schema_version != "1.0" && self.schema_version != "1.1" {
            errs.push(format!(
                "schema_version '{}' no suportada (esperat '1.0' o '1.1')",
                self.schema_version
            ));
        }
        if !is_valid_slug(&self.id, 2, 41) {
            errs.push(format!("id '{}' invàlid", self.id));
        }
        if self.name.trim().is_empty() {
            errs.push("name no pot ser buit".into());
        }
        if self.vendor.trim().is_empty() {
            errs.push("vendor no pot ser buit".into());
        }
        let expected_ns = format!("mod-{}", self.id);
        if self.namespace != expected_ns {
            errs.push(format!(
                "namespace '{}' ha de ser '{expected_ns}'",
                self.namespace
            ));
        }
        if let Err(e) = SemVer::parse(&self.version) {
            errs.push(e);
        }
        if Url::parse(&self.repo_url).is_err() {
            errs.push(format!("repo_url invàlida: '{}'", self.repo_url));
        }
        if Url::parse(&self.changelog_url).is_err() {
            errs.push(format!("changelog_url invàlida: '{}'", self.changelog_url));
        }
        if self.hardware_requirements.min_cpu_cores <= 0.0 {
            errs.push("min_cpu_cores ha de ser > 0".into());
        }
        if self.hardware_requirements.min_ram_mb < 32 {
            errs.push("min_ram_mb ha de ser >= 32 MB".into());
        }
        if self.hardware_requirements.min_disk_gb < 0.0 {
            errs.push("min_disk_gb ha de ser >= 0".into());
        }
        if self.hardware_requirements.supported_arches.is_empty() {
            errs.push("supported_arches no pot ser buit".into());
        }
        if self.chart.reference.trim().is_empty() {
            errs.push("chart.reference no pot ser buit".into());
        }
        if self.chart.sha256.len() != 64
            || !self
                .chart
                .sha256
                .chars()
                .all(|c| matches!(c, '0'..='9' | 'a'..='f'))
        {
            errs.push("chart.sha256 ha de tenir 64 dígits hexadecimals en minúscula".into());
        }
        for route in &self.dns_routes {
            if !is_valid_subdomain(&route.subdomain) {
                errs.push(format!("subdomini DNS invàlid '{}'", route.subdomain));
            }
            if route.service_name.trim().is_empty() {
                errs.push("dns_routes.service_name no pot ser buit".into());
            }
            if route.port == 0 {
                errs.push("dns_routes.port ha de ser >= 1".into());
            }
        }
        if !self.setup_wizard.path.starts_with('/')
            || !self.setup_wizard.ready_probe.starts_with('/')
            || !self.setup_wizard.completion_endpoint.starts_with('/')
        {
            errs.push("totes les rutes de setup_wizard han de començar per '/'".into());
        }
        if let Some(ref st) = self.storage {
            for vol in &st.volumes {
                if !is_valid_slug(&vol.name, 2, 31) {
                    errs.push(format!("nom de volum invàlid '{}'", vol.name));
                }
                if vol.size_gb <= 0.0 {
                    errs.push(format!("size_gb de '{}' ha de ser > 0", vol.name));
                }
                if !vol.mount_path.starts_with('/') {
                    errs.push(format!("mount_path de '{}' ha de començar per '/'", vol.name));
                }
            }
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum HardwareGateDecision {
    Allowed { target_node_id: String },
    Blocked { reasons: Vec<String> },
}

fn check_node_against_reqs(node: &NodeInventory, req: &HardwareRequirements) -> Vec<String> {
    let mut reasons = Vec::new();
    if !req.supported_arches.contains(&node.arch) {
        reasons.push(format!(
            "Arquitectura '{}' incompatible amb el node '{}' ('{}')",
            req.supported_arches
                .iter()
                .map(|a| a.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            node.node_id,
            node.arch.as_str()
        ));
    }
    if node.cpu_cores + f64::EPSILON < req.min_cpu_cores {
        reasons.push(format!(
            "CPU insuficient a '{}': calen {:.2} cores però només n'hi ha {:.2}",
            node.node_id, req.min_cpu_cores, node.cpu_cores
        ));
    }
    if node.ram_mb < req.min_ram_mb {
        reasons.push(format!(
            "RAM insuficient a '{}': calen {} MB però només n'hi ha {} MB",
            node.node_id, req.min_ram_mb, node.ram_mb
        ));
    }
    if node.disk_gb + f64::EPSILON < req.min_disk_gb {
        reasons.push(format!(
            "Disc insuficient a '{}': calen {:.1} GB però només n'hi ha {:.1} GB",
            node.node_id, req.min_disk_gb, node.disk_gb
        ));
    }
    for acc in &req.required_accelerators {
        if !node.accelerators.iter().any(|a| a == acc) {
            reasons.push(format!(
                "Falta l'accelerador requerit '{}' al node '{}'",
                acc, node.node_id
            ));
        }
    }
    reasons
}

pub fn evaluate_hardware_gate(
    manifest: &BitxuModuleManifest,
    cluster: &ClusterInventory,
    preferred_node_id: Option<&str>,
) -> HardwareGateDecision {
    if let Err(reasons) = manifest.validate() {
        return HardwareGateDecision::Blocked { reasons };
    }
    if cluster.nodes.is_empty() {
        return HardwareGateDecision::Blocked {
            reasons: vec!["El clúster no té cap node actiu registrat".into()],
        };
    }

    let req = &manifest.hardware_requirements;
    match req.placement {
        Placement::DedicatedNode => {
            if let Some(pref) = preferred_node_id {
                let Some(node) = cluster.get_node(pref) else {
                    return HardwareGateDecision::Blocked {
                        reasons: vec![format!("El node destí '{pref}' no existeix al clúster")],
                    };
                };
                let reasons = check_node_against_reqs(node, req);
                if reasons.is_empty() {
                    HardwareGateDecision::Allowed {
                        target_node_id: node.node_id.clone(),
                    }
                } else {
                    HardwareGateDecision::Blocked { reasons }
                }
            } else {
                let mut all_reasons = Vec::new();
                for node in cluster.nodes.values() {
                    let reasons = check_node_against_reqs(node, req);
                    if reasons.is_empty() {
                        return HardwareGateDecision::Allowed {
                            target_node_id: node.node_id.clone(),
                        };
                    }
                    all_reasons.extend(reasons);
                }
                HardwareGateDecision::Blocked {
                    reasons: all_reasons,
                }
            }
        }
        Placement::ClusterPool => {
            let mut reasons = Vec::new();
            let total_cpu = cluster.total_cpu_cores();
            let total_ram = cluster.total_ram_mb();
            let total_disk = cluster.total_disk_gb();
            if total_cpu + f64::EPSILON < req.min_cpu_cores {
                reasons.push(format!(
                    "CPU total del clúster insuficient: calen {:.2} cores però el pool en suma {:.2}",
                    req.min_cpu_cores, total_cpu
                ));
            }
            if total_ram < req.min_ram_mb {
                reasons.push(format!(
                    "RAM total del clúster insuficient: calen {} MB però el pool en suma {} MB",
                    req.min_ram_mb, total_ram
                ));
            }
            if total_disk + f64::EPSILON < req.min_disk_gb {
                reasons.push(format!(
                    "Disc total del clúster insuficient: calen {:.1} GB però el pool en suma {:.1} GB",
                    req.min_disk_gb, total_disk
                ));
            }

            let candidate = if let Some(pref) = preferred_node_id {
                match cluster.get_node(pref) {
                    Some(n) => {
                        if !req.supported_arches.contains(&n.arch) {
                            reasons.push(format!(
                                "El node preferit '{}' té arquitectura '{}' no suportada",
                                pref,
                                n.arch.as_str()
                            ));
                        }
                        for acc in &req.required_accelerators {
                            if !n.accelerators.iter().any(|a| a == acc) {
                                reasons.push(format!(
                                    "Al node preferit '{}' li falta l'accelerador '{}'",
                                    pref, acc
                                ));
                            }
                        }
                        Some(n.node_id.clone())
                    }
                    None => {
                        reasons.push(format!("El node preferit '{pref}' no existeix al clúster"));
                        None
                    }
                }
            } else {
                let matching_node = cluster.nodes.values().find(|n| {
                    req.supported_arches.contains(&n.arch)
                        && req
                            .required_accelerators
                            .iter()
                            .all(|acc| n.accelerators.iter().any(|a| a == acc))
                });
                if matching_node.is_none() {
                    reasons.push(
                        "Cap node del clúster compleix l'arquitectura i acceleradors requerits".into(),
                    );
                }
                matching_node.map(|n| n.node_id.clone())
            };

            match (reasons.is_empty(), candidate) {
                (true, Some(target_node_id)) => HardwareGateDecision::Allowed { target_node_id },
                _ => HardwareGateDecision::Blocked { reasons },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::NodeRole;

    fn sample_manifest(min_ram_mb: u64, version: &str) -> BitxuModuleManifest {
        BitxuModuleManifest {
            schema_version: "1.0".into(),
            id: "hello-bitxu".into(),
            name: "Hello Bitxu".into(),
            description: Some("Mòdul de prova".into()),
            version: version.into(),
            vendor: "Bitxu Labs".into(),
            namespace: "mod-hello-bitxu".into(),
            repo_url: "https://repo.bitxu.local/hello-bitxu".into(),
            changelog_url: "https://repo.bitxu.local/hello-bitxu/CHANGELOG.md".into(),
            hardware_requirements: HardwareRequirements {
                min_cpu_cores: 0.5,
                min_ram_mb,
                min_disk_gb: 2.0,
                supported_arches: vec![Arch::Arm64],
                required_accelerators: vec![],
                placement: Placement::DedicatedNode,
            },
            chart: ChartSpec {
                reference: "oci://registry.bitxu.local/hello-bitxu:1.0.0".into(),
                sha256: "a".repeat(64),
            },
            dns_routes: vec![DnsRoute {
                subdomain: "hello".into(),
                service_name: "hello-web".into(),
                port: 8080,
                tls: true,
            }],
            setup_wizard: SetupWizardSpec {
                enabled: true,
                path: "/setup".into(),
                ready_probe: "/healthz".into(),
                completion_endpoint: "/api/setup/status".into(),
            },
            identity: Some(IdentitySpec {
                needs_sso: true,
                oidc_client: Some("hello-bitxu".into()),
                ldap_groups: vec!["bitxu-users".into()],
            }),
            storage: Some(StorageSpec {
                volumes: vec![StorageVolumeSpec {
                    name: "data".into(),
                    storage_class: StorageClass::BitxuPool,
                    size_gb: 1.0,
                    mount_path: "/data".into(),
                }],
            }),
            provides_mcp: Some(false),
            supported_profiles: vec![],
            exposure_policy: None,
            state_model: None,
            category: None,
            replaces: vec![],
        }
    }

    fn sample_cluster() -> ClusterInventory {
        let mut cluster = ClusterInventory::default();
        cluster.add_node(NodeInventory {
            node_id: "node-1".into(),
            hostname: "rpi-01".into(),
            role: NodeRole::StackableNode,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 128.0,
            accelerators: vec![],
        });
        cluster
    }

    #[test]
    fn allows_compatible_manifest_and_blocks_excessive_upgrade() {
        let cluster = sample_cluster();
        let v1 = sample_manifest(256, "1.0.0");
        assert!(v1.validate().is_ok());
        assert_eq!(
            evaluate_hardware_gate(&v1, &cluster, Some("node-1")),
            HardwareGateDecision::Allowed {
                target_node_id: "node-1".into()
            }
        );

        let v2 = sample_manifest(65536, "2.0.0");
        match evaluate_hardware_gate(&v2, &cluster, Some("node-1")) {
            HardwareGateDecision::Blocked { reasons } => {
                assert!(reasons.iter().any(|r| r.contains("65536 MB")));
            }
            other => panic!("esperava bloqueig per RAM, rebut: {other:?}"),
        }
    }

    #[test]
    fn compares_semver_versions_correctly() {
        let v1 = SemVer::parse("1.0.0").unwrap();
        let v1_rc = SemVer::parse("1.0.0-rc.1").unwrap();
        let v2 = SemVer::parse("2.0.0").unwrap();
        assert!(v1 > v1_rc);
        assert!(v2 > v1);
    }

    #[test]
    fn blocks_missing_accelerator_even_when_ram_fits() {
        let cluster = sample_cluster();
        let mut llm = sample_manifest(512, "1.0.0");
        llm.hardware_requirements.required_accelerators = vec!["npu-rknn".into()];
        match evaluate_hardware_gate(&llm, &cluster, Some("node-1")) {
            HardwareGateDecision::Blocked { reasons } => {
                assert!(reasons.iter().any(|r| r.contains("npu-rknn")));
            }
            other => panic!("esperava bloqueig per accelerador, rebut: {other:?}"),
        }
    }
}
