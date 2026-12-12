# Full de Ruta de Bitxu

El projecte s'executa en **6 fases incrementals (Fase 0 – Fase 5)** perquè cada capa sigui verificable abans de construir-hi la següent a sobre.

## Visió General de Fases

| Fase | Nom | Fita Verificable (Definition of Done) | Estat |
| :--- | :--- | :--- | :--- |
| **Fase 0** | **Arquitectura i Contractes** | Glossari de domini, arquitectura en 7 pilars, esquema de mòdul, estratègia de test local i ADRs 0001–0005 tancats. | Completada |
| **Fase 1** | **Nucli Sobirà (OS + Clúster + App)** | Endollar Controlador ARM, configurar Wi-Fi per BLE des de l'app, arrencar K8s + DNS intern + persistència SQLite + JWT/CA + app mòbil, aprovar Node Apilable i desplegar `Bitxu Module`. | Completada (programari + cross-compile ARM64) |
| **Fase 2** | **Desconnexió Multimèdia i Subscripcions** | Mediateca Sobirana i Descarregador de Subscripcions amb lectura real de feeds RSS/Atom. | Completada |
| **Fase 3** | **Capa Agèntica Local** | `Bitxu LLM Gateway` xifrat (0-retention) + connectors reals (`MCP Patró`, `Llull`, Web, `SMTP`, `Telegram`/`WhatsApp`, veu). | Completada |
| **Fase 4** | **Superfície *Anywhere* (`*.is.bitxu.com`)** | Sync Log peer-to-peer real, Tunnel Proxy, Backup AES-256-GCM, OAuth 2.1 i manifests K8s `*.is.bitxu.com`. | Completada |
| **Fase 5** | **Sobirania Total (Horitzó)** | Mòdul `llm-local`, Telèfon Essencial a l'app mòbil i a `/phone`, i builder d'imatges ARM64. | Completada (programari; pendent flaix SD físic) |

---

## Fase 0: Arquitectura i Contractes

- [x] Manifest conceptual del projecte ([MANIFESTO.md](../MANIFESTO.md))
- [x] Estructura documental base i glossari de domini ([GLOSSARY.md](../GLOSSARY.md))
- [x] Visió arquitectònica en 7 pilars ([architecture.md](./architecture.md))
- [x] ADR-0001: Sincronització híbrida Casa ↔ `*.is.bitxu.com` ([0001-hybrid-single-writer-sync-log.md](./adr/0001-hybrid-single-writer-sync-log.md))
- [x] ADR-0002: Emmagatzematge distribuït i gestió de recursos dels nodes apilables ([0002-tiered-storage-and-node-inventory.md](./adr/0002-tiered-storage-and-node-inventory.md))
- [x] ADR-0003: Contracte d'empaquetatge `Bitxu Module` i validació de requisits de maquinari ([0003-bitxu-module-contract-and-hardware-gate.md](./adr/0003-bitxu-module-contract-and-hardware-gate.md) + [bitxu-module.schema.json](../schemas/bitxu-module.schema.json))
- [x] ADR-0004: Protocol d'emparellament BLE / Wi-Fi i cicle de vida de `Bitxu OS` ([0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md](./adr/0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md))
- [x] ADR-0005: Identitat local (LLDAP + OIDC), CoreDNS, TLS i federació ([0005-local-identity-dns-and-tls.md](./adr/0005-local-identity-dns-and-tls.md))
- [x] Estratègia unificada de testabilitat local en 3 nivells ([local-testing.md](./local-testing.md))

---

## Fase 1: Nucli Sobirà (Progrés)

- [x] Cargo workspace base i domini pur `bitxu-core` ([crates/bitxu-core](../crates/bitxu-core/Cargo.toml))
- [x] Broker i client `VirtualBleTransport` (`bitxu-paird`) amb test TCP ([crates/bitxu-paird](../crates/bitxu-paird/Cargo.toml))
- [x] Control Plane API, Control de Requisits, DNS dinàmic i servidor `/mcp` (`bitxu-ctl`) amb test E2E ([crates/bitxu-ctl](../crates/bitxu-ctl/Cargo.toml))
- [x] Sandbox local `dev/` (CoreDNS, LLDAP, repositori mock `hello-bitxu`, manifest K3s `arm64` i [smoke-test.sh](../dev/scripts/smoke-test.sh))
- [x] Driver real d'execució K8s/Helm des de `bitxu-ctl` (`K8sApiDeployer` + `HelmCliDeployer` + Helm chart [hello-bitxu](../dev/charts/hello-bitxu/Chart.yaml) + [k3s-dev.sh](../dev/scripts/k3s-dev.sh))
- [x] `LanDiscoveryTransport` (UDP/HTTP real), `BleTransport` BlueZ D-Bus natiu en Linux ARM64 (`zbus`) i `NetworkManagerWifiConfigurator` (`nmcli`) ([ble.rs](../crates/bitxu-paird/src/ble.rs), [wifi.rs](../crates/bitxu-paird/src/wifi.rs), [lan.rs](../crates/bitxu-paird/src/lan.rs))
- [x] Persistència SQLite (`BITXU_DB_PATH`), caixa forta AES-256-GCM per a secrets LLM, autenticació JWT (`BITXU_AUTH_REQUIRED`), autoritat CA/TLS domèstica (`rcgen`) i directori `SqliteIdentityDirectory` ([storage.rs](../crates/bitxu-ctl/src/storage.rs), [auth.rs](../crates/bitxu-ctl/src/auth.rs), [tls.rs](../crates/bitxu-ctl/src/tls.rs))
- [x] Builder real d'imatges Linux ARM64 `.img.xz` (`os/builder/mkimage.sh` + `Dockerfile.arm64-builder`), Longhorn StorageClasses (`bitxu-pool` + `bitxu-local` a [longhorn-storage.yaml](../os/k8s/longhorn-storage.yaml)), cross-compilació `cargo-zigbuild` i telemetria real `/metrics/inventory`
- [x] App mòbil React Native + Expo + TypeScript (`apps/mobile`) amb detecció Wi-Fi → fallback BLE → espera guiada → recuperació d'errors → configuració estàndard, IA/Agent, Telèfon Essencial, Login JWT i `eas.json` ([apps/mobile](../apps/mobile/README.md))
- [x] Connectors agèntics reals (`patron_mcp`, `llull_search`, `web_search`, `smtp`, `telegram`, `whatsapp`, `voice_agent`), parser RSS/Atom real, replicació HTTP peer-to-peer, Tunnel Proxy, Backup AES-256-GCM, OAuth 2.1 i manifests [k8s/anywhere/](../k8s/anywhere/README.md) ([deploy-anywhere.sh](../deploy-anywhere.sh))
- [ ] Provar en plaques físiques Raspberry Pi / Orange Pi gravant `.img.xz` a microSD i compilar IPA/APK natiu amb BLE (`eas build`)
