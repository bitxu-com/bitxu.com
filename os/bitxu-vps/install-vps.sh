#!/usr/bin/env bash
set -euo pipefail

DRY_RUN=0
DOMAIN=""
EMAIL="admin@bitxu.example"
PACK_ID="pack-pime"
PORT="8080"

usage() {
  cat <<'EOF'
Ús: install-vps.sh --domain <domini> [--pack <pack-id>] [--email <acme-email>] [--port <port>] [--dry-run]
Exemple:
  ./os/bitxu-vps/install-vps.sh --dry-run --domain empresa.cat --pack pack-pime --email ops@empresa.cat
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --domain)
      DOMAIN="${2:-}"
      shift 2
      ;;
    --pack)
      PACK_ID="${2:-pack-pime}"
      shift 2
      ;;
    --email)
      EMAIL="${2:-}"
      shift 2
      ;;
    --port)
      PORT="${2:-8080}"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Opció desconeguda: $1" >&2
      usage
      exit 1
      ;;
  esac
done

if [[ -z "$DOMAIN" ]]; then
  echo "Error: cal especificar --domain <domini>" >&2
  exit 1
fi

ARCH="$(uname -m)"
echo "==> Bitxu VPS Bootstrap (arch: $ARCH, domini: *.$DOMAIN, pack: $PACK_ID, BLE: desactivat)"

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "   [dry-run] Pas 1/5: Instal·lar K3s single-server + StorageClass local"
  echo "   [dry-run] Pas 2/5: Aplicar Traefik TLS + cert-manager ClusterIssuer (email: $EMAIL)"
  echo "   [dry-run] Pas 3/5: Preparar interfície WireGuard opcional (wg-peer.conf.tmpl)"
  echo "   [dry-run] Pas 4/5: Arrencar bitxu-ctl amb BITXU_PROFILE=vps BITXU_DNS_DOMAIN=$DOMAIN PORT=$PORT"
  echo "   [dry-run] Pas 5/5: Avaluar i desplegar $PACK_ID via POST /api/packs/install"
  echo "✅ Dry-run VPS completat sense modificar el sistema."
  exit 0
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "Error: la instal·lació real només s'executa en servidors Linux (usa --dry-run per validar)." >&2
  exit 1
fi

echo "==> Instal·lant K3s i configurant Bitxu VPS per a *.$DOMAIN..."
curl -sfL https://get.k3s.io | INSTALL_K3S_EXEC="server" sh -
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
kubectl apply -f "$SCRIPT_DIR/k8s/cert-manager-issuer.yaml"

cat <<EOF >/etc/bitxu/instance.env
PORT=$PORT
BITXU_PROFILE=vps
BITXU_DEPLOYER=k8s
BITXU_KUBECONFIG=/etc/rancher/k3s/k3s.yaml
BITXU_DNS_DOMAIN=$DOMAIN
BITXU_ACME_EMAIL=$EMAIL
BITXU_DEFAULT_PACK=$PACK_ID
EOF

echo "✅ VPS base configurat. Executa bitxu-ctl i selecciona $PACK_ID a https://admin.$DOMAIN"
