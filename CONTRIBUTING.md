# Contribuir a Bitxu (`CONTRIBUTING.md`)

Gràcies per ajudar a construir sobirania digital modular i oberta!

## Requisits de Desenvolupament

- **Rust** (`cargo`, edició 2021+)
- **Python 3** (validació d'esquemes i enllaços)
- **Docker / Colima** (opcional, per validar Compose / K3s en local)

## Verificació Abans d'Obrir una Pull Request

Executa la bateria completa de proves locals:

```bash
./dev/scripts/smoke-test.sh
```

Això verifica automàticament:
1. Tots els 18 manifests contra [schemas/bitxu-module.schema.json](./schemas/bitxu-module.schema.json), els 3 Packs contra [schemas/bitxu-pack.schema.json](./schemas/bitxu-pack.schema.json) i els 16 Helm charts.
2. `cargo test --workspace` (sense warnings).
3. Validació dels perfils `Bitxu OS` (ARM64) i `bitxu-vps` (`amd64`/`arm64`).
4. Simulador end-to-end (`bitxu-sim --once`) i auditoria SHA-256.
5. Validació de `web/` (sense CDNs externs, `CA/ES/EN`) i `./deploy-web.sh --dry-run`.
6. Higiene conceptual de [GLOSSARY.md](./GLOSSARY.md) i [MANIFESTO.md](./MANIFESTO.md) (lliures d'argot d'implementació) + tots els enllaços interns Markdown.

## Regles de Qualitat

- **Zero secrets:** no incloguis mai IPs privades, claus API, contrasenyes reals ni fitxers `.env`.
- **Domini net:** mantén `GLOSSARY.md` i `MANIFESTO.md` comprensibles i sense termes d'implementació tècnica.
- **Llicència:** totes les contribucions s'accepten sota [Elastic License 2.0 (ELv2)](./LICENSE).
