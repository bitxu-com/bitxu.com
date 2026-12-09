---
status: accepted
date: 2026-12-08
---

# Protocol d'emparellament BLE/Wi-Fi amb transport injectable i cicle de vida de Bitxu OS

Distribuïm dues imatges headless ARM64 de sistema operatiu (`bitxu-os-controller` i `bitxu-os-node`) governades per un únic daemon en Rust (`bitxu-paird`) modelat com una màquina d'estats determinista sobre un **trait hexagonal `PairingTransport`**. L'emparellament prioritza **Bluetooth Low Energy (GATT)** xifrat per lliurar credencials Wi-Fi i tokens del clúster sense fricció, amb fallback automàtic a **mDNS / broadcast UDP** a la xarxa local (també disponible com a mode Wi-Fi avançat), i exigeix sempre aprovació explícita des de l'App abans d'incorporar cap Node Apilable a Kubernetes.

## Considered Options

- **Portal captiu Wi-Fi temporal (Access Point)**: obliga el telèfon a desconnectar-se de la xarxa domèstica, és inestable a iOS/Android i dificulta descobrir nous nodes apilables en cadena.
- **Acoblament directe a BlueZ/D-Bus dins el flux d'onboarding**: impedeix executar proves automatitzades d'extrem a extrem a macOS o CI sense adaptadors Bluetooth físics.
- **Unió automàtica de nodes detectats sense confirmació humana**: obre un vector d'intrussió on qualsevol placa propera podria incorporar-se al clúster sense permís.

## Consequences

- **Màquina d'estats determinista**:
  - `bitxu-os-controller`: `UNPROVISIONED_BLE` → `CONNECTING_WIFI` → `BOOTING_CLUSTER` → `READY` (només torna a `RECOVERY_BLE` davant una caiguda prolongada de Wi-Fi o polsació física de reset).
  - `bitxu-os-node`: `UNPROVISIONED_SCAN` (BLE prioritari, fallback broadcast/mDNS) → `REGISTERED_PENDING` → (aprovació explícita des de l'App) → `APPROVED_JOINING` → `JOINED_ACTIVE`.
- **Seguretat del canal d'emparellament**: la sessió GATT fa intercanvi de claus ECDH amb verificació de sessió, i els tokens d'unió a K3s són d'un sol ús i amb caducitat curta.
- **Testabilitat local (sense Raspberry Pi ni ràdio BLE)**: el trait `PairingTransport` disposa de tres implementacions amb el mateix protocol de missatges: `BleTransport` (BlueZ/D-Bus a Linux ARM), `LanDiscoveryTransport` (mDNS `_bitxu._tcp.local` + HTTPS) i **`VirtualBleTransport`** (broker TCP local en Docker), fet que permet validar a macOS el cicle complet: Controlador sense Wi-Fi → provisió des d'una App simulada → detecció de Node nou → estat `REGISTERED_PENDING` → aprovació (`Instal·lar`) → incorporació a K3s + DNS + mòdul + caiguda simulada de Wi-Fi.
