#!/usr/bin/env bash
# Smoke-test the isolated native opencode-rust ELF on Termux.
set -euo pipefail

DEST="${1:-$HOME/opencode-rust-final}"
BIN="$DEST/bin/opencode-rust-wrapper"
PORT="${PORT:-4100}"
PASS="termux-smoke-$$"
LOG="$DEST/logs/smoke-$(date +%s).log"

test -x "$BIN"
echo "== version"
"$BIN" --version

echo "== serve"
OPENCODE_PASSWORD="$PASS" "$BIN" serve --hostname 127.0.0.1 --port "$PORT" >"$LOG" 2>&1 &
PID=$!
cleanup() {
  kill "$PID" 2>/dev/null || true
  wait "$PID" 2>/dev/null || true
}
trap cleanup EXIT

for _ in $(seq 1 60); do
  if curl -fsS -u "opencode:$PASS" "http://127.0.0.1:$PORT/api/info" >/dev/null 2>&1; then
    break
  fi
  sleep 1
done

echo "== /api/info"
curl -fsS -u "opencode:$PASS" "http://127.0.0.1:$PORT/api/info" | head -c 2000
echo
echo "== /api/session"
curl -fsS -u "opencode:$PASS" "http://127.0.0.1:$PORT/api/session" | head -c 2000
echo

echo "== v2.4.3 core-gap endpoints"
code() { curl -s -o /dev/null -w '%{http_code}' -u "opencode:$PASS" "$@"; }
echo "plugin/gui missing -> $(code "http://127.0.0.1:$PORT/api/plugin/gui?id=missing")"
echo "permission/saved patch missing -> $(code -X PATCH -H 'content-type: application/json' -d '{}' "http://127.0.0.1:$PORT/api/permission/saved/missing")"
echo "debug/heap-dump -> $(code -X POST "http://127.0.0.1:$PORT/api/debug/heap-dump?directory=$DEST/logs")"
echo "integration connect/external missing -> $(code -X POST -H 'content-type: application/json' -d '{"methodID":"missing"}' "http://127.0.0.1:$PORT/api/integration/missing/connect/external")"

echo "== create/delete session"
SID="$(curl -fsS -u "opencode:$PASS" -H 'content-type: application/json' \
  -d '{"title":"termux-smoke"}' "http://127.0.0.1:$PORT/api/session" \
  | python3 -c 'import json,sys; print(json.load(sys.stdin).get("id",""))')"
if [ -n "$SID" ]; then
  echo "created $SID"
  curl -fsS -u "opencode:$PASS" -X DELETE "http://127.0.0.1:$PORT/api/session/$SID" >/dev/null
  echo "deleted $SID"
fi

echo "== log tail"
tail -20 "$LOG"
echo "OK"
