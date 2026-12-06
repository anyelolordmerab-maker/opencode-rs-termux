# Translation plan for OpenCode 2.4.3

Base contract: `contracts/2.4.3.json`
New contract:  `contracts/2.4.3.json`
Upstream:      `upstream/2.4.3` (`v2.4.3`)

## 1. Contract and frozen lock

```
python3 scripts/contract-extract.py upstream/2.4.3 --version 2.4.3 --prefer openapi --deterministic -o contracts/2.4.3.json
python3 scripts/contract-diff.py contracts/2.4.3.json contracts/2.4.3.json \
  --json-out reports/translation/2.4.3/contract-diff.json \
  --md-out  reports/translation/2.4.3/contract-diff.md
```

The canonical contract is the upstream OpenAPI, not a hand-written Rust table.
The lock is `versions/2.4.3.lock.json`: upstream commit, contract SHA-256,
counts, donor commit and artifact identity.

Port every **added** endpoint first.  Keep removed endpoints as compatibility
aliases until the old clients are gone.

## 2. Upstream Rust client

OpenCode ships `packages/cli-rs` since 2.4.x: a Rust CLI + TUI
(`opencode-native`) that is a client of the TypeScript server.  It is newer
than the donor's v2.0.24 client and must be the base for the CLI/TUI layers.

```
cd upstream/2.4.3/packages/cli-rs
bun run cargo build --release --bin opencode-native
```

The donor remains the base for the Rust **server/core/AI/PTY** layers.  Do not
port the donor TUI/CLI over the upstream `cli-rs` unless `cli-rs` lacks a
specific command or screen.

## 3. Whole-app shape

```
rust-anything analyze upstream/2.4.3 --whole-app --json -o reports/translation/2.4.3/analyze.json
rust-anything map upstream/2.4.3 --write
```

The map is `upstream/2.4.3/rust/PORT_MAP.md`.  Every row is a unit.

## 4. Front door and recordings

Use absolute paths: `rust-anything` changes directory, so a relative
`upstream/...` path breaks.  The 2.4.x CLI entrypoint is
`packages/cli/src/index.ts` (not `packages/opencode`).

```
ROOT="$(pwd)"
CLI="$ROOT/upstream/2.4.3/packages/cli/src/index.ts"
rust-anything app record "$ROOT/upstream/2.4.3" -- bun "$CLI" --version
rust-anything app record --http "$ROOT/upstream/2.4.3" -- \
  bun "$CLI" serve --port '{port}'
rust-anything app front-door "$ROOT/upstream/2.4.3"
```

## 5. Per-unit loop (repeat for every row in PORT_MAP.md)

```
ROOT="$(pwd)"
UNIT='<unit-id>'
CRATE='<crate-name>'

rust-anything bridge "$ROOT/upstream/2.4.3" "$UNIT" --lang ts
rust-anything record "$ROOT/upstream/2.4.3/rust/$CRATE" --count 200 -- <test command>
rust-anything go "$ROOT/upstream/2.4.3" --function "$UNIT" \
  --agent scripts/ci/apinex-agent.sh --lang ts --count 200 --rounds 3 \
  -- <workload command>
rust-anything gate "$ROOT/upstream/2.4.3/rust/$CRATE"
rust-anything app wire "$ROOT/upstream/2.4.3" "$CRATE" --route '<METHOD> /api/<path>'
rust-anything app replay "$ROOT/upstream/2.4.3" --build <rust-binary>
```

Never wire a unit before `gate` passes.  Keep the kill switch
`RUST_ANYTHING_UNIT_<NAME>=original` until replay is green.

## 6. Server parity gates

```
rust-anything app replay upstream/2.4.3 --build <rust-binary>
rust-anything app shadow upstream/2.4.3 -- <original command>
rust-anything app drift  upstream/2.4.3 -- <original command>
rust-anything app lift   upstream/2.4.3 --build <rust-binary>
```

Definition of done for the server:

- 100% of **core** contract endpoints wired.
- 100% of **experimental** endpoints either wired or explicitly listed as
  `501`/exempt in `contracts/2.4.3.exemptions.json`.
- replay 100% passed, fallback 0.
- shadow and drift green.
- `app lift` produces a pure Rust app with no fallback.

## 7. Termux ELF

```
scripts/build-termux-elf.sh --donor-ref <pinned-ref> --out dist
scripts/verify-elf.sh dist/opencode-rust-android
```

Then, only when the user authorizes a download to the phone:

```
scripts/termux-install-donor.sh dist/opencode-rust-android-<sha>.tar.zst
scripts/termux-test-donor.sh
python3 scripts/termux-test-tui.py
```

## 8. Version bump checklist

- [ ] `contracts/2.4.3.json` committed.
- [ ] `reports/translation/2.4.3/contract-diff.md` reviewed.
- [ ] every added endpoint has an owning unit.
- [ ] every removed endpoint has an alias or an explicit removal note.
- [ ] `rust/PORT_MAP.md` committed.
- [ ] replay/shadow/drift/lift green.
- [ ] single ELF: no sibling `.so`, `readelf -d` only system libs.
- [ ] on-device smoke: `--version`, `serve`, API, TUI.
