# Community Rust coverage against OpenCode v2.4.3

Date: 2026-12-03  
Contract: `rust/crates/server/src/endpoints.rs` (190 operations)  
Reference binary: `opencode-embedded-2.4.3` (native Termux build)

## Verdict

`Eternal130/OpenCode-Rust` is the only community repo that is close enough to use as a
server donor. It covers **138/190 operations (72.6%)** of the v2.4.3 contract and
**111/115 non-experimental operations (96.5%)**.

The remaining gap is small and explicit:

- **4 core operations missing**
- **48 experimental operations missing**
- 4 older operations that no longer exist in v2.4.3

This is not a drop-in replacement. It is a very strong starting point for the server
core, with a bounded porting list.

## Repositories

| Repo | Rust files | Rust size | Crates | Role |
|---|---:|---:|---:|---|
| `Eternal130/OpenCode-Rust` | 1,169 | 30.52 MiB | 14 | Primary server donor; claims v2.0.24 parity |
| `vakandi/opencode-rust` | 246 | 3.23 MiB | 20 | Legacy `/session` HTTP surface; architecture/session/storage/MCP/LSP donor |
| `ChrisFeldmeier/OpenCodeRust` | 208 | 2.84 MiB | 19 | Similar legacy surface; secondary reference |
| `Blankeos/crabcode` | 203 | 5.31 MiB | n/a | Rust TUI alternative; not a server donor |

`ocserver` was searched and did not produce an OpenCode server equivalent. Results were
OpenConstructor, game-server and proxy projects.

## Coverage matrix

| Metric | Value |
|---|---:|
| v2.4.3 contract operations | 190 |
| Core operations | 115 |
| Experimental operations | 75 |
| Eternal130 OpenAPI operations | 142 |
| Covered by Eternal130 | 138 |
| Total coverage | 72.6% |
| Core coverage | 96.5% |
| Experimental coverage | 36.0% |
| Missing core | 4 |
| Missing experimental | 48 |
| Eternal130 extra operations | 4 |

## Missing core operations

- `GET /api/plugin/gui`
- `PATCH /api/permission/saved/{id}`
- `POST /api/debug/heap-dump`
- `POST /api/integration/{id}/connect/external`

These are small, bounded ports compared with rebuilding the whole server.

## Missing experimental operations by prefix

| Prefix | Missing |
|---|---:|
| `/api/experimental/push` | 9 |
| `/api/experimental/artifacts` | 7 |
| `/api/experimental/automation` | 6 |
| `/api/experimental/generate` | 5 |
| `/api/experimental/space` | 5 |
| `/api/experimental/machine` | 3 |
| `/api/experimental/fs` | 2 |
| `/api/experimental/job` | 2 |
| `/api/experimental/voice` | 2 |
| `/api/experimental/blob` | 1 |
| `/api/experimental/browser` | 1 |
| `/api/experimental/flag` | 1 |
| `/api/experimental/media` | 1 |
| `/api/experimental/skill` | 1 |
| `/api/experimental/usage` | 1 |
| `/api/experimental/client-mcp` | 1 |

## Eternal130 operations not in v2.4.3

- `POST /api/experimental/generate`
- `POST /api/plugin/install`
- `GET /api/pty/{id}/connect`
- `GET /api/experimental/persistent-pty/{id}/connect`

The v2.4.3 contract split or renamed these operations. They should be mapped during
the wire phase, not copied blindly.

## What can be reused

From `Eternal130/OpenCode-Rust`:

- `oc-server` routing and handlers
- `oc-http` HTTP layer
- `oc-core` session/message model
- `oc-schema` types
- `oc-ai` provider layer
- `oc-client` client
- `oc-pty` PTY layer
- `oc-plugin-host` plugin bridge
- `oc-syntax` syntax support
- `oc-tui` / `oc-tui-core` as TUI reference, not as a drop-in replacement for OpenTUI 0.9.9
- parity goldens and tests as behavioral references

From `vakandi/opencode-rust` and `ChrisFeldmeier/OpenCodeRust`:

- session/storage/tool/provider/MCP/LSP crate layout
- tests for SSE livestream, message paging, agent listing, wire contract
- PTY, worktree, OAuth and MCP proxy patterns

Their HTTP surface is the older `/session` API, not the v2.4.3 `/api/...` contract.
They are architecture donors, not route donors.

## Integration decision

1. Pin `Eternal130/OpenCode-Rust` to a commit and vendor it with MIT attribution.
2. Compare its routes against `endpoints.rs` on every change.
3. Port the four missing core operations first.
4. Port the 48 experimental operations as a separate wave.
5. Run contract tests and `rust-anything` replay against the native 2.4.3 binary.
6. Only then attempt `app lift` and single-ELF packaging for Termux.

The expected saving is large: the core HTTP/session/storage/tool/provider layer does
not need to be written from zero. The remaining work is adaptation, the four core
holes, the experimental surface, Termux/Bionic portability and behavioral parity.
