# Bitxu (`bitxu.com`)

> *Posem les coses al seu lloc. Desconnectar està a les teves mans.*

**Bitxu** és un ecosistema modular de sobirania digital que retorna a les persones la propietat de la seva infraestructura, dades, continguts multimèdia, comunicacions i intel·ligència artificial. Combina maquinari domèstic apilable sense fricció amb una superfície remota selectiva (`*.is.bitxu.com`) perquè tot funcioni des de casa i des de qualsevol lloc sense cedir el control.

## Documentació del Projecte

| Document | Propòsit |
| :--- | :--- |
| [MANIFESTO.md](./MANIFESTO.md) | Motiu conceptual, principis i visió de sobirania digital de Bitxu |
| [GLOSSARY.md](./GLOSSARY.md) | Llenguatge ubic del domini Bitxu i termes canònics |
| [docs/architecture.md](./docs/architecture.md) | Arquitectura en 7 pilars i decisions tancades de la Fase 0 |
| [docs/roadmap.md](./docs/roadmap.md) | Full de ruta en 6 fases (Fase 0 – Fase 5) |
| [docs/local-testing.md](./docs/local-testing.md) | Estratègia i entorn de test local en 3 nivells (`arm64` / Docker / Rust) |
| [schemas/bitxu-module.schema.json](./schemas/bitxu-module.schema.json) | Contracte JSON Schema estricte per a `bitxu-module.yaml` |
| [schemas/bitxu-pack.schema.json](./schemas/bitxu-pack.schema.json) | Contracte JSON Schema estricte per a packs compostos (`Pack Llar`, `Pack Pime`, `Pack Arquitectura`) |
| [schemas/bitxu-marketplace-appliance.schema.json](./schemas/bitxu-marketplace-appliance.schema.json) | Contracte JSON Schema per a servidors locals i targetes preconfigurades del Marketplace (`Stripe Connect`) |

## Decisions d'Arquitectura (ADRs)

| ADR | Decisió |
| :--- | :--- |
| [ADR-0001](./docs/adr/0001-hybrid-single-writer-sync-log.md) | Sincronització híbrida Master–Slave per microapp/àmbit via Sync Log al runtime |
| [ADR-0002](./docs/adr/0002-tiered-storage-and-node-inventory.md) | Emmagatzematge en dues capes (Longhorn + Local Path) i inventari de recursos |
| [ADR-0003](./docs/adr/0003-bitxu-module-contract-and-hardware-gate.md) | Contracte `Bitxu Module` sobre Helm OCI + manifest estricte i porta de maquinari |
| [ADR-0004](./docs/adr/0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md) | Protocol d'emparellament BLE/Wi-Fi amb transport injectable i cicle de `Bitxu OS` |
| [ADR-0005](./docs/adr/0005-local-identity-dns-and-tls.md) | Identitat local lleugera (LLDAP + OIDC), CoreDNS i CA privada domèstica |
| [ADR-0006](./docs/adr/0006-autonomous-instances-and-peer-federation.md) | Instàncies autònomes (`home`, `vps`, `managed`), federació opcional per parells i Packs de Sobirania |
| [ADR-0007](./docs/adr/0007-namespace-standard-observability-and-pluggable-apps.md) | Estàndard de Namespaces (`bitxu-system` + `mod-<id>`), PostgreSQL central i logging (`VictoriaLogs + Fluent Bit`) |
| [ADR-0008](./docs/adr/0008-module-updater-github-autodiscovery-and-marketplace.md) | Actualitzador de mòduls, autodescobriment GitHub (`bitxu-mod-<id>`), onboarding efímer i Marketplace |
| [ADR-0009](./docs/adr/0009-cluster-backup-and-restore.md) | Backup del clúster (PostgreSQL + claus xifrades Zero-Knowledge i dades de mòduls via Longhorn) |
| [ADR-0010](./docs/adr/0010-s3-backup-targets-quotas-and-rack-s3.md) | Destins S3 per app (`filesystem_name`), quotes Stripe Managed S3 (`bitxu-backup-service`) i mòdul S3 al rack (`bitxu-mod-s3`) |
| [ADR-0011](./docs/adr/0011-mcp-first-os-and-integrated-autonomous-agent.md) | Sistema operatiu MCP-First, auto-registre per mòdul i Agent Autònom integrat |
| [ADR-0012](./docs/adr/0012-agentic-infrastructure-files-channels-and-approvals.md) | Infraestructura Agèntica unificada: fitxers sobre S3, `stalwart-mail` (Rust + JMAP/MIME), canals bidireccionals, Scheduler/Event Bus i aprovacions mòbils |
| [ADR-0014](./docs/adr/0014-stripe-zero-risk-prebilling-and-hetzner-s3-backup-only.md) | Facturació Stripe rellotge suís (dia 25 / gràcia 5 dies / risc zero) i revenda 1:1 Hetzner Storage Box (5 / 10 / 20 TB) només per a backups |
| [ADR-0015](./docs/adr/0015-hardware-appliance-marketplace-and-stripe-connect.md) | Marketplace de maquinari i programari de tercers (targetes preconfigurades, perfils certificats i Stripe Connect) |
| [module-authoring.md](./docs/module-authoring.md) | Guia pràctica per crear mòduls a partir de les plantilles oficials (`bitxu-mod-mediateca` i `bitxu-mod-subscripcions`) |

## Inici Ràpid i Proves Locals

| Crate / Directori | Responsabilitat |
| :--- | :--- |
| [crates/bitxu-core](./crates/bitxu-core/Cargo.toml) | Inventari de nodes, contracte `Bitxu Module`, Control de Requisits, FSM d'emparellament, `SyncCoordinator` i `PairingAuditLog` (SHA-256 JSONL) |
| [crates/bitxu-paird](./crates/bitxu-paird/Cargo.toml) | Transports d'emparellament (`VirtualBleTransport`, `LanDiscoveryTransport` UDP/HTTP, GATT `BleTransport`) i `NodeAgentServer` (`/healthz`, `/node/shutdown`) |
| [crates/bitxu-ai](./crates/bitxu-ai/Cargo.toml) | Passarel·la LLM 0-Retention (`/api/llm/*`, `/v1/chat/completions`) i Agent Sobirà amb connectors (`/api/agent/*`) |
| [crates/bitxu-sync](./crates/bitxu-sync/Cargo.toml) | Motor de sincronització *Anywhere* (`/api/sovereignty/*`, `/api/sync/*`) i Backup Zero-Knowledge client-side |
| [crates/bitxu-ctl](./crates/bitxu-ctl/Cargo.toml) | Control Plane API, UI Web (`/`), identitat, salut de nodes (`/api/nodes/health-check`), `shutdown` (`/api/nodes/{id}/shutdown`), auditoria (`/api/audit/pairing`), K8s/Helm i `/mcp` |
| [crates/bitxu-sim](./crates/bitxu-sim/Cargo.toml) | Simulador complet (**Orange Pi 4 Pro 4 GB** + **Raspberry Pi 4B 4 GB** + App de Prova + validador JSONL) |
| [os/](./os/README.md) | Perfils declaratius ARM64 (`bitxu-os-controller`, `bitxu-os-node`) i perfil VPS `amd64`/`arm64` (`os/bitxu-vps/`) |
| [dev/](./dev/docker-compose.yml) | Sandbox local (`CoreDNS`, `LLDAP`, `mock-module-repo` amb 18 manifests + 3 Packs, 16 Helm charts i scripts) |
| [apps/mobile/](./apps/mobile/README.md) | App mòbil i web (React Native + Expo + TypeScript): onboarding Wi-Fi → Bluetooth BLE → espera + recuperació d'errors → tauler de gestió |
| [web/](./web/index.html) | Web pública de `bitxu.com` (8 idiomes: EN/ZH/HI/ES/FR/PT/DE/CA, Nucli Sobirà interactiu, onboarding 4 passos i preus lineals) amb [Dockerfile](./web/Dockerfile) i [nginx.conf](./web/nginx.conf) |
| **Desplegament (privat)** | Els scripts de desplegament de producció, manifests K8s (`web/`, `anywhere/`, `backup-service/`), gestió dinàmica del tallafocs (`hostctl`) i pipelines CI/CD viuen estrictament aïllats al repositori privat `bitxu-com/bitxu-deploy`. L'autoallotjament públic segueix disponible a [os/bitxu-vps/](./os/README.md). |

```bash
# Executar el simulador en directe (Orange Pi 4 Pro 4 GB + Raspberry Pi 4B 4 GB + App de Prova)
./dev/scripts/run-simulator.sh --serve
# → Panell Admin Web:    http://127.0.0.1:18080
# → Telèfon Minimalista: http://127.0.0.1:18080/phone
# → Log Auditoria JSONL: dev/.runtime/simulator/pairing-audit.jsonl (i GET /api/audit/pairing)

# Arrencar només el panell d'administració local
PORT=18080 cargo run -p bitxu-ctl
# Opcionalment connectat a LLDAP:
# PORT=18080 BITXU_LLDAP_URL="http://127.0.0.1:17170" cargo run -p bitxu-ctl

# Demo en directe d'Onboarding Mòbil (Wi-Fi offline -> Bluetooth BLE -> Wi-Fi online)
cargo run -p bitxu-sim -- --onboarding-demo --ctl-port 18082 --ble-port 18097
# I en una segona terminal arrenca l'app mòbil/web:
# cd apps/mobile && npm install && npm run web

# Proves ràpides en Rust (tots els 6 crates del nucli)
cargo test --workspace

# Validació completa (18 manifests, 3 Packs, tests Rust, perfils Bitxu OS/VPS, simulador i Compose)
./dev/scripts/smoke-test.sh

# Nota de seguretat: el desplegament a producció (scripts, k8s i pipelines)
# viu aïllat al repositori privat bitxu-com/bitxu-deploy.
```

## Repositoris Germans (Codi Obert / Source-Available)

- **Patró (`2mes4/patro`)**: [github.com/2mes4/patro](https://github.com/2mes4/patro) — nucli del runtime de microapps d'entitat única, àmbits transversals, OAuth 2.1 amb *scopes* granulars, zona DMZ i `voice-agent` (base compartida entre el clúster domèstic i `*.is.bitxu.com`).
- **Llull (`2mes4/llull-searchengine`)**: [github.com/2mes4/llull-searchengine](https://github.com/2mes4/llull-searchengine) — motor de cerca propi integrat dins la infraestructura agèntica de Bitxu per indexar i consultar continguts sobirans sense dependre de cercadors externs.
- **Plantilles de Mòduls (`bitxu-com/bitxu-mod-*`)**:
  - [bitxu-com/bitxu-mod-mediateca](https://github.com/bitxu-com/bitxu-mod-mediateca) — Mediateca Sobirana (`mod-mediateca`, plantilla GitHub oficial amb pod efímer d'onboarding).
  - [bitxu-com/bitxu-mod-subscripcions](https://github.com/bitxu-com/bitxu-mod-subscripcions) — Subscripcions Offline (`mod-subscripcions`, plantilla GitHub oficial amb pod efímer d'onboarding).
  - [bitxu-com/bitxu-mod-s3](https://github.com/bitxu-com/bitxu-mod-s3) — Bitxu S3 Vault (`mod-s3`, mòdul S3 plugable al rack amb navegador web de fitxers i Repositori de Fitxers Agèntic `/inbox`, `/scratch`, `/shared`).
  - [bitxu-com/bitxu-mod-channels](https://github.com/bitxu-com/bitxu-mod-channels) — Bitxu Channels (`mod-channels`, ponts bidireccionals de Telegram, WhatsApp, Matrix i Signal cap a `POST /api/agent/inbound`).
  - [bitxu-com/bitxu-mod-sandbox](https://github.com/bitxu-com/bitxu-mod-sandbox) — Bitxu Sandbox (`mod-sandbox`, entorn d'execució *rootless* efímer sense xarxa externa amb `/inbox` només lectura i `/scratch`).
- **Servei de Backups Gestionats (`bitxu-com/bitxu-backup-service`)**: [github.com/bitxu-com/bitxu-backup-service](https://github.com/bitxu-com/bitxu-backup-service) — backend opcional de pagament per capacitat (Stripe + quota dura + retenció GFS) per a còpies Zero-Knowledge fora de casa.

## Seguretat, Contribució i Llicència

- **Llicència:** [Elastic License 2.0 (ELv2)](./LICENSE) *(Source-Available)* — ús gratuït per a autoallotjament domèstic, VPS propi, modificació i ús intern d'empresa; es prohibeix oferir el programari a tercers com a servei gestionat o SaaS al núvol sense llicència comercial.
- **Política de seguretat i gestió de secrets:** [SECURITY.md](./SECURITY.md)
- **Guia de contribució i verificació local:** [CONTRIBUTING.md](./CONTRIBUTING.md)
- **Codi de conducta:** [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)
