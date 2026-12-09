#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE_FILE="$ROOT_DIR/dev/docker-compose.k3s.yml"
KUBECONFIG_PATH="$ROOT_DIR/dev/.runtime/kubeconfig/kubeconfig.yaml"

CMD="${1:-status}"

case "$CMD" in
  up)
    mkdir -p "$(dirname "$KUBECONFIG_PATH")"
    echo "==> Arrencant clúster multinode K3s-en-Docker (1 Controlador + 2 Nodes ARM64)..."
    docker compose -f "$COMPOSE_FILE" up -d
    echo "==> Esperant kubeconfig a $KUBECONFIG_PATH..."
    for i in $(seq 1 60); do
      if [[ -s "$KUBECONFIG_PATH" ]]; then
        break
      fi
      if [[ "$i" -eq 60 ]]; then
        echo "Error: kubeconfig no generat després de 60 s" >&2
        exit 1
      fi
      sleep 1
    done
    echo "✅ Clúster K3s llest!"
    echo "   Executa ara bitxu-ctl connectat al clúster:"
    echo "   BITXU_KUBECONFIG=\"$KUBECONFIG_PATH\" cargo run -p bitxu-ctl"
    ;;
  status)
    docker compose -f "$COMPOSE_FILE" ps
    if [[ -s "$KUBECONFIG_PATH" ]]; then
      echo "Kubeconfig: $KUBECONFIG_PATH"
    fi
    ;;
  down)
    echo "==> Aturant i netejant clúster K3s local..."
    docker compose -f "$COMPOSE_FILE" down -v
    ;;
  *)
    echo "Ús: $0 {up|status|down}" >&2
    exit 1
    ;;
esac
