use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResidencyMode {
    LocalOnly,
    TunnelOnly,
    CloudHighAvailability,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeSide {
    Home,
    Cloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeploymentProfile {
    #[default]
    Home,
    Vps,
    Managed,
}

impl DeploymentProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeploymentProfile::Home => "home",
            DeploymentProfile::Vps => "vps",
            DeploymentProfile::Managed => "managed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunnelTransport {
    DirectHttps,
    WireGuard,
    LocalLoopback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PeerPolicy {
    #[default]
    Isolated,
    TunnelProxy,
    ActiveReplica,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerInstance {
    pub instance_id: String,
    pub label: String,
    pub profile: DeploymentProfile,
    pub endpoint: String,
    pub tunnel: TunnelTransport,
    #[serde(default)]
    pub public_key: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExposedModuleRoute {
    pub module_id: String,
    pub owner_instance_id: String,
    pub proxy_peer_id: String,
    pub subdomain: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum SyncOp {
    SchemaDdl { ddl_sql: String },
    RowUpsert { record_id: String, payload: Value },
    RowDelete { record_id: String },
    HandoverBegin { new_master: NodeSide },
    HandoverCommit { new_master: NodeSide },
    CloudPurge,
    InstanceHandoverBegin { new_master_instance_id: String },
    InstanceHandoverCommit { new_master_instance_id: String },
    PeerPurge { target_instance_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncLogEntry {
    pub sync_seq: u64,
    pub microapp_slug: String,
    pub ambit_id: String,
    pub op: SyncOp,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SyncError {
    #[error("Escriptura denegada: el node '{attempted:?}' no és el Mestre actiu (Mestre actual: '{active:?}')")]
    NotMaster { attempted: NodeSide, active: NodeSide },
    #[error("Escriptura denegada: la instància '{attempted}' no és el Mestre actiu (Mestre actual: '{active}')")]
    NotMasterInstance { attempted: String, active: String },
    #[error("Relació invàlida de '{from}' cap a '{to}': una microapp CloudHighAvailability no pot referenciar una entitat local sense stub")]
    CrossResidencyRelationBlocked { from: String, to: String },
    #[error("No cal traspàs: el destí ja és l'estat actual")]
    AlreadyInTargetMode,
    #[error("Peer desconegut: '{0}' no està federat amb aquesta instància")]
    UnknownPeer(String),
    #[error("La instància '{0}' ja és el Mestre actiu d'aquesta entitat")]
    AlreadyMaster(String),
    #[error("El peer '{0}' ja està registrat a la federació")]
    DuplicatePeer(String),
}

#[derive(Debug)]
pub struct SyncCoordinator {
    next_seq: u64,
    local_instance_id: String,
    profile: DeploymentProfile,
    peers: BTreeMap<String, PeerInstance>,
    masters: BTreeMap<(String, String), String>,
    peer_policies: BTreeMap<(String, String, String), PeerPolicy>,
    exposed_modules: BTreeMap<(String, String), ExposedModuleRoute>,
    residency: BTreeMap<(String, String), ResidencyMode>,
    log: Vec<SyncLogEntry>,
}

impl Default for SyncCoordinator {
    fn default() -> Self {
        Self::new("inst-local", DeploymentProfile::Home)
    }
}

impl SyncCoordinator {
    pub fn new(local_instance_id: impl Into<String>, profile: DeploymentProfile) -> Self {
        Self {
            next_seq: 0,
            local_instance_id: local_instance_id.into(),
            profile,
            peers: BTreeMap::new(),
            masters: BTreeMap::new(),
            peer_policies: BTreeMap::new(),
            exposed_modules: BTreeMap::new(),
            residency: BTreeMap::new(),
            log: Vec::new(),
        }
    }

    pub fn local_instance_id(&self) -> &str {
        &self.local_instance_id
    }

    pub fn profile(&self) -> DeploymentProfile {
        self.profile
    }

    pub fn list_tracked_keys(&self) -> Vec<(String, String)> {
        let mut set: std::collections::BTreeSet<(String, String)> = self
            .residency
            .keys()
            .cloned()
            .chain(self.masters.keys().cloned())
            .collect();
        std::mem::take(&mut set).into_iter().collect()
    }

    pub fn apply_replicated_entries(&mut self, entries: Vec<SyncLogEntry>) -> usize {
        let mut applied = 0usize;
        for entry in entries {
            let duplicate = self.log.iter().any(|existing| {
                existing.sync_seq == entry.sync_seq
                    && existing.microapp_slug == entry.microapp_slug
                    && existing.ambit_id == entry.ambit_id
                    && existing.timestamp == entry.timestamp
            });
            if duplicate {
                continue;
            }
            if entry.sync_seq > self.next_seq {
                self.next_seq = entry.sync_seq;
            }
            match &entry.op {
                SyncOp::InstanceHandoverCommit {
                    new_master_instance_id,
                } => {
                    self.masters.insert(
                        (entry.microapp_slug.clone(), entry.ambit_id.clone()),
                        new_master_instance_id.clone(),
                    );
                }
                SyncOp::HandoverCommit { new_master } => {
                    let id = match new_master {
                        NodeSide::Home => "home",
                        NodeSide::Cloud => "cloud",
                    };
                    self.masters.insert(
                        (entry.microapp_slug.clone(), entry.ambit_id.clone()),
                        id.to_string(),
                    );
                }
                _ => {}
            }
            self.log.push(entry);
            applied += 1;
        }
        applied
    }

    pub fn export_state_json(&self) -> Result<Value, String> {
        #[derive(Serialize)]
        struct EntryResidency {
            microapp_slug: String,
            ambit_id: String,
            mode: ResidencyMode,
        }
        #[derive(Serialize)]
        struct EntryMaster {
            microapp_slug: String,
            ambit_id: String,
            master_instance_id: String,
        }
        #[derive(Serialize)]
        struct EntryPolicy {
            microapp_slug: String,
            ambit_id: String,
            peer_instance_id: String,
            policy: PeerPolicy,
        }
        let res_vec: Vec<EntryResidency> = self
            .residency
            .iter()
            .map(|((m, a), mode)| EntryResidency {
                microapp_slug: m.clone(),
                ambit_id: a.clone(),
                mode: *mode,
            })
            .collect();
        let masters_vec: Vec<EntryMaster> = self
            .masters
            .iter()
            .map(|((m, a), master)| EntryMaster {
                microapp_slug: m.clone(),
                ambit_id: a.clone(),
                master_instance_id: master.clone(),
            })
            .collect();
        let policies_vec: Vec<EntryPolicy> = self
            .peer_policies
            .iter()
            .map(|((m, a, p), policy)| EntryPolicy {
                microapp_slug: m.clone(),
                ambit_id: a.clone(),
                peer_instance_id: p.clone(),
                policy: *policy,
            })
            .collect();
        let peers_vec: Vec<PeerInstance> = self.peers.values().cloned().collect();
        let exposed_vec: Vec<ExposedModuleRoute> =
            self.exposed_modules.values().cloned().collect();
        Ok(serde_json::json!({
            "next_seq": self.next_seq,
            "local_instance_id": self.local_instance_id,
            "profile": self.profile,
            "peers": peers_vec,
            "residency": res_vec,
            "masters": masters_vec,
            "peer_policies": policies_vec,
            "exposed_modules": exposed_vec,
            "log": self.log,
        }))
    }

    pub fn import_state_json(&mut self, val: &Value) -> Result<(), String> {
        #[derive(Deserialize)]
        struct EntryResidency {
            microapp_slug: String,
            ambit_id: String,
            mode: ResidencyMode,
        }
        #[derive(Deserialize)]
        struct EntryMaster {
            microapp_slug: String,
            ambit_id: String,
            master_instance_id: String,
        }
        #[derive(Deserialize)]
        struct EntryPolicy {
            microapp_slug: String,
            ambit_id: String,
            peer_instance_id: String,
            policy: PeerPolicy,
        }
        if let Some(seq) = val.get("next_seq").and_then(Value::as_u64) {
            self.next_seq = seq;
        }
        if let Some(peers_val) = val.get("peers") {
            let peers_vec: Vec<PeerInstance> =
                serde_json::from_value(peers_val.clone()).map_err(|e| e.to_string())?;
            self.peers.clear();
            for p in peers_vec {
                self.peers.insert(p.instance_id.clone(), p);
            }
        }
        if let Some(res_val) = val.get("residency") {
            let vec: Vec<EntryResidency> =
                serde_json::from_value(res_val.clone()).map_err(|e| e.to_string())?;
            self.residency.clear();
            for item in vec {
                self.residency
                    .insert((item.microapp_slug, item.ambit_id), item.mode);
            }
        }
        if let Some(m_val) = val.get("masters") {
            let vec: Vec<EntryMaster> =
                serde_json::from_value(m_val.clone()).map_err(|e| e.to_string())?;
            self.masters.clear();
            for item in vec {
                self.masters
                    .insert((item.microapp_slug, item.ambit_id), item.master_instance_id);
            }
        }
        if let Some(p_val) = val.get("peer_policies") {
            let vec: Vec<EntryPolicy> =
                serde_json::from_value(p_val.clone()).map_err(|e| e.to_string())?;
            self.peer_policies.clear();
            for item in vec {
                self.peer_policies.insert(
                    (item.microapp_slug, item.ambit_id, item.peer_instance_id),
                    item.policy,
                );
            }
        }
        if let Some(exp_val) = val.get("exposed_modules") {
            let vec: Vec<ExposedModuleRoute> =
                serde_json::from_value(exp_val.clone()).map_err(|e| e.to_string())?;
            self.exposed_modules.clear();
            for item in vec {
                self.exposed_modules
                    .insert((item.proxy_peer_id.clone(), item.subdomain.clone()), item);
            }
        }
        if let Some(log_val) = val.get("log") {
            self.log = serde_json::from_value(log_val.clone()).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn is_standalone(&self) -> bool {
        self.peers.is_empty()
    }

    pub fn register_peer(&mut self, peer: PeerInstance) -> Result<(), SyncError> {
        if peer.instance_id == self.local_instance_id || self.peers.contains_key(&peer.instance_id)
        {
            return Err(SyncError::DuplicatePeer(peer.instance_id));
        }
        self.peers.insert(peer.instance_id.clone(), peer);
        Ok(())
    }

    pub fn remove_peer(&mut self, peer_id: &str) -> Result<PeerInstance, SyncError> {
        let removed = self
            .peers
            .remove(peer_id)
            .ok_or_else(|| SyncError::UnknownPeer(peer_id.to_string()))?;
        self.peer_policies
            .retain(|(_, _, pid), _| pid != peer_id);
        self.exposed_modules
            .retain(|(_, pid), _| pid != peer_id);
        Ok(removed)
    }

    pub fn list_peers(&self) -> Vec<&PeerInstance> {
        self.peers.values().collect()
    }

    pub fn list_exposed_modules(&self) -> Vec<&ExposedModuleRoute> {
        self.exposed_modules.values().collect()
    }

    pub fn master_instance(&self, microapp_slug: &str, ambit_id: &str) -> String {
        if let Some(m) = self
            .masters
            .get(&(microapp_slug.into(), ambit_id.into()))
        {
            return m.clone();
        }
        if self.mode_of(microapp_slug, ambit_id) == ResidencyMode::CloudHighAvailability {
            "inst-cloud".into()
        } else {
            self.local_instance_id.clone()
        }
    }

    pub fn set_peer_policy(
        &mut self,
        microapp_slug: &str,
        ambit_id: &str,
        peer_id: &str,
        policy: PeerPolicy,
    ) -> Result<(), SyncError> {
        if !self.peers.contains_key(peer_id) {
            return Err(SyncError::UnknownPeer(peer_id.to_string()));
        }
        self.peer_policies.insert(
            (microapp_slug.into(), ambit_id.into(), peer_id.into()),
            policy,
        );
        Ok(())
    }

    pub fn peer_policy(&self, microapp_slug: &str, ambit_id: &str, peer_id: &str) -> PeerPolicy {
        self.peer_policies
            .get(&(microapp_slug.into(), ambit_id.into(), peer_id.into()))
            .copied()
            .unwrap_or(PeerPolicy::Isolated)
    }

    pub fn append_instance_mutation(
        &mut self,
        writer_instance_id: &str,
        microapp_slug: &str,
        ambit_id: &str,
        op: SyncOp,
        timestamp: DateTime<Utc>,
    ) -> Result<SyncLogEntry, SyncError> {
        let active = self.master_instance(microapp_slug, ambit_id);
        if writer_instance_id != active {
            return Err(SyncError::NotMasterInstance {
                attempted: writer_instance_id.to_string(),
                active,
            });
        }
        Ok(self.push_entry(microapp_slug, ambit_id, op, timestamp))
    }

    pub fn handover_master(
        &mut self,
        microapp_slug: &str,
        ambit_id: &str,
        target_instance_id: &str,
        previous_master_policy: PeerPolicy,
        purge_previous: bool,
        timestamp: DateTime<Utc>,
    ) -> Result<Vec<SyncLogEntry>, SyncError> {
        if target_instance_id != self.local_instance_id
            && !self.peers.contains_key(target_instance_id)
        {
            return Err(SyncError::UnknownPeer(target_instance_id.to_string()));
        }
        let previous = self.master_instance(microapp_slug, ambit_id);
        if previous == target_instance_id {
            return Err(SyncError::AlreadyMaster(target_instance_id.to_string()));
        }

        let mut events = Vec::new();
        events.push(self.push_entry(
            microapp_slug,
            ambit_id,
            SyncOp::InstanceHandoverBegin {
                new_master_instance_id: target_instance_id.to_string(),
            },
            timestamp,
        ));

        self.masters.insert(
            (microapp_slug.into(), ambit_id.into()),
            target_instance_id.to_string(),
        );
        if target_instance_id != self.local_instance_id {
            self.peer_policies.insert(
                (
                    microapp_slug.into(),
                    ambit_id.into(),
                    target_instance_id.to_string(),
                ),
                PeerPolicy::ActiveReplica,
            );
        }
        if previous != self.local_instance_id && self.peers.contains_key(&previous) {
            self.peer_policies.insert(
                (microapp_slug.into(), ambit_id.into(), previous.clone()),
                previous_master_policy,
            );
        }

        events.push(self.push_entry(
            microapp_slug,
            ambit_id,
            SyncOp::InstanceHandoverCommit {
                new_master_instance_id: target_instance_id.to_string(),
            },
            timestamp,
        ));

        if purge_previous {
            events.push(self.push_entry(
                microapp_slug,
                ambit_id,
                SyncOp::PeerPurge {
                    target_instance_id: previous,
                },
                timestamp,
            ));
        }

        Ok(events)
    }

    pub fn expose_stateful_module(
        &mut self,
        module_id: &str,
        proxy_peer_id: &str,
        subdomain: &str,
    ) -> Result<ExposedModuleRoute, SyncError> {
        if !self.peers.contains_key(proxy_peer_id) {
            return Err(SyncError::UnknownPeer(proxy_peer_id.to_string()));
        }
        let route = ExposedModuleRoute {
            module_id: module_id.into(),
            owner_instance_id: self.local_instance_id.clone(),
            proxy_peer_id: proxy_peer_id.into(),
            subdomain: subdomain.into(),
        };
        self.exposed_modules.insert(
            (module_id.into(), proxy_peer_id.into()),
            route.clone(),
        );
        Ok(route)
    }

    pub fn set_residency(&mut self, microapp_slug: &str, ambit_id: &str, mode: ResidencyMode) {
        self.residency
            .insert((microapp_slug.into(), ambit_id.into()), mode);
    }

    pub fn mode_of(&self, microapp_slug: &str, ambit_id: &str) -> ResidencyMode {
        self.residency
            .get(&(microapp_slug.into(), ambit_id.into()))
            .copied()
            .unwrap_or(ResidencyMode::LocalOnly)
    }

    pub fn active_master(&self, microapp_slug: &str, ambit_id: &str) -> NodeSide {
        match self.mode_of(microapp_slug, ambit_id) {
            ResidencyMode::CloudHighAvailability => NodeSide::Cloud,
            ResidencyMode::LocalOnly | ResidencyMode::TunnelOnly => NodeSide::Home,
        }
    }

    pub fn append_mutation(
        &mut self,
        writer_side: NodeSide,
        microapp_slug: &str,
        ambit_id: &str,
        op: SyncOp,
        timestamp: DateTime<Utc>,
    ) -> Result<SyncLogEntry, SyncError> {
        let active = self.active_master(microapp_slug, ambit_id);
        if writer_side != active {
            return Err(SyncError::NotMaster {
                attempted: writer_side,
                active,
            });
        }
        Ok(self.push_entry(microapp_slug, ambit_id, op, timestamp))
    }

    pub fn validate_relation(
        &self,
        from_microapp: &str,
        from_ambit: &str,
        to_microapp: &str,
        to_ambit: &str,
        allow_stub: bool,
    ) -> Result<(), SyncError> {
        let from_cloud = self.mode_of(from_microapp, from_ambit) == ResidencyMode::CloudHighAvailability;
        let to_local = self.mode_of(to_microapp, to_ambit) != ResidencyMode::CloudHighAvailability;
        if from_cloud && to_local && !allow_stub {
            return Err(SyncError::CrossResidencyRelationBlocked {
                from: format!("{from_microapp}:{from_ambit}"),
                to: format!("{to_microapp}:{to_ambit}"),
            });
        }
        Ok(())
    }

    pub fn promote_to_cloud(
        &mut self,
        microapp_slug: &str,
        ambit_id: &str,
        timestamp: DateTime<Utc>,
    ) -> Result<Vec<SyncLogEntry>, SyncError> {
        if self.mode_of(microapp_slug, ambit_id) == ResidencyMode::CloudHighAvailability {
            return Err(SyncError::AlreadyInTargetMode);
        }
        let begin = self.push_entry(
            microapp_slug,
            ambit_id,
            SyncOp::HandoverBegin {
                new_master: NodeSide::Cloud,
            },
            timestamp,
        );
        self.set_residency(microapp_slug, ambit_id, ResidencyMode::CloudHighAvailability);
        let commit = self.push_entry(
            microapp_slug,
            ambit_id,
            SyncOp::HandoverCommit {
                new_master: NodeSide::Cloud,
            },
            timestamp,
        );
        Ok(vec![begin, commit])
    }

    pub fn handover_to_home(
        &mut self,
        microapp_slug: &str,
        ambit_id: &str,
        target_mode: ResidencyMode,
        timestamp: DateTime<Utc>,
    ) -> Result<Vec<SyncLogEntry>, SyncError> {
        if target_mode == ResidencyMode::CloudHighAvailability
            || self.mode_of(microapp_slug, ambit_id) != ResidencyMode::CloudHighAvailability
        {
            return Err(SyncError::AlreadyInTargetMode);
        }
        let begin = self.push_entry(
            microapp_slug,
            ambit_id,
            SyncOp::HandoverBegin {
                new_master: NodeSide::Home,
            },
            timestamp,
        );
        self.set_residency(microapp_slug, ambit_id, target_mode);
        let commit = self.push_entry(
            microapp_slug,
            ambit_id,
            SyncOp::HandoverCommit {
                new_master: NodeSide::Home,
            },
            timestamp,
        );
        let purge = self.push_entry(microapp_slug, ambit_id, SyncOp::CloudPurge, timestamp);
        Ok(vec![begin, commit, purge])
    }

    pub fn pull_since(&self, last_seq: u64) -> Vec<SyncLogEntry> {
        self.log
            .iter()
            .filter(|e| e.sync_seq > last_seq)
            .cloned()
            .collect()
    }

    fn push_entry(
        &mut self,
        microapp_slug: &str,
        ambit_id: &str,
        op: SyncOp,
        timestamp: DateTime<Utc>,
    ) -> SyncLogEntry {
        self.next_seq += 1;
        let entry = SyncLogEntry {
            sync_seq: self.next_seq,
            microapp_slug: microapp_slug.into(),
            ambit_id: ambit_id.into(),
            op,
            timestamp,
        };
        self.log.push(entry.clone());
        entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn enforces_single_writer_atomic_ddl_handover_and_cloud_purge() {
        let mut sync = SyncCoordinator::default();
        let now = Utc::now();

        // By default an entity is LocalOnly (Home is Master)
        assert_eq!(sync.active_master("tasques", "feina"), NodeSide::Home);
        assert_eq!(
            sync.append_mutation(
                NodeSide::Cloud,
                "tasques",
                "feina",
                SyncOp::RowDelete {
                    record_id: "1".into()
                },
                now,
            ),
            Err(SyncError::NotMaster {
                attempted: NodeSide::Cloud,
                active: NodeSide::Home,
            })
        );

        // Promote to CloudHighAvailability -> Cloud becomes Master, Home becomes Slave
        sync.promote_to_cloud("tasques", "feina", now).unwrap();
        assert_eq!(sync.active_master("tasques", "feina"), NodeSide::Cloud);
        assert!(sync
            .append_mutation(
                NodeSide::Home,
                "tasques",
                "feina",
                SyncOp::RowUpsert {
                    record_id: "t1".into(),
                    payload: json!({"title": "no permès a casa"})
                },
                now,
            )
            .is_err());

        // Atomic DDL + row write on Cloud Master
        let ddl = sync
            .append_mutation(
                NodeSide::Cloud,
                "tasques",
                "feina",
                SyncOp::SchemaDdl {
                    ddl_sql: "ALTER TABLE mapp_tasques.tasques ADD COLUMN priority TEXT".into(),
                },
                now,
            )
            .unwrap();
        let row = sync
            .append_mutation(
                NodeSide::Cloud,
                "tasques",
                "feina",
                SyncOp::RowUpsert {
                    record_id: "t1".into(),
                    payload: json!({"title": "Revisar Bitxu", "priority": "alta"}),
                },
                now,
            )
            .unwrap();
        assert_eq!(row.sync_seq, ddl.sync_seq + 1);

        // Cross-residency relation to LocalOnly blocked unless stub is allowed
        sync.set_residency("persones", "personal", ResidencyMode::LocalOnly);
        assert!(sync
            .validate_relation("tasques", "feina", "persones", "personal", false)
            .is_err());
        assert!(sync
            .validate_relation("tasques", "feina", "persones", "personal", true)
            .is_ok());

        // Handover back to Home emits Begin -> Commit -> CloudPurge
        let handover_events = sync
            .handover_to_home("tasques", "feina", ResidencyMode::TunnelOnly, now)
            .unwrap();
        assert_eq!(handover_events.len(), 3);
        assert_eq!(handover_events[2].op, SyncOp::CloudPurge);
        assert_eq!(sync.active_master("tasques", "feina"), NodeSide::Home);

        // Catch-up pull after Home offline outage
        let catchup = sync.pull_since(ddl.sync_seq - 1);
        assert_eq!(catchup.len(), 5);
    }

    #[test]
    fn standalone_vps_and_home_to_vps_peer_federation_without_cloud() {
        let now = Utc::now();

        // 1. VPS runs 100% standalone with zero peers (no home box, no *.is.bitxu.com)
        let mut vps = SyncCoordinator::new("inst-vps-pime", DeploymentProfile::Vps);
        assert!(vps.is_standalone());
        assert_eq!(vps.master_instance("factures", "empresa"), "inst-vps-pime");
        let entry = vps
            .append_instance_mutation(
                "inst-vps-pime",
                "factures",
                "empresa",
                SyncOp::RowUpsert {
                    record_id: "f1".into(),
                    payload: json!({"total": 1200}),
                },
                now,
            )
            .unwrap();
        assert_eq!(entry.sync_seq, 1);

        // 2. Home federates directly with user's own VPS via WireGuard (no *.is.bitxu.com)
        let mut casa = SyncCoordinator::new("inst-casa-01", DeploymentProfile::Home);
        assert!(casa.is_standalone());
        casa.register_peer(PeerInstance {
            instance_id: "inst-vps-pime".into(),
            label: "VPS Hetzner Propi".into(),
            profile: DeploymentProfile::Vps,
            endpoint: "https://bitxu.empresa.cat".into(),
            tunnel: TunnelTransport::WireGuard,
            public_key: Some("wg-pubkey-vps".into()),
            enabled: true,
        })
        .unwrap();
        assert!(!casa.is_standalone());

        // Handover microapp master Casa -> VPS
        let to_vps = casa
            .handover_master(
                "tasques",
                "feina",
                "inst-vps-pime",
                PeerPolicy::ActiveReplica,
                false,
                now,
            )
            .unwrap();
        assert_eq!(to_vps.len(), 2);
        assert_eq!(casa.master_instance("tasques", "feina"), "inst-vps-pime");

        // Casa cannot write while VPS is active master
        let denied = casa.append_instance_mutation(
            "inst-casa-01",
            "tasques",
            "feina",
            SyncOp::RowDelete {
                record_id: "1".into(),
            },
            now,
        );
        assert!(matches!(denied, Err(SyncError::NotMasterInstance { .. })));

        // Handover back to Casa + purge VPS replica
        let back = casa
            .handover_master(
                "tasques",
                "feina",
                "inst-casa-01",
                PeerPolicy::Isolated,
                true,
                now,
            )
            .unwrap();
        assert_eq!(back.len(), 3);
        assert!(matches!(
            back[2].op,
            SyncOp::PeerPurge { ref target_instance_id } if target_instance_id == "inst-vps-pime"
        ));

        // Stateful module (Immich) exposed through VPS as TunnelProxy without data replication
        let exposed = casa
            .expose_stateful_module("immich", "inst-vps-pime", "fotos")
            .unwrap();
        assert_eq!(exposed.owner_instance_id, "inst-casa-01");
        assert_eq!(exposed.proxy_peer_id, "inst-vps-pime");

        // Unfederating VPS restores full standalone mode cleanly
        casa.remove_peer("inst-vps-pime").unwrap();
        assert!(casa.is_standalone());
        assert!(casa.list_exposed_modules().is_empty());
    }
}
