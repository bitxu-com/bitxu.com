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
assert (root / "os/k8s/longhorn-storage.yaml").is_file()
assert (root / "os/k8s/core-postgres.yaml").is_file()
bolt_yaml = (root / "os/k8s/core-bolt.yaml")
assert bolt_yaml.is_file()
bolt_text = bolt_yaml.read_text()
for needle in ('memory: "6Gi"', "OLLAMA_CONTEXT_LENGTH", "OLLAMA_FLASH_ATTENTION", "OLLAMA_KV_CACHE_TYPE", "OLLAMA_NUM_PARALLEL", "BITXU_BOLT_EMBED_MODEL"):
    assert needle in bolt_text, f"Falta configuració BOLT <=6Gi '{needle}' a {bolt_yaml}"
agent_yaml = (root / "os/k8s/core-agent.yaml")
assert agent_yaml.is_file()
agent_text = agent_yaml.read_text()
for needle in ('memory: "512Mi"', "BITXU_BOLT_ENDPOINT", "BITXU_OS_MCP_URL"):
    assert needle in agent_text, f"Falta configuració d'agent '{needle}' a {agent_yaml}"
llull_yaml = (root / "os/k8s/core-llull.yaml")
assert llull_yaml.is_file()
llull_text = llull_yaml.read_text()
for needle in ('memory: "256Mi"', "bitxu-global", "/v1/health"):
    assert needle in llull_text, f"Falta configuració de Llull '{needle}' a {llull_yaml}"
assert (root / "os/k8s/backup-longhorn.yaml").is_file()
assert (root / "os/k8s/observability-logging.yaml").is_file()
assert (root / "os/builder/Dockerfile.arm64-builder").is_file()
assert (root / "os/builder/mkimage.sh").is_file()
print("   ✓ Longhorn YAML i builder d'imatges ARM64 presents")
PY

"$ROOT_DIR/os/bitxu-vps/install-vps.sh" --dry-run --domain empresa.cat --pack pack-pime --email ops@empresa.cat

cross_compile_arm64() {
  if ! command -v cargo-zigbuild >/dev/null 2>&1; then
    echo "Cal instal·lar cargo-zigbuild i zig per compilar binaris Linux ARM64." >&2
    exit 1
  fi
  mkdir -p "$ROOT_DIR/os/dist/arm64"
  echo "==> Compilant binaris Linux ARM64 (aarch64-unknown-linux-gnu.2.31) amb cargo-zigbuild..."
  (
    cd "$ROOT_DIR"
    cargo zigbuild --release --target aarch64-unknown-linux-gnu.2.31 -p bitxu-ctl -p bitxu-paird
  )
  cp "$ROOT_DIR/target/aarch64-unknown-linux-gnu/release/bitxu-ctl" "$ROOT_DIR/os/dist/arm64/bitxu-ctl"
  cp "$ROOT_DIR/target/aarch64-unknown-linux-gnu/release/bitxu-paird" "$ROOT_DIR/os/dist/arm64/bitxu-paird"
  (cd "$ROOT_DIR/os/dist/arm64" && shasum -a 256 bitxu-ctl bitxu-paird > SHA256SUMS)
  echo "✅ Binaris Linux ARM64 generats a os/dist/arm64/"
  ls -lh "$ROOT_DIR/os/dist/arm64"
}

case "$MODE" in
  --dry-run)
    echo "✅ Perfils Bitxu OS i Bitxu VPS validats (dry-run)."
    ;;
  --cross-compile)
    cross_compile_arm64
    ;;
  --build-img)
    cross_compile_arm64
    if ! command -v docker >/dev/null 2>&1; then
      echo "Cal Docker per executar el contenidor arm64-builder." >&2
      exit 1
    fi
    docker build --platform linux/arm64 -t bitxu-arm64-builder -f "$ROOT_DIR/os/builder/Dockerfile.arm64-builder" "$ROOT_DIR"
    docker run --rm --privileged --platform linux/arm64 -v "$ROOT_DIR:/workspace" bitxu-arm64-builder controller
    docker run --rm --privileged --platform linux/arm64 -v "$ROOT_DIR:/workspace" bitxu-arm64-builder node
    ;;
  *)
    echo "Ús: $0 [--dry-run|--cross-compile|--build-img]" >&2
    exit 1
    ;;
esac
