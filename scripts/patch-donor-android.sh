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

CORE_PATCH="$ROOT/patches/donor-core-gaps.patch"
if [ -f "$CORE_PATCH" ]; then
  echo "applying v2.4.3 core-gap patch"
  if git -C "$DONOR" apply --check "$CORE_PATCH" 2>/dev/null; then
    git -C "$DONOR" apply "$CORE_PATCH"
  elif git -C "$DONOR" apply --reverse --check "$CORE_PATCH" 2>/dev/null; then
    echo "core-gap patch already applied"
  else
    echo "core-gap patch does not apply to $DONOR" >&2
    exit 1
  fi
fi

EXP_PATCH="$ROOT/patches/donor-experimental.patch"
if [ -f "$EXP_PATCH" ]; then
  echo "applying v2.4.3 experimental coverage patch"
  if git -C "$DONOR" apply --check "$EXP_PATCH" 2>/dev/null; then
    git -C "$DONOR" apply "$EXP_PATCH"
  elif git -C "$DONOR" apply --reverse --check "$EXP_PATCH" 2>/dev/null; then
    echo "experimental patch already applied"
  else
    echo "experimental patch does not apply to $DONOR" >&2
    exit 1
  fi
fi

SIZE_PATCH="$ROOT/patches/donor-size-opt.patch"
if [ -f "$SIZE_PATCH" ]; then
  echo "applying size/RAM optimization patch"
  if git -C "$DONOR" apply --check "$SIZE_PATCH" 2>/dev/null; then
    git -C "$DONOR" apply "$SIZE_PATCH"
  elif git -C "$DONOR" apply --reverse --check "$SIZE_PATCH" 2>/dev/null; then
    echo "size patch already applied"
  else
    echo "size patch does not apply to $DONOR" >&2
    exit 1
  fi
fi

JS_PATCH="$ROOT/patches/donor-js-plugin.patch"
if [ -f "$JS_PATCH" ]; then
  echo "applying embedded JS plugin ABI patch"
  if git -C "$DONOR" apply --check "$JS_PATCH" 2>/dev/null; then
    git -C "$DONOR" apply "$JS_PATCH"
  elif git -C "$DONOR" apply --reverse --check "$JS_PATCH" 2>/dev/null; then
    echo "js plugin patch already applied"
  else
    echo "js plugin patch does not apply to $DONOR" >&2
    exit 1
  fi
fi

# The embedded models.dev snapshot is version data, not code: refresh it from
# the frozen upstream tag so /api/model and /api/provider match the oracle.
if [ -f "$ROOT/scripts/fetch-models-snapshot.sh" ]; then
  "$ROOT/scripts/fetch-models-snapshot.sh" "$DONOR" "${OPENCODE_VERSION:-2.4.3}"
fi
