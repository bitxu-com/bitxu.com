---
status: accepted
date: 2026-12-28
---

# ADR-0015: Marketplace de Maquinari i Programari de Tercers (Targetes Preconfigurades) amb Stripe Connect

Aquesta decisió separa clarament l'ecosistema comercial de Bitxu en **dues capes complementàries** —sense barrejar paquets artificials— i estén el Marketplace de mòduls ([ADR-0008](./0008-module-updater-github-autodiscovery-and-marketplace.md)) cap a una veritable *App Store Física* de sobirania digital.

## Context

Els usuaris i empreses que volen desconnectar-se de les grans plataformes no només necessiten serveis externs opcionals (com còpies S3 a Hetzner UE), sinó també una manera senzilla d'adquirir el seu **servidor local modular** i **targetes preconfigurades** (per exemple, **Immich + 5 TB** per substituir Google Photos / iCloud, **badia multi-disc per a S3 local**, **catàlegs de pel·lícules i música**, o **programari de facturació i nòmines** venut per fabricants de tercers).

## Decisió

### 1. Arquitectura comercial en dues capes

1. **Capa 1 — Serveis recurrents externs de risc zero (Stripe Subscriptions):**
   - Gestionada per `bitxu-backup-service` segons [ADR-0014](./0014-stripe-zero-risk-prebilling-and-hetzner-s3-backup-only.md).
   - Inclou l'oferta 1:1 d'Hetzner Storage Box (5 / 10 / 20 TB, *backup-only*) i futurs serveis externs modulars (túnel *Anywhere* post-quàntic, relay SMTP, crèdits IA 0-Retention).
   - Si s'atura el pagament, només s'atura el servei extern; el servidor local continua 100% operatiu.

2. **Capa 2 — Bitxu Marketplace de Maquinari i Programari (Stripe Checkout + Stripe Connect):**
   - Els usuaris poden comprar el **servidor local base** (`Bitxu Core`) i **targetes/mòduls físics preconfigurats** que simplement s'endollen al servidor local i queden detectats automàticament per `bitxu-paird` ([ADR-0004](./0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md)) i validats pel *Hardware Gate* ([ADR-0003](./0003-bitxu-module-contract-and-hardware-gate.md)).
   - Els **fabricants de programari de tercers** (ISVs de facturació, nòmines/RRHH, clínica, comerç o projectes Open Source) venen el seu programari preintegrat sobre **perfils de targeta certificats** sense haver de dissenyar plaques ni gestionar estoc.

### 2. Perfils certificats de targeta

| Perfil (`profile_id`) | Funció | Exemples inicials (`Coming Soon`) |
| :--- | :--- | :--- |
| `core-chassis` | Servidor local base modular (`Bitxu OS` pregravat, zero ports oberts) | Bitxu Core · Servidor Local Modular |
| `app-storage-blade` | Placa + SSD/NVMe amb app i dades preconfigurades | Bitxu Memòria (Immich) · Targeta 5 TB |
| `multidisk-s3-bay` | Badia de 2–4 discs SATA/NVMe amb RAID local per a S3 (`bitxu-mod-s3`) | Bitxu S3 Vault Multi-Disc · Badia Local |
| `media-catalog-blade` | Emmagatzematge optimitzat per a reproducció local de cinema o música | Bitxu Cine (Jellyfin), Bitxu Música (Navidrome) |
| `business-appliance` | Targeta empresarial xifrada amb SSO/MFA i backups locals automàtics | Facturació & Comptabilitat Local, Nòmines & RRHH Local |
| `ai-accelerator-blade` | Accelerador dedicat NPU/GPU per a inferència local (`llm-local` + MCP) | IA Local & Agent Sobirà · Targeta NPU/GPU |

### 3. Model econòmic de risc zero (Stripe Connect + fabricació sota comanda)

- **Pagament únic (i llicència/suport anual opcional) amb repartiment automàtic via Stripe Connect:**
  1. **Ensamblador / Proveïdor de maquinari UE:** fabrica sota comanda (*build-to-order*), grava la imatge certificada i gestiona enviament, marcatge CE i garantia física.
  2. **Fabricant de software:** rep el seu marge per unitat venuda sense haver de muntar un SaaS al núvol ni assumir logística física.
  3. **Bitxu:** percep una comissió transparent de plataforma i pot oferir en 1 clic el servei recurrent complementari (p. ex., activar Backup S3 extern a Hetzner UE segons [ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md)).
- **Preus sense IVA (`tax_behavior: "exclusive"`):** coherent amb [ADR-0014](./0014-stripe-zero-risk-prebilling-and-hetzner-s3-backup-only.md).
- **Zero *lock-in*:** tot i que una llicència externa o un fabricant deixi d'existir, el maquinari físic continua sent propietat del comprador i executa `Bitxu OS` estàndard.

## Contracte de Dades

Cada fitxa del Marketplace es valida contra [`schemas/bitxu-marketplace-appliance.schema.json`](../../schemas/bitxu-marketplace-appliance.schema.json). Els 8 exemples inicials s'exposen públicament a `bitxu.com/#marketplace` i al panell local de `bitxu-ctl` marcats explícitament com a **`Coming Soon`** fins a activar el desplegament real amb Stripe Connect.
