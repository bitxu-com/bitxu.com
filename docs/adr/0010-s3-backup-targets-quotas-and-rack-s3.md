---
status: accepted
date: 2026-12-13
---

# ADR-0010: Destins de Backup S3 per App, `filesystem_name` Declaratiu, Quotes Managed i Mòdul S3 al Rack

Aquesta decisió amplia l'[ADR-0009](./0009-cluster-backup-and-restore.md) perquè les còpies de seguretat Zero-Knowledge siguin **seleccionables per aplicació**, puguin apuntar tant a infraestructura pròpia com a un servei de pagament per capacitat, i disposin d'un mòdul S3 plugable directament al rack de Bitxu.

## Decisions d'Arquitectura

1. **Declaració de `filesystem_name` per aplicació (`bitxu-module.json` v1.2):**
   - Cada mòdul declara quin és el nom del seu sistema de fitxers a `storage.volumes[].filesystem_name` i opcionalment al bloc `backup` (`filesystem_name`, `paths`, `supports_online_snapshot`, `default_enabled`).
   - L'endpoint `GET /api/apps` exposa `filesystem_name` i `backup_filesystems`, permetent a la persona decidir exactament **quines aplicacions** vol incloure a les còpies, **a quin destí** s'envien, i quina **periodicitat i retenció GFS** (`keep_daily`, `keep_weekly`, `keep_monthly`) aplicar-hi.

2. **Model de destins sense bloqueig de proveïdor (`BackupTarget` a `bitxu-ctl`):**
   - `local_dir`: còpies locals xifrades dins `BITXU_BACKUP_DIR/apps/...`.
   - `custom_s3`: qualsevol endpoint S3 compatible aportat per la persona (MinIO, R2, S3 domèstic, etc.), 100% gratuït dins de Bitxu.
   - `rack_s3`: autodetectat quan s'instal·la el mòdul [`bitxu-com/bitxu-mod-s3`](https://github.com/bitxu-com/bitxu-mod-s3) al rack; exposa el seu endpoint S3 i una **interfície web de navegació (`/ui`)** per explorar buckets, prefixos i objectes `.bitxubak`.
   - `bitxu_managed_s3`: servei extern [`bitxu-com/bitxu-backup-service`](https://github.com/bitxu-com/bitxu-backup-service), que cobra per capacitat via **Stripe** en plans per nivells (`tier-100gb`, `tier-500gb`, `tier-1tb`), aplica **quota dura** (`507 Insufficient Storage` / `QuotaExceeded`, `402 Payment Required` si la subscripció caduca) i executa retenció GFS acotada al pla contractat.

3. **Zero-Knowledge client-side invariant i secrets xifrats:**
   - Tot objecte enviat a S3 es xifra primer al Control Plane (`AES-256-GCM + HMAC-SHA256` amb contrasenya de l'usuari); ni `bitxu-backup-service` ni cap destí S3 extern poden llegir el contingut dels backups.
   - Les credencials (`secret_key`, `instance_token`) es guarden xifrades a `encrypted_secrets["backup_targets"]` del PostgreSQL central i mai s'exposen en pla per l'API de llistat.

4. **Controlador de Discs Físics al Rack S3 (`bitxu-mod-s3` v1.1.0):**
   - El repositori independent [`bitxu-com/bitxu-mod-s3`](https://github.com/bitxu-com/bitxu-mod-s3) incorpora descobriment de discs USB/SATA/NVMe (`lsblk` + mode virtual de proves), muntatge persistent i publicació al clúster (`StorageClass` / `PersistentVolume` + bucket S3 sobre el disc) sincronitzada directament amb `POST /api/backups/rack-s3/sync-disks`.
   - Tots els destins conviuen al registre unificat `/api/backups/systems` amb àmbit explícit (`local`, `online`, `mesh_peer`), permetent combinar en un mateix servidor apps en local (ex: `immich` cap a USB al Rack) i apps en línia (ex: gestió econòmica cap al núvol S3).

5. **Malla Multi-Ubicació i Rèplica Creuada sense obrir ports (`Casa ↔ Oficina`):**
   - Dos clústers complets s'enllacen mitjançant `WireGuard Mesh` (`PersistentKeepalive = 25`) o relé sortint (`relay.is.bitxu.com:51820`) sense exposar cap port del router domèstic ni de l'oficina.
   - Els parells registrats (`/api/mesh/clusters`) autentiquen per capçalera `X-Bitxu-Mesh-Token`, descobreixen automàticament els seus sistemes de backup, i executen rèplica automàtica selectiva (`replica_target_ids` -> `PUT /api/mesh/backups/receive`) perquè les còpies xifrades d'unes apps seleccionades de l'Oficina es guardin automàticament al Rack USB de Casa.

6. **NVIDIA BOLT Incrustat al Controlador (`/v1` OpenAI) i Agents Patró Multi-Clúster (Perfil `<= 6 GiB` dins `12 GiB`):**
   - El servidor controlador integra **NVIDIA BOLT** (`nemotron-3.5-bolt:e4b` quantitzat a `UD-Q3_K_XL`, `os/k8s/core-bolt.yaml`) exposant l'API estàndard OpenAI (`/v1/models`, `/v1/chat/completions` amb `tools` i `tool_calls`) a nivell de clúster (`POST /api/llm/providers/bolt-preset`).
   - El desplegament es blinda amb límit dur de memòria `6Gi` (`6,144 MiB`), finestra de context màxima validada **64K (`OLLAMA_CONTEXT_LENGTH=65536`)** (extensible fins a `131072`), KV cache **`q8_0` + `OLLAMA_FLASH_ATTENTION=1`** i `OLLAMA_NUM_PARALLEL=1`, mantenint ~5,06 GiB de pic (~960 MiB de marge) i reservant els **6 GiB** restants del controlador de `12 GiB` per a K3s, `bitxu-ctl`, PostgreSQL 16, VictoriaLogs, Longhorn i memòria cau del sistema.
   - Qualsevol agent construït amb **Patró** pot apuntar el seu LLM al gateway `/v1` de BOLT i federar els endpoints `/mcp` de cada clúster connectat a la malla (`GET /api/agent/multi-cluster-blueprint`, 24 eines MCP incloses `list_mesh_clusters` i `replicate_app_backups_to_peer`).
