#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WITH_DOCKER=0
if [[ "${1:-}" == "--with-docker" ]]; then
  WITH_DOCKER=1
fi

echo "==> [1/8] Validant els 18 manifests Bitxu Module i els 3 Packs contra els seus JSON Schemas..."
python3 - "$ROOT_DIR" <<'PY'
import json, re, sys
from pathlib import Path

root = Path(sys.argv[1])
mod_schema = json.loads((root / "schemas/bitxu-module.schema.json").read_text())
pack_schema = json.loads((root / "schemas/bitxu-pack.schema.json").read_text())

try:
    import jsonschema
    use_jsonschema = True
except ImportError:
    use_jsonschema = False

manifest_paths = sorted((root / "dev/mock-module-repo").glob("*/v*/bitxu-module.json"))
assert len(manifest_paths) == 18, f"Esperats 18 manifests, trobats {len(manifest_paths)}"

resolved_modules = {}
for mp in manifest_paths:
    data = json.loads(mp.read_text())
    if use_jsonschema:
        jsonschema.validate(instance=data, schema=mod_schema)
    else:
        for req_key in mod_schema["required"]:
            assert req_key in data, f"Falta camp obligatori {req_key} a {mp}"
        assert set(data.keys()).issubset(set(mod_schema["properties"].keys())), f"Camps desconeguts a {mp}"
        assert re.match(mod_schema["properties"]["id"]["pattern"], data["id"])
        assert re.match(mod_schema["properties"]["namespace"]["pattern"], data["namespace"])
        assert re.match(mod_schema["properties"]["version"]["pattern"], data["version"])
        assert re.match(mod_schema["properties"]["chart"]["properties"]["sha256"]["pattern"], data["chart"]["sha256"])
    resolved_modules[(data["id"], data["version"])] = data
print(f"   ✓ {len(manifest_paths)} manifests Bitxu Module vàlids")

pack_paths = sorted((root / "dev/mock-module-repo/packs").glob("pack-*.json"))
assert len(pack_paths) == 3, f"Esperats 3 Packs, trobats {len(pack_paths)}"
for pp in pack_paths:
    pdata = json.loads(pp.read_text())
    if use_jsonschema:
        jsonschema.validate(instance=pdata, schema=pack_schema)
    else:
        for req_key in pack_schema["required"]:
            assert req_key in pdata, f"Falta camp obligatori {req_key} a {pp}"
        assert set(pdata.keys()).issubset(set(pack_schema["properties"].keys())), f"Camps desconeguts a {pp}"
    for mref in pdata["modules"]:
        assert (mref["id"], mref["version"]) in resolved_modules, f"Pack {pp.name} referencia {mref} inexistent"
print(f"   ✓ {len(pack_paths)} Packs vàlids i referencialment íntegres")

chart_dirs = sorted([d for d in (root / "dev/charts").iterdir() if d.is_dir()])
assert len(chart_dirs) == 16, f"Esperats 16 Helm charts, trobats {len(chart_dirs)}"
for cd in chart_dirs:
    assert (cd / "Chart.yaml").is_file()
    assert (cd / "values.yaml").is_file()
    for tpl in ("deployment.yaml", "service.yaml", "ingress.yaml", "pvc.yaml", "networkpolicy.yaml"):
        assert (cd / "templates" / tpl).is_file(), f"Falta {cd.name}/templates/{tpl}"
print(f"   ✓ {len(chart_dirs)} Helm charts complets verificats")
PY

echo "==> [2/8] Executant cargo test --workspace..."
(cd "$ROOT_DIR" && cargo test --workspace)

echo "==> [3/8] Validant perfils Bitxu OS (controller + node + bitxu-vps)..."
"$ROOT_DIR/os/scripts/build-images.sh" --dry-run

echo "==> [4/8] Executant simulador Orange Pi 4 Pro 4GB + Raspberry Pi 4B 4GB + Log SHA-256..."
(cd "$ROOT_DIR" && cargo run -p bitxu-sim -- --once)

echo "==> [5/8] Validant configuracions Docker Compose (Nivell 2 i Nivell 3)..."
docker compose -f "$ROOT_DIR/dev/docker-compose.yml" config -q
docker compose -f "$ROOT_DIR/dev/docker-compose.k3s.yml" config -q
echo "   ✓ Compose manifests vàlids"

echo "==> [6/8] Validant web pública bitxu.com, manifests k8s/web i deploy-web.sh (sense CDNs externs, CA/ES/EN)..."
python3 - "$ROOT_DIR" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
web = root / "web"
for f in ("index.html", "styles.css", "catalog-data.js", "app.js", "Dockerfile", "nginx.conf"):
    assert (web / f).is_file(), f"Falta web/{f}"
html = (web / "index.html").read_text()
assert "https://" not in html and "http://" not in html, "web/index.html no pot carregar recursos externs"
app_js = (web / "app.js").read_text()
for lang in ("ca:", "es:", "en:"):
    assert lang in app_js, f"Falta idioma {lang} a web/app.js"
for k8s_f in ("k8s/web/01-deployment-service.yaml", "k8s/web/02-ingress.yaml"):
    assert (root / k8s_f).is_file(), f"Falta {k8s_f}"
ing = (root / "k8s/web/02-ingress.yaml").read_text()
assert "host: bitxu.com" in ing and "host: www.bitxu.com" in ing and "letsencrypt-prod" in ing
print("   ✓ web/ i k8s/web/ verificats (CA/ES/EN, zero CDNs)")
for f in ("package.json", "app.json", "eas.json", "src/App.tsx"):
    assert (root / "apps/mobile" / f).is_file(), f"Falta apps/mobile/{f}"
print("   ✓ apps/mobile/ i eas.json presents")
PY
"$ROOT_DIR/deploy-web.sh" --dry-run
"$ROOT_DIR/deploy-anywhere.sh" --dry-run

echo "==> [7/8] Validant GLOSSARY.md, MANIFESTO.md i enllaços interns Markdown..."
python3 - "$ROOT_DIR" <<'PY'
import re, sys
from pathlib import Path

root = Path(sys.argv[1])
jargon = [
    "kubernetes", "k3s", "rust", "postgresql", "wireguard", "helm",
    "docker", "json", "http", "oidc", "ldap", "vps", "traefik"
]
for doc in ("GLOSSARY.md", "MANIFESTO.md"):
    text = (root / doc).read_text().lower()
    for term in jargon:
        assert not re.search(rf"\b{re.escape(term)}\b", text), f"Argot tècnic '{term}' trobat a {doc}"

md_files = list(root.glob("*.md")) + list((root / "docs").rglob("*.md")) + list((root / "os").rglob("*.md"))
checked_links = 0
for md in md_files:
    txt = md.read_text()
    for target in re.findall(r"\]\(([^)]+)\)", txt):
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        clean = target.split("#")[0]
        if not clean:
            continue
        resolved = (md.parent / clean).resolve()
        assert resolved.exists(), f"Enllaç trencat a {md}: {target}"
        checked_links += 1
print(f"   ✓ GLOSSARY/MANIFESTO nets d'argot tècnic; {checked_links} enllaços interns vàlids")
PY

if [[ "$WITH_DOCKER" -eq 1 ]]; then
  echo "==> [8/8] Arrencant i verificant serveis Nivell 2 (CoreDNS, LLDAP, mock-module-repo)..."
  cleanup() {
    docker compose -f "$ROOT_DIR/dev/docker-compose.yml" down -v >/dev/null 2>&1 || true
  }
  trap cleanup EXIT

  docker compose -f "$ROOT_DIR/dev/docker-compose.yml" up -d

  for i in $(seq 1 30); do
    if dig @127.0.0.1 -p 1053 admin.bitxu.home +short 2>/dev/null | grep -qx "127.0.0.1" \
      && curl -fsS http://127.0.0.1:18090/hello-bitxu/index.json >/dev/null 2>&1 \
      && curl -fsS http://127.0.0.1:17170/ >/dev/null 2>&1; then
      break
    fi
    if [[ "$i" -eq 30 ]]; then
      echo "Error: els serveis Nivell 2 no han respost a temps" >&2
      docker compose -f "$ROOT_DIR/dev/docker-compose.yml" logs --tail=30 >&2
      exit 1
    fi
    sleep 1
  done

  DNS_OUT="$(dig @127.0.0.1 -p 1053 admin.bitxu.home +short)"
  echo "   ✓ CoreDNS admin.bitxu.home -> $DNS_OUT"
  curl -fsS http://127.0.0.1:18090/hello-bitxu/index.json >/dev/null && echo "   ✓ Mock Module Repo accessible a :18090"
  curl -fsS http://127.0.0.1:17170/ >/dev/null && echo "   ✓ LLDAP UI accessible a :17170"
else
  echo "==> [8/8] Omesa l'arrencada Docker (executa amb --with-docker per aixecar Nivell 2)"
fi

echo "✅ Smoke test de Bitxu completat!"
