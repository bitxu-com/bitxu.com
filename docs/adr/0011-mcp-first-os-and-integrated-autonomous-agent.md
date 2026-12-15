---
status: accepted
date: 2026-12-13
---

# ADR-0011: Sistema Operatiu MCP-First, Auto-Registre per Mòdul i Agent Autònom Integrat

Aquesta decisió formalitza el model **MCP-First** del sistema operatiu `Bitxu OS` perquè cada servei del clúster (el propi controlador base i totes les aplicacions/mòduls apilables) exposi una interfície **MCP per defecte**, s'autoregistrí automàticament davant l'Agent Autònom en instal·lar-se o arrancar, i permeti operar i diagnosticar tot el clúster des d'un LLM local (`NVIDIA BOLT`).

## Context

Fins a l'[ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md), el servidor base ja oferia `POST /mcp` amb eines de govern del clúster i una passarel·la `/v1` amb **NVIDIA BOLT** (acotat a `6 GiB` i `64K` de context dins dels `12 GiB` del controlador), però els mòduls individuals només declaraven un booleà `provides_mcp` sense contracte ni auto-anunci estandarditzat, i l'agent conversacional no tenia un registre viu ni un bucle multi-torn `tool_calls` sobre tots els MCPs del clúster.

## Decisions d'Arquitectura

1. **Contracte `mcp` al manifest (`bitxu-module.schema.json` v1.2):**
   - Cada mòdul declara opcionalment el bloc estructurat `mcp`: `enabled`, `transport` (`jsonrpc_http` / `streamable_http` / `sse`), `path` (per defecte `/mcp`), `service_name`, `port`, `auth_mode` (`mesh_token` / `jwt` / `none`), `capabilities`, `health_tool` i `default_tools[]` (amb `mutating` i `risk_level`: `read | write | destructive`).
   - Quan un mòdul heretat només indica `"provides_mcp": true`, `BitxuModuleManifest::effective_mcp_spec()` en deriva automàticament un contracte per defecte amb ruta `/mcp` i eina de salut `<id>_health`.
   - Les plantilles oficials independents (`bitxu-mod-mediateca`, `bitxu-mod-subscripcions` i `bitxu-mod-s3`) incorporen de sèrie el seu servidor `POST /mcp` JSON-RPC 2.0 real.

2. **Auto-Registre i Presentació Automàtica davant l'Agent (`McpRegistry`):**
   - En arrencar `bitxu-ctl`, el propi OS s'inscriu com a **`bitxu-os-core`** amb 26 eines de control, observabilitat, identitat, xarxa, backups i malla.
   - **Al moment d'instal·lar/actualitzar un mòdul o node apilable (`sync_connector_for_module`):** si el manifest declara o deriva `mcp`, es registra automàticament `mod-<id>` a `McpRegistry` i s'emet un `McpAnnouncementEvent` tant al registre intern com a `VictoriaLogs` (`bitxu-system/bitxu-agent-0`). En desinstal·lar-se, es dóna de baixa automàticament.
   - **Auto-anunci actiu dels pods en arrencar (`POST /api/agent/mcp/announce`):** cada contenidor de mòdul amb `BITXU_CONTROLLER_URL` invoca `/api/agent/mcp/announce`, permetent que el controlador descobreixi en viu `tools/list`, presenti el nou MCP a l'Agent i persisteixi l'estat xifrat a `encrypted_secrets["mcp_registry"]` al PostgreSQL central.
   - **Federació amb clústers remots:** vincular un clúster parell per la malla WireGuard (`POST /api/mesh/clusters`) també l'autoregistra com a servidor MCP `peer-<id>` amb autenticació `X-Bitxu-Mesh-Token`.
   - **Mode de simulació instantània (`POST /api/agent/mcp/simulate-pair`):** permet simular l'emparellament d'un servei MCP nou (`sim://mod-<id>/mcp`) amb eines configurades o personalitzades per validar l'orquestració abans de desplegar plaques reals.

3. **Agent Autònom Integrat (`POST /api/agent/run`, `POST /api/agent/diagnose`, `os/k8s/core-agent.yaml`):**
   - S'executa com a pod lleuger dedicat dins `bitxu-system` (`requests.memory: 128Mi`, `limits.memory: 512Mi`) o integrat en-procés a `bitxu-ctl`, reutilitzant la passarel·la **NVIDIA BOLT (`/v1/chat/completions`)** sense duplicar pesos en RAM.
   - Exposa al model LLM el catàleg complet d'eines de tots els servidors MCP registrats (`<server_id>__<tool_name>`), executa el bucle multi-torn OpenAI `tool_calls -> tools/call -> tool_result` fins a obtenir resposta verificada, i disposa d'un planificador local determinista de *fallback* si no hi ha cap LLM extern actiu.
   - **Diagnòstic Global (`POST /api/agent/diagnose`):** audita l'estat de K3s, salut dels nodes, errors recents de `VictoriaLogs`, actualitzacions i invoca el `health_tool` de cada mòdul MCP registrat.
   - **Guardarraíl de seguretat:** qualsevol eina marcada amb `mutating: true` o `risk_level: destructive` queda aturada a `pending_approvals` tret que la petició porti confirmació explícita (`auto_approve_writes: true`).
