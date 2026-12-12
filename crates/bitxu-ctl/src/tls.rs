use rcgen::{BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct LocalCaBundle {
    pub ca_subject: String,
    pub ca_cert_pem: String,
    pub leaf_cert_pem: String,
    #[serde(skip_serializing)]
    pub leaf_key_pem: String,
    pub leaf_domains: Vec<String>,
    pub fingerprint_sha256: String,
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

pub fn load_or_generate_local_ca(
    dns_domain: &str,
    cert_dir: Option<&Path>,
) -> Result<LocalCaBundle, String> {
    let domains = vec![
        format!("*.{dns_domain}"),
        dns_domain.to_string(),
        "bitxu.local".into(),
        "localhost".into(),
        "127.0.0.1".into(),
    ];
    let ca_subject = format!("Bitxu Local Sovereign CA ({dns_domain})");

    if let Some(dir) = cert_dir {
        let ca_path = dir.join("bitxu-ca.crt");
        let leaf_path = dir.join("bitxu-leaf.crt");
        let key_path = dir.join("bitxu-leaf.key");
        if ca_path.exists() && leaf_path.exists() && key_path.exists() {
            let ca_cert_pem = fs::read_to_string(&ca_path).map_err(|e| e.to_string())?;
            let leaf_cert_pem = fs::read_to_string(&leaf_path).map_err(|e| e.to_string())?;
            let leaf_key_pem = fs::read_to_string(&key_path).map_err(|e| e.to_string())?;
            let fingerprint_sha256 = hex_encode(&Sha256::digest(ca_cert_pem.as_bytes()));
            return Ok(LocalCaBundle {
                ca_subject,
                ca_cert_pem,
                leaf_cert_pem,
                leaf_key_pem,
                leaf_domains: domains,
                fingerprint_sha256,
            });
        }
    }

    let mut ca_params = CertificateParams::new(Vec::<String>::new()).map_err(|e| e.to_string())?;
    ca_params.distinguished_name.push(DnType::CommonName, &ca_subject);
    ca_params
        .distinguished_name
        .push(DnType::OrganizationName, "Bitxu Sovereign Infrastructure");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let ca_key = KeyPair::generate().map_err(|e| e.to_string())?;
    let ca_cert = ca_params.self_signed(&ca_key).map_err(|e| e.to_string())?;
    let ca_cert_pem = ca_cert.pem();

    let mut leaf_params = CertificateParams::new(domains.clone()).map_err(|e| e.to_string())?;
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, format!("*.{dns_domain}"));
    leaf_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    leaf_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let leaf_key = KeyPair::generate().map_err(|e| e.to_string())?;
    let leaf_cert = leaf_params
        .signed_by(&leaf_key, &ca_cert, &ca_key)
        .map_err(|e| e.to_string())?;
    let leaf_cert_pem = leaf_cert.pem();
    let leaf_key_pem = leaf_key.serialize_pem();
    let fingerprint_sha256 = hex_encode(&Sha256::digest(ca_cert_pem.as_bytes()));

    if let Some(dir) = cert_dir {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        fs::write(dir.join("bitxu-ca.crt"), &ca_cert_pem).map_err(|e| e.to_string())?;
        fs::write(dir.join("bitxu-leaf.crt"), &leaf_cert_pem).map_err(|e| e.to_string())?;
        let key_path = dir.join("bitxu-leaf.key");
        fs::write(&key_path, &leaf_key_pem).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
        }
    }

    Ok(LocalCaBundle {
        ca_subject,
        ca_cert_pem,
        leaf_cert_pem,
        leaf_key_pem,
        leaf_domains: domains,
        fingerprint_sha256,
    })
}
