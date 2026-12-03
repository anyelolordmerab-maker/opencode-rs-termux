# Community Rust integration plan for OpenCode v2.4.3

Status: analysis complete, integration not started.  
Primary donor: `Eternal130/OpenCode-Rust` (MIT).  
Secondary donors: `vakandi/opencode-rust`, `ChrisFeldmeier/OpenCodeRust` (MIT).

## Why this order

`Eternal130/OpenCode-Rust` covers **112/116 non-experimental v2.4.3 operations
(96.6%)** and **141/195 total operations (72.3%)**. It is the only community repo
that already speaks the `/api/...` v2.4.3 surface. Upstream `packages/cli-rs`
already provides the v2.4.3 Rust CLI/TUI client.

The four missing core operations are:

- `GET /api/plugin/gui`
- `PATCH /api/permission/saved/{id}`
- `POST /api/debug/heap-dump`
- `POST /api/integration/{id}/connect/external`

The other 50 missing operations are experimental. They should be a separate wave,
not a reason to delay the core port.

## Donor mapping

| Our need | Donor | Action |
|---|---|---|
| HTTP router and handlers | `Eternal130/crates/oc-server` | vendor, adapt to `endpoints.rs` |
| HTTP primitives | `Eternal130/crates/oc-http` | reuse |
| Session/message model | `Eternal130/crates/oc-core` | reuse, verify SQLite schema |
| Schema/types | `Eternal130/crates/oc-schema` | reuse, diff against v2.4.3 |
| Providers/models | `Eternal130/crates/oc-ai` | reuse, add v2.4.3 provider changes |
| PTY | `Eternal130/crates/oc-pty` | reuse |
| Plugins | `Eternal130/crates/oc-plugin-host` | reuse, add missing plugin/gui |
| Syntax | `Eternal130/crates/oc-syntax` | reuse |
| TUI | `Eternal130/crates/oc-tui` | reference only; our target is OpenTUI 0.9.9 |
| Session/storage patterns | `vakandi/opencode-rust` | compare and borrow |
| MCP/LSP/OAuth/PTY tests | `vakandi`, `ChrisFeldmeier` | test and architecture reference |

Do not copy `vakandi` or `ChrisFeldmeier` routes as-is: their HTTP surface is the
older `/session` API, not the v2.4.3 `/api/...` contract.

## Integration sequence

### 1. Pin and vendor

- Pin the donor commit.
- Add `THIRD_PARTY.md` with MIT attribution.
- Keep donor code under `vendor/community/eternal130/` until a crate passes tests.
- Do not rewrite the donor tree in place.

### 2. Contract gate

For every adopted crate:

- `cargo check`
- `cargo test`
- endpoint table diff against `rust/crates/server/src/endpoints.rs`
- `rust-anything gate`
- replay against the native 2.4.3 binary

### 3. Core adoption

Order:

1. `oc-schema`
2. `oc-core`
3. `oc-http`
4. `oc-server`
5. `oc-ai`
6. `oc-pty`
7. `oc-plugin-host`
8. `oc-syntax`

Keep our `opencode-cli` and `opencode-tui` as the front end while the server is
swapped underneath.

### 4. Missing core

Implement the four core operations against the real v2.4.3 behavior. Do not guess
request or response shapes; capture them with `rust-anything app record`.

### 5. Experimental wave

Port the 48 experimental operations by prefix:

- push, artifacts, automation, generate, space
- machine, fs, job, voice, blob, browser
- flag, media, skill, usage, client-mcp

These are not required for the first usable server, but they are required for full
v2.4.3 parity.

### 6. Termux/Bionic

After behavior parity:

- target `aarch64-linux-android24`
- NDK clang and linker64
- static OpenTUI 0.9.9
- no loose `.so`
- qemu/bionic validation
- single ELF, then `.tar.zst` + `.sha256`

## Acceptance criteria

- 190/190 endpoints covered
- 115/115 core endpoints pass replay
- 75/75 experimental endpoints pass or are explicitly gated
- SQLite/session/message compatibility verified
- SSE and PTY behavior verified
- ELF is AArch64-bionic
- no Bun/JS runtime in the final Rust path

## Current decision

Proceed with `Eternal130/OpenCode-Rust` as the primary donor. Keep the scope split:
core first, experimental second, Termux packaging last.
