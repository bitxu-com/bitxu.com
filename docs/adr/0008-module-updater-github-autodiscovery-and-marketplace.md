---
status: accepted
date: 2026-12-12
---

# Actualitzador de Mòduls, Autodescobriment GitHub (`bitxu-mod-<id>`) i Marketplace Sobirà

Per convertir Bitxu en un ecosistema obert on qualsevol desenvolupador pugui crear funcionalitats *plug-and-play* —des d'un servei petit desplegable al **Servidor Base (`base_server`)** fins a aplicacions multicontenidor com **Immich** o **Nextcloud**— establim tres peces coordinades:

1. **Descriptor enriquït per Namespace (`bitxu-module.json` v1.2)** amb inventari explícit de **pods i repositoris per pod (`pods[]`)**, requisits tècnics verificables i metadades de **Marketplace**.
2. **Convenció d'Autodescobriment a GitHub inspirada en `n8n` (`bitxu-mod-<id>` + topic `bitxu-module`)**.
3. **Motor d'Actualitzacions protegit pel *Hardware Gate*** que inspecciona versions i changelogs per mòdul i impedeix actualitzacions incompatibles abans de desplegar.

## 1. Inventari de Pods i Repositoris per Namespace (`pods[]`)

Cada mòdul viu al seu namespace aïllat `mod-<id>` (segons l'[ADR-0007](./0007-namespace-standard-observability-and-pluggable-apps.md)) i declara al seu `bitxu-module.json` tots els pods necessaris dins aquell namespace juntament amb el repositori origen de cadascun:

- `name`: nom del pod dins `mod-<id>` (ex. `immich-server`, `immich-machine-learning`, `immich-postgres`, `immich-redis`).
- `role`: rol funcional (`server`, `worker`, `ml`, `database`, `cache`, `mcp`, `proxy`).
- `image`: imatge OCI/Docker exacta desplegada.
- `repo_url`: URL del repositori origen d'aquell pod o component (per exemple `https://github.com/immich-app/immich` o `https://hub.docker.com/_/postgres`).
- `digest` *(opcional)* i `update_channel` *(opcional: `stable` | `pinned` | `rolling`)*.

### Modes de col·locació (`hardware_requirements.placement`)

| Mode | Quan utilitzar-lo | Validació del *Hardware Gate* |
| :--- | :--- | :--- |
| **`base_server`** | Mòduls petits i lleugers pensats per instal·lar-se directament al controlador (`bitxu-os-controller`), fins i tot amb un sol node encès. | Valida arquitectura, CPU, RAM i disc lliures directament contra el node `Controller`. |
| **`cluster_pool`** | Aplicacions estàndard distribuïbles en qualsevol node del clúster. | Suma CPU, RAM i disc disponibles del pool global i verifica arquitectura/acceleradors en un node elegible. |
| **`dedicated_node`** | Mòduls amb requisits dedicats (ex. NPU local per `llm-local` o emmagatzematge dedicat). | Exigeix un únic node que compleixi tots els requisits per si sol. |

## 2. Convenció d'Autodescobriment a GitHub (Estil `n8n`)

Igual que `n8n` descobreix connectors mitjançant `n8n-nodes-*`, qualsevol repositori públic a GitHub que vulgui aparèixer automàticament al Marketplace de Bitxu ha de complir 4 regles estrictes:

1. **Nomenclatura exacta del repositori:** `bitxu-mod-<id>` (ex. `bitxu-mod-notes`, `bitxu-mod-homebox`), on `<id>` coincideix amb el camp `id` del manifest (`^[a-z][a-z0-9-]{1,40}$`).
2. **Topic obligatori de GitHub:** `bitxu-module`.
3. **Fitxer descriptiu a l'arrel:** `bitxu-module.json` a la branca per defecte, vàlid contra [`bitxu-module.schema.json`](../../schemas/bitxu-module.schema.json) i amb `namespace == "mod-<id>"`.
4. **Historial de canvis a l'arrel:** `CHANGELOG.md` referenciat per `changelog_url`.
5. **Pods efímers d'onboarding (`setup_wizard.ephemeral_pod`) i sentinelles persistents:** un mòdul pot declarar un subdomini i port dedicats (ex. `setup-mediateca.<domini>:8081/setup`) per aixecar un pod temporal `<id>-onboarding`. Quan la persona completa la configuració, el pod invoca el webhook `POST /api/modules/{id}/onboarding/complete` amb `X-Bitxu-Onboarding-Token`; el controlador atura el pod d'onboarding, retira la ruta DNS temporal i escriu el sentinella immutable `/var/lib/bitxu/state/onboarding/mod-<id>.done.json` (més registre a `bitxu_core.module_onboardings` de PostgreSQL) per evitar que torni a saltar en reinicis o actualitzacions.

El Control Plane (`GET /api/marketplace`, `POST /api/marketplace/sync`, `POST /api/marketplace/import-repo`) filtra estrictament els repositoris que compleixen aquest nom, en valida el manifest amb el **Hardware Gate** abans d'oferir el botó d'instal·lació, i permet a l'usuari seleccionar apps des de la mini-app **Marketplace** integrada tant al Panell Web com a l'App Mòbil. Els repositoris oficials [`bitxu-com/bitxu-mod-mediateca`](https://github.com/bitxu-com/bitxu-mod-mediateca) i [`bitxu-com/bitxu-mod-subscripcions`](https://github.com/bitxu-com/bitxu-mod-subscripcions) funcionen com a *GitHub Template Repositories* de referència.

## 3. Motor d'Actualitzacions (`GET /api/updates/check`, `POST /api/updates/{id}/apply`)

- Inspecciona tots els mòduls instal·lats consultant `repo_url/index.json` (amb *fallback* local/GitHub quan el repositori extern no és accessible en xarxes aïllades).
- Calcula `latest_version`, l'extracte del `CHANGELOG.md` i `best_compatible_version`: la versió SemVer superior més recent que **supera el Hardware Gate** del clúster actual.
- Si una versió futura (ex. `hello-bitxu v2.0.0` amb requisit de 64 GB RAM) supera els recursos físics, es mostra bloquejada amb el motiu exacte i no es permet desplegar fins que s'afegeixin nodes apilables suficients.

Consulta la guia pas a pas per a creadors de mòduls a [`docs/module-authoring.md`](../module-authoring.md).
