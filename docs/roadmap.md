# Full de Ruta de Bitxu

El projecte s'executa en **6 fases incrementals (Fase 0 – Fase 5)** perquè cada capa sigui verificable abans de construir-hi la següent a sobre.

## Visió General de Fases

| Fase | Nom | Fita Verificable (Definition of Done) | Estat |
| :--- | :--- | :--- | :--- |
| **Fase 0** | **Arquitectura i Contractes** | Glossari de domini, arquitectura en 7 pilars, esquema de mòdul, estratègia de test local i ADRs 0001–0005 tancats. | Completada |
| **Fase 1** | **Nucli Sobirà (OS + Clúster + App)** | Endollar Controlador ARM, configurar Wi-Fi per BLE des de l'app, arrencar K8s + DNS intern + persistència PostgreSQL central + sentinelles al filesystem + JWT/CA + app mòbil, aprovar Node Apilable i desplegar `Bitxu Module`. | Completada (programari + cross-compile ARM64) |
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
- [x] ADR-0006: Instàncies autònomes i federació opcional entre parells ([0006-autonomous-instances-and-peer-federation.md](./adr/0006-autonomous-instances-and-peer-federation.md))
- [x] ADR-0007: Estàndard de Namespaces (`bitxu-system` + `mod-<id>`), observabilitat (`VictoriaLogs + Fluent Bit`) i apps pluggables ([0007-namespace-standard-observability-and-pluggable-apps.md](./adr/0007-namespace-standard-observability-and-pluggable-apps.md))
- [x] ADR-0008: Actualitzador de mòduls, autodescobriment GitHub (`bitxu-mod-<id>`) i Marketplace ([0008-module-updater-github-autodiscovery-and-marketplace.md](./adr/0008-module-updater-github-autodiscovery-and-marketplace.md) + [guia d'autors](./module-authoring.md))
- [x] ADR-0009: Backup del clúster (PostgreSQL + claus xifrades Zero-Knowledge i dades de mòduls via Longhorn) ([0009-cluster-backup-and-restore.md](./adr/0009-cluster-backup-and-restore.md))
- [x] ADR-0010: Destins S3 per app (`filesystem_name`), quotes Stripe Managed S3 (`bitxu-backup-service`) i mòdul S3 plugable al rack ([`bitxu-mod-s3`](https://github.com/bitxu-com/bitxu-mod-s3)) ([0010-s3-backup-targets-quotas-and-rack-s3.md](./adr/0010-s3-backup-targets-quotas-and-rack-s3.md))
- [x] ADR-0011: Sistema operatiu MCP-First, auto-registre per mòdul i Agent Autònom integrat ([0011-mcp-first-os-and-integrated-autonomous-agent.md](./adr/0011-mcp-first-os-and-integrated-autonomous-agent.md))
- [x] ADR-0012: Infraestructura Agèntica unificada — fitxers agèntics, `stalwart-mail` (Rust/JMAP/MIME), canals bidireccionals, Scheduler/Event Bus, sandbox i aprovacions mòbils ([0012-agentic-infrastructure-files-channels-and-approvals.md](./adr/0012-agentic-infrastructure-files-channels-and-approvals.md))
- [x] Estratègia unificada de testabilitat local en 3 nivells ([local-testing.md](./local-testing.md))

---

## Fase 1: Nucli Sobirà (Progrés)

- [x] Cargo workspace base i domini pur `bitxu-core` ([crates/bitxu-core](../crates/bitxu-core/Cargo.toml))
- [x] Broker i client `VirtualBleTransport` (`bitxu-paird`) amb test TCP ([crates/bitxu-paird](../crates/bitxu-paird/Cargo.toml))
- [x] Control Plane API, Control de Requisits, DNS dinàmic i servidor `/mcp` (`bitxu-ctl`) amb test E2E ([crates/bitxu-ctl](../crates/bitxu-ctl/Cargo.toml))
- [x] Sandbox local `dev/` (CoreDNS, LLDAP, repositori mock `hello-bitxu`, manifest K3s `arm64` i [smoke-test.sh](../dev/scripts/smoke-test.sh))
- [x] Driver real d'execució K8s/Helm des de `bitxu-ctl` (`K8sApiDeployer` + `HelmCliDeployer` + Helm chart [hello-bitxu](../dev/charts/hello-bitxu/Chart.yaml) + [k3s-dev.sh](../dev/scripts/k3s-dev.sh))
- [x] `LanDiscoveryTransport` (UDP/HTTP real), `BleTransport` BlueZ D-Bus natiu en Linux ARM64 (`zbus`) i `NetworkManagerWifiConfigurator` (`nmcli`) ([ble.rs](../crates/bitxu-paird/src/ble.rs), [wifi.rs](../crates/bitxu-paird/src/wifi.rs), [lan.rs](../crates/bitxu-paird/src/lan.rs))
- [x] Persistència central PostgreSQL (`BITXU_DATABASE_URL`, [core-postgres.yaml](../os/k8s/core-postgres.yaml)), caixa forta AES-256-GCM per a secrets LLM (`master.key` al filesystem), sentinelles persistents (`/var/lib/bitxu/state/*.done.json`), autenticació JWT (`BITXU_AUTH_REQUIRED`), autoritat CA/TLS domèstica (`rcgen`) i directori `PostgresIdentityDirectory` ([storage.rs](../crates/bitxu-ctl/src/storage.rs), [auth.rs](../crates/bitxu-ctl/src/auth.rs), [tls.rs](../crates/bitxu-ctl/src/tls.rs))
- [x] Builder real d'imatges Linux ARM64 `.img.xz` (`os/builder/mkimage.sh` + `Dockerfile.arm64-builder` + unitats `bitxu-firstboot.service`), Longhorn StorageClasses (`bitxu-pool` + `bitxu-local` a [longhorn-storage.yaml](../os/k8s/longhorn-storage.yaml)), pila d'observabilitat unificada ([observability-logging.yaml](../os/k8s/observability-logging.yaml)), cross-compilació `cargo-zigbuild` i telemetria real `/metrics/inventory`
- [x] Monitorització viva per clúster, node i Namespace (`GET /api/cluster/metrics`), agregador d'apps pluggables (`GET /api/apps`), visor de logs unificat (`VictoriaLogs` + `/api/cluster/logs`) i repositoris plantilla independents ([`bitxu-mod-mediateca`](https://github.com/bitxu-com/bitxu-mod-mediateca) i [`bitxu-mod-subscripcions`](https://github.com/bitxu-com/bitxu-mod-subscripcions))
- [x] Motor d'actualitzacions protegit pel *Hardware Gate* (`GET /api/updates/check`, `POST /api/updates/{id}/apply`), autodescobriment GitHub `bitxu-mod-*`, pods efímers d'onboarding amb tancament via webhook (`/api/modules/{id}/onboarding/complete`) i mini-app visual de Marketplace + Actualitzacions a l'app mòbil i panell web
- [x] App mòbil React Native + Expo + TypeScript (`apps/mobile`) amb detecció Wi-Fi → fallback BLE → espera guiada → recuperació d'errors → configuració estàndard, IA/Agent, Telèfon Essencial, Login JWT i `eas.json` ([apps/mobile](../apps/mobile/README.md))
- [x] Connectors agèntics reals (`patron_mcp`, `llull_search`, `web_search`, `smtp`, `telegram`, `whatsapp`, `voice_agent`), parser RSS/Atom real, replicació HTTP peer-to-peer, Tunnel Proxy, Backup AES-256-GCM, OAuth 2.1 i manifests [k8s/anywhere/](../k8s/anywhere/README.md) ([deploy-anywhere.sh](../deploy-anywhere.sh))
- [ ] Provar en plaques físiques Raspberry Pi / Orange Pi gravant `.img.xz` a microSD i compilar IPA/APK natiu amb BLE (`eas build`)
- [x] **ADR-0012 · Tall 1 (Fitxers + App Mòbil + Aprovacions):** `bitxu-mod-s3` ampliat amb zones `/inbox`, `/scratch`, `/shared`, enllaços signats HMAC i 10 eines MCP; cua persistent `agent_approvals` i API de fitxers (proxy S3 + fallback sobirà) a `bitxu-ctl`; pestanya `Fitxers` i targetes d'Aprovació Humana en 1 clic a `apps/mobile` i panell web
- [x] **ADR-0012 · Nucli Tall 2 (Inbound + Sessions + Memòria + Scheduler/Event Bus + Correu JMAP/MIME):** passarel·la `POST /api/agent/inbound` amb llista blanca de remitents, confiança per canal (`email`/`web` sempre `untrusted`), ingesta d'adjunts a `/inbox` per referència, memòria cercable, Scheduler/Event Bus (`/api/agent/triggers`, `/api/agent/events`), client JMAP/SMTP MIME a `bitxu-ai` i bloc `mcp` al manifest de `stalwart-mail`
- [x] **ADR-0012 · Mòduls externs implementats:** repositoris independents `bitxu-mod-channels` (webhooks entrants/sortints de Telegram, WhatsApp Meta/bridge, Matrix i Signal cap a `/api/agent/inbound` amb auto-resposta i 5 eines MCP) i `bitxu-mod-sandbox` (contenidor *rootless* sense xarxa externa, `/inbox` en només lectura, `/scratch` en escriptura, transformacions CSV/JSON/text, timeout i 4 eines MCP)
