#!/usr/bin/env bash
# Lista TODOS los archivos de anomalyco/opencode en un tag (por defecto v2.4.3).
# Ejecutar en CI (GitHub Actions) o en un PC, NO en el teléfono. Necesita `gh` autenticado o GITHUB_TOKEN.
set -euo pipefail
TAG="${1:-v2.4.3}"
OUT="${2:-reports/translation/${TAG#v}/upstream-tree.txt}"
mkdir -p "$(dirname "$OUT")"
# La API devuelve el árbol completo en una llamada (si `truncated` es true, usar git clone --filter=blob:none).
gh api "repos/anomalyco/opencode/git/trees/${TAG}?recursive=1" \
  --jq '.tree[] | select(.type=="blob") | .path' | sort > "$OUT"
echo "archivos: $(wc -l < "$OUT")  ->  $OUT"
TRUNC=$(gh api "repos/anomalyco/opencode/git/trees/${TAG}?recursive=1" --jq '.truncated')
[ "$TRUNC" = "false" ] || { echo "ATENCIÓN: árbol truncado; usa: git clone --depth 1 --filter=blob:none --branch ${TAG} https://github.com/anomalyco/opencode.git && git ls-files"; exit 2; }
