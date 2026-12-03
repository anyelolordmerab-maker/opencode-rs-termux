#!/usr/bin/env bash
# Verify that the produced artifact is a single native aarch64-bionic ELF.
set -euo pipefail

BIN="${1:?usage: $0 <opencode-rust-android>}"
test -f "$BIN"

echo "== file"
file "$BIN"

if ! file "$BIN" | grep -q 'ARM aarch64'; then
  echo "FAIL: not an aarch64 ELF" >&2
  exit 1
fi

echo "== NEEDED"
NEEDED="$(readelf -d "$BIN" | awk -F'[][]' '/NEEDED/ {print $2}')"
printf '%s\n' "$NEEDED"

# Bionic system libraries are allowed.  Anything else means a loose .so would
# be required at runtime, which violates the single-ELF requirement.
ALLOWED='^(libc|libm|libdl|liblog|libandroid|libOpenSLES|libz|libunwind|libstdc\+\+|libc\+\+_shared|libclang_rt\.builtins)\.so'
bad=0
while IFS= read -r lib; do
  [ -z "$lib" ] && continue
  if ! printf '%s\n' "$lib" | grep -Eq "$ALLOWED"; then
    echo "FAIL: non-system dependency: $lib" >&2
    bad=1
  fi
done <<< "$NEEDED"
if [ "$bad" -ne 0 ]; then
  exit 1
fi

echo "== sibling shared objects"
if find "$(dirname "$BIN")" -maxdepth 1 -name '*.so' -print -quit | grep -q .; then
  echo "FAIL: loose .so next to the binary" >&2
  find "$(dirname "$BIN")" -maxdepth 1 -name '*.so'
  exit 1
fi

echo "OK: single aarch64-bionic ELF"
