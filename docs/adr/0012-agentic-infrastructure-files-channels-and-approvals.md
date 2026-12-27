---
status: accepted
date: 2026-12-27
---

# ADR-0012: Infraestructura Agèntica Unificada (Fitxers, Canals Bidireccionals, Proactivitat i Aprovacions Mòbils)

Aquesta decisió amplia l'[ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md) i l'[ADR-0011](./0011-mcp-first-os-and-integrated-autonomous-agent.md) per formalitzar la capa completa d'**Infraestructura Agèntica** de Bitxu: una separació clara entre governança al **Controlador** i serveis d'entrada/sortida en **Mòduls Bitxu** pluggables, un **Repositori de Fitxers Agèntic** sobre `bitxu-mod-s3` integrat amb l'app mòbil, canals i correu bidireccionals sobre una sessió única, execució proactiva amb sandbox efímer i un flux persistent d'**Aprovació Humana**.

## Context

Amb les decisions anteriors el sistema ja disposa d'una base sòlida MCP-First, però una part important de la interacció continua sent unidireccional o de només lectura:

- **Orquestració MCP-First existent (`bitxu-ctl` / `bitxu-ai`):** `McpRegistry`, bucle multi-torn `/api/agent/run`, passarel·la **NVIDIA BOLT** (`/v1`) i bloqueig efímer `pending_approvals` dins la resposta de la petició, però sense cua persistent ni gestió visual des del mòbil.
- **Fitxers i S3 (`bitxu-mod-s3`):** el mòdul ja gestiona discs USB/SATA/NVMe i buckets S3, però les seves 4 eines MCP actuals (`s3_rack_health`, `list_rack_disks`, `list_s3_buckets`, `list_bucket_objects`) són exclusivament de lectura i l'app mòbil no disposa d'un explorador de fitxers integrat.
- **Connectors unidireccionals (`crates/bitxu-ai/src/connectors.rs`):** SMTP envia text pla sense STARTTLS ni adjunts MIME, i Telegram/WhatsApp només suporten enviament sortint HTTP; manca recepció entrant (IMAP/JMAP, webhooks/ponts de xat) i memòria conversacional compartida entre canals.
- **Capacitats inexistents:** encara no hi ha un programador de tasques ni bus d'esdeveniments agèntic (*Scheduler / Event Bus*) ni un entorn d'execució aïllat (*sandbox*) per processar fitxers.

## Decisions d'Arquitectura

1. **Frontera Nucli vs Mòduls Bitxu (`bitxu-system` vs `mod-<id>`):**
   - **Al Controlador (`bitxu-ctl` + `bitxu-ai` dins `bitxu-system`):** hi resideix únicament la governança transversal i l'orquestració lleugera:
     - `McpRegistry` i gestió de sessions conversacionals unificades.
     - Memòria episòdica i semàntica sobre PostgreSQL 16 + `pgvector`.
     - Cua persistent d'**Aprovació Humana** i polítiques de permisos per canal, eina i zona.
     - **Scheduler i Event Bus agèntic** (tasques programades i activadors per esdeveniments).
     - Enrutament intel·ligent de la **Passarel·la LLM** entre **NVIDIA BOLT** local i proveïdors externs 0-retention.
   - **Com a Mòduls Bitxu pluggables (`mod-<id>`, MCP-First):** hi resideixen tots els serveis d'E/S i protocols externs, instal·lables segons necessitat i recursos disponibles:
     - Extensió de [`bitxu-mod-s3`](https://github.com/bitxu-com/bitxu-mod-s3) com a **Repositori de Fitxers Agèntic**.
     - `stalwart-mail` (adaptat com a `bitxu-mod-mail` / *sidecar* MCP): reutilitza **[Stalwart Mail Server](https://stalw.art/)** (`stalwartlabs/mail-server`, ja escrit en **Rust** i empaquetat a `dev/mock-module-repo/stalwart-mail`) per a SMTP, STARTTLS, DKIM/DMARC/SPF, IMAP, JMAP i CalDAV/CardDAV, sense reimplementar un servidor SMTP des de zero; s'hi afegeix únicament una capa fina MCP/JMAP i MIME.
     - `bitxu-mod-channels`: ponts bidireccionals (entrants i sortints) per a Telegram, WhatsApp i futurs canals sobirans (Matrix, Signal).
     - `bitxu-mod-sandbox`: contenidor efímer sense xarxa per executar scripts i transformacions sobre fitxers.
     - Opcionalment, exposició via MCP del servidor CalDAV/CardDAV ja integrat a `stalwart-mail` (o un Mòdul Bitxu separat).
   - *Justificació:* aquesta frontera preserva el marge de `6 GiB` de RAM del Controlador reservat fora d'**NVIDIA BOLT** i respecta l'aïllament *Plug & Play* de l'[ADR-0007](./0007-namespace-standard-observability-and-pluggable-apps.md).

2. **Repositori de Fitxers Agèntic sobre `bitxu-mod-s3` i Integració amb l'App Mòbil:**
   - Es reutilitzen els buckets S3 de `bitxu-mod-s3` (emmagatzemats sobre Longhorn o discs físics USB/SATA/NVMe) estructurats per **Àmbit** en tres zones lògiques ben diferenciades:
     - `/inbox`: entrades immutables procedents de l'app mòbil o càmera, adjunts de correu i fitxers arribats per missatgeria. Cada ingesta dispara indexació automàtica (OCR/extracció de text + embeddings a `pgvector`/`Llull`) i emet l'esdeveniment `file.ingested`.
     - `/scratch`: zona de treball temporal on l'**Agent Sobirà** i el sandbox escriuen esborranys, conversions i artefactes intermedis sense alterar els fitxers consolidats.
     - `/shared`: fitxers consolidats compartits entre la persona i l'**Agent Sobirà**, navegables directament des de la pestanya de Fitxers de l'app mòbil (`apps/mobile`) i compartibles per xat o correu mitjançant adjunts o enllaços firmats temporals.
   - El servidor `/mcp` de `bitxu-mod-s3` s'amplia amb eines classificades per nivell de risc:
     - `read`: `read_file`, `search_files` (mantenint les quatre eines de lectura existents).
     - `write`: `write_file`, `move_file`, `create_signed_share_link`.
     - `destructive`: `delete_file`.

3. **Canals Bidireccionals, Sessió Unificada i Correu Complet:**
   - **Sessió única multi-canal:** totes les interaccions —app mòbil, veu (`bitxu-voice-agent`), `bitxu-mod-channels` i `bitxu-mod-mail`— entren per una passarel·la normalitzada al Controlador (`POST /api/agent/inbound`). Aquesta mapeja `canal + remitent autoritzat → usuari + Àmbit + sessió` i persisteix l'historial i la memòria a PostgreSQL 16 + `pgvector`.
   - **Adjunts integrats per referència:** qualsevol fitxer rebut per Telegram, WhatsApp o correu s'ingereix automàticament a `/inbox` i s'entrega a l'**Agent Sobirà** mitjançant referència i metadades (sense incrustar binaris dins del prompt).
   - **Correu complet (`stalwart-mail` + adaptador MCP/JMAP):** es reutilitza `stalwartlabs/mail-server` (Rust, SMTP + STARTTLS/DKIM + IMAP + JMAP + CalDAV/CardDAV) juntament amb el client JMAP/SMTP amb adjunts MIME a `bitxu-ai` per enviar correus, llegir fils, indexar adjunts a `/inbox` i emetre esdeveniments `mail.received`.

4. **Proactivitat (*Scheduler / Event Bus*) i Sandbox Efímer:**
   - **Scheduler i Event Bus al Controlador:** permet programar tasques periòdiques (crons persistents) i activadors reactius (`file.ingested`, `mail.received`, `cluster.alert`). Cada execució autònoma té pressupostos durs (`max_steps`, límit de tokens i finestra de refredament) per impedir bucles o consum descontrolat.
   - **Sandbox efímer (`bitxu-mod-sandbox`):** execució *rootless* d'un sol ús, sense accés a xarxa, amb límits estrictes de CPU, RAM i temps, i muntatge selectiu (`/inbox` en només lectura i `/scratch` en lectura/escriptura) per processar PDFs, fulls de càlcul o imatges amb total aïllament.

5. **Seguretat, Defensa contra *Prompt Injection* i Aprovacions en 1 Clic a l'App Mòbil:**
   - **Cua persistent d'aprovacions (`agent_approvals`):** transforma els `pending_approvals` efímers de l'[ADR-0011](./0011-mcp-first-os-and-integrated-autonomous-agent.md) en registres persistents amb identificador, caducitat, canal d'origen, resum llegible i arguments exactes:
     - `GET /api/agent/approvals`
     - `POST /api/agent/approvals/{id}/approve`
     - `POST /api/agent/approvals/{id}/reject`
   - **Centre de comandament mòbil:** l'app mòbil rep notificacions push (o sincronització segura LAN / Superfície Anywhere) amb targetes d'**Aprovació Humana** en 1 clic abans que l'**Agent Sobirà** enviï correus o missatges externs, esborri fitxers de `/shared` o executi eines marcades com a `destructive`.
   - **Nivells de confiança per canal:** qualsevol contingut procedent de correu electrònic o cerca web es marca com a entrada *no fiable* (*untrusted*) i mai no pot auto-aprovar eines `write`/`destructive` ni modificar polítiques; els xats externs requereixen llista blanca d'identitats emparellades.
   - **Auditoria unificada:** totes les invocacions MCP, operacions sobre fitxers i decisions d'aprovació queden registrades tant a `VictoriaLogs` com a la persistència del Controlador.

6. **Enrutament d'IA i Governança de Costos:**
   - La **Passarel·la LLM** incorpora enrutament per tasca i sensibilitat: **NVIDIA BOLT** local per a classificació d'entrades, indexació o resum de documents privats i diagnòstic del clúster; proveïdors externs 0-retention només quan el raonament complex ho requereixi i dins de les quotes de tokens configurades per **Àmbit** o tasca programada.

7. **Índex General Centralitzat de Llull al Controlador (`os/k8s/core-llull.yaml`, `bitxu-global`):**
   - **Llull** s'executa a la placa del **Controlador** (`bitxu-system`, límit `256Mi`, persistència `BoltDB` a `llull-data`) mantenint un **únic índex general (`bitxu-global`)**.
   - Qualsevol nou **Mòdul Bitxu** o **Node Apilable** rep automàticament `BITXU_LLULL_URL`, `BITXU_LLULL_INDEX=bitxu-global` i `BITXU_LLULL_TOKEN` en desplegar-se i fa *push* automàtic (`POST /v1/bitxu-global/index`, `action: INDEX | DELETE`) cap al Llull del Controlador (directament o via `POST /api/search/index`), sense necessitat d'executar motors de cerca locals addicionals.
   - `bitxu-ctl`, l'**Agent Sobirà** (`global_search`, `index_global_document`) i l'app mòbil (`GET /api/search`) consulten `GET /v1/bitxu-global/search?q=...&fuzzy=true` amb *fallback* lèxic local si Llull no està disponible.

## Alternatives Descartades

1. **Integrar el servidor de correu, els ponts de xat i el sandbox dins `bitxu-ctl`:** descartat perquè trencaria el pressupost de `6 GiB` del Controlador, ampliaria innecessàriament la superfície d'atac del nucli i contradiria l'arquitectura *Plug & Play* de l'[ADR-0007](./0007-namespace-standard-observability-and-pluggable-apps.md).
2. **Crear un sistema d'emmagatzematge de fitxers separat de `bitxu-mod-s3`:** descartat per evitar duplicar el controlador de discs USB/SATA/NVMe, el navegador web S3 i la integració amb els Backups Zero-Knowledge de l'[ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md).
3. **Permetre escriptures o enviaments autònoms directes des de correus o xats externs sense cua d'aprovació persistent:** descartat pel risc elevat de *prompt injection* indirecta mitjançant adjunts o missatges entrants.
4. **Reimplementar un servidor SMTP/IMAP propi en Rust:** descartat perquè la pila completa de correu (STARTTLS, DKIM, SPF, DMARC, cues, reintents, antispam, IMAP i JMAP) és complexa i crítica en seguretat; `stalwart-mail` ja és en Rust, ja està empaquetat al catàleg de Bitxu i cobreix també CalDAV/CardDAV.

## Conseqüències i Pla d'Execució

La implementació s'executa en **dos talls verticals verificables**:

- **Tall 1 — Fitxers + App Mòbil + Aprovacions:** ampliar `bitxu-mod-s3` amb les zones `/inbox`, `/scratch` i `/shared` i les eines MCP de lectura/escriptura/cerca/esborrat; afegir la cua persistent `agent_approvals` i l'API de fitxers a `bitxu-ctl`; incorporar a `apps/mobile` la pestanya de Fitxers i les targetes d'**Aprovació Humana** en 1 clic.
- **Tall 2 — Bidireccionalitat + Proactivitat + Sandbox:** desplegar la passarel·la `POST /api/agent/inbound` i la memòria/sessions unificades a PostgreSQL 16 + `pgvector`, crear els Mòduls Bitxu `bitxu-mod-channels` i `bitxu-mod-mail`, i afegir el *Scheduler / Event Bus* i `bitxu-mod-sandbox`.

8. **Cerca Híbrida (Llull Lèxic + RAG Semàntic amb NVIDIA BOLT local) i Nomenclatura Unificada d'Índexs:**
   - **Un sol nom d'índex per a tot:** el mateix `index` (`[a-z0-9-]`, màxim 63 caràcters, per defecte `bitxu-global`; p. ex. `bitxu-s3`, `bitxu-mail`) s'usa alhora a Llull (`/v1/{index}/index` i `/v1/{index}/search`), al magatzem vectorial (`rag_chunks.index_name` a PostgreSQL 16 + `pgvector`) i al mirall local. Una consulta sobre l'índex `X` només cerca a Llull `X` i als fragments RAG de `X`; un `DELETE` sobre `(X, id)` els esborra tots dos sense tocar cap altre índex. Els mòduls reben `BITXU_SEARCH_INDEX` (alias de `BITXU_LLULL_INDEX`) en desplegar-se.
   - **Ingesta unificada:** els mòduls (`bitxu-mod-s3`, correu, memòria) fan un únic *push* `INDEX | DELETE` a `POST /api/search/index` del **Controlador**, que alimenta Llull i el RAG alhora. Els buckets de rèplica de backup actius no s'indexen.
   - **Consulta:** `GET /api/search?index=&mode=hybrid|lexical|semantic` (fusió *Reciprocal Rank Fusion*), `POST /api/rag/query` (resposta amb cites) i eines MCP `rag_semantic_search` i `rag_ask_bolt`.
   - **100% local:** embeddings (`nomic-embed-text`, `POST /v1/embeddings`) i síntesi s'executen només sobre proveïdors `LocalCluster` (**NVIDIA BOLT**), mai al núvol (`bolt_only: true`). `OLLAMA_MAX_LOADED_MODELS=2` manté BOLT i el model d'embeddings residents dins els `6Gi`. Sense Ollama (simulador/proves) s'usa un embedder local determinista multilingüe.
   - **Catàleg d'Índexs Unificat (`bitxu-catalog`):** el Controlador manté un catàleg de tots els índexs existents amb nom, descripció, component propietari i volumetria en viu (`documents_indexed`, `llull_docs`, `rag_docs`, `rag_chunks`, `total_bytes`), indexat al meta-índex `bitxu-catalog` pel mateix pipeline Llull + BOLT RAG. L'MCP base exposa únicament eines de consulta (`list_index_catalog`, `get_index_catalog_entry`) per descobrir índexs abans de consultar-los; l'alta i la purga completa (Llull + mirall local + fragments RAG) s'automatitzen via API interna (`POST`/`DELETE /api/search/catalog`) i als ganxos del cicle de vida del SO (instal·lació/desinstal·lació de mòduls, alta/apagat de nodes i publicació/desmuntatge de discs USB a `bitxu-mod-s3`).

## 9. Jerarquia d'Emmagatzematge (Disc Genèric -> Override S3 Avançat) i Polítiques Declarades per App

- **Tres nivells de proveïdor (`GET /api/storage/providers`):**
  1. **Nivell 1 — `advanced_s3_synced` (prioritat 110 per disc USB/SATA/NVMe publicat a `bitxu-mod-s3`, 100 per `rack-s3`):** emmagatzematge sincronitzat i indexat al Catàleg d'Índexs que **sobreescriu el disc genèric** quan la política del mòdul ho permet.
  2. **Nivell 2 — `cluster_pool` (`bitxu-pool`, Longhorn, prioritat 50):** pool replicat del clúster.
  3. **Nivell 3 — `generic_local` (`bitxu-local`, `local-path`, prioritat 10):** disc genèric base del servidor, sempre present com a fallback garantit.
- **Política declarada al manifest (`storage.volumes[].storage_policy`):**
  - `auto` (per defecte): vincula el volum al millor proveïdor disponible (`advanced_s3_synced` > `cluster_pool` > `generic_local`).
  - `prefer_advanced_s3`: prioritza explícitament el node S3 sincronitzat/indexat i fa fallback a `bitxu-pool` / `bitxu-local`.
  - `local_primary_s3_backup` (**Immich**): manté el sistema de fitxers POSIX actiu ràpid i local a la targeta de la pròpia app (`/usr/src/app/upload` sobre `bitxu-local`), i connecta automàticament la política de còpies/sincronització (`immich-photos`) al millor destí S3 disponible (`rack_s3` > `bitxu_managed_s3` > `custom_s3` > `peer_cluster` > fallback genèric `local-default`).
  - `local_only`: manté el volum estrictament a `bitxu-local`.
- **Protecció Zero-Trust i Rebind Dinàmic:**
  - Quan una app resol accés S3 (`overrode_generic` o `backup_sync_s3_enabled`), el desplegador etiqueta el namespace (`bitxu.com/storage-s3-access=true`) i aplica la `NetworkPolicy` `bitxu-storage-s3-egress` restringint l'egress als ports `9000`/`19000` de `mod-s3`, `8080` de `bitxu-system` i DNS `53`.
  - `POST /api/storage/modules/{id}/rebind` permet promocionar en calent una app ja instal·lada (p. ex. Immich) quan es connecta un nou disc S3 sense tocar les seves dades locals actives.
  - L'MCP base exposa en només lectura `list_storage_providers` i `resolve_module_storage` (45 eines OS Core).
