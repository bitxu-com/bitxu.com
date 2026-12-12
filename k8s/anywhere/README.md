# Bitxu Anywhere (`*.is.bitxu.com`) — Manifests Kubernetes

Desplegament sobirà de la superfície *Anywhere* amb:
- `00-namespace.yaml`: Namespace `bitxu-anywhere` + plantilla de secrets sense claus reals.
- `01-postgres-statefulset.yaml`: PostgreSQL 16 + `pgvector` persistent.
- `02-patro-anywhere-deployment.yaml`: Control Plane + runtime `bitxu-ctl` (`BITXU_PROFILE=managed`, `BITXU_AUTH_REQUIRED=true`, SQLite + OAuth 2.1 + `SyncCoordinator`).
- `03-llull-deployment.yaml`: Motor de cerca `2mes4/llull-searchengine`.
- `04-ingress-wildcard.yaml`: Ingress TLS per `is.bitxu.com` i `*.is.bitxu.com` via `letsencrypt-prod`.
- `05-wireguard-relay.yaml`: Relay WireGuard UDP `:51820` per als túnels sortints dels clústers domèstics darrere NAT.

## Validació i desplegament

```bash
./deploy-anywhere.sh --dry-run
# Per aplicar sobre el teu clúster real (amb secrets generats via env):
# BITXU_SSH_HOST=my-cluster BITXU_CLUSTER_IP=203.0.113.10 ./deploy-anywhere.sh
```
