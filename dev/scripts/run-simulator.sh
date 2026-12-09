#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

if [[ "${1:-}" == "--serve" ]]; then
  echo "==> Iniciant simulador Bitxu en directe (Orange Pi 4 Pro 4 GB + Raspberry Pi 4B 4 GB + App de Prova)..."
  exec cargo run -p bitxu-sim -- --serve --ctl-port 18080 --ble-port 18095
else
  echo "==> Executant simulador Bitxu en mode verificació única..."
  exec cargo run -p bitxu-sim -- --once
fi
