#!/usr/bin/env bash
# Bootstrap the reproducible translation of a new OpenCode version to Rust.
#
# Usage:
#   scripts/translate-version.sh 2.5.0
#   scripts/translate-version.sh 2.5.0 --ref v2.5.0 --base 2.4.3 --bootstrap
#
# It performs the deterministic, no-LLM part of the pipeline:
#   1. clone the upstream tag
#   2. extract its HTTP contract
#   3. diff it against the previous version
#   4. run rust-anything analyze + map
#   5. write reports/translation/<version>/PLAN.md with the exact next commands
#
# The per-unit port is deliberately explicit: run `rust-anything go` for each
# unit listed in the generated plan, then wire/replay/shadow/lift.  This keeps
# every step auditable and repeatable instead of hiding it in one opaque agent.
set -euo pipefail

VERSION="${1:?usage: $0 <version> [--ref REF] [--base VERSION] [--bootstrap]}"
shift || true
REF="v${VERSION}"
BASE="2.4.3"
BOOTSTRAP=0

while [ $# -gt 0 ]; do
  case "$1" in
    --ref) REF="$2"; shift 2 ;;
    --base) BASE="$2"; shift 2 ;;
    --bootstrap) BOOTSTRAP=1; shift ;;
    -h|--help) sed -n '1,24p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UPSTREAM="$ROOT/upstream/$VERSION"
REPORTS="$ROOT/reports/translation/$VERSION"
CONTRACT="$ROOT/contracts/$VERSION.json"
BASE_CONTRACT="$ROOT/contracts/$BASE.json"
CLI_ENTRY="$UPSTREAM/packages/cli/src/index.ts"
CLI_RS="$UPSTREAM/packages/cli-rs"
RA="${RUST_ANYTHING:-rust-anything}"

mkdir -p "$REPORTS" "$ROOT/contracts"

if [ ! -d "$UPSTREAM/.git" ]; then
  echo "== clone $REF"
  rm -rf "$UPSTREAM"
  mkdir -p "$(dirname "$UPSTREAM")"
  if ! git clone --depth 1 --branch "$REF" https://github.com/anomalyco/opencode.git "$UPSTREAM"; then
    echo "tag $REF not found; retrying with $VERSION" >&2
    git clone --depth 1 --branch "$VERSION" https://github.com/anomalyco/opencode.git "$UPSTREAM"
  fi
else
  echo "== reuse $UPSTREAM"
fi

echo "== contract"
if ! python3 "$ROOT/scripts/contract-extract.py" "$UPSTREAM" \
  --version "$VERSION" --prefer openapi -o "$CONTRACT"; then
  echo "OpenAPI not found; falling back to auto detection" >&2
  python3 "$ROOT/scripts/contract-extract.py" "$UPSTREAM" \
    --version "$VERSION" --prefer auto -o "$CONTRACT"
fi

echo "== freeze lock"
"$ROOT/scripts/freeze-version.sh" "$VERSION" --no-clone \
  --upstream-dir "$UPSTREAM" --base "$BASE" || true
python3 "$ROOT/scripts/verify-freeze.py" "$VERSION"

if [ -f "$CLI_RS" ]; then
  echo "== upstream Rust client detected: packages/cli-rs (CLI + TUI)"
fi

if [ -f "$BASE_CONTRACT" ]; then
  echo "== diff against $BASE"
  python3 "$ROOT/scripts/contract-diff.py" "$BASE_CONTRACT" "$CONTRACT" \
    --json-out "$REPORTS/contract-diff.json" \
    --md-out "$REPORTS/contract-diff.md" || true
else
  echo "warning: $BASE_CONTRACT missing; skipping diff" >&2
fi

echo "== rust-anything analyze"
"$RA" analyze "$UPSTREAM" --whole-app --json -o "$REPORTS/analyze.json"

echo "== rust-anything map"
"$RA" map "$UPSTREAM" --write

if [ "$BOOTSTRAP" = "1" ]; then
  echo "== rust-anything app record (CLI)"
  "$RA" app record "$UPSTREAM" -- bun "$CLI_ENTRY" || true
  echo "== rust-anything app record (HTTP)"
  "$RA" app record --http --port 4099 "$UPSTREAM" -- \
    bun "$CLI_ENTRY" serve --port '{port}' || true
  echo "== rust-anything app front-door"
  "$RA" app front-door "$UPSTREAM" --json > "$REPORTS/front-door.json" || true
fi

cat > "$REPORTS/PLAN.md" <<EOF
# Translation plan for OpenCode $VERSION

Base contract: \`contracts/$BASE.json\`
New contract:  \`contracts/$VERSION.json\`
Upstream:      \`upstream/$VERSION\` (\`$REF\`)

## 1. Contract and frozen lock

\`\`\`
python3 scripts/contract-extract.py upstream/$VERSION --version $VERSION --prefer openapi -o contracts/$VERSION.json
python3 scripts/contract-diff.py contracts/$BASE.json contracts/$VERSION.json \\
  --json-out reports/translation/$VERSION/contract-diff.json \\
  --md-out  reports/translation/$VERSION/contract-diff.md
\`\`\`

The canonical contract is the upstream OpenAPI, not a hand-written Rust table.
The lock is \`versions/$VERSION.lock.json\`: upstream commit, contract SHA-256,
counts, donor commit and artifact identity.

Port every **added** endpoint first.  Keep removed endpoints as compatibility
aliases until the old clients are gone.

## 2. Upstream Rust client

OpenCode ships \`packages/cli-rs\` since 2.4.x: a Rust CLI + TUI
(\`opencode-native\`) that is a client of the TypeScript server.  It is newer
than the donor's v2.0.24 client and must be the base for the CLI/TUI layers.

\`\`\`
cd upstream/$VERSION/packages/cli-rs
bun run cargo build --release --bin opencode-native
\`\`\`

The donor remains the base for the Rust **server/core/AI/PTY** layers.  Do not
port the donor TUI/CLI over the upstream \`cli-rs\` unless \`cli-rs\` lacks a
specific command or screen.

## 3. Whole-app shape

\`\`\`
rust-anything analyze upstream/$VERSION --whole-app --json -o reports/translation/$VERSION/analyze.json
rust-anything map upstream/$VERSION --write
\`\`\`

The map is \`upstream/$VERSION/rust/PORT_MAP.md\`.  Every row is a unit.

## 4. Front door and recordings

Use absolute paths: \`rust-anything\` changes directory, so a relative
\`upstream/...\` path breaks.  The 2.4.x CLI entrypoint is
\`packages/cli/src/index.ts\` (not \`packages/opencode\`).

\`\`\`
ROOT="\$(pwd)"
CLI="\$ROOT/upstream/$VERSION/packages/cli/src/index.ts"
rust-anything app record "\$ROOT/upstream/$VERSION" -- bun "\$CLI"
rust-anything app record --http --port 4099 "\$ROOT/upstream/$VERSION" -- \\
  bun "\$CLI" serve --port '{port}'
rust-anything app front-door "\$ROOT/upstream/$VERSION"
\`\`\`

## 5. Per-unit loop (repeat for every row in PORT_MAP.md)

\`\`\`
UNIT='<unit-id>'
CRATE='<crate-name>'

rust-anything bridge upstream/$VERSION "\$UNIT" --lang ts
rust-anything record upstream/$VERSION/rust/\$CRATE --count 200 -- <test command>
rust-anything go upstream/$VERSION --function "\$UNIT" \\
  --agent scripts/ci/apinex-agent.sh --lang ts --count 200 --rounds 3 \\
  -- <workload command>
rust-anything gate upstream/$VERSION/rust/\$CRATE
rust-anything app wire upstream/$VERSION "\$CRATE" --route '<METHOD> /api/<path>'
rust-anything app replay upstream/$VERSION --build <rust-binary>
\`\`\`

Never wire a unit before \`gate\` passes.  Keep the kill switch
\`RUST_ANYTHING_UNIT_<NAME>=original\` until replay is green.

## 6. Server parity gates

\`\`\`
rust-anything app replay upstream/$VERSION --build <rust-binary>
rust-anything app shadow upstream/$VERSION -- <original command>
rust-anything app drift  upstream/$VERSION -- <original command>
rust-anything app lift   upstream/$VERSION --build <rust-binary>
\`\`\`

Definition of done for the server:

- 100% of **core** contract endpoints wired.
- 100% of **experimental** endpoints either wired or explicitly listed as
  \`501\`/exempt in \`contracts/$VERSION.exemptions.json\`.
- replay 100% passed, fallback 0.
- shadow and drift green.
- \`app lift\` produces a pure Rust app with no fallback.

## 7. Termux ELF

\`\`\`
scripts/build-termux-elf.sh --donor-ref <pinned-ref> --out dist
scripts/verify-elf.sh dist/opencode-rust-android
\`\`\`

Then, only when the user authorizes a download to the phone:

\`\`\`
scripts/termux-install-donor.sh dist/opencode-rust-android-<sha>.tar.zst
scripts/termux-test-donor.sh
python3 scripts/termux-test-tui.py
\`\`\`

## 8. Version bump checklist

- [ ] \`contracts/$VERSION.json\` committed.
- [ ] \`reports/translation/$VERSION/contract-diff.md\` reviewed.
- [ ] every added endpoint has an owning unit.
- [ ] every removed endpoint has an alias or an explicit removal note.
- [ ] \`rust/PORT_MAP.md\` committed.
- [ ] replay/shadow/drift/lift green.
- [ ] single ELF: no sibling \`.so\`, \`readelf -d\` only system libs.
- [ ] on-device smoke: \`--version\`, \`serve\`, API, TUI.
EOF

echo "plan written: $REPORTS/PLAN.md"
