#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REGISTRY="${BITXU_REGISTRY:-127.0.0.1:5000}"
IMAGE_NAME="bitxu-web"
TAG="${TAG:-latest}"
FULL_IMAGE="$REGISTRY/$IMAGE_NAME:$TAG"
NAMESPACE="${BITXU_NAMESPACE:-bitxu-platform}"
SSH_HOST="${BITXU_SSH_HOST:-}"
SSH_USER="${BITXU_SSH_USER:-deploy}"
CLUSTER_IP="${BITXU_CLUSTER_IP:-}"
WEB_DOMAIN="${BITXU_WEB_DOMAIN:-bitxu.com}"
DRY_RUN=0

if [[ "${1:-}" == "--dry-run" ]]; then
  DRY_RUN=1
fi

for f in \
  "$ROOT_DIR/web/Dockerfile" \
  "$ROOT_DIR/web/nginx.conf" \
  "$ROOT_DIR/web/index.html" \
  "$ROOT_DIR/k8s/web/01-deployment-service.yaml" \
  "$ROOT_DIR/k8s/web/02-ingress.yaml"; do
  if [[ ! -f "$f" ]]; then
    echo "Error: falta el fitxer requerit $f" >&2
    exit 1
  fi
done

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "==> [dry-run] Validats Dockerfile, nginx.conf, web/ i manifests k8s/web/."
  echo "   • Imatge destí : $FULL_IMAGE"
  echo "   • Namespace    : $NAMESPACE"
  echo "   • Hosts Ingress: $WEB_DOMAIN, www.$WEB_DOMAIN (letsencrypt-prod / traefik)"
  echo "   • Destí SSH    : ${SSH_HOST:-${SSH_USER}@<BITXU_CLUSTER_IP>}"
  exit 0
fi

if [[ -z "$SSH_HOST" && -z "$CLUSTER_IP" ]]; then
  echo "Error: defineix BITXU_SSH_HOST o BITXU_CLUSTER_IP abans de desplegar." >&2
  exit 1
fi

echo "==> [1/4] Comprovant connectivitat SSH..."
SSH_CMD=()
if [[ -n "$SSH_HOST" ]] && ssh -o ConnectTimeout=6 -o BatchMode=yes "$SSH_HOST" "echo ok" >/dev/null 2>&1; then
  SSH_CMD=(ssh -o BatchMode=yes "$SSH_HOST")
elif [[ -n "$CLUSTER_IP" ]] && ssh -o ConnectTimeout=6 -o BatchMode=yes -o ProxyJump=none "${SSH_USER}@${CLUSTER_IP}" "echo ok" >/dev/null 2>&1; then
  echo "   ✓ Connectat directament a ${SSH_USER}@${CLUSTER_IP}"
  SSH_CMD=(ssh -o BatchMode=yes -o ProxyJump=none "${SSH_USER}@${CLUSTER_IP}")
else
  echo "Error: no es pot connectar per SSH a '${SSH_HOST:-${SSH_USER}@${CLUSTER_IP}}'." >&2
  exit 1
fi

echo "==> [2/4] Compilant i pujant imatge $FULL_IMAGE al clúster..."
tar -C "$ROOT_DIR/web" -czf - . \
  | "${SSH_CMD[@]}" "rm -rf /tmp/bitxu-web-build && mkdir -p /tmp/bitxu-web-build && tar -xzf - -C /tmp/bitxu-web-build && cd /tmp/bitxu-web-build && sudo docker build -t $FULL_IMAGE . && sudo docker push $FULL_IMAGE && rm -rf /tmp/bitxu-web-build"

echo "==> [3/4] Aplicant manifests de k8s/web/ al namespace $NAMESPACE i reiniciant deployment/bitxu-web..."
for f in "$ROOT_DIR"/k8s/web/*.yaml; do
  echo "---"
  cat "$f"
done | "${SSH_CMD[@]}" "sudo kubectl apply -f -"

"${SSH_CMD[@]}" "sudo kubectl -n $NAMESPACE rollout restart deployment/bitxu-web && sudo kubectl -n $NAMESPACE rollout status deployment/bitxu-web --timeout=120s"

echo "==> [4/4] Verificant pods, service, ingress, certificat TLS i DNS públic..."
"${SSH_CMD[@]}" "sudo kubectl -n $NAMESPACE get pods -l app=bitxu-web && sudo kubectl -n $NAMESPACE get svc bitxu-web && sudo kubectl -n $NAMESPACE get ingress bitxu-web-ingress && sudo kubectl -n $NAMESPACE get certificate bitxu-web-tls || true"

if [[ -n "$CLUSTER_IP" ]]; then
  DNS_ROOT="$(dig +short "$WEB_DOMAIN" A | head -n 1 || true)"
  DNS_WWW="$(dig +short "www.$WEB_DOMAIN" A | head -n 1 || true)"
  if [[ "$DNS_ROOT" != "$CLUSTER_IP" || "$DNS_WWW" != "$CLUSTER_IP" ]]; then
    echo "AVÍS DNS: $WEB_DOMAIN ('$DNS_ROOT') i www.$WEB_DOMAIN ('$DNS_WWW') han d'apuntar a $CLUSTER_IP per completar el certificat TLS Let's Encrypt." >&2
  fi
fi

echo "✅ Web desplegada al clúster per a https://$WEB_DOMAIN i https://www.$WEB_DOMAIN"
