#!/usr/bin/env bash
# Verify that every patch applies, in order, to a pristine donor checkout.
#
# This is the guard against "the patch only contained the last delta" and
# against silent conflicts: it runs before every preflight and every build.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DONOR="${DONOR_DIR:-vendor/eternal130}"
REF="${ETERNAL130_REF:-cf5d0754c359660e43cc2036bed41fc8ced8066b}"

if [ ! -d "$DONOR" ]; then
  echo "donor not found at $DONOR" >&2
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

git -C "$DONOR" archive "$REF" | tar -x -C "$TMP"

for patch in donor-core-gaps donor-experimental donor-size-opt donor-js-plugin; do
  file="$ROOT/patches/$patch.patch"
  [ -f "$file" ] || { echo "missing patch: $file" >&2; exit 1; }
  if ! git -C "$TMP" apply --check "$file"; then
    echo "patch does not apply: $patch" >&2
    exit 1
  fi
  git -C "$TMP" apply "$file"
  echo "ok $patch"
done

# New files must exist after the chain, otherwise the patch lost content.
for required in \
  "$TMP/crates/oc-server/src/handlers/experimental.rs" \
  "$TMP/crates/oc-server/src/handlers/space.rs" \
  "$TMP/crates/oc-js-plugin/src/lib.rs"; do
  [ -f "$required" ] || { echo "missing after patching: $required" >&2; exit 1; }
done

grep -q 'pub mod space;' "$TMP/crates/oc-server/src/handlers/mod.rs" || {
  echo "space module not wired" >&2
  exit 1
}

echo "patch chain verified"
