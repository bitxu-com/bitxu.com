# Full de Ruta de Bitxu

El projecte s'executa en **6 fases incrementals (Fase 0 – Fase 5)** perquè cada capa sigui verificable abans de construir-hi la següent a sobre.

## Visió General de Fases

| Fase | Nom | Fita Verificable (Definition of Done) | Estat |
| :--- | :--- | :--- | :--- |
| **Fase 0** | **Arquitectura i Contractes** | Glossari de domini, arquitectura en 7 pilars, esquema de mòdul, estratègia de test local i ADRs 0001–0005 tancats. | Completada |
| **Fase 1** | **Nucli Sobirà (OS + Clúster + App)** | Endollar Controlador ARM, configurar Wi-Fi per BLE des de l'app, arrencar K8s + DNS intern + gestió d'usuaris, aprovar un 2n Node Apilable i desplegar un `Bitxu Module` amb *wizard*. | Completada (programari) |
| **Fase 2** | **Desconnexió Multimèdia i Subscripcions** | Primers 2 mòduls productius operatius al clúster: Mediateca Sobirana (música, pel·lícules, sèries, fotos) i Descarregador de Subscripcions (podcasts, vídeos, textos). | Completada (programari) |
| **Fase 3** | **Capa Agèntica Local** | `Bitxu LLM Gateway` simplificat (0-retention) + MCP de dades (`patron`) + cerca (`llull` i web) + SMTP/Telegram/WhatsApp + Agent Conversacional amb veu. | Completada (programari) |
| **Fase 4** | **Superfície *Anywhere* (`*.is.bitxu.com`)** | Tauler de sobirania (Local / Túnel / Alta Disponibilitat), túnel xifrat, Sync Log Master–Slave, Backup Zero-Knowledge i OAuth 2.1 per a agents externs. | Completada (programari) |
| **Fase 5** | **Sobirania Total (Horitzó)** | Mòdul apilable d'LLM local dins del clúster i dispositiu o entorn de Telèfon Minimalista. | Completada (programari) |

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
- [x] `LanDiscoveryTransport` (UDP/HTTP amb test real) i contracte GATT `BleTransport` ([ble.rs](../crates/bitxu-paird/src/ble.rs), [lan.rs](../crates/bitxu-paird/src/lan.rs)); pendent binding BlueZ/D-Bus natiu quan es compili en Linux ARM
- [x] Panell Web embegut d'administració i emparellament (`/`), diagnòstic `/api/cluster/health` i directori LLDAP/simulat ([ui.rs](../crates/bitxu-ctl/src/ui.rs), [identity.rs](../crates/bitxu-ctl/src/identity.rs))
- [x] Perfils declaratius ARM64 i unitats `systemd` per a `bitxu-os-controller` i `bitxu-os-node` ([os/README.md](../os/README.md), [build-images.sh](../os/scripts/build-images.sh))
- [x] Sistema de logs d'auditoria amb cadena de hashes SHA-256 i simulador Orange Pi 4 Pro 4 GB + Raspberry Pi 4B 4 GB ([audit.rs](../crates/bitxu-core/src/audit.rs), [bitxu-sim](../crates/bitxu-sim/src/main.rs))
- [x] Traspàs de credencials Wi-Fi per BLE al node client, health checks actius controlador → nodes i operació remota `shutdown` (desmuntatge de clúster + apagada de SO) ([node_agent.rs](../crates/bitxu-paird/src/node_agent.rs), [health_and_shutdown.rs](../crates/bitxu-ctl/tests/health_and_shutdown.rs))

## Fases 2–5: Desconnexió, Capa Agèntica, Anywhere i Sobirania Total

- [x] **Fase 2:** Mediateca Sobirana i Subscripcions Offline ([bitxu-apps](../crates/bitxu-apps/src/lib.rs), charts [mediateca](../dev/charts/mediateca/Chart.yaml) i [subscripcions](../dev/charts/subscripcions/Chart.yaml))
- [x] **Fase 3:** Passarel·la LLM 0-Retention i Agent Sobirà amb connectors MCP/Llull/Web/SMTP/Telegram/WhatsApp ([bitxu-ai](../crates/bitxu-ai/src/lib.rs))
- [x] **Fase 4:** Motor HTTP *Anywhere* (`SyncCoordinator`, `Handover`, `CloudPurge`) i Backup Zero-Knowledge client-side ([bitxu-sync](../crates/bitxu-sync/src/lib.rs))
- [x] **Fase 5:** Mòdul apilable `llm-local` amb Control de Requisits NPU/8 GB ([llm-local](../dev/charts/llm-local/Chart.yaml)) i Telèfon Minimalista `/phone` ([bitxu-apps](../crates/bitxu-apps/src/lib.rs))

## Extensió Multi-Topologia, Packs i Catàleg Real (ADR-0006)

- [x] **ADR-0006:** Instàncies autònomes (`home`, `vps`, `managed`), federació opcional peer-to-peer sense dependències i perfils d'identitat ([0006-autonomous-instances-and-peer-federation.md](./adr/0006-autonomous-instances-and-peer-federation.md))
- [x] **Contracte `Bitxu Pack`:** esquema [bitxu-pack.schema.json](../schemas/bitxu-pack.schema.json) i avaluador de capacitat agregada a `bitxu-core` / `bitxu-ctl`
- [x] **Perfil VPS (`os/bitxu-vps/`):** `cloud-init.yaml`, `install-vps.sh`, Traefik + `cert-manager` Let's Encrypt i malla WireGuard sortint
- [x] **Catàleg Open Source i 3 Packs:** 12 nous mòduls reals (`vaultwarden`, `patron-core`, `llull-search`, `immich`, `jellyfin`, `navidrome`, `kiosko`, `stalwart-mail`, `nextcloud-office`, `n8n`, `authentik`, `wireguard-mesh`) + `pack-llar`, `pack-pime` i `pack-arquitectura`
- [x] **Landing pública `bitxu.com`:** lloc web estàtic CA/ES/EN sense CDNs externs ([web/index.html](../web/index.html))
