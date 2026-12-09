# Estratègia de Testabilitat Local (`arm64` / macOS + Docker/Colima + Rust)

Totes les decisions d'arquitectura de la Fase 0 ([ADR-0001](./adr/0001-hybrid-single-writer-sync-log.md) – [ADR-0005](./adr/0005-local-identity-dns-and-tls.md)) s'han dissenyat perquè **qualsevol flux es pugui provar en local** sense necessitar plaques Raspberry/Banana/Orange Pi físiques, ràdio Bluetooth real ni desplegament previ al cloud.

En un Mac Apple Silicon (`arm64`) amb **Docker / Colima** i **Rust Cargo**, els contenidors `linux/arm64` s'executen de manera nativa amb la mateixa arquitectura que el maquinari objectiu final.

```mermaid
flowchart TB
    subgraph L1["Nivell 1: Rust Pur (cargo test, <2 s)"]
        U1["Contracte JSON Schema + Hardware Gate"]
        U2["FSM bitxu-paird (Transport en memòria)"]
        U3["Sync Log Master-Slave + Handover / Purge"]
    end

    subgraph L2["Nivell 2: Serveis Docker Compose (<15 s)"]
        B["Broker VirtualBleTransport (TCP)"]
        ID["LLDAP + OIDC + CoreDNS (*.bitxu.localhost) + bitxu-ca"]
        SYNC["Patron Casa + Patron Cloud + Túnel + Backup E2E"]
    end

    subgraph L3["Nivell 3: Clúster K3s Multinode ARM64 (~45 s)"]
        K3S["1 Controlador K3s + 2 Nodes K3s en Docker"]
        MOCK["Mock Repo Bitxu Module (hello-bitxu v1 / v2)"]
        E2E["Onboarding App -> Aprovació -> Deploy -> DNS -> Wizard"]
    end

    L1 --> L2 --> L3
```

---

## Piràmide de Proves en 3 Nivells

### Nivell 1 · Contractes i Màquines d'Estat en Rust (`cargo test`, <2 s, zero Docker)
- **Contracte `Bitxu Module` i Control de Requisits:** valida manifests contra [`bitxu-module.schema.json`](../schemas/bitxu-module.schema.json) i verifica amb fixtures de `NodeInventory` quines versions s'accepten i quines queden bloquejades per manca de CPU, RAM, disc o acceleradors.
- **Màquina d'estats d'emparellament (`bitxu-paird`):** executa totes les transicions de `bitxu-os-controller` i `bitxu-os-node` sobre un transport en memòria (provisió inicial, fallback broadcast/mDNS, rebuig de nodes pendents sense aprovació, pèrdua i recuperació de Wi-Fi).
- **Motor del `Sync Log` Master–Slave:** comprova l'ordre atòmic de canvis DDL + dades via `sync_seq`, el bloqueig d'escriptures al Slave, el **Traspàs de Mestre** (`Handover`) sense pèrdua de registres, el `purge` en passar a `🏠`/`🚇` i les regles de `catalog-graph` per a relacions creuades.

### Nivell 2 · Integració de Serveis Locals (`docker compose`, <15 s, zero K8s)
- **Emparellament Virtual (`VirtualBleTransport`):** un broker TCP simula el canal GATT encriptat entre l'App mòbil simulada (CLI), el `bitxu-paird` del Controlador i nous Nodes que entren en mode descoberta.
- **Identitat, DNS intern i TLS local:** contenidors `linux/arm64` de **LLDAP**, proveïdor **OIDC**, **CoreDNS** i **`bitxu-ca`**. Les resolucions internes es validen directament contra `127.0.0.1:1053` (`dig`) i sota `*.bitxu.localhost` (resol automàticament a `127.0.0.1` a macOS sense editar `/etc/hosts`), comprovant que un usuari creat a l'API de Bitxu autentica tant per LDAP com per OIDC.
- **Sincronització Híbrida Casa ↔ Cloud:** dues instàncies locals del runtime `../patron` amb bases PostgreSQL separades (`casa` i `cloud-simulat`) connectades pel túnel xifrat local per validar els 3 Modes de Residència (`🏠 Només Local`, `🚇 Via Túnel`, `☁️ Alta Disponibilitat`), talls simulats de xarxa i restauració des de **Backup Zero-Knowledge**.

### Nivell 3 · Clúster Multinode K3s-en-Docker (`linux/arm64`, ~30–60 s)
- **Topologia:** 1 contenidor Controlador (`rancher/k3s server`) + 2 contenidors Node Apilable (`rancher/k3s agent`), mapejant `bitxu-local` i `bitxu-pool` a volums locals amb quotes simulades per evitar dependències del mòdul kernel iSCSI a macOS (les proves completes amb Longhorn real s'executen a Linux o CI).
- **Repositori mock de Mòduls:** servidor HTTP/OCI local que serveix un mòdul de prova `hello-bitxu`:
  - **`v1.0.0`:** requisits baixos (p. ex. 0.2 CPU / 128 MB RAM) → desplegament reeixit al namespace `mod-hello-bitxu`, alta automàtica a CoreDNS (`hello.bitxu.localhost`) i obertura de l'**Assistent de Configuració**.
  - **`v2.0.0`:** requisit artificial alt (p. ex. 64 GB RAM) → verificació que el **Control de Requisits** bloqueja l'actualització amb diagnòstic clar abans de tocar el clúster.
- **Prova E2E completa:** arrencada de Controlador sense Wi-Fi → provisió per `VirtualBleTransport` → arrencada K3s + DNS + identitat → connexió d'un 2n Node en estat `REGISTERED_PENDING` → aprovació (`Instal·lar`) des de l'App simulada → desplegament de `hello-bitxu v1.0.0` → intent bloquejat d'actualització a `v2.0.0`.

---

## Mapa de Verificació per ADR

| ADR | Àmbit | Què es verifica en local | Nivell |
| :--- | :--- | :--- | :--- |
| [ADR-0001](./adr/0001-hybrid-single-writer-sync-log.md) | Sync híbrida Casa ↔ `*.is.bitxu.com` | `sync_seq` atòmic (DDL+dades), 3 modes (`🏠`/`🚇`/`☁️`), Handover, `purge`, Backup E2E | Nivell 1 i 2 |
| [ADR-0002](./adr/0002-tiered-storage-and-node-inventory.md) | Emmagatzematge i inventari | Càlcul de capacitat/etiquetes de `bitxu-node-agent` i PVCs sobre `bitxu-local`/`bitxu-pool` | Nivell 1 i 3 |
| [ADR-0003](./adr/0003-bitxu-module-contract-and-hardware-gate.md) | Contracte `Bitxu Module` | Validació contra schema, desplegament `hello-bitxu v1.0.0`, bloqueig `v2.0.0` (64 GB RAM) i wizard | Nivell 1 i 3 |
| [ADR-0004](./adr/0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md) | Emparellament BLE/Wi-Fi i OS | FSM completa, `VirtualBleTransport`, aprovació manual, fallback mDNS i recuperació Wi-Fi | Nivell 1, 2 i 3 |
| [ADR-0005](./adr/0005-local-identity-dns-and-tls.md) | Identitat, DNS i TLS local | Alta d'usuari única amb login LDAP+OIDC, CoreDNS (`*.bitxu.localhost`) i certificats `bitxu-ca` | Nivell 2 i 3 |
