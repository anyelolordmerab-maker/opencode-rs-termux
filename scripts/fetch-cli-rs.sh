#!/usr/bin/env bash
# Fetch the upstream Rust CLI/TUI client for a pinned OpenCode version.
# This is the canonical CLI/TUI base that should replace the donor's v2.0.24
# client in the final Termux ELF.
#
# Usage: scripts/fetch-cli-rs.sh 2.4.3 [out-dir]
set -euo pipefail

VERSION="${1:?usage: $0 <version> [out-dir]}"
# Accept both `2.4.3` and `v2.4.3`; the tag is always `v<version>`.
VERSION="${VERSION#v}"
OUT="${2:-$PWD/vendor/cli-rs-$VERSION}"
REPO="${OPENCODE_REPO:-anomalyco/opencode}"
REF="${OPENCODE_REF:-v$VERSION}"

if [ -d "$OUT/.git" ]; then
  echo "already fetched: $OUT"
  git -C "$OUT" rev-parse HEAD
  exit 0
fi

echo "== sparse clone $REPO @ $REF -> $OUT"
mkdir -p "$(dirname "$OUT")"
git clone --filter=blob:none --no-checkout --depth 1 --branch "$REF" \
  "https://github.com/$REPO.git" "$OUT"
git -C "$OUT" sparse-checkout set --no-cone \
  /packages/cli-rs/ \
  /packages/process-daemon/ \
  /packages/protocol/ \
  /packages/schema/ \
  /packages/ui/ \
  /packages/core/src/ \
  /packages/opencode/
git -C "$OUT" checkout
git -C "$OUT" rev-parse HEAD

echo "== Rust crates in packages/cli-rs"
find "$OUT/packages/cli-rs/crates" -maxdepth 1 -mindepth 1 -type d -printf '%f\n' | sort
echo "== done"
