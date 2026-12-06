#!/usr/bin/env bash
# Apply the committed Rust source overlays to a pristine donor checkout.
#
# `overlays/` mirrors the donor tree and is the single source of truth for
# every Rust change we ship. Copying is idempotent and cannot conflict, which
# removes the "patch generated from the wrong base" failure mode.
set -euo pipefail

DONOR="${1:-vendor/eternal130}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

test -f "$DONOR/Cargo.toml" || { echo "not a donor tree: $DONOR" >&2; exit 1; }
test -d "$ROOT/overlays" || { echo "missing overlays/" >&2; exit 1; }

tar -C "$ROOT/overlays" -cf - . | tar -C "$DONOR" -xf -

for required in \
  "$DONOR/crates/oc-server/src/handlers/experimental.rs" \
  "$DONOR/crates/oc-server/src/handlers/space.rs" \
  "$DONOR/crates/oc-server/src/handlers/push.rs" \
  "$DONOR/crates/oc-js-plugin/src/lib.rs" \
  "$DONOR/crates/oc-plugin-host/src/lib.rs"; do
  [ -f "$required" ] || { echo "overlay missing: $required" >&2; exit 1; }
done

grep -q 'pub mod space;' "$DONOR/crates/oc-server/src/handlers/mod.rs" || {
  echo "space module not wired in mod.rs" >&2
  exit 1
}
grep -q 'oc-js-plugin' "$DONOR/Cargo.toml" || {
  echo "oc-js-plugin not wired in Cargo.toml" >&2
  exit 1
}

echo "overlays applied to $DONOR"

OPENAPI_COUNT="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["count"])' "$ROOT/contracts/2.4.3.json")"
rm -f "$DONOR/crates/oc-server/tests/plugins_production.rs"  # TUI legado: el binario final usa cli-rs
python3 "$ROOT/scripts/patch-gix-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-no-bun.py" "$DONOR"
python3 "$ROOT/scripts/patch-tool-alias-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-vcs-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-skill-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-pty-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-project-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-git2-pure.py" "$DONOR"
python3 "$ROOT/scripts/patch-websearch-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-migrations-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/port-schema-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-params-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/patch-media-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/fix-generated-client.py" "$DONOR"
python3 "$ROOT/scripts/patch-openapi-gen-2.4.3.py" "$DONOR"
python3 "$ROOT/scripts/pin-openapi-2.4.3.py" "$DONOR" "$OPENAPI_COUNT"
