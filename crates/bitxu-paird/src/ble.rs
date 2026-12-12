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

#[cfg(not(target_os = "linux"))]
mod native_ble {
    use super::*;

    pub async fn advertise_impl(
        adapter: &str,
        _ad: PairingAdvertisement,
    ) -> Result<(), PairingError> {
        Err(PairingError::Transport(format!(
            "BleTransport ({adapter}) requereix Linux + BlueZ; fes servir VirtualBleTransport o LanDiscoveryTransport en desenvolupament"
        )))
    }

    pub async fn discover_impl(_adapter: &str) -> Result<Vec<PairingAdvertisement>, PairingError> {
        Err(PairingError::Transport(
            "BleTransport requereix Linux + BlueZ; fes servir VirtualBleTransport o LanDiscoveryTransport en desenvolupament"
                .into(),
        ))
    }

    pub async fn send_to_impl(
        _adapter: &str,
        _target_peer_id: &str,
        _envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        Err(PairingError::Transport(
            "BleTransport requereix Linux + BlueZ".into(),
        ))
    }

    pub async fn recv_impl(
        _adapter: &str,
        _peer_id: &str,
    ) -> Result<Vec<PairingEnvelope>, PairingError> {
        Err(PairingError::Transport(
            "BleTransport requereix Linux + BlueZ".into(),
        ))
    }
}

#[cfg(target_os = "linux")]
mod native_ble {
    use super::*;
    use std::collections::{HashMap, VecDeque};
    use std::sync::{Arc, Mutex, OnceLock};
    use tokio::sync::RwLock;
    use zbus::fdo::{ObjectManager, ObjectManagerProxy};
    use zbus::zvariant::{self, ObjectPath, Value};
    use zbus::{interface, Connection, Proxy};

    const APP_ROOT_PATH: &str = "/com/bitxu/ble";
    const ADV_PATH: &str = "/com/bitxu/ble/adv0";
    const SERVICE_PATH: &str = "/com/bitxu/ble/service0";
    const CHAR_CMD_PATH: &str = "/com/bitxu/ble/service0/char0";
    const CHAR_STATUS_PATH: &str = "/com/bitxu/ble/service0/char1";

    struct BluezRuntime {
        conn: Connection,
        inbox: Arc<Mutex<VecDeque<PairingEnvelope>>>,
        status_frame: Arc<Mutex<Vec<u8>>>,
        registered_adv: RwLock<bool>,
    }

    static BLUEZ_RUNTIME: OnceLock<tokio::sync::Mutex<Option<Arc<BluezRuntime>>>> = OnceLock::new();

    struct BitxuAdvertisement {
        local_name: String,
    }

    #[interface(name = "org.bluez.LEAdvertisement1")]
    impl BitxuAdvertisement {
        #[zbus(property, name = "Type")]
        fn adv_type(&self) -> String {
            "peripheral".into()
        }

        #[zbus(property, name = "ServiceUUIDs")]
        fn service_uuids(&self) -> Vec<String> {
            vec![BITXU_SERVICE_UUID.into()]
        }

        #[zbus(property, name = "LocalName")]
        fn local_name(&self) -> String {
            self.local_name.clone()
        }

        fn release(&self) {
            tracing::info!("BlueZ ha alliberat l'anunci BLE de Bitxu");
        }
    }

    struct BitxuGattService;

    #[interface(name = "org.bluez.GattService1")]
    impl BitxuGattService {
        #[zbus(property, name = "UUID")]
        fn uuid(&self) -> String {
            BITXU_SERVICE_UUID.into()
        }

        #[zbus(property)]
        fn primary(&self) -> bool {
            true
        }
    }

    struct BitxuCommandChar {
        inbox: Arc<Mutex<VecDeque<PairingEnvelope>>>,
    }

    #[interface(name = "org.bluez.GattCharacteristic1")]
    impl BitxuCommandChar {
        #[zbus(property, name = "UUID")]
        fn uuid(&self) -> String {
            CHAR_PROVISION_COMMAND_UUID.into()
        }

        #[zbus(property)]
        fn service(&self) -> zvariant::OwnedObjectPath {
            ObjectPath::try_from(SERVICE_PATH).unwrap().into()
        }

        #[zbus(property)]
        fn flags(&self) -> Vec<String> {
            vec!["write".into(), "write-without-response".into()]
        }

        async fn write_value(
            &self,
            value: Vec<u8>,
            _options: HashMap<String, zvariant::OwnedValue>,
        ) -> zbus::fdo::Result<()> {
            let env = decode_gatt_frame(&value)
                .map_err(|e| zbus::fdo::Error::InvalidArgs(e.to_string()))?;
            self.inbox.lock().unwrap().push_back(env);
            Ok(())
        }
    }

    struct BitxuStatusChar {
        status_frame: Arc<Mutex<Vec<u8>>>,
    }

    #[interface(name = "org.bluez.GattCharacteristic1")]
    impl BitxuStatusChar {
        #[zbus(property, name = "UUID")]
        fn uuid(&self) -> String {
            CHAR_PAIRING_STATUS_UUID.into()
        }

        #[zbus(property)]
        fn service(&self) -> zvariant::OwnedObjectPath {
            ObjectPath::try_from(SERVICE_PATH).unwrap().into()
        }

        #[zbus(property)]
        fn flags(&self) -> Vec<String> {
            vec!["read".into(), "notify".into()]
        }

        async fn read_value(
            &self,
            _options: HashMap<String, zvariant::OwnedValue>,
        ) -> zbus::fdo::Result<Vec<u8>> {
            Ok(self.status_frame.lock().unwrap().clone())
        }
    }

    async fn get_or_init_runtime(local_name: &str) -> Result<Arc<BluezRuntime>, PairingError> {
        let lock = BLUEZ_RUNTIME.get_or_init(|| tokio::sync::Mutex::new(None));
        let mut guard = lock.lock().await;
        if let Some(ref rt) = *guard {
            return Ok(rt.clone());
        }
        let conn = Connection::system()
            .await
            .map_err(|e| PairingError::Transport(format!("No s'ha pogut obrir D-Bus de sistema: {e}")))?;
        let inbox = Arc::new(Mutex::new(VecDeque::new()));
        let default_status = encode_gatt_frame(&PairingEnvelope::WifiAck {
            ok: false,
            message: "UNPROVISIONED_BLE".into(),
        })
        .unwrap_or_default();
        let status_frame = Arc::new(Mutex::new(default_status));

        let server = conn.object_server();
        server
            .at(APP_ROOT_PATH, ObjectManager)
            .await
            .map_err(|e| PairingError::Transport(format!("Error registrant ObjectManager GATT: {e}")))?;
        server
            .at(
                ADV_PATH,
                BitxuAdvertisement {
                    local_name: local_name.to_string(),
                },
            )
            .await
            .map_err(|e| PairingError::Transport(format!("Error registrant LEAdvertisement1: {e}")))?;
        server
            .at(SERVICE_PATH, BitxuGattService)
            .await
            .map_err(|e| PairingError::Transport(format!("Error registrant GattService1: {e}")))?;
        server
            .at(CHAR_CMD_PATH, BitxuCommandChar { inbox: inbox.clone() })
            .await
            .map_err(|e| PairingError::Transport(format!("Error registrant cmd char: {e}")))?;
        server
            .at(
                CHAR_STATUS_PATH,
                BitxuStatusChar {
                    status_frame: status_frame.clone(),
                },
            )
            .await
            .map_err(|e| PairingError::Transport(format!("Error registrant status char: {e}")))?;

        let rt = Arc::new(BluezRuntime {
            conn,
            inbox,
            status_frame,
            registered_adv: RwLock::new(false),
        });
        *guard = Some(rt.clone());
        Ok(rt)
    }

    pub async fn advertise_impl(adapter: &str, ad: PairingAdvertisement) -> Result<(), PairingError> {
        let name = format!("bitxu-{}", ad.peer_id);
        let rt = get_or_init_runtime(&name).await?;
        let ack_env = PairingEnvelope::WifiAck {
            ok: ad.state == "READY",
            message: ad.state.clone(),
        };
        if let Ok(encoded) = encode_gatt_frame(&ack_env) {
            *rt.status_frame.lock().unwrap() = encoded;
        }
        let mut reg_guard = rt.registered_adv.write().await;
        if !*reg_guard {
            let adapter_path = format!("/org/bluez/{adapter}");
            let opts: HashMap<&str, Value<'_>> = HashMap::new();
            let gatt_proxy = Proxy::new(
                &rt.conn,
                "org.bluez",
                adapter_path.as_str(),
                "org.bluez.GattManager1",
            )
            .await
            .map_err(|e| PairingError::Transport(format!("BlueZ GattManager1 error: {e}")))?;
            let app_obj = ObjectPath::try_from(APP_ROOT_PATH).unwrap();
            gatt_proxy
                .call::<_, _, ()>("RegisterApplication", &(app_obj, opts.clone()))
                .await
                .map_err(|e| PairingError::Transport(format!("RegisterApplication fallit: {e}")))?;

            let adv_proxy = Proxy::new(
                &rt.conn,
                "org.bluez",
                adapter_path.as_str(),
                "org.bluez.LEAdvertisingManager1",
            )
            .await
            .map_err(|e| PairingError::Transport(format!("BlueZ LEAdvertisingManager1 error: {e}")))?;
            let adv_obj = ObjectPath::try_from(ADV_PATH).unwrap();
            adv_proxy
                .call::<_, _, ()>("RegisterAdvertisement", &(adv_obj, opts))
                .await
                .map_err(|e| PairingError::Transport(format!("RegisterAdvertisement fallit: {e}")))?;
            *reg_guard = true;
        }
        Ok(())
    }

    pub async fn discover_impl(adapter: &str) -> Result<Vec<PairingAdvertisement>, PairingError> {
        let conn = Connection::system()
            .await
            .map_err(|e| PairingError::Transport(format!("Error obrint D-Bus de sistema: {e}")))?;
        let adapter_path = format!("/org/bluez/{adapter}");
        if let Ok(adapter_proxy) = Proxy::new(&conn, "org.bluez", adapter_path.as_str(), "org.bluez.Adapter1").await {
            let _ = adapter_proxy.call::<_, _, ()>("StartDiscovery", &()).await;
            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
        }
        let om = ObjectManagerProxy::builder(&conn)
            .destination("org.bluez")
            .and_then(|b| b.path("/"))
            .and_then(|b| Ok(b))
            .map_err(|e| PairingError::Transport(e.to_string()))?
            .build()
            .await
            .map_err(|e| PairingError::Transport(format!("BlueZ ObjectManager error: {e}")))?;
        let objects = om
            .get_managed_objects()
            .await
            .map_err(|e| PairingError::Transport(format!("GetManagedObjects error: {e}")))?;

        let mut ads = Vec::new();
        for (_path, ifaces) in objects {
            let Some(dev_props) = ifaces.get("org.bluez.Device1") else {
                continue;
            };
            let uuids = dev_props
                .get("UUIDs")
                .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
                .map(|arr| arr.into_iter().map(|s| s.to_lowercase()).collect::<Vec<_>>())
                .unwrap_or_default();
            if !uuids.iter().any(|u| u == BITXU_SERVICE_UUID) {
                continue;
            }
            let raw_name = dev_props
                .get("Alias")
                .or_else(|| dev_props.get("Name"))
                .and_then(|v| <&str>::try_from(v).ok())
                .unwrap_or("bitxu-controller");
            let peer_id = raw_name.strip_prefix("bitxu-").unwrap_or(raw_name).to_string();
            ads.push(PairingAdvertisement {
                peer_id,
                role: "controller".into(),
                state: "UNPROVISIONED_BLE".into(),
                transport_mode: "bluez_dbus".into(),
            });
        }
        Ok(ads)
    }

    pub async fn send_to_impl(
        adapter: &str,
        target_peer_id: &str,
        envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        let frame = encode_gatt_frame(&envelope)?;
        let conn = Connection::system()
            .await
            .map_err(|e| PairingError::Transport(format!("Error obrint D-Bus de sistema: {e}")))?;
        let om = ObjectManagerProxy::builder(&conn)
            .destination("org.bluez")
            .and_then(|b| b.path("/"))
            .map_err(|e| PairingError::Transport(e.to_string()))?
            .build()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        let objects = om
            .get_managed_objects()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;

        let adapter_prefix = format!("/org/bluez/{adapter}/");
        let target_dev_path = objects.iter().find_map(|(path, ifaces)| {
            if !path.as_str().starts_with(&adapter_prefix) {
                return None;
            }
            let dev = ifaces.get("org.bluez.Device1")?;
            let alias = dev
                .get("Alias")
                .or_else(|| dev.get("Name"))
                .and_then(|v| <&str>::try_from(v).ok())
                .unwrap_or("");
            if alias == target_peer_id || alias == format!("bitxu-{target_peer_id}") {
                Some(path.as_str().to_string())
            } else {
                None
            }
        });
        let Some(dev_path) = target_dev_path else {
            return Err(PairingError::Transport(format!(
                "Dispositiu BlueZ '{target_peer_id}' no trobat"
            )));
        };

        let dev_proxy = Proxy::new(&conn, "org.bluez", dev_path.as_str(), "org.bluez.Device1")
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        let _ = dev_proxy.call::<_, _, ()>("Connect", &()).await;

        let objects_after = om
            .get_managed_objects()
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        let cmd_char_path = objects_after.iter().find_map(|(path, ifaces)| {
            if !path.as_str().starts_with(&dev_path) {
                return None;
            }
            let ch = ifaces.get("org.bluez.GattCharacteristic1")?;
            let uuid = ch.get("UUID").and_then(|v| <&str>::try_from(v).ok())?;
            if uuid.eq_ignore_ascii_case(CHAR_PROVISION_COMMAND_UUID) {
                Some(path.as_str().to_string())
            } else {
                None
            }
        });
        let Some(char_path) = cmd_char_path else {
            return Err(PairingError::Transport(format!(
                "Característica GATT {CHAR_PROVISION_COMMAND_UUID} no trobada a {dev_path}"
            )));
        };

        let char_proxy = Proxy::new(&conn, "org.bluez", char_path.as_str(), "org.bluez.GattCharacteristic1")
            .await
            .map_err(|e| PairingError::Transport(e.to_string()))?;
        let opts: HashMap<&str, Value<'_>> = HashMap::new();
        char_proxy
            .call::<_, _, ()>("WriteValue", &(frame, opts))
            .await
            .map_err(|e| PairingError::Transport(format!("WriteValue GATT fallit: {e}")))?;
        Ok(())
    }

    pub async fn recv_impl(
        _adapter: &str,
        _peer_id: &str,
    ) -> Result<Vec<PairingEnvelope>, PairingError> {
        let Some(lock) = BLUEZ_RUNTIME.get() else {
            return Ok(Vec::new());
        };
        let guard = lock.lock().await;
        if let Some(ref rt) = *guard {
            Ok(rt.inbox.lock().unwrap().drain(..).collect())
        } else {
            Ok(Vec::new())
        }
    }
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
}

#[async_trait]
impl PairingTransport for BleTransport {
    async fn advertise(&self, ad: PairingAdvertisement) -> Result<(), PairingError> {
        native_ble::advertise_impl(&self.adapter_name, ad).await
    }

    async fn discover(&self) -> Result<Vec<PairingAdvertisement>, PairingError> {
        native_ble::discover_impl(&self.adapter_name).await
    }

    async fn send_to(
        &self,
        target_peer_id: &str,
        envelope: PairingEnvelope,
    ) -> Result<(), PairingError> {
        native_ble::send_to_impl(&self.adapter_name, target_peer_id, envelope).await
    }

    async fn recv(&self, peer_id: &str) -> Result<Vec<PairingEnvelope>, PairingError> {
        native_ble::recv_impl(&self.adapter_name, peer_id).await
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
