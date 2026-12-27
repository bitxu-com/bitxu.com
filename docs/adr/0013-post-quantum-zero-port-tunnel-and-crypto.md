# ADR-0013 — Túnel Sortint Zero-Port i Criptografia Post-Quàntica (NIST FIPS 203/204)

- **Estat:** Acceptat i implementat
- **Data:** 2026-12-27
- **Relacionat amb:** [ADR-0006](./0006-autonomous-instances-and-peer-federation.md), [ADR-0010](./0010-s3-backup-targets-quotas-and-rack-s3.md), [ADR-0012](./0012-agentic-infrastructure-files-channels-and-approvals.md)

## Context

Les instàncies sobiranes de Bitxu (llars i pimes) es connecten amb un VPS o el domini wildcard `<tenant>.is.bitxu.com` sense obrir cap port als routers locals ni dependre de relleus de núvol públic. Alhora, l'amenaça *Harvest Now, Decrypt Later* exigeix incorporar criptografia post-quàntica estandarditzada **des d'avui**, no en un futur indefinint.

## Decisió

Adoptem una pila criptogràfica **100% pura Rust** basada en els estàndards NIST definitius de nivell 5 de seguretat:

1. **Intercanvi de claus post-quàntic — `ML-KEM-1024` (NIST FIPS 203, crate `fips203`):**
   - Implementat a `crates/bitxu-sync/src/pqc.rs`.
   - Executa un doble encapsulament mutu (iniciador i VPS) sense dependre de corbes el·líptiques ni RSA per a la confidencialitat del túnel.
2. **Autenticació i signatures post-quàntiques — `ML-DSA-87` (NIST FIPS 204, crate `fips204`):**
   - Cada instància genera una identitat `PqcIdentity` persistent (`0o600`) amb empremta SHA-256 ancorable (*pinning*).
   - Tots els missatges de handshake (`PqcHandshakeInit` i `PqcHandshakeAck`) i sobre d'ordres (`PqcSignedEnvelope`) se signen i es verifiquen amb `ML-DSA-87` i context `bitxu-pq-tunnel-v1`.
3. **Derivació i rotació de `PresharedKey` a WireGuard (estil Rosenpass):**
   - Cada handshake deriva una `PresharedKey` simètrica de 256 bits (`wg_preshared_key_b64`) i una clau de control `AES-256-GCM` mitjançant `HMAC-SHA256` separat per domini sobre `(ss1 || ss2 || handshake_id || tenant_fqdn || epoch || nonce || ct1 || ct2)`.
   - Es rota per època (`epoch` creixent, 120 s per defecte) oferint *forward secrecy* post-quàntica fins i tot davant gravació de trànsit.
4. **TLS 1.3 híbrid post-quàntic al VPS (`X25519MLKEM768`):**
   - `k8s/anywhere/04-ingress-wildcard.yaml` força `VersionTLS13`, preferència de corba `X25519MLKEM768`, `rateLimit` i capçaleres HSTS/anti-framing.
5. **Aïllament Zero-Port i contenció de ràdio d'explosió:**
   - El servidor local obre **0 ports entrants** (`open_local_ports: 0`); tot s'inicia sortint amb `PersistentKeepalive = 25`.
   - Cada tenant rep una IP `/32` aïllada dins `10.66.0.0/16` amb `lan_access_blocked: true` i `NetworkPolicy` `bitxu-wg-relay-isolation` al VPS.
   - `DELETE /api/security/tunnels/{id}` actua com a *kill-switch* instantani posant a zero (`zeroize`) les claus post-quàntiques locals.

## Interfícies

- **API REST (`bitxu-ctl`):**
  - `GET /api/security/pqc/status`
  - `POST /api/security/pqc/handshake/accept`
  - `GET /api/security/tunnels`
  - `POST /api/security/tunnels/connect`
  - `POST /api/security/tunnels/{id}/rotate`
  - `DELETE /api/security/tunnels/{id}`
- **MCP Base (només lectura, 47 eines OS Core):** `pqc_security_status`, `list_pqc_tunnels`.

## Verificació

- Test unitari `ml_kem_1024_and_ml_dsa_87_mutual_handshake_and_rotation` a `crates/bitxu-sync/src/pqc.rs`.
- Test E2E entre dos controladors vius (`home-ctl` ↔ `vps-ctl`) `post_quantum_zero_port_tenant_tunnel_handshake_rotation_and_killswitch_e2e` a `crates/bitxu-ctl/tests/agentic_infra_e2e.rs`.
