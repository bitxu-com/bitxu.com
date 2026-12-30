# AGENTS.md — Bitxu Core (`bitxu.com`)

Guia tècnica per a **persones i agents d'IA** que desenvolupin, operin o integrin serveis sobre la plataforma sobirana **Bitxu OS** (`bitxu.com`).

---

## 1. Arquitectura i crates (`crates/`)

| Crate | Funció |
| --- | --- |
| `bitxu-core` | Tipus i primitives compartides del clúster. |
| `bitxu-ctl` | Controlador principal HTTP/Axum (`:18080` al simulador): Hub d'Apps, Nodes/Emparellament, Backups Zero-Knowledge & S3, Malla WireGuard multi-clúster, Passarel·la LLM `0-Retention` / BOLT, Catàleg d'índexs unificat Llull + MCP, Identitat i **Perfils globals d'usuari**. |
| `bitxu-paird` | Dimoni d'emparellament de nodes (BLE / onboarding). |
| `bitxu-sync` | Sincronització de dades i replicació. |
| `bitxu-ai` | Integració LLM sobirana / agent autònom. |
| `bitxu-sim` | Simulador local complet (Controlador `18080`, Node Agent `18096`, VirtualBLE `18095`, auditoria SHA-256). |

Per a documentació específica del mòdul musical i el reproductor natiu `1920×480`, consulta **[../bitxu-mod-musica/AGENTS.md](../bitxu-mod-musica/AGENTS.md)**.

---

## 2. Subsistemes clau

### 2.1 Perfils globals d'usuari (`crates/bitxu-ctl/src/profiles.rs`, `ui.rs`, `lib.rs`)
- **Ubicació UI:** pestanya dedicada **`Perfils`** a `http://127.0.0.1:18080` (també accessible clicant l'avatar del perfil actiu a la capçalera).
- **Persistència:** `<BITXU_STATE_DIR>/profiles/profiles.json` + `<BITXU_STATE_DIR>/profiles/avatars/<id>.{bin,mime}`.
- **Dades per perfil:** `id`, `username`, `display_name`, `accent_color`, `has_avatar`, `avatar_url` (amb `?v=<ms>` per invalidar caché), `preferences` (`language`, `music_sort`, `queue_mode`, `shuffle`, `note`).
- **Tombstone d'eliminació (`deleted_identity_ids`):** evita que `sync_from_identity_users` ressusciti perfils esborrats. En esborrar un perfil (`DELETE /api/profiles/{id}`) també s'elimina l'usuari d'identitat (excepte `admin`). Tornar a crear el mateix `username` neteja el tombstone.
- **API:**
  - `GET/POST /api/profiles`
  - `GET/PUT /api/profiles/active`
  - `GET/PUT/DELETE /api/profiles/{id}`
  - `GET/PUT/POST/DELETE /api/profiles/{id}/avatar` (públic per `GET` per facilitar càrrega d'imatges des de mòduls i reproductors).

### 2.2 Catàleg d'índexs unificat (Llull + RAG) i MCP
- Els mòduls registren el seu índex internament mitjançant:
  - `GET/POST /api/search/catalog`
  - `GET/DELETE /api/search/catalog/{index}`
- El servidor MCP (`POST /mcp`) exposa eines de **només lectura** per consultar el catàleg d'índexs i cercar sobre un índex concret.
- En donar de baixa o desconnectar un mòdul/disc, el seu índex es purga automàticament.

### 2.3 Emmagatzematge jeràrquic i Backups Zero-Knowledge / S3
- Jerarquia: disc local genèric (`local_primary`) com a base, superposat pel mòdul avançat S3 sincronitzat (`local_primary_s3_backup`) quan hi ha un node/bucket S3 disponible.
- Les còpies de seguretat surten xifrades zero-knowledge en local abans d'enviar-se a S3/VPS.
- Endpoints: `/api/backups/targets`, `/api/backups/policies`, `/api/backups/history`, `/api/mesh/*`.

### 2.4 Passarel·la LLM (`0-Retention`)
- API compatible OpenAI: `GET /v1/models` i `POST /v1/chat/completions`.
- Al simulador per defecte respon el model mock `bitxu-zr-v1` (`zero-ret-demo`, fa eco de la petició); els mòduls consumidors (com `genre_art.rs` a `bitxu-mod-musica`) han de descartar respostes eco/placeholder i utilitzar reserves locals quan no hi ha un LLM real actiu.

### 2.5 Seguretat de xarxa (sense ports oberts)
- Túnels sortints natius **WireGuard** des del Controlador domèstic cap al VPS (sense relleus de núvol públic), aïllament estricte entre tenants i contenció de xarxa local.

---

## 3. Desenvolupament, proves i simulador local

> **Espai en disc ajustat al Mac:** utilitza sempre `CARGO_INCREMENTAL=0`.

```bash
cd /Users/eric/Workspace/bitxu.com

# Tests de perfils (estrictes)
CARGO_INCREMENTAL=0 RUSTFLAGS="-D warnings" cargo test -p bitxu-ctl --lib profiles

# Compilar el simulador
CARGO_INCREMENTAL=0 cargo build -p bitxu-sim

# Arrencar el simulador en directe (port 18080)
BITXU_S3_AGENT_URL=http://127.0.0.1:19000 \
BITXU_LLULL_URL=http://127.0.0.1:19180 \
BITXU_LLULL_INDEX=bitxu-global \
BITXU_SEARCH_INDEX=bitxu-global \
BITXU_LLULL_TOKEN=llull-sim-token \
BITXU_STATE_DIR=/Users/eric/Workspace/bitxu.com/dev/.runtime/agentic-sim/controller \
./target/debug/bitxu-sim --serve --ctl-port 18080 --ble-port 18095 --node-port 18096
```

### Regles per a agents
- **Mai** no facis `git push` sense confirmació explícita; treballa amb commits locals nets.
- **Mai** no escriguis secrets ni claus API al repositori ni a la sortida de terminal.
- **No** toquis `../llull-searchengine` tret que l'usuari ho demani explícitament.
- A `crates/bitxu-ctl/src/ui.rs`, fes servir sempre `data-tab="..."` (no índexs numèrics) quan referenciïs pestanyes des de JavaScript.
- Documentació complementària: [README.md](./README.md), [GLOSSARY.md](./GLOSSARY.md), [SECURITY.md](./SECURITY.md), [CONTRIBUTING.md](./CONTRIBUTING.md).
