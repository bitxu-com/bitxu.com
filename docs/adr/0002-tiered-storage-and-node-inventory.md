---
status: accepted
date: 2026-12-08
---

# Emmagatzematge en dues capes (Longhorn + Local Path) i inventari de recursos del clúster

Per aprofitar els discs que aporta cada nou Node Apilable sense ofegar un Controlador domèstic de baix consum, adoptem un model de dues `StorageClass` abstractes a Kubernetes (`bitxu-local` sobre `local-path-provisioner` de K3s i `bitxu-pool` sobre **Longhorn**) combinat amb un daemon lleuger (`bitxu-node-agent`) que publica l'inventari viu de CPU, RAM, disc, arquitectura i acceleradors de cada node. Tots els mòduls apunten únicament als noms de classe abstractes perquè el proveïdor subjacent pugui intercanviar-se sense modificar manifests entre plaques reals i entorns de prova locals.

## Considered Options

- **Només `local-path` vinculat a cada node**: lleuger i natiu a K3s, però impedeix agregar discs de múltiples nodes apilables en un pool comú ni replicar dades crítiques entre plaques.
- **Ceph (Rook)**: consum excessiu de RAM i CPU per a plaques ARM de 2–8 GB i exigeix un mínim de tres nodes operatius des del primer dia.
- **NFS centralitzat al Controlador**: crea un punt únic de fallada i desaprofita l'emmagatzematge dels nous nodes que s'afegeixen al clúster.

## Consequences

- **Arrencada lleugera i escalat automàtic**: un Controlador sol arrenca amb sobrecàrrega mínima (usant `bitxu-local` o `bitxu-pool` amb 1 rèplica) i activa la replicació distribuïda automàticament en aprovar el segon Node Apilable.
- **Inventari normalitzat per al Control de Requisits**: `bitxu-node-agent` publica etiquetes i capacitat disponible (`bitxu.com/cpu-cores`, `bitxu.com/ram-mb`, `bitxu.com/disk-gb`, `bitxu.com/arch`, `bitxu.com/accel`) perquè l'API, l'MCP i el Control de Requisits validin qualsevol instal·lació o actualització, i Longhorn aporti instantànies directes al **Backup Zero-Knowledge**.
- **Testabilitat local (macOS ARM64 / CI)**: les proves unitàries en Rust injecten fixtures de `NodeInventory` per validar càlculs de capacitat i col·locació; al clúster local K3s-en-Docker (`rancher/k3s` sobre `linux/arm64`), tant `bitxu-local` com `bitxu-pool` es mapegen a volums locals amb quotes simulades per node, evitant dependre de mòduls de kernel iSCSI dins macOS i reservant les proves completes de Longhorn per a Linux o CI.
