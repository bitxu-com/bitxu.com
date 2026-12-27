# Arquitectura de Bitxu

Bitxu s'estructura en **7 pilars desacoblats** que separen el maquinari domèstic apilable, les aplicacions de desconnexió, la capa d'intel·ligència artificial i l'accés remot selectiu sota `*.is.bitxu.com`.

```mermaid
flowchart TB
    U["App Mòbil / Desktop + Telèfon Minimalista"] --> R["Pilar 6: Anywhere (*.is.bitxu.com) + Sync Selectiva"]
    U --> C["Pilar 2: Control Plane, DNS Intern, Identitat, API/MCP"]
    R <--> C
    C --> K["Pilar 1: Bitxu OS (Controller i Nodes) + K8s Lleuger + BLE"]
    K --> M["Pilar 3: Apps de Desconnexió (Media i Subscripcions)"]
    K --> G["Pilar 4: Passarel·la LLM (0-Retention / Futur LLM Local)"]
    K --> I["Pilar 5: Infraestructura Agèntica (MCP Dades, Llull, Web, SMTP, Telegram/WA)"]
    G --> A["Pilar 7: Agent Conversacional + Veu"]
    I --> A
```

---

## Els 7 Pilars

### Pilar 1 · Maquinari, `Bitxu OS` i Clúster Apilable
- **Maquinari objectiu:** plaques ARM de baix consum (Raspberry Pi, Banana Pi, Orange Pi) en format apilable i *screenless*.
- **Dues imatges de sistema (`Bitxu OS`):** ([ADR-0004](./adr/0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md))
  - `bitxu-os-controller`: arrenca el pla de control de Kubernetes lleuger (K3s), el DNS intern, l'API/MCP del clúster i el servei BLE d'emparellament inicial.
  - `bitxu-os-node`: en arrencar sense Wi-Fi ni clúster assignat entra automàticament en mode emparellament (1r via Bluetooth Low Energy per rebre SSID/contrasenya Wi-Fi i token; 2n *fallback* per *broadcast*/mDNS a la xarxa local).
- **Emmagatzematge i inventari:** pool distribuït en dues capes (`bitxu-local` + `bitxu-pool` sobre Longhorn) i agent d'inventari de CPU, RAM, disc i acceleradors per node ([ADR-0002](./adr/0002-tiered-storage-and-node-inventory.md)).
- **Flux d'onboarding sense fricció:**
  1. **Controlador:** endollar → BLE actiu → l'app mòbil li transfereix la xarxa Wi-Fi amb un botó → arrenca Kubernetes i desactiva el mode emparellament mentre tingui connectivitat.
  2. **Node Apilable:** endollar → descobreix el Controlador per BLE (o Wi-Fi si ja està a la mateixa xarxa com a opció avançada) → es registra en estat **pendent d'aprovació** → l'usuari l'autoritza des de l'app → s'incorporen CPU, RAM i disc al clúster, es publiquen les entrades DNS internes, es despleguen els pods al seu `namespace` aïllat i s'habilita l'enllaç al *wizard* web de configuració.
- **Contracte de Mòdul (`Bitxu Module`):** empaquetat amb Helm OCI + manifest estricte validat per [`bitxu-module.schema.json`](../schemas/bitxu-module.schema.json) ([ADR-0003](./adr/0003-bitxu-module-contract-and-hardware-gate.md)). Declara conjunt de pods, `namespace` aïllat (`mod-<id>`), URL del repositori de versions, URL del *changelog* del fabricant, requisits mínims de maquinari per versió (que bloquegen actualitzacions incompatibles via Control de Requisits) i interfície web de configuració (*Assistent de Configuració*).

### Pilar 2 · Xarxa Local, Identitat i Administració
- **DNS intern i TLS local:** CoreDNS (`*.bitxu.home`) + mDNS (`bitxu.local`) amb autoritat de certificació domèstica (`bitxu-ca`) per a accés amigable i segur sense recordar IPs ni ports ([ADR-0005](./adr/0005-local-identity-dns-and-tls.md)).
- **Identitat i usuaris:** directori LLDAP + proveïdor OIDC lleuger governat des d'una interfície senzilla, amb aprovisionament automàtic de grups/clients en instal·lar mòduls ([ADR-0005](./adr/0005-local-identity-dns-and-tls.md)).
- **App Mòbil / Desktop:** descobreix el Controlador dins la xarxa Wi-Fi, gestiona l'emparellament BLE del Controlador i l'aprovació de nous nodes, mostra la monitorització de recursos de tot el clúster, alerta d'incidències i administra usuaris.
- **Observabilitat, Namespaces i Logs unificats:** estàndard `bitxu-system` (servidor base i observabilitat) + `mod-<id>` (tots els pods de cada funcionalitat pluggable agrupats al seu namespace), monitorització en directe de CPU/RAM/disc/pods i pila ultra-lleugera `VictoriaLogs + Fluent Bit` (~50–100 MB totals en ARM64) exposada per API (`/api/cluster/metrics`, `/api/cluster/logs`) i MCP ([ADR-0007](./adr/0007-namespace-standard-observability-and-pluggable-apps.md)).

### Pilar 3 · Aplicacions de Desconnexió (Continguts i Multimèdia)
- **Mediateca Sobirana:** emmagatzematge legal i reproducció moderna (dins i fora de casa) de música, pel·lícules, sèries i fotografies pròpies.
- **Gestor de Subscripcions Offline:** descàrrega automàtica de podcasts, vídeos i textos/notícies per consumir sense algoritmes ni rastreig.

### Pilar 4 · Passarel·la d'IA (`Bitxu LLM Gateway`)
- **Disseny inspirat en Bifrost, simplificat:** l'usuari únicament introdueix la llista d'LLMs desitjats amb les seves API keys i prioritats, i tot el clúster consumeix una interfície unificada.
- **Privacitat per defecte i BOLT integrat:** proveïdors **0-retention** com a opció de primer nivell juntament amb **NVIDIA BOLT** (`nemotron-3.5-bolt`, `os/k8s/core-bolt.yaml`) executat al controlador i exposat per API estàndard OpenAI (`/v1/models`, `/v1/chat/completions` amb `tool_calls`).
- **Horitzó local:** preparat per connectar un futur mòdul apilable d'LLM local dins del mateix clúster com un proveïdor més.

### Pilar 5 · Infraestructura Agèntica (Serveis MCP Compartits)
Basada en els components ja construïts a `../patron` i `../llull-searchengine`:
- **MCP de Model de Dades i Memòria:** capacitat de generar models de dades dinàmics i persistir informació de manera agnòstica respecte a l'LLM.
- **Cerca:** cerca web externa + motor de cerca propi (`llull`).
- **Comunicacions:** servidor SMTP propi + connectors d'emparellament amb Telegram i WhatsApp.

### Pilar 6 · Superfície *Anywhere* (`*.is.bitxu.com`) i Sincronització Híbrida
- **Funció:** publica una interfície remota segura perquè tant persones com agents externs compatibles (Gemini, ChatGPT o clients MCP amb OAuth 2.1 granular) operin des de qualsevol lloc.
- **Principi de sobirania:** **casa és sempre el repositori complet del 100% de les dades**, mentre que `*.is.bitxu.com` actua com una **superfície d'alta disponibilitat selectiva** per a les microapps o àmbits que es vulguin tenir operatius fora de casa.
- **Modes de residència per Microapp / Àmbit:**

| Mode | On resideixen les dades | Accés des de fora | Si cau internet a casa |
| :--- | :--- | :--- | :--- |
| **🏠 Només Local** | Només al clúster de casa | No accessible (només LAN) | Operatiu en local |
| **🚇 Via Túnel** | Només a casa (zero còpia al cloud) | Proxy en directe pel túnel xifrat | Degradació neta (*casa offline*) |
| **☁️ Alta Disponibilitat** | Casa + rèplica activa a `*.is.bitxu.com` | Directe al cloud (Web, App, Voice, MCP extern) | **100% operatiu al cloud**; casa queda en només lectura fins a reconnectar |
| **🔐 Backup Zero-Knowledge** | Blocs xifrats *client-side* al núvol | Opac al cloud (només recuperació amb clau pròpia) | Protecció íntegra de dades `🏠`, `🚇` i `☁️` |

```mermaid
flowchart LR
    Ext["App / Voice Agent / Gemini / ChatGPT"] --> Cloud["*.is.bitxu.com (Superfície Anywhere)"]
    Cloud -->|"Mode Alta Disponibilitat (Master Cloud)"| CloudDB[("PostgreSQL Cloud\n(només entitats actives)")]
    Cloud <-->|"Túnel xifrat sortint (Casa cap a Cloud)"| Home["Bitxu Home Cluster\n(100% Sobirà)"]
    CloudDB -->|"Sync Log ordenat (Cloud cap a Casa)"| HomeDB[("PostgreSQL Casa\n(Masters locals + Slaves cloud)")]
    Home -->|"Live Proxy (Mode Via Túnel)"| HomeDB
    Home -->|"Snapshots xifrats E2E"| Vault[("Object Storage\nBackup Zero-Knowledge")]
```

Detall tècnic del patró **Master–Slave per microapp/àmbit via Sync Log**: consulta [ADR-0001](./adr/0001-hybrid-single-writer-sync-log.md).

### Pilar 7 · Agent Conversacional i Dispositiu Final
- **Agent Conversacional:** combina la Passarel·la LLM, el motor de veu desenvolupat a `../patron` (`bitxu-voice-agent`, STT/TTS) i l'MCP de `patron` amb les seves automatitzacions.
- **Telèfon Minimalista:** punt final de desconnexió amb accés exclusiu al teu Agent Sobirà, correu, telèfon, WhatsApp i continguts personalitzats.

---

## Decisions d'Arquitectura Tancades (Fase 0)

Totes les decisions estructurals de la Fase 0 han quedat formalitzades i acceptades:

1. **Sincronització híbrida Casa ↔ `*.is.bitxu.com`:** Master–Slave per microapp/àmbit via Sync Log al runtime ([ADR-0001](./adr/0001-hybrid-single-writer-sync-log.md)).
2. **Emmagatzematge distribuït i inventari:** dues capes (`bitxu-local` + `bitxu-pool` amb Longhorn) i `bitxu-node-agent` ([ADR-0002](./adr/0002-tiered-storage-and-node-inventory.md)).
3. **Contracte `Bitxu Module`:** Helm OCI + manifest `bitxu-module.yaml` validat per esquema i Control de Requisits ([ADR-0003](./adr/0003-bitxu-module-contract-and-hardware-gate.md)).
4. **Protocol d'emparellament BLE/Wi-Fi i `Bitxu OS`:** màquina d'estats sobre `PairingTransport` injectable amb aprovació explícita ([ADR-0004](./adr/0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md)).
5. **Identitat local, DNS i TLS:** LLDAP + OIDC + CoreDNS + `bitxu-ca` amb rutes `*.bitxu.home` i federació OAuth 2.1 ([ADR-0005](./adr/0005-local-identity-dns-and-tls.md)).
6. **Instàncies autònomes, perfil VPS/Managed i Packs:** cada desplegament (`home`, `vps`, `managed`) funciona 100% sol amb federació opcional peer-to-peer per `master_instance_id`, túnels WireGuard sortints i contracte `Bitxu Pack` (*Pack Llar*, *Pack Pime*, *Pack Arquitectura*) ([ADR-0006](./adr/0006-autonomous-instances-and-peer-federation.md)).
7. **Estàndard de Namespaces, Observabilitat unificada i Apps pluggables:** aïllament estricte entre `bitxu-system` (infraestructura base) i `mod-<id>` (una funcionalitat per namespace), pila de logs `VictoriaLogs + Fluent Bit`, desacoblament complet de `mediateca` i `subscripcions` fora del Control Plane base i connectors agèntics `unpaired` per defecte ([ADR-0007](./adr/0007-namespace-standard-observability-and-pluggable-apps.md)).
8. **Actualitzador de Mòduls, Autodescobriment GitHub i Marketplace:** inventari de repositoris per pod (`pods[]`), col·locació `base_server` al servidor controlador, convenció `bitxu-mod-<id>` + *topic* `bitxu-module` inspirada en `n8n` i motor d'actualitzacions verificat pel Control de Requisits ([ADR-0008](./adr/0008-module-updater-github-autodiscovery-and-marketplace.md) i [guia d'autors](./module-authoring.md)).
9. **Backup Zero-Knowledge, Controlador de Discs S3 al Rack i Malla Multi-Ubicació:** còpies xifrades per aplicació segons el `filesystem_name` declarat al manifest, retenció GFS configurada per l'usuari, registre unificat de destinacions (`Local` / `Online` / `Mesh Peer`), mòdul plugable [`bitxu-mod-s3`](https://github.com/bitxu-com/bitxu-mod-s3) amb controlador de discs USB/SATA/NVMe i navegador web, servei gestionat per capacitat [`bitxu-backup-service`](https://github.com/bitxu-com/bitxu-backup-service), rèplica automatitzada `Casa ↔ Oficina` per WireGuard sense obrir ports al router, i integració d'agents multi-clúster Patró sobre NVIDIA BOLT `/v1` + `/mcp` federat ([ADR-0009](./adr/0009-cluster-backup-and-restore.md) i [ADR-0010](./adr/0010-s3-backup-targets-quotas-and-rack-s3.md)).
10. **Sistema Operatiu MCP-First, Auto-Registre per Mòdul i Agent Autònom Integrat:** cada servei (`bitxu-os-core` + cada `mod-<id>` + parells remots `peer-<id>`) publica el seu servidor MCP per defecte (`bitxu-module.json` bloc `"mcp"` + plantilles oficials amb `POST /mcp` JSON-RPC 2.0), s'autoregistra i es presenta a l'Agent via instal·lació o `POST /api/agent/mcp/announce`, i l'Agent Autònom (`os/k8s/core-agent.yaml`, `512Mi`) orquestra tot el clúster i diagnostica incidències amb NVIDIA BOLT `/v1` ([ADR-0011](./adr/0011-mcp-first-os-and-integrated-autonomous-agent.md)).
11. **Infraestructura Agèntica Unificada:** separa la governança al Controlador (`McpRegistry`, sessions unificades i memòria, **Llull Core** a `os/k8s/core-llull.yaml` amb l'índex general `bitxu-global`, cua persistent d'Aprovació Humana, Scheduler/Event Bus, passarel·la `POST /api/agent/inbound` i enrutament LLM) dels Mòduls Bitxu pluggables d'E/S (`bitxu-mod-s3` ampliat com a Repositori de Fitxers Agèntic `/inbox`, `/scratch`, `/shared` amb enllaços signats, *push* cap a `bitxu-global` i 10 eines MCP, `stalwart-mail` en Rust amb JMAP/MIME, `bitxu-mod-channels` per a webhooks bidireccionals de Telegram/WhatsApp/Matrix/Signal i `bitxu-mod-sandbox` *rootless* sense xarxa externa) integrats amb l'app mòbil com a centre de comandament ([ADR-0012](./adr/0012-agentic-infrastructure-files-channels-and-approvals.md)).

## Testabilitat Local per Disseny

Tots cinc ADRs incorporen abstraccions perquè l'ecosistema es pugui provar íntegrament en local (macOS Apple Silicon `arm64` amb Docker/Colima + Rust Cargo) en tres nivells progressius: proves unitàries en Rust pur, serveis locals integrats via `docker compose` (`VirtualBleTransport`, LLDAP/OIDC/CoreDNS i dues instàncies `patron`) i clúster K3s multinode en contenidors `linux/arm64`. Consulta la guia completa a [local-testing.md](./local-testing.md).

## Implementació Completa i Auditoria d'Emparellament

Totes les capes del nucli de les Fases 1–5 conviuen al workspace Rust (`bitxu-core`, `bitxu-paird`, `bitxu-ai`, `bitxu-sync`, `bitxu-ctl` i `bitxu-sim`) juntament amb els perfils ARM64 de `Bitxu OS` ([os/README.md](../os/README.md)) i la base de dades central **PostgreSQL 16 + pgvector** (`os/k8s/core-postgres.yaml`). Les aplicacions de contingut com [`bitxu-mod-mediateca`](https://github.com/bitxu-com/bitxu-mod-mediateca) i [`bitxu-mod-subscripcions`](https://github.com/bitxu-com/bitxu-mod-subscripcions) resideixen fora del monorepo en repositoris plantilla independents dins `@bitxu-com`. Cada seqüència d'emparellament genera un registre JSONL immutable amb cadena de hashes SHA-256 (`PairingAuditLog` a `crates/bitxu-core/src/audit.rs`) i es valida determinísticament mitjançant `verify_pairing_audit_log` i l'endpoint `/api/audit/pairing`.
