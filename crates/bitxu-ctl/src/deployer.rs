use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use bitxu_core::inventory::NodeInventory;
use bitxu_core::module::{BitxuModuleManifest, Placement};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployedWorkloadSummary {
    pub module_id: String,
    pub version: String,
    pub namespace: String,
    pub target_node_id: String,
    pub backend: String,
    pub resources_applied: Vec<String>,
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
    async fn upgrade_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String>;
    async fn unmount_module(&self, manifest: &BitxuModuleManifest) -> Result<Vec<String>, String>;
    async fn drain_and_remove_node(&self, node_id: &str) -> Result<Vec<String>, String>;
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
        _dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        let mut resources = vec![
            format!("namespace/{}", manifest.namespace),
            "networkpolicy/bitxu-module-isolation".into(),
            format!("deployment/{}", manifest.id),
        ];
        if let Some(ref st) = manifest.storage {
            for vol in &st.volumes {
                resources.push(format!("pvc/{}", vol.name));
            }
        }
        for route in &manifest.dns_routes {
            resources.push(format!("service/{}", route.service_name));
            resources.push(format!("ingress/{}-{}", manifest.id, route.subdomain));
        }
        let summary = DeployedWorkloadSummary {
            module_id: manifest.id.clone(),
            version: manifest.version.clone(),
            namespace: manifest.namespace.clone(),
            target_node_id: target_node_id.into(),
            backend: self.backend_name().into(),
            resources_applied: resources,
            updated_at: Utc::now(),
        };
        self.records.write().await.push(summary.clone());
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
    ) -> Result<DeployedWorkloadSummary, String> {
        let ns = &manifest.namespace;
        let mut applied = Vec::new();

        // 1. Isolated Namespace
        let ns_body = json!({
            "apiVersion": "v1",
            "kind": "Namespace",
            "metadata": {
                "name": ns,
                "labels": {
                    "bitxu.com/managed-by": "bitxu-ctl",
                    "bitxu.com/module-id": manifest.id,
                }
            }
        });
        self.apply_resource("/api/v1/namespaces", &format!("/api/v1/namespaces/{ns}"), &ns_body, false)
            .await?;
        applied.push(format!("namespace/{ns}"));

        // 2. Default NetworkPolicy isolation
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
                    "from": [
                        { "podSelector": {} },
                        { "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "kube-system" } } },
                        { "namespaceSelector": { "matchLabels": { "kubernetes.io/metadata.name": "bitxu-system" } } }
                    ]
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

        // 3. PersistentVolumeClaims (bitxu-pool / bitxu-local)
        let mut volumes_json = Vec::new();
        let mut volume_mounts_json = Vec::new();
        if let Some(ref st) = manifest.storage {
            for vol in &st.volumes {
                let gi = vol.size_gb.ceil().max(1.0) as u64;
                let pvc_body = json!({
                    "apiVersion": "v1",
                    "kind": "PersistentVolumeClaim",
                    "metadata": {
                        "name": vol.name,
                        "namespace": ns,
                    },
                    "spec": {
                        "accessModes": ["ReadWriteOnce"],
                        "storageClassName": vol.storage_class.as_str(),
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
        let mut pod_spec = json!({
            "containers": [{
                "name": manifest.id,
                "image": image,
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
        if manifest.hardware_requirements.placement == Placement::DedicatedNode {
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
                    "bitxu.com/managed-by": "bitxu-ctl"
                }
            },
            "spec": {
                "replicas": 1,
                "selector": { "matchLabels": { "app": manifest.id } },
                "template": {
                    "metadata": {
                        "labels": {
                            "app": manifest.id,
                            "app.kubernetes.io/version": manifest.version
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

        Ok(DeployedWorkloadSummary {
            module_id: manifest.id.clone(),
            version: manifest.version.clone(),
            namespace: ns.clone(),
            target_node_id: target_node_id.into(),
            backend: self.backend_name().into(),
            resources_applied: applied,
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
        self.apply_module_workload(manifest, target_node_id, dns_domain)
            .await
    }

    async fn upgrade_module(
        &self,
        manifest: &BitxuModuleManifest,
        target_node_id: &str,
        dns_domain: &str,
    ) -> Result<DeployedWorkloadSummary, String> {
        self.apply_module_workload(manifest, target_node_id, dns_domain)
            .await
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
