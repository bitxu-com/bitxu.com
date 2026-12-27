use crate::inventory::{Arch, ClusterInventory, NodeInventory, NodeRole, StorageClass};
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
    BaseServer,
    DedicatedNode,
    ClusterPool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateChannel {
    Stable,
    Pinned,
    Rolling,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModulePodSpec {
    pub name: String,
    pub role: String,
    pub image: String,
    pub repo_url: String,
    #[serde(default)]
    pub digest: Option<String>,
    #[serde(default)]
    pub update_channel: Option<UpdateChannel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketplaceMetadata {
    pub summary: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub homepage_url: Option<String>,
    #[serde(default)]
    pub source_repo: Option<String>,
    #[serde(default)]
    pub verified: Option<bool>,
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
    #[serde(default)]
    pub ephemeral_pod: bool,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub subdomain: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub webhook_callback: Option<String>,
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoragePolicy {
    #[default]
    Auto,
    PreferAdvancedS3,
    LocalPrimaryS3Backup,
    LocalOnly,
}

impl StoragePolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::PreferAdvancedS3 => "prefer_advanced_s3",
            Self::LocalPrimaryS3Backup => "local_primary_s3_backup",
            Self::LocalOnly => "local_only",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageVolumeSpec {
    pub name: String,
    pub storage_class: StorageClass,
    #[serde(default)]
    pub storage_policy: Option<StoragePolicy>,
    pub size_gb: f64,
    pub mount_path: String,
    #[serde(default)]
    pub filesystem_name: Option<String>,
    #[serde(default)]
    pub backupable: Option<bool>,
}

impl StorageVolumeSpec {
    pub fn effective_policy(&self) -> StoragePolicy {
        self.storage_policy.unwrap_or(StoragePolicy::Auto)
    }
}

fn default_backup_paths() -> Vec<String> {
    vec!["/data".into()]
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpTransport {
    JsonrpcHttp,
    StreamableHttp,
    Sse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpAuthMode {
    MeshToken,
    Jwt,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpRiskLevel {
    Read,
    Write,
    Destructive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpToolHint {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub mutating: bool,
    #[serde(default = "default_risk_read")]
    pub risk_level: McpRiskLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpServerSpec {
    pub enabled: bool,
    #[serde(default = "default_mcp_transport")]
    pub transport: McpTransport,
    #[serde(default = "default_mcp_path")]
    pub path: String,
    #[serde(default)]
    pub service_name: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default = "default_mcp_auth")]
    pub auth_mode: McpAuthMode,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub health_tool: Option<String>,
    #[serde(default)]
    pub default_tools: Vec<McpToolHint>,
}

fn default_mcp_transport() -> McpTransport {
    McpTransport::JsonrpcHttp
}

fn default_mcp_path() -> String {
    "/mcp".into()
}

fn default_mcp_auth() -> McpAuthMode {
    McpAuthMode::MeshToken
}

fn default_risk_read() -> McpRiskLevel {
    McpRiskLevel::Read
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleBackupSpec {
    pub filesystem_name: String,
    #[serde(default = "default_backup_paths")]
    pub paths: Vec<String>,
    #[serde(default = "default_true")]
    pub supports_online_snapshot: bool,
    #[serde(default)]
    pub default_enabled: bool,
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
    pub mcp: Option<McpServerSpec>,
    #[serde(default)]
    pub supported_profiles: Vec<DeploymentProfile>,
    #[serde(default)]
    pub exposure_policy: Option<ExposurePolicy>,
    #[serde(default)]
    pub state_model: Option<StateModel>,
    #[serde(default)]
    pub category: Option<ModuleCategory>,
    #[serde(default)]
    pub github_repo: Option<String>,
    #[serde(default)]
    pub pods: Vec<ModulePodSpec>,
    #[serde(default)]
    pub marketplace: Option<MarketplaceMetadata>,
    #[serde(default)]
    pub replaces: Vec<String>,
    #[serde(default)]
    pub backup: Option<ModuleBackupSpec>,
}

pub fn expected_github_repo_name(module_id: &str) -> String {
    format!("bitxu-mod-{module_id}")
}

pub fn is_valid_bitxu_github_repo(repo_name: &str) -> bool {
    repo_name
        .strip_prefix("bitxu-mod-")
        .is_some_and(|id| is_valid_slug(id, 2, 41))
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

    pub fn resolved_onboarding_subdomain(&self) -> Option<String> {
        if !self.setup_wizard.enabled {
            return None;
        }
        if self.setup_wizard.ephemeral_pod {
            Some(
                self.setup_wizard
                    .subdomain
                    .clone()
                    .unwrap_or_else(|| format!("setup-{}", self.id)),
            )
        } else {
            self.dns_routes.first().map(|r| r.subdomain.clone())
        }
    }

    pub fn onboarding_url(&self, dns_domain: &str) -> Option<String> {
        if !self.setup_wizard.enabled {
            return None;
        }
        let sub = self.resolved_onboarding_subdomain()?;
        let use_tls = self.dns_routes.first().map(|r| r.tls).unwrap_or(true);
        let scheme = if use_tls { "https" } else { "http" };
        Some(format!("{scheme}://{sub}.{dns_domain}{}", self.setup_wizard.path))
    }

    pub fn declared_filesystem_name(&self) -> Option<String> {
        if let Some(ref b) = self.backup {
            return Some(b.filesystem_name.clone());
        }
        let vols = self.storage.as_ref().map(|s| s.volumes.as_slice()).unwrap_or(&[]);
        if let Some(v) = vols.iter().find(|v| v.backupable != Some(false) && v.filesystem_name.is_some()) {
            return v.filesystem_name.clone();
        }
        vols.iter()
            .find(|v| v.backupable != Some(false))
            .map(|v| format!("{}-{}", self.id, v.name))
    }

    pub fn declared_filesystems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(ref b) = self.backup {
            out.push(b.filesystem_name.clone());
        }
        if let Some(ref st) = self.storage {
            for v in &st.volumes {
                if v.backupable == Some(false) {
                    continue;
                }
                let fs_name = v
                    .filesystem_name
                    .clone()
                    .unwrap_or_else(|| format!("{}-{}", self.id, v.name));
                if !out.contains(&fs_name) {
                    out.push(fs_name);
                }
            }
        }
        out
    }

    pub fn effective_mcp_spec(&self) -> Option<McpServerSpec> {
        let default_health = format!("{}_health", self.id.replace('-', "_"));
        if let Some(ref spec) = self.mcp {
            if !spec.enabled {
                return None;
            }
            let mut resolved = spec.clone();
            if resolved.service_name.is_none() {
                resolved.service_name = self.dns_routes.first().map(|r| r.service_name.clone());
            }
            if resolved.port.is_none() {
                resolved.port = self.dns_routes.first().map(|r| r.port);
            }
            if resolved.health_tool.is_none() {
                resolved.health_tool = Some(default_health.clone());
            }
            if resolved.default_tools.is_empty() {
                resolved.default_tools.push(McpToolHint {
                    name: resolved
                        .health_tool
                        .clone()
                        .unwrap_or_else(|| default_health.clone()),
                    description: format!("Comprova la salut del servei MCP de {}", self.name),
                    mutating: false,
                    risk_level: McpRiskLevel::Read,
                });
            }
            return Some(resolved);
        }
        if self.provides_mcp == Some(true) {
            return Some(McpServerSpec {
                enabled: true,
                transport: McpTransport::JsonrpcHttp,
                path: default_mcp_path(),
                service_name: self.dns_routes.first().map(|r| r.service_name.clone()),
                port: self.dns_routes.first().map(|r| r.port),
                auth_mode: McpAuthMode::MeshToken,
                capabilities: vec![self.id.clone(), "health".into()],
                health_tool: Some(default_health.clone()),
                default_tools: vec![McpToolHint {
                    name: default_health,
                    description: format!("Comprova l'estat operatiu de {}", self.name),
                    mutating: false,
                    risk_level: McpRiskLevel::Read,
                }],
            });
        }
        None
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        if !matches!(self.schema_version.as_str(), "1.0" | "1.1" | "1.2") {
            errs.push(format!(
                "schema_version '{}' no suportada (esperat '1.0', '1.1' o '1.2')",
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
        if self.setup_wizard.ephemeral_pod && !self.setup_wizard.enabled {
            errs.push("setup_wizard.ephemeral_pod requereix setup_wizard.enabled = true".into());
        }
        if let Some(ref sub) = self.setup_wizard.subdomain {
            if !is_valid_subdomain(sub) {
                errs.push(format!("setup_wizard.subdomain invàlid '{sub}'"));
            }
        }
        if self.setup_wizard.port == Some(0) {
            errs.push("setup_wizard.port ha de ser >= 1".into());
        }
        if let Some(ref gh_repo) = self.github_repo {
            let parts: Vec<&str> = gh_repo.split('/').collect();
            let expected = expected_github_repo_name(&self.id);
            if parts.len() != 2 || parts[0].trim().is_empty() || parts[1] != expected {
                errs.push(format!(
                    "github_repo '{gh_repo}' ha de seguir el format 'owner/{expected}'"
                ));
            }
        }
        for pod in &self.pods {
            if !is_valid_slug(&pod.name, 2, 63) {
                errs.push(format!("nom de pod invàlid '{}'", pod.name));
            }
            if pod.role.trim().is_empty() {
                errs.push(format!("el pod '{}' ha d'indicar un 'role'", pod.name));
            }
            if pod.image.trim().is_empty() {
                errs.push(format!("el pod '{}' ha d'indicar una 'image'", pod.name));
            }
            if Url::parse(&pod.repo_url).is_err() {
                errs.push(format!(
                    "repo_url invàlida al pod '{}': '{}'",
                    pod.name, pod.repo_url
                ));
            }
        }
        if let Some(ref mp) = self.marketplace {
            if mp.summary.trim().is_empty() {
                errs.push("marketplace.summary no pot ser buit".into());
            }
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
                if let Some(ref fs_name) = vol.filesystem_name {
                    if !is_valid_slug(fs_name, 2, 41) {
                        errs.push(format!("filesystem_name invàlid '{}' al volum '{}'", fs_name, vol.name));
                    }
                }
            }
        }
        if let Some(ref mcp) = self.mcp {
            if !mcp.path.starts_with('/') {
                errs.push(format!("mcp.path '{}' ha de començar per '/'", mcp.path));
            }
            if mcp.port == Some(0) {
                errs.push("mcp.port ha de ser >= 1".into());
            }
            if let Some(ref ht) = mcp.health_tool {
                if ht.trim().is_empty() {
                    errs.push("mcp.health_tool no pot ser buit".into());
                }
            }
            for tool in &mcp.default_tools {
                if tool.name.trim().is_empty() || tool.description.trim().is_empty() {
                    errs.push("cada eina a mcp.default_tools requereix name i description no buits".into());
                }
            }
        }
        if let Some(ref bk) = self.backup {
            if !is_valid_slug(&bk.filesystem_name, 2, 41) {
                errs.push(format!("backup.filesystem_name invàlid '{}'", bk.filesystem_name));
            }
            for p in &bk.paths {
                if !p.starts_with('/') {
                    errs.push(format!("backup.paths '{p}' ha de començar per '/'"));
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
        Placement::BaseServer => {
            let target_node = if let Some(pref) = preferred_node_id {
                cluster.get_node(pref)
            } else {
                cluster
                    .nodes
                    .values()
                    .find(|n| n.role == NodeRole::Controller)
                    .or_else(|| cluster.nodes.values().next())
            };
            let Some(node) = target_node else {
                return HardwareGateDecision::Blocked {
                    reasons: vec!["No hi ha cap node controlador disponible per a 'base_server'".into()],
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
        }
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
                ephemeral_pod: false,
                image: None,
                subdomain: None,
                port: None,
                webhook_callback: None,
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
                    storage_policy: None,
                    size_gb: 1.0,
                    mount_path: "/data".into(),
                    filesystem_name: Some("hello-data".into()),
                    backupable: Some(true),
                }],
            }),
            provides_mcp: Some(false),
            mcp: None,
            supported_profiles: vec![],
            exposure_policy: None,
            state_model: None,
            category: None,
            github_repo: None,
            pods: vec![],
            marketplace: None,
            replaces: vec![],
            backup: Some(ModuleBackupSpec {
                filesystem_name: "hello-data".into(),
                paths: vec!["/data".into()],
                supports_online_snapshot: true,
                default_enabled: false,
            }),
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

    #[test]
    fn validates_base_server_placement_pod_repos_and_github_naming() {
        assert_eq!(expected_github_repo_name("notes"), "bitxu-mod-notes");
        assert!(is_valid_bitxu_github_repo("bitxu-mod-notes"));
        assert!(!is_valid_bitxu_github_repo("n8n-nodes-notes"));
        assert!(!is_valid_bitxu_github_repo("bitxu-mod-A"));

        let mut cluster = ClusterInventory::default();
        cluster.add_node(NodeInventory {
            node_id: "ctrl-01".into(),
            hostname: "ctrl-01".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 64.0,
            accelerators: vec![],
        });
        cluster.add_node(NodeInventory {
            node_id: "worker-01".into(),
            hostname: "worker-01".into(),
            role: NodeRole::StackableNode,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 256.0,
            accelerators: vec![],
        });

        let mut base_mod = sample_manifest(128, "1.0.0");
        base_mod.schema_version = "1.2".into();
        base_mod.id = "notes".into();
        base_mod.namespace = "mod-notes".into();
        base_mod.github_repo = Some("acme/bitxu-mod-notes".into());
        base_mod.hardware_requirements.placement = Placement::BaseServer;
        base_mod.pods = vec![ModulePodSpec {
            name: "notes-web".into(),
            role: "server".into(),
            image: "ghcr.io/acme/bitxu-mod-notes:1.0.0".into(),
            repo_url: "https://github.com/acme/bitxu-mod-notes".into(),
            digest: None,
            update_channel: Some(UpdateChannel::Stable),
        }];
        base_mod.marketplace = Some(MarketplaceMetadata {
            summary: "Bloc de notes markdown".into(),
            icon: Some("notes".into()),
            tags: vec!["base-server".into()],
            homepage_url: None,
            source_repo: Some("https://github.com/acme/bitxu-mod-notes".into()),
            verified: Some(false),
        });
        assert!(base_mod.validate().is_ok());
        assert_eq!(
            evaluate_hardware_gate(&base_mod, &cluster, None),
            HardwareGateDecision::Allowed {
                target_node_id: "ctrl-01".into()
            }
        );

        base_mod.setup_wizard.ephemeral_pod = true;
        base_mod.setup_wizard.subdomain = Some("setup-notes".into());
        base_mod.setup_wizard.port = Some(8081);
        assert_eq!(
            base_mod.resolved_onboarding_subdomain().as_deref(),
            Some("setup-notes")
        );
        assert!(base_mod.validate().is_ok());

        base_mod.github_repo = Some("acme/wrong-name".into());
        assert!(base_mod.validate().is_err());
    }

    #[test]
    fn validates_backup_filesystem_declaration() {
        let mut m = sample_manifest(256, "1.0.0");
        assert_eq!(m.declared_filesystem_name().as_deref(), Some("hello-data"));
        assert_eq!(m.declared_filesystems(), vec!["hello-data".to_string()]);
        assert!(m.validate().is_ok());

        m.backup = Some(ModuleBackupSpec {
            filesystem_name: "INVALID_FS".into(),
            paths: vec!["relative/path".into()],
            supports_online_snapshot: true,
            default_enabled: true,
        });
        assert!(m.validate().is_err());

        m.backup = None;
        if let Some(ref mut st) = m.storage {
            st.volumes[0].filesystem_name = None;
        }
        assert_eq!(m.declared_filesystem_name().as_deref(), Some("hello-bitxu-data"));
    }

    #[test]
    fn validates_and_derives_default_mcp_spec() {
        let mut m = sample_manifest(256, "1.0.0");
        assert!(m.effective_mcp_spec().is_none());

        m.provides_mcp = Some(true);
        let derived = m.effective_mcp_spec().expect("provides_mcp derives spec");
        assert_eq!(derived.path, "/mcp");
        assert_eq!(derived.health_tool.as_deref(), Some("hello_bitxu_health"));
        assert_eq!(derived.service_name.as_deref(), Some("hello-web"));
        assert_eq!(derived.port, Some(8080));

        m.mcp = Some(McpServerSpec {
            enabled: true,
            transport: McpTransport::JsonrpcHttp,
            path: "no-leading-slash".into(),
            service_name: None,
            port: Some(0),
            auth_mode: McpAuthMode::Jwt,
            capabilities: vec![],
            health_tool: Some(" ".into()),
            default_tools: vec![McpToolHint {
                name: "".into(),
                description: "desc".into(),
                mutating: false,
                risk_level: McpRiskLevel::Read,
            }],
        });
        assert!(m.validate().is_err());
    }
}
