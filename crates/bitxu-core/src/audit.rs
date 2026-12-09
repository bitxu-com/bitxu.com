use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairingEventType {
    ControllerBootUnprovisionedBle,
    ControllerBleAdvertise,
    AppBleDiscoverController,
    AppWifiProvisionSent,
    ControllerWifiConnected,
    ControllerClusterReady,
    NodeBootUnprovisionedScan,
    NodeBleDiscoverController,
    NodeRegistrationSent,
    ControllerNodeRegisteredPending,
    AppNodeApprovalRequested,
    ControllerHardwareGatePassed,
    ControllerHardwareGateBlocked,
    ControllerJoinTokenIssued,
    ControllerModuleDeployed,
    ControllerDnsPublished,
    ControllerWizardEnabled,
    NodeApprovalReceived,
    NodeWifiConfigured,
    NodeJoinTokenVerified,
    NodeJoinedActive,
    AppPairingVerified,
    NodeHealthCheckFailed,
    NodeShutdownRequested,
    NodeClusterUnmounted,
    NodeOsPoweroffIssued,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingAuditEvent {
    pub seq: u64,
    pub timestamp: DateTime<Utc>,
    pub trace_id: String,
    pub component: String,
    pub peer_id: String,
    pub event_type: PairingEventType,
    #[serde(default)]
    pub state_before: Option<String>,
    #[serde(default)]
    pub state_after: Option<String>,
    #[serde(default)]
    pub details: Value,
    pub prev_hash: String,
    pub event_hash: String,
}

#[derive(Debug, Clone)]
pub struct NewAuditEvent {
    pub trace_id: String,
    pub component: String,
    pub peer_id: String,
    pub event_type: PairingEventType,
    pub state_before: Option<String>,
    pub state_after: Option<String>,
    pub details: Value,
}

fn zero_hash() -> String {
    "0".repeat(64)
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

pub fn compute_event_hash(
    seq: u64,
    timestamp: &DateTime<Utc>,
    trace_id: &str,
    component: &str,
    peer_id: &str,
    event_type: PairingEventType,
    state_before: Option<&str>,
    state_after: Option<&str>,
    details: &Value,
    prev_hash: &str,
) -> String {
    let et_str = serde_json::to_string(&event_type).unwrap_or_default();
    let details_str = serde_json::to_string(details).unwrap_or_else(|_| "null".into());
    let canonical = format!(
        "{seq}|{}|{trace_id}|{component}|{peer_id}|{et_str}|{}|{}|{details_str}|{prev_hash}",
        timestamp.to_rfc3339_opts(chrono::SecondsFormat::Nanos, true),
        state_before.unwrap_or(""),
        state_after.unwrap_or(""),
    );
    let digest = Sha256::digest(canonical.as_bytes());
    hex_encode(&digest)
}

#[derive(Default)]
struct AuditInner {
    events: Vec<PairingAuditEvent>,
    jsonl_path: Option<PathBuf>,
}

pub struct PairingAuditLog {
    inner: Mutex<AuditInner>,
}

impl Default for PairingAuditLog {
    fn default() -> Self {
        Self::in_memory()
    }
}

impl PairingAuditLog {
    pub fn in_memory() -> Self {
        Self {
            inner: Mutex::new(AuditInner::default()),
        }
    }

    pub fn with_jsonl_file(path: impl Into<PathBuf>) -> Result<Self, String> {
        let p = path.into();
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| {
                    format!(
                        "No s'ha pogut crear directori per al log d'auditoria '{}': {e}",
                        parent.display()
                    )
                })?;
            }
        }
        // Reset file cleanly for each new run when initialized explicitly
        fs::write(&p, "").map_err(|e| {
            format!(
                "No s'ha pogut inicialitzar fitxer JSONL '{}': {e}",
                p.display()
            )
        })?;
        Ok(Self {
            inner: Mutex::new(AuditInner {
                events: Vec::new(),
                jsonl_path: Some(p),
            }),
        })
    }

    pub fn jsonl_path(&self) -> Option<PathBuf> {
        self.inner.lock().unwrap().jsonl_path.clone()
    }

    pub fn append(&self, input: NewAuditEvent) -> Result<PairingAuditEvent, String> {
        let mut guard = self.inner.lock().unwrap();
        let seq = (guard.events.len() as u64) + 1;
        let prev_hash = guard
            .events
            .last()
            .map(|e| e.event_hash.clone())
            .unwrap_or_else(zero_hash);
        let timestamp = Utc::now();
        let event_hash = compute_event_hash(
            seq,
            &timestamp,
            &input.trace_id,
            &input.component,
            &input.peer_id,
            input.event_type,
            input.state_before.as_deref(),
            input.state_after.as_deref(),
            &input.details,
            &prev_hash,
        );
        let event = PairingAuditEvent {
            seq,
            timestamp,
            trace_id: input.trace_id,
            component: input.component,
            peer_id: input.peer_id,
            event_type: input.event_type,
            state_before: input.state_before,
            state_after: input.state_after,
            details: input.details,
            prev_hash,
            event_hash,
        };

        if let Some(ref path) = guard.jsonl_path {
            let line = serde_json::to_string(&event)
                .map_err(|e| format!("Error serialitzant event d'auditoria: {e}"))?;
            let mut f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("Error obrint JSONL '{}': {e}", path.display()))?;
            writeln!(f, "{line}")
                .map_err(|e| format!("Error escrivint JSONL '{}': {e}", path.display()))?;
        }
        guard.events.push(event.clone());
        Ok(event)
    }

    pub fn append_raw_verified(&self, event: PairingAuditEvent) -> Result<(), String> {
        let mut guard = self.inner.lock().unwrap();
        let expected_seq = (guard.events.len() as u64) + 1;
        let expected_prev = guard
            .events
            .last()
            .map(|e| e.event_hash.clone())
            .unwrap_or_else(zero_hash);
        if event.seq != expected_seq || event.prev_hash != expected_prev {
            return Err("Seqüència o prev_hash inconsistent en inserir event extern".into());
        }
        let expected_hash = compute_event_hash(
            event.seq,
            &event.timestamp,
            &event.trace_id,
            &event.component,
            &event.peer_id,
            event.event_type,
            event.state_before.as_deref(),
            event.state_after.as_deref(),
            &event.details,
            &event.prev_hash,
        );
        if event.event_hash != expected_hash {
            return Err("Hash SHA-256 invàlid a l'event extern".into());
        }
        if let Some(ref path) = guard.jsonl_path {
            let line = serde_json::to_string(&event).map_err(|e| format!("{e}"))?;
            let mut f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("{e}"))?;
            writeln!(f, "{line}").map_err(|e| format!("{e}"))?;
        }
        guard.events.push(event);
        Ok(())
    }

    pub fn events(&self) -> Vec<PairingAuditEvent> {
        self.inner.lock().unwrap().events.clone()
    }

    pub fn to_jsonl(&self) -> String {
        let guard = self.inner.lock().unwrap();
        guard
            .events
            .iter()
            .filter_map(|e| serde_json::to_string(e).ok())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn load_jsonl(path: &Path) -> Result<Vec<PairingAuditEvent>, String> {
        let f = fs::File::open(path)
            .map_err(|e| format!("No s'ha pogut obrir '{}': {e}", path.display()))?;
        let reader = BufReader::new(f);
        let mut out = Vec::new();
        for (idx, line_res) in reader.lines().enumerate() {
            let line = line_res.map_err(|e| format!("Error llegint línia {}: {e}", idx + 1))?;
            if line.trim().is_empty() {
                continue;
            }
            let ev: PairingAuditEvent = serde_json::from_str(&line)
                .map_err(|e| format!("JSON invàlid a la línia {}: {e}", idx + 1))?;
            out.push(ev);
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditCheckResult {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingValidationReport {
    pub valid: bool,
    pub total_events: usize,
    pub chain_intact: bool,
    pub head_hash: String,
    pub checks: Vec<AuditCheckResult>,
    pub errors: Vec<String>,
}

fn find_ordered_positions(
    events: &[PairingAuditEvent],
    peer_filter: Option<&str>,
    sequence: &[PairingEventType],
) -> Result<Vec<usize>, String> {
    let mut positions = Vec::with_capacity(sequence.len());
    let mut cursor = 0usize;
    for &target_et in sequence {
        let found = events[cursor..].iter().position(|e| {
            e.event_type == target_et && peer_filter.map(|p| e.peer_id == p).unwrap_or(true)
        });
        match found {
            Some(rel_idx) => {
                let abs_idx = cursor + rel_idx;
                positions.push(abs_idx);
                cursor = abs_idx + 1;
            }
            None => {
                return Err(format!(
                    "Falta o està fora d'ordre l'esdeveniment '{:?}' (peer={:?})",
                    target_et, peer_filter
                ));
            }
        }
    }
    Ok(positions)
}

fn verify_chain_integrity(
    events: &[PairingAuditEvent],
    errors: &mut Vec<String>,
) -> bool {
    let mut chain_ok = true;
    let mut expected_prev = zero_hash();
    let mut prev_ts: Option<DateTime<Utc>> = None;

    for (idx, ev) in events.iter().enumerate() {
        let expected_seq = (idx as u64) + 1;
        if ev.seq != expected_seq {
            chain_ok = false;
            errors.push(format!(
                "Seqüència trencada a posició {idx}: esperat {expected_seq}, rebut {}",
                ev.seq
            ));
        }
        if ev.prev_hash != expected_prev {
            chain_ok = false;
            errors.push(format!(
                "prev_hash trencat a seq {}: esperat {}, rebut {}",
                ev.seq, expected_prev, ev.prev_hash
            ));
        }
        if let Some(pts) = prev_ts {
            if ev.timestamp < pts {
                chain_ok = false;
                errors.push(format!("Timestamp regressiu a seq {}", ev.seq));
            }
        }
        let recomputed = compute_event_hash(
            ev.seq,
            &ev.timestamp,
            &ev.trace_id,
            &ev.component,
            &ev.peer_id,
            ev.event_type,
            ev.state_before.as_deref(),
            ev.state_after.as_deref(),
            &ev.details,
            &ev.prev_hash,
        );
        if ev.event_hash != recomputed {
            chain_ok = false;
            errors.push(format!(
                "Alteració detectada a seq {}: event_hash no coincideix amb SHA-256",
                ev.seq
            ));
        }
        expected_prev = ev.event_hash.clone();
        prev_ts = Some(ev.timestamp);
    }
    chain_ok
}

pub fn verify_pairing_audit_log(
    events: &[PairingAuditEvent],
    expected_controller_id: &str,
    expected_node_id: &str,
) -> PairingValidationReport {
    let mut checks = Vec::new();
    let mut errors = Vec::new();

    if events.is_empty() {
        errors.push("El log d'auditoria és buit".into());
        return PairingValidationReport {
            valid: false,
            total_events: 0,
            chain_intact: false,
            head_hash: zero_hash(),
            checks: vec![AuditCheckResult {
                name: "non_empty_log".into(),
                passed: false,
                detail: "Cap esdeveniment registrat".into(),
            }],
            errors,
        };
    }

    let chain_ok = verify_chain_integrity(events, &mut errors);
    checks.push(AuditCheckResult {
        name: "hash_chain_sha256".into(),
        passed: chain_ok,
        detail: if chain_ok {
            format!("Cadena SHA-256 intacta ({} esdeveniments)", events.len())
        } else {
            "S'han detectat alteracions o salts a la cadena de hashes".into()
        },
    });

    // 2. Controller onboarding sequence
    let ctrl_seq = [
        PairingEventType::ControllerBootUnprovisionedBle,
        PairingEventType::ControllerBleAdvertise,
        PairingEventType::AppBleDiscoverController,
        PairingEventType::AppWifiProvisionSent,
        PairingEventType::ControllerWifiConnected,
        PairingEventType::ControllerClusterReady,
    ];
    let ctrl_res = find_ordered_positions(events, Some(expected_controller_id), &ctrl_seq);
    let ctrl_ok = ctrl_res.is_ok();
    if let Err(ref e) = ctrl_res {
        errors.push(format!("Seqüència Controlador: {e}"));
    }
    checks.push(AuditCheckResult {
        name: "controller_onboarding_sequence".into(),
        passed: ctrl_ok,
        detail: if ctrl_ok {
            format!("Controlador '{expected_controller_id}' arrencat, provisionat via BLE i READY")
        } else {
            ctrl_res.err().unwrap_or_default()
        },
    });

    // 3. Stackable Node explicit approval sequence
    let node_seq = [
        PairingEventType::NodeBootUnprovisionedScan,
        PairingEventType::NodeBleDiscoverController,
        PairingEventType::NodeRegistrationSent,
        PairingEventType::ControllerNodeRegisteredPending,
        PairingEventType::AppNodeApprovalRequested,
        PairingEventType::ControllerHardwareGatePassed,
        PairingEventType::ControllerJoinTokenIssued,
        PairingEventType::ControllerModuleDeployed,
        PairingEventType::ControllerDnsPublished,
        PairingEventType::ControllerWizardEnabled,
        PairingEventType::NodeApprovalReceived,
        PairingEventType::NodeWifiConfigured,
        PairingEventType::NodeJoinTokenVerified,
        PairingEventType::NodeJoinedActive,
    ];
    let node_res = find_ordered_positions(events, Some(expected_node_id), &node_seq);
    let node_ok = node_res.is_ok();
    let mut verified_ok = false;
    if let Ok(ref pos) = node_res {
        let joined_idx = *pos.last().unwrap();
        let post_verify = events[joined_idx + 1..]
            .iter()
            .any(|e| e.event_type == PairingEventType::AppPairingVerified && e.peer_id == expected_node_id);
        if post_verify {
            verified_ok = true;
        } else {
            errors.push("Falta AppPairingVerified després de NodeJoinedActive".into());
        }
    } else if let Err(ref e) = node_res {
        errors.push(format!("Seqüència Node: {e}"));
    }

    checks.push(AuditCheckResult {
        name: "node_explicit_approval_sequence".into(),
        passed: node_ok,
        detail: if node_ok {
            format!("Node '{expected_node_id}' registrat pendent, aprovat explícitament, verificat i JOINED_ACTIVE")
        } else {
            node_res.err().unwrap_or_default()
        },
    });
    checks.push(AuditCheckResult {
        name: "app_post_pairing_verification".into(),
        passed: verified_ok,
        detail: if verified_ok {
            "L'App de prova ha verificat l'estat final i els endpoints després del join".into()
        } else {
            "Falta la verificació final de l'App després de NodeJoinedActive".into()
        },
    });

    let valid = errors.is_empty() && checks.iter().all(|c| c.passed);
    PairingValidationReport {
        valid,
        total_events: events.len(),
        chain_intact: chain_ok,
        head_hash: events.last().map(|e| e.event_hash.clone()).unwrap_or_else(zero_hash),
        checks,
        errors,
    }
}

pub fn verify_shutdown_audit_log(
    events: &[PairingAuditEvent],
    expected_node_id: &str,
) -> PairingValidationReport {
    let mut checks = Vec::new();
    let mut errors = Vec::new();
    if events.is_empty() {
        errors.push("El log d'auditoria és buit".into());
        return PairingValidationReport {
            valid: false,
            total_events: 0,
            chain_intact: false,
            head_hash: zero_hash(),
            checks: vec![AuditCheckResult {
                name: "non_empty_log".into(),
                passed: false,
                detail: "Cap esdeveniment registrat".into(),
            }],
            errors,
        };
    }

    let chain_ok = verify_chain_integrity(events, &mut errors);
    checks.push(AuditCheckResult {
        name: "hash_chain_sha256".into(),
        passed: chain_ok,
        detail: if chain_ok {
            format!("Cadena SHA-256 intacta ({} esdeveniments)", events.len())
        } else {
            "S'han detectat alteracions o salts a la cadena de hashes".into()
        },
    });

    let seq = [
        PairingEventType::NodeShutdownRequested,
        PairingEventType::NodeClusterUnmounted,
        PairingEventType::NodeOsPoweroffIssued,
    ];
    let res = find_ordered_positions(events, Some(expected_node_id), &seq);
    let seq_ok = res.is_ok();
    if let Err(ref e) = res {
        errors.push(format!("Seqüència Shutdown: {e}"));
    }
    checks.push(AuditCheckResult {
        name: "node_graceful_shutdown_sequence".into(),
        passed: seq_ok,
        detail: if seq_ok {
            format!("Node '{expected_node_id}' desmuntat del clúster i apagat de SO registrat")
        } else {
            res.err().unwrap_or_default()
        },
    });

    let valid = errors.is_empty() && checks.iter().all(|c| c.passed);
    PairingValidationReport {
        valid,
        total_events: events.len(),
        chain_intact: chain_ok,
        head_hash: events.last().map(|e| e.event_hash.clone()).unwrap_or_else(zero_hash),
        checks,
        errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn emit(log: &PairingAuditLog, peer: &str, comp: &str, et: PairingEventType) {
        log.append(NewAuditEvent {
            trace_id: "trace-test".into(),
            component: comp.into(),
            peer_id: peer.into(),
            event_type: et,
            state_before: None,
            state_after: None,
            details: json!({}),
        })
        .unwrap();
    }

    fn build_valid_log() -> PairingAuditLog {
        let log = PairingAuditLog::in_memory();
        let c = "orange-pi-4-pro";
        let n = "raspberry-pi-4b";
        emit(&log, c, "controller", PairingEventType::ControllerBootUnprovisionedBle);
        emit(&log, c, "controller", PairingEventType::ControllerBleAdvertise);
        emit(&log, c, "app", PairingEventType::AppBleDiscoverController);
        emit(&log, c, "app", PairingEventType::AppWifiProvisionSent);
        emit(&log, c, "controller", PairingEventType::ControllerWifiConnected);
        emit(&log, c, "controller", PairingEventType::ControllerClusterReady);
        emit(&log, n, "node", PairingEventType::NodeBootUnprovisionedScan);
        emit(&log, n, "node", PairingEventType::NodeBleDiscoverController);
        emit(&log, n, "node", PairingEventType::NodeRegistrationSent);
        emit(&log, n, "controller", PairingEventType::ControllerNodeRegisteredPending);
        emit(&log, n, "app", PairingEventType::AppNodeApprovalRequested);
        emit(&log, n, "controller", PairingEventType::ControllerHardwareGatePassed);
        emit(&log, n, "controller", PairingEventType::ControllerJoinTokenIssued);
        emit(&log, n, "controller", PairingEventType::ControllerModuleDeployed);
        emit(&log, n, "controller", PairingEventType::ControllerDnsPublished);
        emit(&log, n, "controller", PairingEventType::ControllerWizardEnabled);
        emit(&log, n, "node", PairingEventType::NodeApprovalReceived);
        emit(&log, n, "node", PairingEventType::NodeWifiConfigured);
        emit(&log, n, "node", PairingEventType::NodeJoinTokenVerified);
        emit(&log, n, "node", PairingEventType::NodeJoinedActive);
        emit(&log, n, "app", PairingEventType::AppPairingVerified);
        log
    }

    #[test]
    fn validates_shutdown_sequence_and_detects_missing_unmount() {
        let log = build_valid_log();
        let n = "raspberry-pi-4b";
        emit(&log, n, "controller", PairingEventType::NodeShutdownRequested);
        emit(&log, n, "controller", PairingEventType::NodeClusterUnmounted);
        emit(&log, n, "controller", PairingEventType::NodeOsPoweroffIssued);

        let report = verify_shutdown_audit_log(&log.events(), n);
        assert!(report.valid, "errors: {:?}", report.errors);

        let broken = PairingAuditLog::in_memory();
        emit(&broken, n, "controller", PairingEventType::NodeShutdownRequested);
        emit(&broken, n, "controller", PairingEventType::NodeOsPoweroffIssued);
        let bad = verify_shutdown_audit_log(&broken.events(), n);
        assert!(!bad.valid);
    }

    #[test]
    fn validates_intact_sequence_and_detects_tampering_or_missing_approval() {
        let log = build_valid_log();
        let events = log.events();
        let report = verify_pairing_audit_log(&events, "orange-pi-4-pro", "raspberry-pi-4b");
        assert!(report.valid, "esperava valid, errors: {:?}", report.errors);
        assert!(report.chain_intact);

        // Tampering an event payload breaks chain integrity
        let mut tampered = events.clone();
        tampered[4].details = json!({"tampered": true});
        let bad_hash_report = verify_pairing_audit_log(&tampered, "orange-pi-4-pro", "raspberry-pi-4b");
        assert!(!bad_hash_report.valid);
        assert!(!bad_hash_report.chain_intact);

        // Rebuilt log missing AppNodeApprovalRequested fails sequence validation
        let incomplete_log = PairingAuditLog::in_memory();
        for ev in events
            .iter()
            .filter(|e| e.event_type != PairingEventType::AppNodeApprovalRequested)
        {
            emit(&incomplete_log, &ev.peer_id, &ev.component, ev.event_type);
        }
        let missing_app = verify_pairing_audit_log(
            &incomplete_log.events(),
            "orange-pi-4-pro",
            "raspberry-pi-4b",
        );
        assert!(!missing_app.valid);
        assert!(missing_app.chain_intact);
    }
}
