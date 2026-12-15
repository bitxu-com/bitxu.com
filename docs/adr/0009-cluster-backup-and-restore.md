---
status: accepted
date: 2026-12-12
---

# Backup del cl\u00faster: estat del Control Plane (PostgreSQL + claus) i dades dels m\u00f2duls (Longhorn)

Un backup complet de Bitxu ha de cobrir dues capes diferents, amb mecanismes diferents, i **sempre xifrat abans de sortir del servidor** (Zero-Knowledge, coherent amb l'[ADR-0001](./0001-hybrid-single-writer-sync-log.md)).

## Capes i mecanisme

| Capa | Qu\u00e8 cont\u00e9 | Mecanisme |
| :--- | :--- | :--- |
| **Estat del Control Plane** | PostgreSQL central (`bitxu_core`: usuaris, secrets xifrats, estat del cl\u00faster, onboardings) + `master.key` + sentinelles de `/var/lib/bitxu/state` | `bitxu-ctl` genera un payload \u00fanic i el xifra amb AES-256-GCM + HMAC (clau derivada d'una contrasenya que nom\u00e9s t\u00e9 la persona). Fitxer `.bitxubak` a `BITXU_BACKUP_DIR`. |
| **Dades dels m\u00f2duls** (fotos, m\u00fasica, bases de dades de cada `mod-<id>`) | PVC `bitxu-pool` | Longhorn: `RecurringJob` di\u00e0ria de *snapshot* i setmanal de *backup* cap al `backup-target` ([backup-longhorn.yaml](../../os/k8s/backup-longhorn.yaml)). |

La `master.key` va **dins** el bundle xifrat: sense la contrasenya del backup no es pot restaurar, i sense el backup no s'exposa cap secret.

## Decisions

1. **Local primer, fora de casa opcional.** Els bundles es desen a `BITXU_BACKUP_DIR` (per defecte `/var/lib/bitxu/backups`, retenci\u00f3 `BITXU_BACKUP_RETENTION`=7). Si es defineix `BITXU_BACKUP_OFFSITE_URL` (WebDAV/S3 prefirmat/`*.is.bitxu.com`), cada bundle es puja amb `PUT`; en ser Zero-Knowledge, el destinatari no pot llegir-lo.
2. **Programaci\u00f3.** Amb `BITXU_BACKUP_PASSPHRASE` definida (a `/etc/bitxu/backup.env`, fora del repositori) `bitxu-ctl` fa un backup cada `BITXU_BACKUP_INTERVAL_HOURS` (24 h). Sense passphrase nom\u00e9s hi ha backups manuals.
3. **API.** `GET/POST /api/backups`, `POST /api/backups/{id}/verify` (comprova contrasenya i integritat sense tocar res) i `POST /api/backups/{id}/restore` (requereix reinici de `bitxu-ctl` per carregar la `master.key` restaurada). Totes darrere JWT.
4. **Restaurar sempre es valida abans d'esborrar**: el payload s'analitza completament abans de buidar les taules.

## Limitacions conegudes

- El backup del Control Plane **no** inclou les dades dels m\u00f2duls: aix\u00f2 ho cobreix Longhorn, i necessita un `backup-target` configurat.
- Les bases de dades internes de cada m\u00f2dul (ex. `immich-postgres`) es protegeixen nom\u00e9s via snapshot de volum (consistent en cas de fallada, no l\u00f2gic).
- La restauraci\u00f3 d'un controlador nou requereix la contrasenya del backup; si es perd, el backup \u00e9s irrecuperable per disseny.


> Ampliació activa: consulta l'[ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md) per al suport de destins S3 per app (`filesystem_name`), mòdul S3 plugable al rack i servei Managed S3 amb quotes Stripe.
