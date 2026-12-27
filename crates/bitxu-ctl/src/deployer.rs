use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use bitxu_core::inventory::NodeInventory;
use bitxu_core::module::{BitxuModuleManifest, Placement};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodStatusInfo {
    pub name: String,
    pub namespace: String,
    pub layer: String,
    #[serde(default)]
    pub module_id: Option<String>,
    pub node_id: String,
    pub phase: String,
    pub ready: bool,
    pub restarts: u32,
    pub cpu_millicores: u64,
    pub memory_mb: u64,
    #[serde(default)]
    pub containers: Vec<String>,
}

pub fn classify_namespace_layer(ns: &str) -> &'static str {
    match ns {
        "bitxu-system" => "system",
        "longhorn-system" => "storage",
        "kube-system" | "kube-public" | "kube-node-lease" => "cluster",
        other if other.starts_with("mod-") => "module",
        _ => "other",
    }
}

pub fn parse_k8s_cpu_millicores(raw: &str) -> u64 {
    let s = raw.trim();
    if let Some(n) = s.strip_suffix('n') {
        return n.parse::<u64>().unwrap_or(0) / 1_000_000;
    }
    if let Some(u) = s.strip_suffix('u') {
        return u.parse::<u64>().unwrap_or(0) / 1_000;
    }
    if let Some(m) = s.strip_suffix('m') {
        return m.parse::<u64>().unwrap_or(0);
    }
    (s.parse::<f64>().unwrap_or(0.0) * 1000.0).round() as u64
}

pub fn parse_k8s_memory_mb(raw: &str) -> u64 {
    let s = raw.trim();
    if let Some(v) = s.strip_suffix("Ki") {
        return v.parse::<u64>().unwrap_or(0) / 1024;
    }
    if let Some(v) = s.strip_suffix("Mi") {
        return v.parse::<u64>().unwrap_or(0);
    }
    if let Some(v) = s.strip_suffix("Gi") {
        return v.parse::<u64>().unwrap_or(0) * 1024;
    }
    s.parse::<u64>().unwrap_or(0) / (1024 * 1024)
}

pub fn parse_k8s_pods_list(pods_json: &Value, metrics_json: Option<&Value>) -> Vec<PodStatusInfo> {
    let mut metrics_map: BTreeMap<(String, String), (u64, u64)> = BTreeMap::new();
    if let Some(items) = metrics_json.and_then(|m| m.get("items")).and_then(Value::as_array) {
        for item in items {
            let ns = item["metadata"]["namespace"].as_str().unwrap_or("default").to_string();
            let name = item["metadata"]["name"].as_str().unwrap_or("").to_string();
            let mut cpu_m = 0u64;
            let mut mem_mb = 0u64;
            if let Some(cs) = item["containers"].as_array() {
                for c in cs {
                    cpu_m += c["usage"]["cpu"].as_str().map(parse_k8s_cpu_millicores).unwrap_or(0);
                    mem_mb += c["usage"]["memory"].as_str().map(parse_k8s_memory_mb).unwrap_or(0);
                }
            }
            metrics_map.insert((ns, name), (cpu_m, mem_mb));
        }
    }

    let Some(items) = pods_json.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .map(|p| {
            let ns = p["metadata"]["namespace"].as_str().unwrap_or("default").to_string();
            let name = p["metadata"]["name"].as_str().unwrap_or("pod").to_string();
            let labels = &p["metadata"]["labels"];
            let layer = labels["bitxu.com/layer"]
                .as_str()
                .unwrap_or_else(|| classify_namespace_layer(&ns))
                .to_string();
            let module_id = labels["bitxu.com/module"]
                .as_str()
                .or_else(|| labels["bitxu.com/module-id"].as_str())
                .or_else(|| ns.strip_prefix("mod-"))
                .map(ToOwned::to_owned);
            let node_id = p["spec"]["nodeName"].as_str().unwrap_or("unscheduled").to_string();
            let phase = p["status"]["phase"].as_str().unwrap_or("Unknown").to_string();
            let statuses = p["status"]["containerStatuses"].as_array();
            let ready = statuses
                .map(|arr| !arr.is_empty() && arr.iter().all(|c| c["ready"].as_bool() == Some(true)))
                .unwrap_or(phase == "Running");
            let restarts: u32 = statuses
                .map(|arr| {
                    arr.iter()
                        .map(|c| c["restartCount"].as_u64().unwrap_or(0) as u32)
                        .sum()
                })
                .unwrap_or(0);
            let containers = p["spec"]["containers"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|c| c["name"].as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let (cpu_millicores, memory_mb) = metrics_map
                .get(&(ns.clone(), name.clone()))
                .copied()
                .unwrap_or((15, 32));
            PodStatusInfo {
                name,
                namespace: ns,
                layer,
                module_id,
                node_id,
                phase,
                ready,
                restarts,
                cpu_millicores,
                memory_mb,
                containers,
            }
        })
        .collect()
}

fn simulated_module_pods(summary: &DeployedWorkloadSummary) -> Vec<PodStatusInfo> {
    let ns = &summary.namespace;
    let node = &summary.target_node_id;
    let id = &summary.module_id;
    let mut pods = if !summary.declared_pods.is_empty() {
        summary
            .declared_pods
            .iter()
            .map(|(pname, role)| {
                let (cpu, mem) = match role.as_str() {
                    "ml" => (260, 540),
                    "database" => (75, 176),
                    "cache" => (25, 48),
                    "worker" => (95, 180),
                    _ => (120, 210),
                };
                PodStatusInfo {
                    name: format!("{pname}-0"),
                    namespace: ns.clone(),
                    layer: "module".into(),
                    module_id: Some(id.clone()),
                    node_id: node.clone(),
                    phase: "Running".into(),
                    ready: true,
                    restarts: 0,
                    cpu_millicores: cpu,
                    memory_mb: mem,
                    containers: vec![role.clone()],
                }
            })
            .collect()
    } else {
        let specs: Vec<(&str, u64, u64, &str)> = match id.as_str() {
            "immich" => vec![
                ("immich-server", 180, 420, "server"),
                ("immich-machine-learning", 260, 540, "ml"),
                ("immich-postgres", 80, 192, "postgres"),
                ("immich-redis", 25, 48, "redis"),
            ],
            "nextcloud-office" => vec![
                ("nextcloud-web", 160, 320, "nextcloud"),
                ("collabora-online", 220, 460, "collabora"),
                ("nextcloud-postgres", 70, 160, "postgres"),
            ],
            "patron-core" => vec![
                ("patron-runtime", 120, 180, "patron"),
                ("patron-postgres", 70, 160, "postgres"),
            ],
            "stalwart-mail" => vec![
                ("stalwart-mail", 85, 190, "stalwart"),
            ],
            "authentik" => vec![
                ("authentik-server", 150, 420, "server"),
                ("authentik-worker", 110, 260, "worker"),
                ("authentik-postgres", 60, 140, "postgres"),
            ],
            _ => vec![],
        };

        if specs.is_empty() {
            vec![PodStatusInfo {
                name: format!("{id}-web-0"),
                namespace: ns.clone(),
                layer: "module".into(),
                module_id: Some(id.clone()),
                node_id: node.clone(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 65,
                memory_mb: 128,
                containers: vec![id.clone()],
            }]
        } else {
            specs
                .into_iter()
                .map(|(pname, cpu, mem, cname)| PodStatusInfo {
                    name: format!("{pname}-0"),
                    namespace: ns.clone(),
                    layer: "module".into(),
                    module_id: Some(id.clone()),
                    node_id: node.clone(),
                    phase: "Running".into(),
                    ready: true,
                    restarts: 0,
                    cpu_millicores: cpu,
                    memory_mb: mem,
                    containers: vec![cname.into()],
                })
                .collect()
        }
    };

    if summary.onboarding_pod_active {
        let ob_name = summary
            .onboarding_pod_name
            .clone()
            .unwrap_or_else(|| format!("{id}-onboarding"));
        pods.push(PodStatusInfo {
            name: format!("{ob_name}-0"),
            namespace: ns.clone(),
            layer: "module".into(),
            module_id: Some(id.clone()),
            node_id: node.clone(),
            phase: "Running".into(),
            ready: true,
            restarts: 0,
            cpu_millicores: 15,
            memory_mb: 32,
            containers: vec!["onboarding".into()],
        });
    }
    pods
}

#[derive(Debug, Clone, Default)]
pub struct DeployOptions {
    pub skip_onboarding_pod: bool,
    pub onboarding_webhook_url: Option<String>,
    pub onboarding_token: Option<String>,
    pub volume_storage_class_overrides: BTreeMap<String, String>,
    pub extra_env: Vec<(String, String)>,
    pub storage_s3_authorized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployedWorkloadSummary {
    pub module_id: String,
    pub version: String,
    pub namespace: String,
    pub target_node_id: String,
    pub backend: String,
    pub resources_applied: Vec<String>,
    #[serde(default)]
    pub declared_pods: Vec<(String, String)>,
    #[serde(default)]
    pub onboarding_pod_active: bool,
    #[serde(default)]
    pub onboarding_pod_name: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[async_trait]
pub trait ClusterDeployer: Send + Sync {
    fn backend_name(&self) -> &'static str;
    async fn label_node(&self, node: &NodeInventory) -> Result<(), String>;
    async fn deploy_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String>;
    async fn deploy_module_with_options(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
        _opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.deploy_module(manifest, target_node_id, dns_domain).await
    }
    async fn upgrade_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String>;
    async fn upgrade_module_with_options(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
        _opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.upgrade_module(manifest, target_node_id, dns_domain).await
    }
    async fn stop_onboarding_pod(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String>;
    async fn unmount_module(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String>;
    async fn drain_and_remove_node(&self, node_id: &str) -> Result<Vec<String>, String>;
    async fn list_pods(&self) -> Result<Vec<PodStatusInfo>, String>;
}

#[derive(Default)]
pub struct SimulatedDeployer {
    records: Arc<RwLock<Vec<DeployedWorkloadSummary>>>,
}

#[async_trait]
impl ClusterDeployer for SimulatedDeployer {
    fn backend_name(&self) -> &'static str {
        "simulated"
    }

    async fn label_node(&self, _node: &NodeInventory) -> Result<(), String> {
        Ok(())
    }

    async fn deploy_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.deploy_module_with_options(manifest, target_node_id, dns_domain, &DeployOptions::default())
            .await
    }

    async fn deploy_module_with_options(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        _dns_domain: &str,
        opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        let mut resources = vec![
            format!("namespace/{}", manifest.namespace),
            "networkpolicy/bitxu-module-isolation".into(),
            format!("deployment/{}", manifest.id),
        ];
        if let Some(ref st) = manifest.storage {
            for vol in &st.volumes {
                let sc = opts
                    .volume_storage_class_overrides
                    .get(&vol.name)
                    .map(String::as_str)
                    .unwrap_or_else(|| vol.storage_class.as_str());
                resources.push(format!("pvc/{}", vol.name));
                resources.push(format!("storagebinding/{}={sc}", vol.name));
            }
        }
        if opts.storage_s3_authorized {
            resources.push("networkpolicy/bitxu-storage-s3-egress".into());
        }
        for route in &manifest.dns_routes {
            resources.push(format!("service/{}", route.service_name));
            resources.push(format!("ingress/{}-{}", manifest.id, route.subdomain));
        }
        let spawn_onboarding = manifest.setup_wizard.enabled
            && manifest.setup_wizard.ephemeral_pod
            && !opts.skip_onboarding_pod;
        let onboarding_pod_name = if spawn_onboarding {
            let ob = format!("{}-onboarding", manifest.id);
            resources.push(format!("deployment/{ob}"));
            resources.push(format!("service/{ob}"));
            resources.push(format!("ingress/{ob}"));
            Some(ob)
        } else {
            None
        };
        let summary = DeployedWorkloadSummary {
            module_id: manifest.id.clone(),
            version: manifest.version.clone(),
            namespace: manifest.namespace.clone(),
            target_node_id: target_node_id.into(),
            backend: self.backend_name().into(),
            resources_applied: resources,
            declared_pods: manifest
                .pods
                .iter()
                .map(|p| (p.name.clone(), p.role.clone()))
                .collect(),
            onboarding_pod_active: spawn_onboarding,
            onboarding_pod_name,
            updated_at: Utc::now(),
        };
        let mut guard = self.records.write().await;
        guard.retain(|r| r.module_id != manifest.id);
        guard.push(summary.clone());
        Ok(summary)
    }

    async fn upgrade_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.deploy_module(manifest, target_node_id, dns_domain).await
    }

    async fn upgrade_module_with_options(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
        opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.deploy_module_with_options(manifest, target_node_id, dns_domain, opts)
            .await
    }

    async fn stop_onboarding_pod(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String> {
        let mut guard = self.records.write().await;
        if let Some(rec) = guard.iter_mut().find(|r| r.module_id == manifest.id) {
            rec.onboarding_pod_active = false;
            rec.onboarding_pod_name = None;
        }
        Ok(vec![
            format!("deployment/{}-onboarding (stopped)", manifest.id),
            format!("service/{}-onboarding (deleted)", manifest.id),
            format!("ingress/{}-onboarding (deleted)", manifest.id),
        ])
    }

    async fn unmount_module(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String> {
        let mut unmounted = Vec::new();
        for route in &manifest.dns_routes {
            unmounted.push(format!("ingress/{}-{}", manifest.id, route.subdomain));
            unmounted.push(format!("service/{}", route.service_name));
        }
        unmounted.push(format!("deployment/{}", manifest.id));
        if let Some(ref st) = manifest.storage {
            for vol in &st.volumes {
                unmounted.push(format!("pvc/{}", vol.name));
            }
        }
        unmounted.push("networkpolicy/bitxu-module-isolation".into());
        unmounted.push(format!("namespace/{}", manifest.namespace));
        self.records
            .write()
            .await
            .retain(|r| r.module_id != manifest.id);
        Ok(unmounted)
    }

    async fn drain_and_remove_node(&self, node_id: &str) -> Result<Vec<String>, String> {
        Ok(vec![format!("node/{node_id} (drained+removed)")])
    }

    async fn list_pods(&self) -> Result<Vec<PodStatusInfo>, String> {
        let mut pods = vec![
            PodStatusInfo {
                name: "bitxu-ctl-0".into(),
                namespace: "bitxu-system".into(),
                layer: "system".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 45,
                memory_mb: 64,
                containers: vec!["bitxu-ctl".into()],
            },
            PodStatusInfo {
                name: "bitxu-postgres-0".into(),
                namespace: "bitxu-system".into(),
                layer: "system".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 50,
                memory_mb: 112,
                containers: vec!["postgres".into()],
            },
            PodStatusInfo {
                name: "bitxu-paird-0".into(),
                namespace: "bitxu-system".into(),
                layer: "system".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 20,
                memory_mb: 24,
                containers: vec!["bitxu-paird".into()],
            },
            PodStatusInfo {
                name: "coredns-local-0".into(),
                namespace: "bitxu-system".into(),
                layer: "system".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 15,
                memory_mb: 28,
                containers: vec!["coredns".into()],
            },
            PodStatusInfo {
                name: "victorialogs-0".into(),
                namespace: "bitxu-system".into(),
                layer: "system".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 35,
                memory_mb: 58,
                containers: vec!["victorialogs".into()],
            },
            PodStatusInfo {
                name: "fluent-bit-ctrl".into(),
                namespace: "bitxu-system".into(),
                layer: "system".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 12,
                memory_mb: 22,
                containers: vec!["fluent-bit".into()],
            },
            PodStatusInfo {
                name: "longhorn-manager-0".into(),
                namespace: "longhorn-system".into(),
                layer: "storage".into(),
                module_id: None,
                node_id: "controller".into(),
                phase: "Running".into(),
                ready: true,
                restarts: 0,
                cpu_millicores: 40,
                memory_mb: 110,
                containers: vec!["longhorn-manager".into()],
            },
        ];
        for rec in self.records.read().await.iter() {
            pods.extend(simulated_module_pods(rec));
        }
        Ok(pods)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kubeconfig {
    pub server: String,
    pub ca_cert_pem: Option<Vec<u8>>,
    pub client_cert_pem: Option<Vec<u8>>,
    pub client_key_pem: Option<Vec<u8>>,
    pub token: Option<String>,
}

fn clean_yaml_scalar(raw: &str) -> String {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| trimmed.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(trimmed);
    stripped.trim().to_string()
}

impl Kubeconfig {
    pub fn parse(yaml: &str) -> Result<Self, String> {
        let mut server: Option<String> = None;
        let mut ca_b64: Option<String> = None;
        let mut cert_b64: Option<String> = None;
        let mut key_b64: Option<String> = None;
        let mut token: Option<String> = None;

        for line in yaml.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let normalized = trimmed.strip_prefix("- ").unwrap_or(trimmed).trim();
            let Some((k, v)) = normalized.split_once(':') else {
                continue;
            };
            let key = k.trim();
            let val = clean_yaml_scalar(v);
            if val.is_empty() {
                continue;
            }
            match key {
                "server" if server.is_none() => server = Some(val),
                "certificate-authority-data" if ca_b64.is_none() => ca_b64 = Some(val),
                "client-certificate-data" if cert_b64.is_none() => cert_b64 = Some(val),
                "client-key-data" if key_b64.is_none() => key_b64 = Some(val),
                "token" if token.is_none() => token = Some(val),
                _ => {}
            }
        }

        let server = server.ok_or_else(|| "El kubeconfig no conté el camp 'server'".to_string())?;
        let decode_b64 = |label: &str, opt: Option<String>| -> Result<Option<Vec<u8>>, String> {
            match opt {
                Some(b64) => STANDARD
                    .decode(b64.as_bytes())
                    .map(Some)
                    .map_err(|e| format!("Error descodificant base64 de '{label}': {e}")),
                None => Ok(None),
            }
        };

        Ok(Self {
            server: server.trim_end_matches('/').to_string(),
            ca_cert_pem: decode_b64("certificate-authority-data", ca_b64)?,
            client_cert_pem: decode_b64("client-certificate-data", cert_b64)?,
            client_key_pem: decode_b64("client-key-data", key_b64)?,
            token,
        })
    }
}

#[derive(Clone)]
pub struct K8sApiDeployer {
    api_base: String,
    token: Option<String>,
    client: reqwest::Client,
}

impl K8sApiDeployer {
    pub fn with_plain_http(api_base: impl Into<String>, token: Option<String>) -> Self {
        Self {
            api_base: api_base.into().trim_end_matches('/').to_string(),
            token,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    pub fn from_kubeconfig_file(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("No s'ha pogut llegir kubeconfig '{}': {e}", path.display()))?;
        let kube = Kubeconfig::parse(&raw)?;
        let mut builder = reqwest::Client::builder().timeout(Duration::from_secs(15));

        if let Some(ref ca_pem) = kube.ca_cert_pem {
            let cert = reqwest::Certificate::from_pem(ca_pem)
                .map_err(|e| format!("Certificat CA invàlid al kubeconfig: {e}"))?;
            builder = builder.add_root_certificate(cert);
        }

        if let (Some(cert_pem), Some(key_pem)) = (&kube.client_cert_pem, &kube.client_key_pem) {
            let mut combined = Vec::with_capacity(cert_pem.len() + key_pem.len() + 2);
            combined.extend_from_slice(cert_pem);
            if !combined.ends_with(b"\n") {
                combined.push(b'\n');
            }
            combined.extend_from_slice(key_pem);
            let identity = reqwest::Identity::from_pem(&combined)
                .map_err(|e| format!("Identitat mTLS (cert+key) invàlida al kubeconfig: {e}"))?;
            builder = builder.identity(identity);
        }

        let client = builder
            .build()
            .map_err(|e| format!("No s'ha pogut construir el client TLS per K8s: {e}"))?;

        Ok(Self {
            api_base: kube.server,
            token: kube.token,
            client,
        })
    }

    pub fn from_in_cluster() -> Result<Self, String> {
        let token_path = Path::new("/var/run/secrets/kubernetes.io/serviceaccount/token");
        let ca_path = Path::new("/var/run/secrets/kubernetes.io/serviceaccount/ca.crt");
        let token = fs::read_to_string(token_path)
            .map_err(|e| format!("No s'ha pogut llegir token in-cluster: {e}"))?
            .trim()
            .to_string();

        let mut builder = reqwest::Client::builder().timeout(Duration::from_secs(15));
        if let Ok(ca_bytes) = fs::read(ca_path) {
            let cert = reqwest::Certificate::from_pem(&ca_bytes)
                .map_err(|e| format!("Certificat CA in-cluster invàlid: {e}"))?;
            builder = builder.add_root_certificate(cert);
        }
        let client = builder
            .build()
            .map_err(|e| format!("No s'ha pogut construir client K8s in-cluster: {e}"))?;

        Ok(Self {
            api_base: "https://kubernetes.default.svc".into(),
            token: Some(token),
            client,
        })
    }

    fn apply_auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.token {
            Some(tok) if !tok.is_empty() => req.bearer_auth(tok),
            _ => req,
        }
    }

    async fn apply_resource(
        &self,
        create_path: &str,
        update_path: &str,
        body: &Value,
        allow_update: bool,
    ) -> Result<(), String> {
        let post_url = format!("{}{create_path}", self.api_base);
        let resp = self
            .apply_auth(self.client.post(&post_url).json(body))
            .send()
            .await
            .map_err(|e| format!("Error K8s POST {create_path}: {e}"))?;

        let status = resp.status();
        if status.is_success() {
            return Ok(());
        }
        if status.as_u16() == 409 {
            if !allow_update {
                return Ok(());
            }
            let put_url = format!("{}{update_path}", self.api_base);
            let put_resp = self
                .apply_auth(self.client.put(&put_url).json(body))
                .send()
                .await
                .map_err(|e| format!("Error K8s PUT {update_path}: {e}"))?;
            if put_resp.status().is_success() {
                return Ok(());
            }
            let txt = put_resp.text().await.unwrap_or_default();
            return Err(format!("K8s PUT {update_path}: {txt}"));
        }
        let txt = resp.text().await.unwrap_or_default();
        Err(format!("K8s POST {create_path} ({status}): {txt}"))
    }

    async fn delete_resource_ignore_404(&self, path: &str) -> Result<(), String> {
        let url = format!("{}{path}", self.api_base);
        let resp = self
            .apply_auth(self.client.delete(&url))
            .send()
            .await
            .map_err(|e| format!("Error K8s DELETE {path}: {e}"))?;
        let status = resp.status();
        if status.is_success() || status.as_u16() == 404 {
            Ok(())
        } else {
            let txt = resp.text().await.unwrap_or_default();
            Err(format!("K8s DELETE {path} ({status}): {txt}"))
        }
    }

    fn resolve_runtime_image(manifest: &BitxuModuleManifest) -> String {
        if manifest.chart.reference.starts_with("oci://registry.bitxu.local/") {
            "nginx:alpine".into()
        } else {
            manifest.chart.reference.clone()
        }
    }

    async fn apply_module_workload(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
        opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        let ns = &manifest.namespace;
        let mut applied = Vec::new();

        // 1. Isolated Namespace
        let mut ns_labels = json!({
            "bitxu.com/managed-by": "bitxu-ctl",
            "bitxu.com/layer": "module",
            "bitxu.com/module": manifest.id,
            "bitxu.com/module-id": manifest.id,
        });
        if opts.storage_s3_authorized {
            ns_labels["bitxu.com/storage-s3-access"] = json!("true");
        }
        let ns_body = json!({
            "apiVersion": "v1",
            "kind": "Namespace",
            "metadata": {
                "name": ns,
                "labels": ns_labels
            }
        });
        self.apply_resource("/api/v1/namespaces", &format!("/api/v1/namespaces/{ns}"), &ns_body, false)
            .await?;
        applied.push(format!("namespace/{ns}"));

        // 2. Default NetworkPolicy isolation (+ Zero-Trust S3 storage rules)
        let mut ingress_from = vec![
            json!({ "podSelector": {} }),
            json!({ "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "kube-system" } } }),
            json!({ "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "bitxu-system" } } }),
        ];
        if manifest.id == "s3" {
            ingress_from.push(json!({
                "namespaceSelector": {
                    "matchLabels": { "bitxu.com/storage-s3-access": "true" }
                }
            }));
        }
        let netpol_body = json!({
            "apiVersion": "networking.k8s.io/v1",
            "kind": "NetworkPolicy",
            "metadata": {
                "name": "bitxu-module-isolation",
                "namespace": ns,
            },
            "spec": {
                "podSelector": {},
                "policyTypes": ["Ingress"],
                "ingress": [{
                    "from": ingress_from
                }]
            }
        });
        self.apply_resource(
            &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies"),
            &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies/bitxu-module-isolation"),
            &netpol_body,
            true,
        )
        .await?;
        applied.push("networkpolicy/bitxu-module-isolation".into());

        if opts.storage_s3_authorized {
            let s3_egress_body = json!({
                "apiVersion": "networking.k8s.io/v1",
                "kind": "NetworkPolicy",
                "metadata": {
                    "name": "bitxu-storage-s3-egress",
                    "namespace": ns,
                },
                "spec": {
                    "podSelector": {},
                    "policyTypes": ["Egress"],
                    "egress": [
                        {
                            "to": [{ "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "mod-s3" } } }],
                            "ports": [
                                { "protocol": "TCP", "port": 9000 },
                                { "protocol": "TCP", "port": 19000 }
                            ]
                        },
                        {
                            "to": [{ "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "bitxu-system" } } }],
                            "ports": [{ "protocol": "TCP", "port": 8080 }]
                        },
                        {
                            "to": [{ "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "kube-system" } } }],
                            "ports": [
                                { "protocol": "UDP", "port": 53 },
                                { "protocol": "TCP", "port": 53 }
                            ]
                        }
                    ]
                }
            });
            self.apply_resource(
                &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies"),
                &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies/bitxu-storage-s3-egress"),
                &s3_egress_body,
                true,
            )
            .await?;
            applied.push("networkpolicy/bitxu-storage-s3-egress".into());
        }

        // 3. PersistentVolumeClaims (resolved storage class overrides generic bitxu-pool / bitxu-local)
        let mut volumes_json = Vec::new();
        let mut volume_mounts_json = Vec::new();
        if let Some(ref st) = manifest.storage {
            for vol in &st.volumes {
                let gi = vol.size_gb.ceil().max(1.0) as u64;
                let storage_class_name = opts
                    .volume_storage_class_overrides
                    .get(&vol.name)
                    .map(String::as_str)
                    .unwrap_or_else(|| vol.storage_class.as_str());
                let pvc_body = json!({
                    "apiVersion": "v1",
                    "kind": "PersistentVolumeClaim",
                    "metadata": {
                        "name": vol.name,
                        "namespace": ns,
                    },
                    "spec": {
                        "accessModes": ["ReadWriteOnce"],
                        "storageClassName": storage_class_name,
                        "resources": {
                            "requests": {
                                "storage": format!("{gi}Gi")
                            }
                        }
                    }
                });
                self.apply_resource(
                    &format!("/api/v1/namespaces/{ns}/persistentvolumeclaims"),
                    &format!("/api/v1/namespaces/{ns}/persistentvolumeclaims/{}", vol.name),
                    &pvc_body,
                    false,
                )
                .await?;
                applied.push(format!("pvc/{}", vol.name));
                volumes_json.push(json!({
                    "name": vol.name,
                    "persistentVolumeClaim": { "claimName": vol.name }
                }));
                volume_mounts_json.push(json!({
                    "name": vol.name,
                    "mountPath": vol.mount_path
                }));
            }
        }

        // 4. Deployment
        let primary_port = manifest.dns_routes.first().map(|r| r.port).unwrap_or(8080);
        let image = Self::resolve_runtime_image(manifest);
        let llull_url = env::var("BITXU_LLULL_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "http://bitxu-llull.bitxu-system.svc.cluster.local:8080".into());
        let llull_index = env::var("BITXU_LLULL_INDEX")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "bitxu-global".into());
        let llull_token = env::var("BITXU_LLULL_TOKEN")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "llull-bitxu-internal".into());
        let mut env_vars = vec![
            json!({ "name": "BITXU_CONTROLLER_URL", "value": "http://bitxu-ctl.bitxu-system.svc.cluster.local:8080" }),
            json!({ "name": "BITXU_MODULE_ID", "value": manifest.id }),
            json!({ "name": "BITXU_LLULL_URL", "value": llull_url }),
            json!({ "name": "BITXU_LLULL_INDEX", "value": llull_index }),
            json!({ "name": "BITXU_SEARCH_INDEX", "value": llull_index }),
            json!({ "name": "BITXU_MODULE_INDEX", "value": format!("bitxu-{}", manifest.id) }),
            json!({ "name": "BITXU_LLULL_TOKEN", "value": llull_token }),
        ];
        for (k, v) in &opts.extra_env {
            env_vars.push(json!({ "name": k, "value": v }));
        }
        let mut pod_spec = json!({
            "containers": [{
                "name": manifest.id,
                "image": image,
                "env": env_vars,
                "ports": [{ "containerPort": primary_port }],
                "readinessProbe": {
                    "httpGet": {
                        "path": manifest.setup_wizard.ready_probe,
                        "port": primary_port
                    },
                    "initialDelaySeconds": 2,
                    "periodSeconds": 5
                },
                "volumeMounts": volume_mounts_json
            }],
            "volumes": volumes_json
        });
        if matches!(
            manifest.hardware_requirements.placement,
            Placement::DedicatedNode | Placement::BaseServer
        ) {
            pod_spec["nodeSelector"] = json!({ "kubernetes.io/hostname": target_node_id });
        }

        let deploy_body = json!({
            "apiVersion": "apps/v1",
            "kind": "Deployment",
            "metadata": {
                "name": manifest.id,
                "namespace": ns,
                "labels": {
                    "app.kubernetes.io/name": manifest.id,
                    "app.kubernetes.io/version": manifest.version,
                    "bitxu.com/managed-by": "bitxu-ctl",
                    "bitxu.com/layer": "module",
                    "bitxu.com/module": manifest.id
                }
            },
            "spec": {
                "replicas": 1,
                "selector": { "matchLabels": { "app": manifest.id } },
                "template": {
                    "metadata": {
                        "labels": {
                            "app": manifest.id,
                            "app.kubernetes.io/version": manifest.version,
                            "bitxu.com/layer": "module",
                            "bitxu.com/module": manifest.id
                        }
                    },
                    "spec": pod_spec
                }
            }
        });
        self.apply_resource(
            &format!("/apis/apps/v1/namespaces/{ns}/deployments"),
            &format!("/apis/apps/v1/namespaces/{ns}/deployments/{}", manifest.id),
            &deploy_body,
            true,
        )
        .await?;
        applied.push(format!("deployment/{}", manifest.id));

        // 5 & 6. Services + Ingresses for declared DNS routes
        for route in &manifest.dns_routes {
            let svc_body = json!({
                "apiVersion": "v1",
                "kind": "Service",
                "metadata": {
                    "name": route.service_name,
                    "namespace": ns
                },
                "spec": {
                    "selector": { "app": manifest.id },
                    "ports": [{
                        "name": "http",
                        "port": route.port,
                        "targetPort": route.port
                    }]
                }
            });
            self.apply_resource(
                &format!("/api/v1/namespaces/{ns}/services"),
                &format!("/api/v1/namespaces/{ns}/services/{}", route.service_name),
                &svc_body,
                true,
            )
            .await?;
            applied.push(format!("service/{}", route.service_name));

            let host = format!("{}.{}", route.subdomain, dns_domain);
            let ingress_name = format!("{}-{}", manifest.id, route.subdomain);
            let mut ingress_spec = json!({
                "rules": [{
                    "host": host,
                    "http": {
                        "paths": [{
                            "path": "/",
                            "pathType": "Prefix",
                            "backend": {
                                "service": {
                                    "name": route.service_name,
                                    "port": { "number": route.port }
                                }
                            }
                        }]
                    }
                }]
            });
            if route.tls {
                ingress_spec["tls"] = json!([{
                    "hosts": [host],
                    "secretName": format!("{ingress_name}-tls")
                }]);
            }
            let ing_body = json!({
                "apiVersion": "networking.k8s.io/v1",
                "kind": "Ingress",
                "metadata": {
                    "name": ingress_name,
                    "namespace": ns
                },
                "spec": ingress_spec
            });
            self.apply_resource(
                &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses"),
                &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{ingress_name}"),
                &ing_body,
                true,
            )
            .await?;
            applied.push(format!("ingress/{ingress_name}"));
        }

        // 7. Ephemeral Onboarding Pod + Service + Ingress (if not yet completed)
        let spawn_onboarding = manifest.setup_wizard.enabled
            && manifest.setup_wizard.ephemeral_pod
            && !opts.skip_onboarding_pod;
        let onboarding_pod_name = if spawn_onboarding {
            let ob_name = format!("{}-onboarding", manifest.id);
            let ob_port = manifest.setup_wizard.port.unwrap_or(8081);
            let ob_image = manifest
                .setup_wizard
                .image
                .clone()
                .unwrap_or_else(|| image.clone());
            let mut ob_pod_spec = json!({
                "containers": [{
                    "name": ob_name,
                    "image": ob_image,
                    "env": [
                        { "name": "BITXU_MODE", "value": "onboarding" },
                        { "name": "PORT", "value": ob_port.to_string() },
                        { "name": "BITXU_MODULE_ID", "value": manifest.id },
                        {
                            "name": "BITXU_ONBOARDING_WEBHOOK",
                            "value": opts.onboarding_webhook_url.clone().unwrap_or_default()
                        },
                        {
                            "name": "BITXU_ONBOARDING_TOKEN",
                            "value": opts.onboarding_token.clone().unwrap_or_default()
                        }
                    ],
                    "ports": [{ "containerPort": ob_port }],
                    "readinessProbe": {
                        "httpGet": {
                            "path": manifest.setup_wizard.ready_probe,
                            "port": ob_port
                        },
                        "initialDelaySeconds": 1,
                        "periodSeconds": 3
                    },
                    "volumeMounts": volume_mounts_json
                }],
                "volumes": volumes_json
            });
            if matches!(
                manifest.hardware_requirements.placement,
                Placement::DedicatedNode | Placement::BaseServer
            ) {
                ob_pod_spec["nodeSelector"] = json!({ "kubernetes.io/hostname": target_node_id });
            }
            let ob_deploy = json!({
                "apiVersion": "apps/v1",
                "kind": "Deployment",
                "metadata": {
                    "name": ob_name,
                    "namespace": ns,
                    "labels": {
                        "app.kubernetes.io/name": ob_name,
                        "bitxu.com/managed-by": "bitxu-ctl",
                        "bitxu.com/layer": "module",
                        "bitxu.com/module": manifest.id,
                        "bitxu.com/role": "onboarding"
                    }
                },
                "spec": {
                    "replicas": 1,
                    "selector": { "matchLabels": { "app": ob_name } },
                    "template": {
                        "metadata": {
                            "labels": {
                                "app": ob_name,
                                "bitxu.com/layer": "module",
                                "bitxu.com/module": manifest.id,
                                "bitxu.com/role": "onboarding"
                            }
                        },
                        "spec": ob_pod_spec
                    }
                }
            });
            self.apply_resource(
                &format!("/apis/apps/v1/namespaces/{ns}/deployments"),
                &format!("/apis/apps/v1/namespaces/{ns}/deployments/{ob_name}"),
                &ob_deploy,
                true,
            )
            .await?;
            applied.push(format!("deployment/{ob_name}"));

            let ob_svc = json!({
                "apiVersion": "v1",
                "kind": "Service",
                "metadata": { "name": ob_name, "namespace": ns },
                "spec": {
                    "selector": { "app": ob_name },
                    "ports": [{ "name": "http", "port": ob_port, "targetPort": ob_port }]
                }
            });
            self.apply_resource(
                &format!("/api/v1/namespaces/{ns}/services"),
                &format!("/api/v1/namespaces/{ns}/services/{ob_name}"),
                &ob_svc,
                true,
            )
            .await?;
            applied.push(format!("service/{ob_name}"));

            let ob_sub = manifest
                .resolved_onboarding_subdomain()
                .unwrap_or_else(|| format!("setup-{}", manifest.id));
            let ob_host = format!("{ob_sub}.{dns_domain}");
            let mut ob_ing_spec = json!({
                "rules": [{
                    "host": ob_host,
                    "http": {
                        "paths": [{
                            "path": "/",
                            "pathType": "Prefix",
                            "backend": {
                                "service": { "name": ob_name, "port": { "number": ob_port } }
                            }
                        }]
                    }
                }]
            });
            let use_tls = manifest.dns_routes.first().map(|r| r.tls).unwrap_or(true);
            if use_tls {
                ob_ing_spec["tls"] = json!([{
                    "hosts": [ob_host],
                    "secretName": format!("{ob_name}-tls")
                }]);
            }
            let ob_ing = json!({
                "apiVersion": "networking.k8s.io/v1",
                "kind": "Ingress",
                "metadata": { "name": ob_name, "namespace": ns },
                "spec": ob_ing_spec
            });
            self.apply_resource(
                &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses"),
                &format!("/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{ob_name}"),
                &ob_ing,
                true,
            )
            .await?;
            applied.push(format!("ingress/{ob_name}"));
            Some(ob_name)
        } else {
            None
        };

        Ok(DeployedWorkloadSummary {
            module_id: manifest.id.clone(),
            version: manifest.version.clone(),
            namespace: ns.clone(),
            target_node_id: target_node_id.into(),
            backend: self.backend_name().into(),
            resources_applied: applied,
            declared_pods: manifest
                .pods
                .iter()
                .map(|p| (p.name.clone(), p.role.clone()))
                .collect(),
            onboarding_pod_active: spawn_onboarding,
            onboarding_pod_name,
            updated_at: Utc::now(),
        })
    }
}

#[async_trait]
impl ClusterDeployer for K8sApiDeployer {
    fn backend_name(&self) -> &'static str {
        "k8s-api"
    }

    async fn label_node(&self, node: &NodeInventory) -> Result<(), String> {
        let url = format!("{}/api/v1/nodes/{}", self.api_base, node.node_id);
        let patch = json!({ "metadata": { "labels": node.k8s_labels() } });
        let resp = self
            .apply_auth(
                self.client
                    .patch(&url)
                    .header("content-type", "application/merge-patch+json")
                    .json(&patch),
            )
            .send()
            .await
            .map_err(|e| format!("Error etiquetant node '{}' a K8s: {e}", node.node_id))?;

        let status = resp.status();
        if status.is_success() {
            Ok(())
        } else if status.as_u16() == 404 {
            tracing::warn!(node_id = %node.node_id, "Node no trobat encara a K8s API (404); s'omet l'etiquetatge");
            Ok(())
        } else {
            let txt = resp.text().await.unwrap_or_default();
            Err(format!("Error K8s PATCH node '{}' ({status}): {txt}", node.node_id))
        }
    }

    async fn deploy_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.apply_module_workload(
            manifest,
            target_node_id,
            dns_domain,
            &DeployOptions::default(),
        )
        .await
    }

    async fn deploy_module_with_options(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
        opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.apply_module_workload(manifest, target_node_id, dns_domain, opts)
            .await
    }

    async fn upgrade_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.apply_module_workload(
            manifest,
            target_node_id,
            dns_domain,
            &DeployOptions::default(),
        )
        .await
    }

    async fn upgrade_module_with_options(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
        opts: &DeployOptions,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.apply_module_workload(manifest, target_node_id, dns_domain, opts)
            .await
    }

    async fn stop_onboarding_pod(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String> {
        let ns = &manifest.namespace;
        let ob_name = format!("{}-onboarding", manifest.id);
        self.delete_resource_ignore_404(&format!(
            "/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{ob_name}"
        ))
        .await?;
        self.delete_resource_ignore_404(&format!(
            "/api/v1/namespaces/{ns}/services/{ob_name}"
        ))
        .await?;
        self.delete_resource_ignore_404(&format!(
            "/apis/apps/v1/namespaces/{ns}/deployments/{ob_name}"
        ))
        .await?;
        Ok(vec![
            format!("ingress/{ob_name} (deleted)"),
            format!("service/{ob_name} (deleted)"),
            format!("deployment/{ob_name} (deleted)"),
        ])
    }

    async fn unmount_module(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String> {
        let ns = &manifest.namespace;
        let mut removed = Vec::new();

        for route in &manifest.dns_routes {
            let ing_name = format!("{}-{}", manifest.id, route.subdomain);
            self.delete_resource_ignore_404(&format!(
                "/apis/networking.k8s.io/v1/namespaces/{ns}/ingresses/{ing_name}"
            ))
            .await?;
            removed.push(format!("ingress/{ing_name}"));

            self.delete_resource_ignore_404(&format!(
                "/api/v1/namespaces/{ns}/services/{}",
                route.service_name
            ))
            .await?;
            removed.push(format!("service/{}", route.service_name));
        }

        self.delete_resource_ignore_404(&format!(
            "/apis/apps/v1/namespaces/{ns}/deployments/{}",
            manifest.id
        ))
        .await?;
        removed.push(format!("deployment/{}", manifest.id));

        self.delete_resource_ignore_404(&format!(
            "/apis/networking.k8s.io/v1/namespaces/{ns}/networkpolicies/bitxu-module-isolation"
        ))
        .await?;
        removed.push("networkpolicy/bitxu-module-isolation".into());

        self.delete_resource_ignore_404(&format!("/api/v1/namespaces/{ns}"))
            .await?;
        removed.push(format!("namespace/{ns}"));

        Ok(removed)
    }

    async fn drain_and_remove_node(&self, node_id: &str) -> Result<Vec<String>, String> {
        let patch_url = format!("{}/api/v1/nodes/{node_id}", self.api_base);
        let cordon = json!({ "spec": { "unschedulable": true } });
        let resp = self
            .apply_auth(
                self.client
                    .patch(&patch_url)
                    .header("content-type", "application/merge-patch+json")
                    .json(&cordon),
            )
            .send()
            .await
            .map_err(|e| format!("Error K8s cordon node '{node_id}': {e}"))?;
        if !resp.status().is_success() && resp.status().as_u16() != 404 {
            let txt = resp.text().await.unwrap_or_default();
            return Err(format!("Error K8s cordon node '{node_id}': {txt}"));
        }

        self.delete_resource_ignore_404(&format!("/api/v1/nodes/{node_id}"))
            .await?;
        Ok(vec![format!("node/{node_id} (cordoned+deleted)")])
    }

    async fn list_pods(&self) -> Result<Vec<PodStatusInfo>, String> {
        let pods_url = format!("{}/api/v1/pods", self.api_base);
        let resp = self
            .apply_auth(self.client.get(&pods_url))
            .send()
            .await
            .map_err(|e| format!("Error K8s GET /api/v1/pods: {e}"))?;
        if resp.status().as_u16() == 404 {
            return Ok(Vec::new());
        }
        if !resp.status().is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(format!("Error K8s GET /api/v1/pods: {txt}"));
        }
        let pods_json: Value = resp
            .json()
            .await
            .map_err(|e| format!("JSON invàlid de K8s /api/v1/pods: {e}"))?;

        let metrics_url = format!("{}/apis/metrics.k8s.io/v1beta1/pods", self.api_base);
        let metrics_json = match self.apply_auth(self.client.get(&metrics_url)).send().await {
            Ok(mr) if mr.status().is_success() => mr.json::<Value>().await.ok(),
            _ => None,
        };
        Ok(parse_k8s_pods_list(&pods_json, metrics_json.as_ref()))
    }
}

#[derive(Clone, Default)]
pub struct HelmCliDeployer {
    kubeconfig: Option<PathBuf>,
    charts_dir: Option<PathBuf>,
}

impl HelmCliDeployer {
    pub fn new(kubeconfig: Option<PathBuf>, charts_dir: Option<PathBuf>) -> Self {
        Self {
            kubeconfig,
            charts_dir,
        }
    }

    fn resolve_chart_target(&self, manifest: &BitxuModuleManifest) -> String {
        if let Some(ref base_dir) = self.charts_dir {
            let candidate = base_dir.join(&manifest.id);
            if candidate.exists() {
                return candidate.display().to_string();
            }
        }
        manifest.chart.reference.clone()
    }
}

#[async_trait]
impl ClusterDeployer for HelmCliDeployer {
    fn backend_name(&self) -> &'static str {
        "helm-cli"
    }

    async fn label_node(&self, _node: &NodeInventory) -> Result<(), String> {
        Ok(())
    }

    async fn deploy_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        let chart_ref = self.resolve_chart_target(manifest);
        let mut cmd = Command::new("helm");
        cmd.arg("upgrade")
            .arg("--install")
            .arg(&manifest.id)
            .arg(&chart_ref)
            .arg("--namespace")
            .arg(&manifest.namespace)
            .arg("--create-namespace")
            .arg("--set")
            .arg(format!("appVersion={}", manifest.version));

        if let Some(route) = manifest.dns_routes.first() {
            cmd.arg("--set")
                .arg(format!("ingress.host={}.{}", route.subdomain, dns_domain));
        }
        if let Some(ref kc) = self.kubeconfig {
            cmd.arg("--kubeconfig").arg(kc);
        }

        let out = cmd
            .output()
            .await
            .map_err(|e| format!("No s'ha pogut executar helm: {e}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!("helm upgrade --install ha fallat: {stderr}"));
        }

        Ok(DeployedWorkloadSummary {
            module_id: manifest.id.clone(),
            version: manifest.version.clone(),
            namespace: manifest.namespace.clone(),
            target_node_id: target_node_id.into(),
            backend: self.backend_name().into(),
            resources_applied: vec![format!("helm-release/{}", manifest.id)],
            declared_pods: manifest
                .pods
                .iter()
                .map(|p| (p.name.clone(), p.role.clone()))
                .collect(),
            onboarding_pod_active: false,
            onboarding_pod_name: None,
            updated_at: Utc::now(),
        })
    }

    async fn upgrade_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.deploy_module(manifest, target_node_id, dns_domain).await
    }

    async fn stop_onboarding_pod(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String> {
        let ob_name = format!("{}-onboarding", manifest.id);
        Ok(vec![format!("helm/{ob_name} (stopped)")])
    }

    async fn unmount_module(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String> {
        let mut cmd = Command::new("helm");
        cmd.arg("uninstall")
            .arg(&manifest.id)
            .arg("--namespace")
            .arg(&manifest.namespace);
        if let Some(ref kc) = self.kubeconfig {
            cmd.arg("--kubeconfig").arg(kc);
        }
        let out = cmd
            .output()
            .await
            .map_err(|e| format!("No s'ha pogut executar helm uninstall: {e}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            if !stderr.contains("not found") {
                return Err(format!("helm uninstall ha fallat: {stderr}"));
            }
        }
        Ok(vec![format!("helm-release/{} (uninstalled)", manifest.id)])
    }

    async fn drain_and_remove_node(&self, node_id: &str) -> Result<Vec<String>, String> {
        Ok(vec![format!("node/{node_id} (drained)")])
    }

    async fn list_pods(&self) -> Result<Vec<PodStatusInfo>, String> {
        let mut cmd = Command::new("kubectl");
        cmd.args(["get", "pods", "-A", "-o", "json"]);
        if let Some(ref kc) = self.kubeconfig {
            cmd.arg("--kubeconfig").arg(kc);
        }
        let Ok(out) = cmd.output().await else {
            return Ok(Vec::new());
        };
        if !out.status.success() {
            return Ok(Vec::new());
        }
        let Ok(pods_json) = serde_json::from_slice::<Value>(&out.stdout) else {
            return Ok(Vec::new());
        };
        Ok(parse_k8s_pods_list(&pods_json, None))
    }
}

pub fn try_build_deployer_from_env() -> Result<Arc<dyn ClusterDeployer>, String> {
    let backend = env::var("BITXU_DEPLOY_BACKEND").ok().unwrap_or_default();
    let kubeconfig_path = env::var("BITXU_KUBECONFIG")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);
    let charts_dir = env::var("BITXU_CHARTS_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);

    if backend == "helm" {
        return Ok(Arc::new(HelmCliDeployer::new(kubeconfig_path, charts_dir)));
    }

    if let Some(api_url) = env::var("BITXU_K8S_API_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        let token = env::var("BITXU_K8S_TOKEN").ok().filter(|s| !s.trim().is_empty());
        return Ok(Arc::new(K8sApiDeployer::with_plain_http(api_url, token)));
    }

    if let Some(ref kc_path) = kubeconfig_path {
        return Ok(Arc::new(K8sApiDeployer::from_kubeconfig_file(kc_path)?));
    }

    if Path::new("/var/run/secrets/kubernetes.io/serviceaccount/token").exists() {
        return Ok(Arc::new(K8sApiDeployer::from_in_cluster()?));
    }

    Ok(Arc::new(SimulatedDeployer::default()))
}

pub fn build_deployer_from_env() -> Arc<dyn ClusterDeployer> {
    try_build_deployer_from_env().unwrap_or_else(|e| panic!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_k3s_style_kubeconfig_with_base64_certs() {
        let ca_b64 = STANDARD.encode(b"---CA-PEM---");
        let cert_b64 = STANDARD.encode(b"---CERT-PEM---");
        let key_b64 = STANDARD.encode(b"---KEY-PEM---");
        let yaml = format!(
            r#"
apiVersion: v1
clusters:
- cluster:
    certificate-authority-data: {ca_b64}
    server: https://127.0.0.1:6443
  name: default
contexts:
- context:
    cluster: default
    user: default
  name: default
current-context: default
kind: Config
users:
- name: default
  user:
    client-certificate-data: {cert_b64}
    client-key-data: {key_b64}
"#
        );

        let parsed = Kubeconfig::parse(&yaml).unwrap();
        assert_eq!(parsed.server, "https://127.0.0.1:6443");
        assert_eq!(parsed.ca_cert_pem.as_deref(), Some(b"---CA-PEM---".as_slice()));
        assert_eq!(parsed.client_cert_pem.as_deref(), Some(b"---CERT-PEM---".as_slice()));
        assert_eq!(parsed.client_key_pem.as_deref(), Some(b"---KEY-PEM---".as_slice()));
        assert_eq!(parsed.token, None);
    }
}
