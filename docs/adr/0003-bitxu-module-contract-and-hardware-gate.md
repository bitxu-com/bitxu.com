---
status: accepted
date: 2026-12-08
---

# Contracte Bitxu Module sobre Helm OCI + manifest estricte i porta de maquinari

Cada **Mòdul Bitxu** s'empaqueta com un **Helm Chart estàndard (OCI o tarball amb digest SHA-256)** acompanyat d'un manifest **`bitxu-module.yaml`** validat contra [`schemas/bitxu-module.schema.json`](../../schemas/bitxu-module.schema.json), on es declaren el `namespace` aïllat (`mod-<id>`), la URL del repositori de versions, la URL del *changelog* del fabricant, els requisits mínims de maquinari per versió, les rutes DNS internes, els requisits d'identitat i l'Assistent de Configuració. El Controlador executa un **Control de Requisits** determinista abans de cada instal·lació o actualització, bloquejant qualsevol versió que superi els recursos verificats del clúster o del node destí.

## Considered Options

- **Manifests Kubernetes plans sense empaquetatge**: no ofereixen versionat atòmic, parametrització segura ni *rollback* net davant d'una actualització fallida.
- **Operador Kubernetes (CRD) propi des de zero**: afegeix complexitat d'operació i manteniment innecessària a la Fase 1 quan Helm ja gestiona plantilles, *releases* i *rollbacks*.
- **Docker Compose fora de Kubernetes**: trenca l'orquestració multinode, l'aïllament per `namespace` i les polítiques de xarxa compartides del clúster.

## Consequences

- **Aïllament i contractes explícits**: cada mòdul s'executa al seu `namespace` (`mod-<id>`) amb `NetworkPolicy` restrictiva per defecte i només accedeix als serveis compartits declarats (`bitxu-pool`, DNS intern, identitat, Passarel·la LLM).
- **Actualitzacions segures per maquinari**: si una nova versió `vX.Y.Z` publicada al repositori del fabricant exigeix més CPU, RAM, disc o acceleradors (per exemple NPU per a LLM local) dels disponibles, l'actualització queda bloquejada amb explicació clara via API, MCP i App.
- **Activació automàtica de l'Assistent de Configuració**: un cop els pods estan sans, el Controlador publica les rutes DNS internes i habilita l'enllaç directe a `setup_wizard.path` fins que `setup_wizard.completion_endpoint` confirma que la configuració s'ha completat.
- **Testabilitat local**: la validació d'esquema i la lògica del Control de Requisits s'executen en Rust pur (`cargo test`, <1 s), i un servidor mock HTTP/OCI dins `docker compose` serveix el mòdul de prova `hello-bitxu` en dues versions (`v1.0.0` instal·lable i `v2.0.0` amb requisit de 64 GB de RAM per verificar el bloqueig d'actualització sobre K3s local).
