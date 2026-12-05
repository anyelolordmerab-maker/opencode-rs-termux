#!/usr/bin/env bash
# Freeze one upstream OpenCode version into a reproducible lock file.
#
# Usage:
#   scripts/freeze-version.sh 2.4.3
#   scripts/freeze-version.sh 2.5.0 --ref v2.5.0 --base 2.4.3 \
#     --donor-ref <commit> --artifact-run <run-id> \
#     --artifact-name <name> --artifact-bytes <n>
#
# It records the upstream commit, the canonical OpenAPI contract, its SHA-256,
# the donor commit, and (optionally) the Android artifact identity.  The lock
# is the source of truth for every later translation run.
set -euo pipefail

case "${1:-}" in -h|--help) sed -n '1,20p' "$0"; exit 0 ;; esac

VERSION="${1:?usage: $0 <version> [options]}"
shift || true

REPO="${OPENCODE_REPO:-anomalyco/opencode}"
REF="v${VERSION}"
BASE=""
DONOR_REPO="${DONOR_REPO:-Eternal130/OpenCode-Rust}"
DONOR_REF="${DONOR_REF:-cf5d0754c359660e43cc2036bed41fc8ced8066b}"
UPSTREAM="$PWD/upstream/$VERSION"
NO_CLONE=0
FORCE=0
ARTIFACT_RUN=""
ARTIFACT_NAME=""
ARTIFACT_BYTES=""

while [ $# -gt 0 ]; do
  case "$1" in
    --ref) REF="$2"; shift 2 ;;
    --base) BASE="$2"; shift 2 ;;
    --repo) REPO="$2"; shift 2 ;;
    --donor-repo) DONOR_REPO="$2"; shift 2 ;;
    --donor-ref) DONOR_REF="$2"; shift 2 ;;
    --upstream-dir) UPSTREAM="$2"; shift 2 ;;
    --no-clone) NO_CLONE=1; shift ;;
    --force) FORCE=1; shift ;;
    --artifact-run) ARTIFACT_RUN="$2"; shift 2 ;;
    --artifact-name) ARTIFACT_NAME="$2"; shift 2 ;;
    --artifact-bytes) ARTIFACT_BYTES="$2"; shift 2 ;;
    -h|--help) sed -n '1,20p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="$ROOT/contracts/$VERSION.json"
CONTRACT_REL="contracts/$VERSION.json"
LOCK="$ROOT/versions/$VERSION.lock.json"
LOCK_REL="versions/$VERSION.lock.json"
mkdir -p "$ROOT/contracts" "$ROOT/versions"

if [ -f "$LOCK" ] && [ "$FORCE" = "0" ]; then
  echo "== already frozen: $LOCK_REL"
  python3 "$ROOT/scripts/verify-freeze.py" "$VERSION"
  exit 0
fi

if [ ! -d "$UPSTREAM/.git" ] && [ "$NO_CLONE" = "0" ]; then
  echo "== clone $REPO @ $REF"
  rm -rf "$UPSTREAM"
  mkdir -p "$(dirname "$UPSTREAM")"
  if ! git clone --depth 1 --branch "$REF" "https://github.com/$REPO.git" "$UPSTREAM"; then
    echo "tag $REF not found; retrying with $VERSION" >&2
    git clone --depth 1 --branch "$VERSION" "https://github.com/$REPO.git" "$UPSTREAM"
  fi
fi

if [ ! -d "$UPSTREAM" ]; then
  echo "error: upstream checkout missing: $UPSTREAM" >&2
  echo "run without --no-clone or pass --upstream-dir" >&2
  exit 1
fi

COMMIT="$(git -C "$UPSTREAM" rev-parse HEAD)"
echo "== upstream commit $COMMIT"

echo "== contract"
if ! python3 "$ROOT/scripts/contract-extract.py" "$UPSTREAM" \
  --version "$VERSION" --prefer openapi --deterministic -o "$CONTRACT"; then
  echo "OpenAPI not found; falling back to auto detection" >&2
  python3 "$ROOT/scripts/contract-extract.py" "$UPSTREAM" \
    --version "$VERSION" --prefer auto --deterministic -o "$CONTRACT"
fi
CONTRACT_SHA="$(sha256sum "$CONTRACT" | awk '{print $1}')"
read -r TOTAL CORE EXP < <(python3 - "$CONTRACT" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
print(d["count"], d["core"], d["experimental"])
PY
)

DONOR_COMMIT="$DONOR_REF"
if [ -d "$ROOT/community/eternal/.git" ]; then
  DONOR_COMMIT="$(git -C "$ROOT/community/eternal" rev-parse HEAD)"
fi

python3 - "$LOCK" "$VERSION" "$REPO" "$REF" "$COMMIT" "$CONTRACT_REL" "$CONTRACT_SHA" \
  "$TOTAL" "$CORE" "$EXP" "$DONOR_REPO" "$DONOR_COMMIT" "$BASE" \
  "$ARTIFACT_RUN" "$ARTIFACT_NAME" "$ARTIFACT_BYTES" <<'PY'
import json, sys, datetime
(lock, version, repo, ref, commit, contract, contract_sha, total, core,
 experimental, donor_repo, donor_commit, base, run, name, size) = sys.argv[1:]
data = {
    "version": version,
    "frozen_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "upstream": {
        "repo": repo,
        "tag": ref,
        "commit": commit,
    },
    "contract": {
        "path": contract,
        "sha256": contract_sha,
        "operations": int(total),
        "core": int(core),
        "experimental": int(experimental),
        "source": "reference/protocol/openapi.json (upstream tag)",
    },
    "upstream_rust_client": {
        "path": "packages/cli-rs",
        "role": "Rust CLI + TUI client of the TypeScript server",
    },
    "donor": {
        "repo": donor_repo,
        "commit": donor_commit,
        "license": "MIT",
        "role": "Rust server/core/AI/PTY/CLI/TUI accelerator",
    },
    "base": base or None,
    "android_artifact": {
        "run": run or None,
        "name": name or None,
        "bytes": int(size) if size else None,
        "downloaded": False,
    },
}
with open(lock, "w", encoding="utf-8") as fh:
    json.dump(data, fh, indent=2, sort_keys=False)
    fh.write("\n")
print(lock)
PY

echo "== frozen"
echo "contract: $CONTRACT ($TOTAL ops: $CORE core, $EXP experimental)"
echo "sha256:   $CONTRACT_SHA"
echo "lock:     $LOCK_REL"
