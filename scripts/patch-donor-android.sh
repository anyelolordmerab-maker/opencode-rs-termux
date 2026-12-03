#!/usr/bin/env bash
# Apply the minimal Android/bionic compatibility patches to the fetched donor.
set -euo pipefail

DONOR="${1:-vendor/eternal130}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

test -f "$DONOR/Cargo.toml"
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
