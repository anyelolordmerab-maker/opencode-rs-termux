#!/usr/bin/env bash
# Fetch the pinned Eternal130/OpenCode-Rust donor into vendor/eternal130.
#
# The donor is MIT-licensed (see THIRD_PARTY.md).  It is fetched at a pinned
# commit instead of being committed here, so this repository stays small while
# still being reproducible: the commit hash is the source of truth.
set -euo pipefail

REF="${ETERNAL130_REF:-cf5d0754c359660e43cc2036bed41fc8ced8066b}"
DEST="${1:-vendor/eternal130}"
REPO="${ETERNAL130_REPO:-https://github.com/Eternal130/OpenCode-Rust.git}"

if [ -d "$DEST/.git" ]; then
  HAVE="$(git -C "$DEST" rev-parse HEAD 2>/dev/null || true)"
  if [ "$HAVE" = "$REF" ]; then
    echo "donor already at $REF"
    exit 0
  fi
fi

rm -rf "$DEST"
mkdir -p "$(dirname "$DEST")"
git init -q "$DEST"
git -C "$DEST" remote add origin "$REPO"
git -C "$DEST" fetch --depth 1 origin "$REF"
git -C "$DEST" checkout -q --detach FETCH_HEAD
test "$(git -C "$DEST" rev-parse HEAD)" = "$REF"
echo "donor ready at $REF in $DEST"
