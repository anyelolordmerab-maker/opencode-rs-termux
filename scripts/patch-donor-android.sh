#!/usr/bin/env bash
# Prepare the pinned donor checkout for Android/bionic.
#
# Source of truth: `overlays/` (committed Rust files). This script only
# applies those overlays plus the two things that are not plain files:
# the vendored Android `termios` crate and the models.dev snapshot.
set -euo pipefail

DONOR="${1:-vendor/eternal130}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

test -f "$DONOR/Cargo.toml" || { echo "not a donor tree: $DONOR" >&2; exit 1; }

"$ROOT/scripts/apply-overlays.sh" "$DONOR"

rm -rf "$DONOR/termios-android"
cp -r "$ROOT/patches/termios-android" "$DONOR/termios-android"

python3 - "$DONOR/Cargo.toml" <<'PY'
import pathlib
import sys

p = pathlib.Path(sys.argv[1])
s = p.read_text()
line = 'termios = { path = "termios-android" }\n'
if line not in s:
    marker = '[patch.crates-io]\n'
    if marker not in s:
        raise SystemExit('missing [patch.crates-io] in donor Cargo.toml')
    s = s.replace(marker, marker + line, 1)
    p.write_text(s)
print('patched termios for android')
PY

if [ -f "$ROOT/scripts/fetch-models-snapshot.sh" ]; then
  "$ROOT/scripts/fetch-models-snapshot.sh" "$DONOR" "${OPENCODE_VERSION:-2.4.3}"
fi
