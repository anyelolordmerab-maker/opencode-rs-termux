#!/usr/bin/env bash
# Verify that the committed overlays reproduce a complete donor tree.
#
# The source of truth is `overlays/`; `patches/*.patch` are review artifacts.
# This guard runs on a pristine checkout so a missing or partial overlay fails
# before any build.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DONOR="${DONOR_DIR:-vendor/eternal130}"
REF="${ETERNAL130_REF:-cf5d0754c359660e43cc2036bed41fc8ced8066b}"

[ -d "$DONOR" ] || { echo "donor not found at $DONOR" >&2; exit 1; }
[ -d "$ROOT/overlays" ] || { echo "missing overlays/" >&2; exit 1; }

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

git -C "$DONOR" archive "$REF" | tar -x -C "$TMP"
"$ROOT/scripts/apply-overlays.sh" "$TMP"

for required in \
  "$TMP/crates/oc-server/src/handlers/experimental.rs" \
  "$TMP/crates/oc-server/src/handlers/space.rs" \
  "$TMP/crates/oc-server/src/handlers/push.rs" \
  "$TMP/crates/oc-js-plugin/src/lib.rs" \
  "$TMP/crates/oc-js-plugin/Cargo.toml" \
  "$TMP/crates/oc-plugin-host/src/lib.rs"; do
  [ -f "$required" ] || { echo "missing after overlays: $required" >&2; exit 1; }
done

# Every overlay file must exist in the donor tree (typos and stale paths).
while IFS= read -r -d '' file; do
  rel="${file#"$ROOT/overlays/"}"
  [ -f "$TMP/$rel" ] || { echo "overlay target missing: $rel" >&2; exit 1; }
done < <(find "$ROOT/overlays" -type f -print0)

echo "overlay chain verified ($(find "$ROOT/overlays" -type f | wc -l) files)"
