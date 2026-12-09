# Bitxu OS — Perfils ARM64 i Perfil VPS (`amd64` / `arm64`)

Aquest directori defineix tant les imatges headless ARM64 descrites a [ADR-0004](../docs/adr/0004-ble-wifi-pairing-and-bitxu-os-lifecycle.md) com el perfil VPS/Cloud descrit a [ADR-0006](../docs/adr/0006-autonomous-instances-and-peer-federation.md):

- **`bitxu-os-controller/`**: Controlador K3s + `bitxu-paird` + `bitxu-ctl` + CoreDNS + LLDAP per a plaques com **Orange Pi 4 Pro (4 GB)**, **Raspberry Pi 4/5 (4 GB)** o **Banana Pi M5**.
- **`bitxu-os-node/`**: Client/Node Apilable mínim amb K3s agent + `bitxu-paird` en mode descoberta automàtica (`UNPROVISIONED_SCAN`).
- **`bitxu-vps/`**: Perfil autònom per a VPS propis (`amd64`/`arm64`) sense BLE, amb K3s + Traefik + `cert-manager` Let's Encrypt, `cloud-init.yaml`, `install-vps.sh` i túnel sortint opcional WireGuard.

## Validació Local

```bash
./os/scripts/build-images.sh --dry-run
./os/bitxu-vps/install-vps.sh --dry-run --domain empresa.cat --pack pack-pime
```
