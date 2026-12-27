use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{DateTime, Utc};
use fips203::ml_kem_1024;
use fips203::traits::{Decaps, Encaps, KeyGen as KemKeyGen, SerDes as KemSerDes};
use fips204::ml_dsa_87;
use fips204::traits::{SerDes as DsaSerDes, Signer, Verifier};
use hmac::{Hmac, Mac};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub const PQC_SUITE_NAME: &str = "ML-KEM-1024 + ML-DSA-87 + AES-256-GCM (NIST FIPS 203/204 Level 5)";
pub const PQC_KEM_ALGORITHM: &str = "ML-KEM-1024";
pub const PQC_SIG_ALGORITHM: &str = "ML-DSA-87";
pub const PQC_NIST_LEVEL: u8 = 5;
pub const PQC_CONTEXT: &[u8] = b"bitxu-pq-tunnel-v1";

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn compute_bundle_fingerprint(sign_pk: &[u8], kem_ek: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(PQC_CONTEXT);
    hasher.update(b":fp:");
    hasher.update((sign_pk.len() as u64).to_be_bytes());
    hasher.update(sign_pk);
    hasher.update((kem_ek.len() as u64).to_be_bytes());
    hasher.update(kem_ek);
    hex_encode(&hasher.finalize())
}

fn decode_fixed<const N: usize>(b64: &str, label: &str) -> Result<[u8; N], String> {
    let raw = STANDARD
        .decode(b64.as_bytes())
        .map_err(|e| format!("Base64 invàlid per a {label}: {e}"))?;
    raw.try_into()
        .map_err(|v: Vec<u8>| format!("Mida invàlida per a {label}: rebut {} bytes, esperats {N}", v.len()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqcIdentity {
    pub instance_id: String,
    pub kem_ek_b64: String,
    pub kem_dk_b64: String,
    pub sign_pk_b64: String,
    pub sign_sk_b64: String,
    pub fingerprint_sha256: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PqcPublicBundle {
    pub instance_id: String,
    pub algorithm_suite: String,
    pub kem_algorithm: String,
    pub sig_algorithm: String,
    pub nist_level: u8,
    pub classical_pk_required: bool,
    pub kem_ek_b64: String,
    pub sign_pk_b64: String,
    pub fingerprint_sha256: String,
    pub created_at: DateTime<Utc>,
}

impl PqcIdentity {
    pub fn generate(instance_id: impl Into<String>) -> Result<Self, String> {
        let instance_id = instance_id.into();
        let (ek, dk) = ml_kem_1024::KG::try_keygen()
            .map_err(|e| format!("Error generant claus ML-KEM-1024: {e:?}"))?;
        let (pk, sk) = ml_dsa_87::try_keygen()
            .map_err(|e| format!("Error generant claus ML-DSA-87: {e:?}"))?;

        let ek_bytes = ek.into_bytes();
        let dk_bytes = dk.into_bytes();
        let pk_bytes = pk.into_bytes();
        let sk_bytes = sk.into_bytes();
        let fingerprint_sha256 = compute_bundle_fingerprint(&pk_bytes, &ek_bytes);

        Ok(Self {
            instance_id,
            kem_ek_b64: STANDARD.encode(ek_bytes),
            kem_dk_b64: STANDARD.encode(dk_bytes),
            sign_pk_b64: STANDARD.encode(pk_bytes),
            sign_sk_b64: STANDARD.encode(sk_bytes),
            fingerprint_sha256,
            created_at: Utc::now(),
        })
    }

    pub fn public_bundle(&self) -> PqcPublicBundle {
        PqcPublicBundle {
            instance_id: self.instance_id.clone(),
            algorithm_suite: PQC_SUITE_NAME.into(),
            kem_algorithm: PQC_KEM_ALGORITHM.into(),
            sig_algorithm: PQC_SIG_ALGORITHM.into(),
            nist_level: PQC_NIST_LEVEL,
            classical_pk_required: false,
            kem_ek_b64: self.kem_ek_b64.clone(),
            sign_pk_b64: self.sign_pk_b64.clone(),
            fingerprint_sha256: self.fingerprint_sha256.clone(),
            created_at: self.created_at,
        }
    }

    fn sign_bytes(&self, message: &[u8]) -> Result<Vec<u8>, String> {
        let sk_bytes: [u8; ml_dsa_87::SK_LEN] = decode_fixed(&self.sign_sk_b64, "ML-DSA-87 SK")?;
        let sk = ml_dsa_87::PrivateKey::try_from_bytes(sk_bytes)
            .map_err(|e| format!("Clau privada ML-DSA-87 invàlida: {e}"))?;
        let sig = sk
            .try_sign(message, PQC_CONTEXT)
            .map_err(|e| format!("Error signant amb ML-DSA-87: {e}"))?;
        Ok(sig.to_vec())
    }

    fn decapsulate(&self, ct_b64: &str) -> Result<[u8; 32], String> {
        let dk_bytes: [u8; ml_kem_1024::DK_LEN] = decode_fixed(&self.kem_dk_b64, "ML-KEM-1024 DK")?;
        let dk = ml_kem_1024::DecapsKey::try_from_bytes(dk_bytes)
            .map_err(|e| format!("Clau de desencapsulació ML-KEM-1024 invàlida: {e}"))?;
        let ct_bytes: [u8; ml_kem_1024::CT_LEN] = decode_fixed(ct_b64, "ML-KEM-1024 CT")?;
        let ct = ml_kem_1024::CipherText::try_from_bytes(ct_bytes)
            .map_err(|e| format!("Ciphertext ML-KEM-1024 invàlid: {e}"))?;
        let ss = dk
            .try_decaps(&ct)
            .map_err(|e| format!("Error desencapsulant ML-KEM-1024: {e}"))?;
        Ok(ss.into_bytes())
    }
}

fn validate_and_extract_bundle(
    bundle: &PqcPublicBundle,
    pinned_fingerprint: Option<&str>,
) -> Result<(ml_kem_1024::EncapsKey, ml_dsa_87::PublicKey), String> {
    if bundle.kem_algorithm != PQC_KEM_ALGORITHM || bundle.sig_algorithm != PQC_SIG_ALGORITHM {
        return Err(format!(
            "Suite post-quàntica no suportada: {}/{} (cal {}/{})",
            bundle.kem_algorithm, bundle.sig_algorithm, PQC_KEM_ALGORITHM, PQC_SIG_ALGORITHM
        ));
    }
    let ek_bytes: [u8; ml_kem_1024::EK_LEN] = decode_fixed(&bundle.kem_ek_b64, "ML-KEM-1024 EK")?;
    let pk_bytes: [u8; ml_dsa_87::PK_LEN] = decode_fixed(&bundle.sign_pk_b64, "ML-DSA-87 PK")?;

    let expected_fp = compute_bundle_fingerprint(&pk_bytes, &ek_bytes);
    if expected_fp != bundle.fingerprint_sha256 {
        return Err("La empremta SHA-256 del paquet públic PQ no coincideix amb les claus reals".into());
    }
    if let Some(pin) = pinned_fingerprint.map(str::trim).filter(|s| !s.is_empty()) {
        if expected_fp != pin {
            return Err("La empremta PQ del parell no coincideix amb el valor ancorat (pinning)".into());
        }
    }

    let ek = ml_kem_1024::EncapsKey::try_from_bytes(ek_bytes)
        .map_err(|e| format!("Clau d'encapsulació ML-KEM-1024 invàlida: {e}"))?;
    let pk = ml_dsa_87::PublicKey::try_from_bytes(pk_bytes)
        .map_err(|e| format!("Clau pública ML-DSA-87 invàlida: {e}"))?;
    Ok((ek, pk))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqcSignedEnvelope {
    pub signer_id: String,
    pub signer_fingerprint: String,
    pub sig_algorithm: String,
    pub payload_b64: String,
    pub signature_b64: String,
    pub signed_at: DateTime<Utc>,
}

pub fn sign_envelope(identity: &PqcIdentity, payload: &[u8]) -> Result<PqcSignedEnvelope, String> {
    let sig = identity.sign_bytes(payload)?;
    Ok(PqcSignedEnvelope {
        signer_id: identity.instance_id.clone(),
        signer_fingerprint: identity.fingerprint_sha256.clone(),
        sig_algorithm: PQC_SIG_ALGORITHM.into(),
        payload_b64: STANDARD.encode(payload),
        signature_b64: STANDARD.encode(sig),
        signed_at: Utc::now(),
    })
}

pub fn verify_envelope(peer: &PqcPublicBundle, env: &PqcSignedEnvelope) -> Result<Vec<u8>, String> {
    let (_, pk) = validate_and_extract_bundle(peer, Some(&env.signer_fingerprint))?;
    if env.sig_algorithm != PQC_SIG_ALGORITHM {
        return Err("Algoritme de signatura PQ no suportat".into());
    }
    let payload = STANDARD
        .decode(env.payload_b64.as_bytes())
        .map_err(|e| format!("Payload base64 invàlid: {e}"))?;
    let sig_bytes: [u8; ml_dsa_87::SIG_LEN] = decode_fixed(&env.signature_b64, "ML-DSA-87 SIG")?;
    if !pk.verify(&payload, &sig_bytes, PQC_CONTEXT) {
        return Err("Signatura post-quàntica ML-DSA-87 invàlida".into());
    }
    Ok(payload)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqcHandshakeInit {
    pub handshake_id: String,
    pub initiator_id: String,
    pub responder_id: String,
    pub tenant_fqdn: String,
    pub epoch: u64,
    pub nonce_b64: String,
    pub initiator_kem_ct_b64: String,
    pub initiator_bundle: PqcPublicBundle,
    pub signature_b64: String,
}

#[derive(Debug, Clone)]
pub struct PendingPqcHandshake {
    pub handshake_id: String,
    pub initiator_id: String,
    pub responder_id: String,
    pub tenant_fqdn: String,
    pub epoch: u64,
    pub nonce: [u8; 32],
    pub ss1: [u8; 32],
    pub initiator_kem_ct: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqcHandshakeAck {
    pub handshake_id: String,
    pub responder_id: String,
    pub epoch: u64,
    pub responder_kem_ct_b64: String,
    pub responder_bundle: PqcPublicBundle,
    pub session_fingerprint: String,
    pub signature_b64: String,
}

#[derive(Debug, Clone)]
pub struct PqcTunnelKeys {
    pub handshake_id: String,
    pub epoch: u64,
    pub wg_preshared_key_b64: String,
    pub control_aead_key: [u8; 32],
    pub session_fingerprint: String,
    pub derived_at: DateTime<Utc>,
}

fn len_prefixed(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    buf.extend_from_slice(bytes);
}

fn init_transcript(
    handshake_id: &str,
    initiator_id: &str,
    responder_id: &str,
    tenant_fqdn: &str,
    epoch: u64,
    nonce: &[u8; 32],
    ct1: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(ct1.len() + 256);
    out.extend_from_slice(b"bitxu-pqc-init-v1");
    len_prefixed(&mut out, handshake_id.as_bytes());
    len_prefixed(&mut out, initiator_id.as_bytes());
    len_prefixed(&mut out, responder_id.as_bytes());
    len_prefixed(&mut out, tenant_fqdn.as_bytes());
    out.extend_from_slice(&epoch.to_be_bytes());
    out.extend_from_slice(nonce);
    len_prefixed(&mut out, ct1);
    out
}

fn ack_transcript(
    handshake_id: &str,
    responder_id: &str,
    epoch: u64,
    nonce: &[u8; 32],
    ct1: &[u8],
    ct2: &[u8],
    session_fingerprint: &str,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(ct1.len() + ct2.len() + 256);
    out.extend_from_slice(b"bitxu-pqc-ack-v1");
    len_prefixed(&mut out, handshake_id.as_bytes());
    len_prefixed(&mut out, responder_id.as_bytes());
    out.extend_from_slice(&epoch.to_be_bytes());
    out.extend_from_slice(nonce);
    len_prefixed(&mut out, ct1);
    len_prefixed(&mut out, ct2);
    len_prefixed(&mut out, session_fingerprint.as_bytes());
    out
}

fn hkdf_like_derive(ikm: &[u8], label: &[u8]) -> [u8; 32] {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(label).expect("HMAC key");
    mac.update(ikm);
    let out = mac.finalize().into_bytes();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

fn derive_tunnel_keys(
    handshake_id: &str,
    tenant_fqdn: &str,
    epoch: u64,
    nonce: &[u8; 32],
    ss1: &[u8; 32],
    ss2: &[u8; 32],
    ct1: &[u8],
    ct2: &[u8],
) -> PqcTunnelKeys {
    let mut master_input = Vec::with_capacity(ss1.len() + ss2.len() + ct1.len() + ct2.len() + 192);
    master_input.extend_from_slice(ss1);
    master_input.extend_from_slice(ss2);
    len_prefixed(&mut master_input, handshake_id.as_bytes());
    len_prefixed(&mut master_input, tenant_fqdn.as_bytes());
    master_input.extend_from_slice(&epoch.to_be_bytes());
    master_input.extend_from_slice(nonce);
    len_prefixed(&mut master_input, ct1);
    len_prefixed(&mut master_input, ct2);

    let wg_psk = hkdf_like_derive(&master_input, b"bitxu-pq-wg-psk-mlkem1024-v1");
    let control_aead_key = hkdf_like_derive(&master_input, b"bitxu-pq-ctrl-aead-aes256gcm-v1");
    let fp_bytes = hkdf_like_derive(&master_input, b"bitxu-pq-session-fingerprint-v1");

    PqcTunnelKeys {
        handshake_id: handshake_id.to_string(),
        epoch,
        wg_preshared_key_b64: STANDARD.encode(wg_psk),
        control_aead_key,
        session_fingerprint: hex_encode(&fp_bytes),
        derived_at: Utc::now(),
    }
}

pub fn start_pq_handshake(
    initiator: &PqcIdentity,
    responder_bundle: &PqcPublicBundle,
    tenant_fqdn: &str,
    epoch: u64,
) -> Result<(PqcHandshakeInit, PendingPqcHandshake), String> {
    let (resp_ek, _) = validate_and_extract_bundle(responder_bundle, None)?;
    let (ss1_obj, ct1_obj) = resp_ek
        .try_encaps()
        .map_err(|e| format!("Error encapsulant ML-KEM-1024: {e}"))?;
    let ss1 = ss1_obj.into_bytes();
    let ct1 = ct1_obj.into_bytes().to_vec();

    let mut nonce = [0u8; 32];
    OsRng.fill_bytes(&mut nonce);
    let handshake_id = format!("pqh-{}", Uuid::new_v4().simple());

    let tr = init_transcript(
        &handshake_id,
        &initiator.instance_id,
        &responder_bundle.instance_id,
        tenant_fqdn,
        epoch,
        &nonce,
        &ct1,
    );
    let sig = initiator.sign_bytes(&tr)?;

    let init = PqcHandshakeInit {
        handshake_id: handshake_id.clone(),
        initiator_id: initiator.instance_id.clone(),
        responder_id: responder_bundle.instance_id.clone(),
        tenant_fqdn: tenant_fqdn.to_string(),
        epoch,
        nonce_b64: STANDARD.encode(nonce),
        initiator_kem_ct_b64: STANDARD.encode(&ct1),
        initiator_bundle: initiator.public_bundle(),
        signature_b64: STANDARD.encode(sig),
    };

    let pending = PendingPqcHandshake {
        handshake_id,
        initiator_id: initiator.instance_id.clone(),
        responder_id: responder_bundle.instance_id.clone(),
        tenant_fqdn: tenant_fqdn.to_string(),
        epoch,
        nonce,
        ss1,
        initiator_kem_ct: ct1,
    };

    Ok((init, pending))
}

pub fn accept_pq_handshake(
    responder: &PqcIdentity,
    pinned_initiator_fingerprint: Option<&str>,
    init: &PqcHandshakeInit,
) -> Result<(PqcHandshakeAck, PqcTunnelKeys), String> {
    if init.epoch == 0 {
        return Err("L'època del handshake PQ ha de ser >= 1".into());
    }
    let (init_ek, init_pk) =
        validate_and_extract_bundle(&init.initiator_bundle, pinned_initiator_fingerprint)?;

    let nonce: [u8; 32] = decode_fixed(&init.nonce_b64, "handshake nonce")?;
    let ct1_arr: [u8; ml_kem_1024::CT_LEN] =
        decode_fixed(&init.initiator_kem_ct_b64, "initiator ML-KEM-1024 CT")?;
    let sig_arr: [u8; ml_dsa_87::SIG_LEN] =
        decode_fixed(&init.signature_b64, "initiator ML-DSA-87 SIG")?;

    let tr = init_transcript(
        &init.handshake_id,
        &init.initiator_id,
        &init.responder_id,
        &init.tenant_fqdn,
        init.epoch,
        &nonce,
        &ct1_arr,
    );
    if !init_pk.verify(&tr, &sig_arr, PQC_CONTEXT) {
        return Err("Signatura post-quàntica ML-DSA-87 d'inici de túnel invàlida".into());
    }

    let ss1 = responder.decapsulate(&init.initiator_kem_ct_b64)?;
    let (ss2_obj, ct2_obj) = init_ek
        .try_encaps()
        .map_err(|e| format!("Error encapsulant resposta ML-KEM-1024: {e}"))?;
    let ss2 = ss2_obj.into_bytes();
    let ct2 = ct2_obj.into_bytes().to_vec();

    let keys = derive_tunnel_keys(
        &init.handshake_id,
        &init.tenant_fqdn,
        init.epoch,
        &nonce,
        &ss1,
        &ss2,
        &ct1_arr,
        &ct2,
    );

    let ack_tr = ack_transcript(
        &init.handshake_id,
        &responder.instance_id,
        init.epoch,
        &nonce,
        &ct1_arr,
        &ct2,
        &keys.session_fingerprint,
    );
    let ack_sig = responder.sign_bytes(&ack_tr)?;

    let ack = PqcHandshakeAck {
        handshake_id: init.handshake_id.clone(),
        responder_id: responder.instance_id.clone(),
        epoch: init.epoch,
        responder_kem_ct_b64: STANDARD.encode(&ct2),
        responder_bundle: responder.public_bundle(),
        session_fingerprint: keys.session_fingerprint.clone(),
        signature_b64: STANDARD.encode(ack_sig),
    };

    Ok((ack, keys))
}

pub fn finalize_pq_handshake(
    initiator: &PqcIdentity,
    pending: &PendingPqcHandshake,
    ack: &PqcHandshakeAck,
    pinned_responder_fingerprint: Option<&str>,
) -> Result<PqcTunnelKeys, String> {
    if ack.handshake_id != pending.handshake_id || ack.epoch != pending.epoch {
        return Err("La resposta PQ no correspon al handshake o època esperats".into());
    }
    let (_, resp_pk) =
        validate_and_extract_bundle(&ack.responder_bundle, pinned_responder_fingerprint)?;

    let ct2_arr: [u8; ml_kem_1024::CT_LEN] =
        decode_fixed(&ack.responder_kem_ct_b64, "responder ML-KEM-1024 CT")?;
    let sig_arr: [u8; ml_dsa_87::SIG_LEN] =
        decode_fixed(&ack.signature_b64, "responder ML-DSA-87 SIG")?;

    let ack_tr = ack_transcript(
        &pending.handshake_id,
        &ack.responder_id,
        pending.epoch,
        &pending.nonce,
        &pending.initiator_kem_ct,
        &ct2_arr,
        &ack.session_fingerprint,
    );
    if !resp_pk.verify(&ack_tr, &sig_arr, PQC_CONTEXT) {
        return Err("Signatura post-quàntica ML-DSA-87 de resposta del VPS invàlida".into());
    }

    let ss2 = initiator.decapsulate(&ack.responder_kem_ct_b64)?;
    let keys = derive_tunnel_keys(
        &pending.handshake_id,
        &pending.tenant_fqdn,
        pending.epoch,
        &pending.nonce,
        &pending.ss1,
        &ss2,
        &pending.initiator_kem_ct,
        &ct2_arr,
    );
    if keys.session_fingerprint != ack.session_fingerprint {
        return Err("Mismatch d'empremta de sessió post-quàntica (possible alteració MITM)".into());
    }
    Ok(keys)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PqcSealedFrame {
    pub cipher: String,
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}

pub fn pq_seal_frame(
    key: &[u8; 32],
    aad: &[u8],
    plaintext: &[u8],
) -> Result<PqcSealedFrame, String> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| e.to_string())?;
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|e| format!("Error xifrant trama PQ AES-256-GCM: {e}"))?;
    Ok(PqcSealedFrame {
        cipher: "aes-256-gcm".into(),
        nonce_b64: STANDARD.encode(nonce),
        ciphertext_b64: STANDARD.encode(ct),
    })
}

pub fn pq_open_frame(
    key: &[u8; 32],
    aad: &[u8],
    frame: &PqcSealedFrame,
) -> Result<Vec<u8>, String> {
    let nonce: [u8; 12] = decode_fixed(&frame.nonce_b64, "AES-256-GCM nonce")?;
    let ct = STANDARD
        .decode(frame.ciphertext_b64.as_bytes())
        .map_err(|e| format!("Ciphertext base64 invàlid: {e}"))?;
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| e.to_string())?;
    cipher
        .decrypt(
            Nonce::from_slice(&nonce),
            Payload { msg: &ct, aad },
        )
        .map_err(|_| "Fallada d'autenticació AES-256-GCM en trama post-quàntica".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ml_kem_1024_and_ml_dsa_87_mutual_handshake_and_rotation() {
        let home = PqcIdentity::generate("inst-home-casa").unwrap();
        let vps = PqcIdentity::generate("inst-vps-is-bitxu").unwrap();

        let (init1, pending1) =
            start_pq_handshake(&home, &vps.public_bundle(), "casa.is.bitxu.com", 1).unwrap();
        let (ack1, vps_keys1) =
            accept_pq_handshake(&vps, Some(&home.fingerprint_sha256), &init1).unwrap();
        let home_keys1 = finalize_pq_handshake(
            &home,
            &pending1,
            &ack1,
            Some(&vps.fingerprint_sha256),
        )
        .unwrap();

        assert_eq!(home_keys1.wg_preshared_key_b64, vps_keys1.wg_preshared_key_b64);
        assert_eq!(home_keys1.control_aead_key, vps_keys1.control_aead_key);
        assert_eq!(home_keys1.session_fingerprint, vps_keys1.session_fingerprint);

        // Authenticated PQ frame encryption roundtrip
        let frame = pq_seal_frame(
            &home_keys1.control_aead_key,
            b"casa.is.bitxu.com",
            b"fotos-immich-control",
        )
        .unwrap();
        let plain =
            pq_open_frame(&vps_keys1.control_aead_key, b"casa.is.bitxu.com", &frame).unwrap();
        assert_eq!(plain, b"fotos-immich-control");
        assert!(pq_open_frame(&vps_keys1.control_aead_key, b"altre.is.bitxu.com", &frame).is_err());

        // Forward-secret epoch 2 rotation produces a brand new PSK
        let (init2, pending2) =
            start_pq_handshake(&home, &vps.public_bundle(), "casa.is.bitxu.com", 2).unwrap();
        let (ack2, vps_keys2) = accept_pq_handshake(&vps, None, &init2).unwrap();
        let home_keys2 = finalize_pq_handshake(&home, &pending2, &ack2, None).unwrap();
        assert_eq!(home_keys2.wg_preshared_key_b64, vps_keys2.wg_preshared_key_b64);
        assert_ne!(home_keys1.wg_preshared_key_b64, home_keys2.wg_preshared_key_b64);
        assert_ne!(home_keys1.session_fingerprint, home_keys2.session_fingerprint);

        // Tampered transcript rejected by ML-DSA-87
        let mut bad_init = init1.clone();
        bad_init.tenant_fqdn = "evil.is.bitxu.com".into();
        assert!(accept_pq_handshake(&vps, None, &bad_init).is_err());

        // Signed envelope roundtrip + tamper detection
        let env = sign_envelope(&home, b"policy-update").unwrap();
        assert_eq!(
            verify_envelope(&home.public_bundle(), &env).unwrap(),
            b"policy-update"
        );
        let mut bad_env = env;
        bad_env.payload_b64 = STANDARD.encode(b"policy-tampered");
        assert!(verify_envelope(&home.public_bundle(), &bad_env).is_err());
    }
}
