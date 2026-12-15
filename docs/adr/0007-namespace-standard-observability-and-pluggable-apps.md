---
status: accepted
date: 2026-12-12
---

# Estàndard de Namespaces (`bitxu-system` + `mod-<id>`), Logging Lleuger Unificat (`VictoriaLogs + Fluent Bit`) i Desacoblament d'Apps Pluggables

El servidor base de Bitxu (`bitxu-os-controller` + `bitxu-ctl` + `bitxu-paird`) ha d'oferir únicament **infraestructura, govern del clúster, identitat, xarxa local, monitorització i passarel·la IA**, mantenint totes les aplicacions de contingut (incloent la **Mediateca** i les **Subscripcions Offline**) desacoblades com a mòduls *plug-and-play* independents. Alhora, qualsevol funcionalitat instal·lada —tot i requerir múltiples pods (servidor web, motor ML, PostgreSQL, Redis, etc.)— s'ha d'agrupar sempre dins un únic `namespace` aïllat per facilitar-ne la monitorització de recursos, l'aïllament de xarxa i la inspecció unificada de logs.

## Estàndard de Namespaces de Bitxu

| Capa (`bitxu.com/layer`) | Namespace | Propòsit | Contingut i Aïllament |
| :--- | :--- | :--- | :--- |
| **`system`** | `bitxu-system` | **Servidor Base i Observabilitat** | `bitxu-ctl`, `bitxu-paird`, **PostgreSQL 16 central + pgvector** (`postgres.bitxu-system.svc.cluster.local`), CoreDNS (`*.bitxu.home`), identitat local, autoritat CA/TLS (`bitxu-ca`) i pila de logs unificats (`victorialogs` + `fluent-bit`). |
| **`storage` / `cluster`** | `longhorn-system` / `kube-system` | **Emmagatzematge i Nucli Kubernetes** | Longhorn (`bitxu-pool`), `local-path` (`bitxu-local`), ingress controller i serveis interns de K3s. Separats visualment de les apps d'usuari. |
| **`module`** | `mod-<id>` (`^mod-[a-z][a-z0-9-]{1,40}$`) | **Una funcionalitat pluggable per namespace** | Tots els pods necessaris per a una mateixa app (ex. a `mod-immich`: `immich-server`, `immich-machine-learning`, `immich-postgres` i `immich-redis`) sota un únic `Namespace` amb `NetworkPolicy` per defecte, quotes/etiquetes (`bitxu.com/layer=module`, `bitxu.com/module=<id>`) i neteja atòmica en desinstal·lar. |

## Considered Options (Logging Unificat)

- **Grafana Loki + Promtail + Grafana**: descartat per a microordinadors ARM64 (2–4 GB RAM). En estat de repòs i càrrega moderada consumeix ~500 MB–1 GB+ només per als components bàsics (i fins a >6 GB sota càrrega alta o cardinalitat elevada d'etiquetes) i requereix Grafana separat per consultar visualment.
- **OpenObserve (Rust, binari únic)**: descartat per dos motius: consum base superior sense tuning (~150–300+ MB en plaques ARM amb risc d'OOM si no es desactiven cachés) i llicència copyleft de xarxa (**AGPL-3.0**).
- **Elastic / OpenSearch (EFK)**: descartat totalment pel consum de JVM i RAM incompatibles amb ARM domèstic.
- **VictoriaLogs + Fluent Bit (tots dos Apache 2.0)**: seleccionats.
  - **Fluent Bit** (escrit en C) corre com a `DaemonSet` a `bitxu-system` amb ~15–30 MB de RAM per node, recollint `/var/log/pods/*/*/*.log` amb metadades Kubernetes (`namespace`, `pod`, `container`, `host`).
  - **VictoriaLogs** (binari únic en Go sense dependències externes ni S3 obligatori) arrenca amb ~30–70 MB de RAM en repòs, limita estrictament el consum amb `-memory.allowedBytes=128MiB`, comprimeix ~10× en estructura columnar protegint targetes SD/eMMC, inclou UI nativa (`vmui`) i respon consultes **LogsQL** per HTTP dins `bitxu-ctl` (`/api/cluster/logs` i MCP `query_cluster_logs`).

## Consequences

1. **Extracció total de Mediateca i Subscripcions fora del monorepo**: `bitxu-ctl` no incorpora rutes `/api/media/*` ni `/api/subscriptions/*`, i el codi d'aquests mòduls viu en dos repositoris independents dins l'organització `@bitxu-com` (`bitxu-com/bitxu-mod-mediateca` i `bitxu-com/bitxu-mod-subscripcions`) que alhora serveixen de plantilla oficial per a tercers.
2. **Base de dades central PostgreSQL + sentinelles al sistema de fitxers**: el nucli abandona SQLite i desa tot l'estat operatiu i d'usuaris al PostgreSQL central de `bitxu-system` (esquema `bitxu_core`), mantenint `master.key` i els sentinelles de primer arrencada i onboarding (`/var/lib/bitxu/state/`) al sistema de fitxers.
2. **Connectors agèntics `unpaired` per defecte**: els 6 connectors predefinits (`patron_mcp`, `llull_search`, `web_search`, `smtp`, `telegram`, `whatsapp`) neixen en estat `unpaired` i només passen a `paired` quan s'instal·la el mòdul corresponent (`patron-core`, `llull-search`, `stalwart-mail`) o quan la persona els configura explícitament.
3. **Observabilitat per Namespace al Tauler Web, App Mòbil i MCP**:
   - `GET /api/cluster/metrics` + MCP `cluster_metrics` retornen CPU en ús (%), RAM usada/total, disc usat/lliure, telemetria per node i el desglossament complet **agrupat per Namespace** amb tots els seus pods.
   - `GET /api/cluster/logs` + MCP `query_cluster_logs` unifiquen tots els logs del clúster filtrables per `namespace`, `pod`, `node`, `level` i text (`VictoriaLogs` en producció / *ring-buffer* local en simulació).
   - `GET /api/apps` + MCP `list_installed_apps` i `POST /api/modules/install` / `DELETE /api/modules/{id}` alimenten el **Hub d'Aplicacions** agregat al servidor base i al Telèfon Essencial (`/phone`).
