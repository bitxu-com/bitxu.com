#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ANYWHERE_DIR="$ROOT_DIR/k8s/anywhere"

DRY_RUN=0
if [[ "${1:-}" == "--dry-run" ]]; then
  DRY_RUN=1
fi

for f in \
  "$ANYWHERE_DIR/00-namespace.yaml" \
  "$ANYWHERE_DIR/01-postgres-statefulset.yaml" \
  "$ANYWHERE_DIR/02-patro-anywhere-deployment.yaml" \
  "$ANYWHERE_DIR/03-llull-deployment.yaml" \
  "$ANYWHERE_DIR/04-ingress-wildcard.yaml" \
  "$ANYWHERE_DIR/05-wireguard-relay.yaml"; do
  if [[ ! -f "$f" ]]; then
    echo "Falta el manifest $f" >&2
    exit 1
  fi
done

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "==> [dry-run] Validats 6 manifests Anywhere (PostgreSQL pgvector, bitxu-ctl/patro, Llull, wildcard *.is.bitxu.com TLS, WireGuard relay)."
  echo "   • Namespace    : bitxu-anywhere"
  echo "   • Hosts Ingress: is.bitxu.com, *.is.bitxu.com (letsencrypt-prod)"
  echo "   • WireGuard UDP: 51820"
  exit 0
fi

SSH_HOST="${BITXU_SSH_HOST:-}"
SSH_USER="${BITXU_SSH_USER:-deploy}"
CLUSTER_IP="${BITXU_CLUSTER_IP:-<BITXU_CLUSTER_IP>}"

if [[ -n "$SSH_HOST" ]]; then
  ssh "${SSH_USER}@${SSH_HOST}" "kubectl apply -f -" < <(cat \
    "$ANYWHERE_DIR/00-namespace.yaml" \
    "$ANYWHERE_DIR/01-postgres-statefulset.yaml" \
    "$ANYWHERE_DIR/02-patro-anywhere-deployment.yaml" \
    "$ANYWHERE_DIR/03-llull-deployment.yaml" \
    "$ANYWHERE_DIR/04-ingress-wildcard.yaml" \
    "$ANYWHERE_DIR/05-wireguard-relay.yaml")
  echo "✅ Manifests Anywhere aplicats via SSH a ${SSH_USER}@${SSH_HOST}."
else
  kubectl apply -f "$ANYWHERE_DIR"
  echo "✅ Manifests Anywhere aplicats al context kubectl actual ($CLUSTER_IP)."
fi
