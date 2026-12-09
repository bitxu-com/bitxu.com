---
status: accepted
date: 2026-12-09
---

# Instàncies autònomes de Bitxu i federació opcional entre parells (Casa, VPS propi i `*.is.bitxu.com`)

Per posicionar Bitxu com una arquitectura de sobirania digital vàlida tant per a llars com per a pimes —sense dependència estructural entre el servidor domèstic, un servidor VPS propi (Hetzner, Contabo, AWS o bare-metal) i la superfície gestionada `*.is.bitxu.com`—, definim la **Instància Bitxu** (`instance_id`, `DeploymentProfile`: `home` | `vps` | `managed`) com a unitat arquitectònica autònoma per defecte.

Qualsevol instal·lació arrenca en mode **100% autònom** (`standalone = true`, `peers = []`), amb el seu propi pla de control, directori d'identitat, resolució DNS/Ingress i catàleg de mòduls i packs. Quan la persona o empresa decideix combinar dos o més entorns (per exemple, **Casa ↔ VPS propi** sense utilitzar `is.bitxu.com`, o **Casa ↔ `*.is.bitxu.com`**), activa una **Federació entre Instàncies** opcional per parells (*peer-to-peer*), generalitzant el Sync Log Single-Writer d'[ADR-0001](./0001-hybrid-single-writer-sync-log.md) de `Home | Cloud` cap a `master_instance_id` simètric.

## Considered Options

- **Mantenir el binomi fix `Home ↔ Cloud (*.is.bitxu.com)` d'ADR-0001**: descartat perquè obliga implícitament a tenir una placa domèstica vinculada a `is.bitxu.com` i impedeix desplegar un VPS corporatiu autònom o federar `Casa ↔ VPS propi` sense passar pel domini gestionat.
- **Replicació activa multi-màster per a aplicacions Open Source stateful (Immich, Nextcloud, Stalwart)**: descartada perquè genera conflictes de bases de dades, corrupció d'índexs de fitxers i duplicitat d'enviaments de correu o automatitzacions.
- **Imposar Keycloak a totes les instal·lacions**: descartat per a perfils `home` de 2–4 GB de RAM per petjada de memòria; en canvi, es mantenen dos perfils validats pel Control de Requisits darrere del mateix contracte OIDC/LDAP.

## Consequences

- **Zero dependències circulars entre Casa, VPS i `*.is.bitxu.com`**:
  - Un clúster `home` funciona 100% sol sota `*.bitxu.home` amb `bitxu-ca` i emparellament BLE ([ADR-0004](./0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md) i [ADR-0005](./0005-local-identity-dns-and-tls.md)).
  - Un servidor `vps` (`amd64` o `arm64`) arrenca directament en estat `READY` sense BLE ni mDNS, amb domini propi (`*.empresa.cat`), Traefik i `cert-manager` (Let's Encrypt).
  - Un tenant `managed` (`*.is.bitxu.com`) executa el mateix pla de control amb subdomini automatitzat i zona DMZ d'agents externs.
- **Sync Log simètric per `master_instance_id` i `PeerPurge`**: les microapps estructurades del runtime `patron` (`state_model: patron_sync_log`) assignen el **Mestre d'Entitat** a qualsevol `instance_id` (local o peer registrat), apliquen polítiques per parell (`Isolated`, `TunnelProxy`, `ActiveReplica`) i executen traspassos atòmics (`InstanceHandoverBegin` → `InstanceHandoverCommit` → opcional `PeerPurge`).
- **Mòduls Open Source *stateful* amb un sol propietari (`state_model: single_instance`)**: aplicacions com Immich, Jellyfin, Nextcloud, Stalwart Mail o Vaultwarden tenen una única instància propietària. Si cal exposar-les des d'un VPS o `*.is.bitxu.com` sense obrir ports al router domèstic, s'utilitza exclusivament `TunnelProxy` sobre túnel sortint WireGuard/mTLS i **Backup Zero-Knowledge** cap a emmagatzematge d'objectes.
- **Dos perfils d'identitat sota un únic contracte OIDC/LDAP**: `identity-lite` (LLDAP + OIDC lleuger, ~40 MB RAM) per a Llar i clústers ARM; `identity-enterprise` (Authentik, `min_ram_mb: 2048`) per a VPS/Pime quan cal MFA avançat o SAML, sempre amb administrador local d'emergència i federació OIDC opcional entre parells.
- **Contracte `Bitxu Pack` (`schemas/bitxu-pack.schema.json`)**: agrupa els mòduls de **Pack Llar**, **Pack Professional / Pime** i **Pack Arquitectura / Custom** amb validació agregada de CPU, RAM, disc, arquitectura i perfil abans del desplegament.
