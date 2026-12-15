# Guia per a Creadors de Mòduls Bitxu (`bitxu-mod-<id>`)

Qualsevol desenvolupador pot crear una funcionalitat *plug-and-play* per al ecosistema Bitxu —des d'un microservei petit per al servidor base fins a una aplicació completa multicontenidor— i fer que aparegui automàticament al **Marketplace de l'app mòbil i del panell web**.

> [!TIP]
> **Repositoris Plantilla Oficials (`Use this template` a GitHub):**
> - [`bitxu-com/bitxu-mod-mediateca`](https://github.com/bitxu-com/bitxu-mod-mediateca) — Exemple complet amb servei principal, servidor MCP (`/mcp`) + auto-anunci, i pod efímer d'onboarding (`/setup`).
> - [`bitxu-com/bitxu-mod-subscripcions`](https://github.com/bitxu-com/bitxu-mod-subscripcions) — Exemple complet de descàrrega offline, MCP per defecte (`/mcp`) i configuració per wizard efímer.
> - [`bitxu-com/bitxu-mod-s3`](https://github.com/bitxu-com/bitxu-mod-s3) — S3 plugable al rack amb controlador de discos USB/SATA/NVMe, navegador web i servidor MCP (`/mcp`).

---

## Regles d'Or per a l'Autodescobriment a GitHub (Convenció estil `n8n`)

1. **Nom del repositori GitHub:** ha de seguir estrictament el patró **`bitxu-mod-<id>`** (minúscules, dígits i guions; ex. `bitxu-mod-notes`, `bitxu-mod-calibre`).
2. **Topic de GitHub:** afegeix el *topic* **`bitxu-module`** al repositori perquè `POST /api/marketplace/sync` el descobreixi automàticament.
3. **Namespace únic:** tots els pods del mòdul viuen junts dins `mod-<id>` (ex. `mod-notes`).
4. **Fitxers obligatoris a l'arrel del repositori:**
   - `bitxu-module.json`: descriptor vàlid contra [`bitxu-module.schema.json`](../schemas/bitxu-module.schema.json).
   - `CHANGELOG.md`: notes de versió consumides per l'actualitzador.
   - `index.json`: mapa de versions SemVer disponibles per a `GET /api/updates/check`.

---

## Triar la Col·locació (`placement`)

- **`base_server`**: per a eines petites i lleugeres (`<= 512 MB RAM`, 1 pod o servei auxiliar) que es poden instal·lar directament sobre el controlador principal sense requerir nodes apilables extra.
- **`cluster_pool`**: per a aplicacions generals (`immich`, `nextcloud-office`, `subscripcions`) que poden ubicar-se en qualsevol node del pool amb recursos suficients.
- **`dedicated_node`**: per a mòduls pesants o amb maquinari específic (NPU, discs grans dedicats) que requereixen tot el còmput en un sol node.

---

## Exemple Complet de `bitxu-module.json` (v1.2)

```json
{
  "schema_version": "1.2",
  "id": "notes",
  "name": "Bitxu Notes",
  "description": "Bloc de notes markdown sobirà i sincronitzat amb cerca local.",
  "version": "1.0.0",
  "vendor": "Comunitat Bitxu",
  "namespace": "mod-notes",
  "github_repo": "acme/bitxu-mod-notes",
  "repo_url": "https://raw.githubusercontent.com/acme/bitxu-mod-notes/main",
  "changelog_url": "https://raw.githubusercontent.com/acme/bitxu-mod-notes/main/CHANGELOG.md",
  "hardware_requirements": {
    "min_cpu_cores": 0.25,
    "min_ram_mb": 128,
    "min_disk_gb": 1.0,
    "supported_arches": ["arm64", "amd64"],
    "placement": "base_server"
  },
  "chart": {
    "reference": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  },
  "pods": [
    {
      "name": "notes-web",
      "role": "server",
      "image": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
      "repo_url": "https://github.com/acme/bitxu-mod-notes",
      "update_channel": "stable"
    },
    {
      "name": "notes-sqlite-sync",
      "role": "worker",
      "image": "ghcr.io/acme/bitxu-mod-notes-sync:1.0.0",
      "repo_url": "https://github.com/acme/bitxu-mod-notes",
      "update_channel": "stable"
    }
  ],
  "dns_routes": [
    {
      "subdomain": "notes",
      "service_name": "notes-web",
      "port": 8080,
      "tls": true
    }
  ],
  "setup_wizard": {
    "enabled": true,
    "path": "/setup",
    "ready_probe": "/healthz",
    "completion_endpoint": "/api/modules/notes/onboarding/complete",
    "ephemeral_pod": true,
    "image": "ghcr.io/acme/bitxu-mod-notes:1.0.0",
    "subdomain": "setup-notes",
    "port": 8081,
    "webhook_callback": "/api/modules/notes/onboarding/complete"
  },
  "marketplace": {
    "summary": "Notes xifrades i rapides al teu propi servidor base.",
    "icon": "notes",
    "tags": ["productivitat", "base-server", "markdown"],
    "homepage_url": "https://github.com/acme/bitxu-mod-notes",
    "source_repo": "https://github.com/acme/bitxu-mod-notes",
    "verified": false
  },
  "category": "files",
  "storage": {
    "volumes": [
      {
        "name": "data",
        "storage_class": "bitxu-pool",
        "size_gb": 5.0,
        "mount_path": "/data",
        "filesystem_name": "notes-data",
        "backupable": true
      }
    ]
  },
  "backup": {
    "filesystem_name": "notes-data",
    "paths": ["/data"],
    "supports_online_snapshot": true,
    "default_enabled": true
  },
  "provides_mcp": true,
  "mcp": {
    "enabled": true,
    "transport": "jsonrpc_http",
    "path": "/mcp",
    "service_name": "notes-web",
    "port": 8080,
    "auth_mode": "mesh_token",
    "capabilities": ["notes", "search", "health"],
    "health_tool": "notes_health",
    "default_tools": [
      {
        "name": "notes_health",
        "description": "Comprova la salut del servei de notes",
        "mutating": false,
        "risk_level": "read"
      }
    ]
  },
  "replaces": ["Notion", "Apple Notes", "Google Keep"]
}
```

---

## Estàndard MCP per Defecte (`POST /mcp` + Auto-Anunci)

Tot mòdul nou hauria d'exposar `POST /mcp` seguint **JSON-RPC 2.0** (`initialize`, `tools/list`, `tools/call`) i declarar el bloc `"mcp"` a `bitxu-module.json`:
1. Quan la persona instal·la el mòdul, `bitxu-ctl` registra automàticament `mod-<id>` davant l'**Agent Autònom integrat** ([ADR-0011](./adr/0011-mcp-first-os-and-integrated-autonomous-agent.md)).
2. En arrencar el pod, si detecta `BITXU_CONTROLLER_URL`, fa `POST {controller}/api/agent/mcp/announce` perquè l'Agent descobreixi en viu totes les eines reals (`tools/list`) i les deixi operatives al moment.
3. Si només vols provar la integració abans de construir la imatge, pots simular un emparellament des de `POST /api/agent/mcp/simulate-pair` o des del panell web/mòbil.

---

## Exemple de `index.json` per a Actualitzacions

```json
{
  "module_id": "notes",
  "latest": "1.1.0",
  "changelog": "CHANGELOG.md",
  "versions": {
    "1.0.0": { "manifest": "v1.0.0/bitxu-module.json" },
    "1.1.0": { "manifest": "v1.1.0/bitxu-module.json" }
  }
}
```

Quan es publica la versió `1.1.0`, el motor d'actualitzacions de Bitxu (`GET /api/updates/check`) valida automàticament els seus requisits tècnics contra el clúster abans d'habilitar el botó **Actualitzar** a l'app mòbil. Si una futura `2.0.0` supera la RAM o disc disponibles, quedarà bloquejada amb el motiu exacte fins que s'afegeixin nous nodes.

---

## Validació Local Abans de Publicar

Executa el validador local dins del repositori `bitxu.com`:

```bash
python3 -c 'import json, jsonschema; s=json.load(open("schemas/bitxu-module.schema.json")); m=json.load(open("bitxu-module.json")); jsonschema.validate(m, s); print("✓ Manifest vàlid")'
```
