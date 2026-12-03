#!/usr/bin/env bash
# Replace the donor's embedded models.dev snapshot with the one pinned by the
# frozen OpenCode version. The snapshot drives `GET /api/model` and
# `GET /api/provider`, so shipping 2.4.3's snapshot is what makes the Rust
# server expose the same catalog as the official 2.4.3 binary.
#
# Usage: scripts/fetch-models-snapshot.sh <donor-dir> [version]
set -euo pipefail

DONOR="${1:?usage: fetch-models-snapshot.sh <donor-dir> [version]}"
VERSION="${2:-2.4.3}"

# sha256 of packages/core/src/models-dev/snapshot.txt at tag v2.4.3
SNAPSHOT_SHA256="84218d33aacf0f589e872e5854b55f2b27b7a9da71bc7b1ff3bc64023f5f612f"
URL="https://raw.githubusercontent.com/anomalyco/opencode/v${VERSION}/packages/core/src/models-dev/snapshot.txt"
DEST="$DONOR/crates/oc-core/src/provider_catalog/models-dev-snapshot.txt"

test -d "$DONOR/crates/oc-core/src/provider_catalog" || {
  echo "not an opencode-rust donor tree: $DONOR" >&2
  exit 1
}

tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT

ok=0
for attempt in 1 2 3 4 5; do
  if curl -fsSL --retry 3 --connect-timeout 20 -o "$tmp" "$URL"; then
    ok=1
    break
  fi
  echo "snapshot download failed (attempt $attempt)" >&2
  sleep $((attempt * 5))
done
test "$ok" -eq 1 || { echo "could not download $URL" >&2; exit 1; }

actual="$(sha256sum "$tmp" | awk '{print $1}')"
if [ "$actual" != "$SNAPSHOT_SHA256" ]; then
  echo "snapshot checksum mismatch" >&2
  echo "  expected $SNAPSHOT_SHA256" >&2
  echo "  actual   $actual" >&2
  exit 1
fi

install -m 0644 "$tmp" "$DEST"
echo "models.dev snapshot ${VERSION}: $(wc -c < "$DEST") bytes, sha256 ${actual}"
