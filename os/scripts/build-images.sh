#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MODE="${1:---dry-run}"

echo "==> Validant perfils Bitxu OS (controller + node ARM64) i perfil VPS (amd64/arm64)..."
python3 - "$ROOT_DIR" <<'PY'
import json, sys
from pathlib import Path

root = Path(sys.argv[1])
for role in ("bitxu-os-controller", "bitxu-os-node"):
    base = root / "os" / role
    prof_path = base / "image-profile.json"
    prof = json.loads(prof_path.read_text())
    assert prof["arch"] == "arm64", f"Arquitectura invàlida a {prof_path}"
    assert prof["headless"] is True, f"Ha de ser headless a {prof_path}"
    for svc in prof["services"]:
        svc_path = base / svc
        assert svc_path.is_file(), f"Falta unitat systemd: {svc_path}"
        content = svc_path.read_text()
        assert "[Service]" in content and "ExecStart=" in content
    print(f"   ✓ {role}: {', '.join(prof['supported_boards'])} ({len(prof['services'])} serveis)")

vps_base = root / "os" / "bitxu-vps"
vps_prof = json.loads((vps_base / "image-profile.json").read_text())
assert vps_prof["role"] == "vps"
assert vps_prof["ble_enabled"] is False
assert set(vps_prof["supported_arches"]) == {"arm64", "amd64"}
for svc in vps_prof["services"]:
    svc_path = vps_base / svc
    assert svc_path.is_file(), f"Falta unitat systemd VPS: {svc_path}"
    content = svc_path.read_text()
    assert "[Service]" in content and "ExecStart=" in content
assert "#cloud-config" in (vps_base / "cloud-init.yaml").read_text()
assert "PersistentKeepalive" in (vps_base / "wireguard/wg-peer.conf.tmpl").read_text()
assert (vps_base / "k8s/cert-manager-issuer.yaml").is_file()
assert (vps_base / "k8s/traefik-ingress-values.yaml").is_file()
print(f"   ✓ bitxu-vps: {', '.join(vps_prof['supported_arches'])} sense BLE ({len(vps_prof['services'])} serveis)")
PY

"$ROOT_DIR/os/bitxu-vps/install-vps.sh" --dry-run --domain empresa.cat --pack pack-pime --email ops@empresa.cat

if [[ "$MODE" == "--dry-run" ]]; then
  echo "✅ Perfils Bitxu OS i Bitxu VPS validats (dry-run)."
else
  echo "Per generar imatges .img reals cal executar aquest builder dins Linux ARM64 amb debos / systemd-nspawn." >&2
  exit 1
fi
