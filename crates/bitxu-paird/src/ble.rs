use async_trait::async_trait;
use bitxu_core::pairing::{PairingAdvertisement, PairingEnvelope, PairingError, PairingTransport};
use sha2::{Digest, Sha256};

pub const BITXU_SERVICE_UUID: &str = "7f420001-9a1d-4d6f-9c21-626974787501";
pub const CHAR_DEVICE_IDENTITY_UUID: &str = "7f420002-9a1d-4d6f-9c21-626974787501";
pub const CHAR_PROVISION_COMMAND_UUID: &str = "7f420003-9a1d-4d6f-9c21-626974787501";
pub const CHAR_PAIRING_STATUS_UUID: &str = "7f420004-9a1d-4d6f-9c21-626974787501";

const MAGIC: &[u8; 2] = b"BX";
const MAX_FRAME_LEN: usize = 64 * 1024;

/// Encapsulates a `PairingEnvelope` into an integrity-protected GATT frame:
/// `[2B magic "BX"][4B big-endian payload len][JSON payload][32B SHA-256 digest]`.
pub fn encode_gatt_frame(envelope: &PairingEnvelope) -> Result<Vec<u8>, PairingError> {
    let json = serde_json::to_vec(envelope)
        .map_err(|e| PairingError::Transport(format!("Error serialitzant trama GATT: {e}")))?;
    if json.len() > MAX_FRAME_LEN {
        return Err(PairingError::Transport(
            "La trama GATT supera la mida màxima de 64 KB".into(),
        ));
    }
    let len_u32 = u32::try_from(json.len())
        .map_err(|_| PairingError::Transport("Longitud de trama fora de rang".into()))?;
    let digest = Sha256::digest(&json);

    let mut out = Vec::with_capacity(2 + 4 + json.len() + 32);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&len_u32.to_be_bytes());
    out.extend_from_slice(&json);
    out.extend_from_slice(&digest);
    Ok(out)
}

pub fn decode_gatt_frame(frame: &[u8]) -> Result<PairingEnvelope, PairingError> {
    if frame.len() < 2 + 4 + 32 {
        return Err(PairingError::Transport("Trama GATT massa curta".into()));
    }
    if &frame[..2] != MAGIC {
        return Err(PairingError::Transport(
            "Capçalera màgica de trama GATT invàlida".into(),
        ));
    }
    let len = u32::from_be_bytes([frame[2], frame[3], frame[4], frame[5]]) as usize;
    if len > MAX_FRAME_LEN || frame.len() != 2 + 4 + len + 32 {
        return Err(PairingError::Transport(
            "Longitud declarada de trama GATT inconsistent".into(),
        ));
    }
    let payload = &frame[6..6 + len];
    let expected_sig = &frame[6 + len..];
    let actual_sig = Sha256::digest(payload);
    if actual_sig.as_slice() != expected_sig {
        return Err(PairingError::Transport(
            "Integritat SHA-256 de trama GATT fallida".into(),
        ));
    }
    serde_json::from_slice(payload)
        .map_err(|e| PairingError::Transport(format!("JSON GATT invàlid: {e}")))
}

#[derive(Debug, Clone, Default)]
pub struct BleTransport {
    pub adapter_name: String,
}

impl BleTransport {
    pub fn new(adapter_name: impl Into<String>) -> Self {
        Self {
            adapter_name: adapter_name.into(),
        }
    }

    fn unsupported_error(&self) -> PairingError {
        if cfg!(target_os = "linux") {
            PairingError::Transport(format!(
                "Adaptador BlueZ '{}' encara no vinculat a D-Bus en aquesta build; utilitza VirtualBleTransport o LanDiscoveryTransport",
                self.adapter_name
            ))
        } else {
            PairingError::Transport(
                "BleTransport requereix Linux + BlueZ; fes servir VirtualBleTransport o LanDiscoveryTransport en local"
                    .into(),
            )
        }
    }
}

#[async_trait]
impl PairingTransport for BleTransport {
    async fn advertise(&self, _ad: PairingAdvertisement) -> Result<(), PairingError> {
        Err(self.unsupported_error())
    }

    async fn discover(&self) -> Result<Vec<PairingAdvertisement>, PairingError> {
        Err(self.unsupported_error())
    }

    async fn send_to(
        &self,
        _target_peer_id: &str,
        _envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        Err(self.unsupported_error())
    }

    async fn recv(&self, _peer_id: &str) -> Result<Vec<PairingEnvelope>, PairingError> {
        Err(self.unsupported_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitxu_core::pairing::WifiCredentials;

    #[test]
    fn gatt_frame_roundtrip_and_tamper_detection() {
        let msg = PairingEnvelope::WifiProvision(WifiCredentials {
            ssid: "BitxuLAN".into(),
            password: "clave-molt-segura".into(),
        });
        let mut frame = encode_gatt_frame(&msg).unwrap();
        let decoded = decode_gatt_frame(&frame).unwrap();
        match decoded {
            PairingEnvelope::WifiProvision(c) => assert_eq!(c.ssid, "BitxuLAN"),
            other => panic!("inesperat: {other:?}"),
        }

        // Flip a byte inside the payload -> integrity check must fail
        frame[8] ^= 0xFF;
        assert!(decode_gatt_frame(&frame).is_err());
    }
}
