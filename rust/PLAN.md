# Rust migration plan: reference (TypeScript/JavaScript)

13 packages, 1759 source files (487711 lines), 1406 test files, 633 UI files, grouped into 421 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 114 | 154 | 6 | 147 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `ui/src/motion-tuning-features.ts` | 103 | 75 | 100 | 1 | wasm-bindgen | String offsets and slicing (1); Insertion-ordered maps and object keys (2) |
| 2 | `protocol/src/client.ts` | 113 | 72 | 94 | 2 | wasm-bindgen | Insertion-ordered maps and object keys (3); Class inheritance (2) |
| 3 | `cli/src/node/` | 95 | 70 | 90 | 1 | napi-rs | Reflection and prototypes (2); Dynamic typing (1); Async and promises (1) |
| 4 | `server/src/fetch.ts` | 46 | 68 | 94 | 23 | napi-rs | Generators (7); Callback-shaped APIs (1) |
| 5 | `core/src/oauth/` | 260 | 68 | 87 | 1 | napi-rs | Generators (4); Dynamic typing (1); Callback-shaped APIs (1) |
| 6 | `tui/src/routes/session/grouping/` | 233 | 68 | 85 | 8 | napi-rs | String offsets and slicing (6); Insertion-ordered maps and object keys (1); Callback-shaped APIs (1) |
| 7 | `server/src/content-headers.ts` | 23 | 67 | 99 | 1 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1); Number semantics (1) |
| 8 | `data/core/src/sync-range.ts` | 36 | 67 | 95 | 1 | napi-rs | Date parsing (7) |
| 9 | `app/vite.js` | 105 | 67 | 84 | 1 | napi-rs | Regex features the `regex` crate lacks (1); URL and encoding APIs (3); State outside the arguments (globals, environment) (2) |
| 10 | `cli/src/app-archive.ts` | 29 | 66 | 95 | 1 | napi-rs | Insertion-ordered maps and object keys (2); URL and encoding APIs (2); JSON round-trips (1) |

### `ui/src/motion-tuning-features.ts`

103 lines in 1 file, wave 2, priority 75, readiness 100, bridge **wasm-bindgen**.

- Imports `ui/src/motion-tuning.ts`, `ui/src/motion/`: port them first, or port them together.
- 1 test file imports it directly.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- String offsets and slicing x1: `ui/src/motion-tuning-features.ts:40`
- Insertion-ordered maps and object keys x2: `ui/src/motion-tuning-features.ts:41`, `ui/src/motion-tuning-features.ts:62`

### `protocol/src/client.ts`

113 lines in 1 file, wave 3, priority 72, readiness 94, bridge **wasm-bindgen**.

- 1 npm dependency not in the crate table: check it by hand.
- Imports `protocol/src/api.ts`, `protocol/src/errors.ts`, `protocol/src/groups/`: port them first, or port them together.
- 2 test files import it directly.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- Insertion-ordered maps and object keys x3: `protocol/src/client.ts:80`, `protocol/src/client.ts:109`, `protocol/src/client.ts:116`
- Class inheritance x2: `protocol/src/client.ts:8`, `protocol/src/client.ts:13`

### `cli/src/node/`

95 lines in 4 files, wave 7, priority 70, readiness 90, bridge **napi-rs**.

- 2 npm dependencies not in the crate table: check them by hand.
- Imports `cli/src/index.ts`: port it first, or port them together.
- 1 test file imports it directly.
- Reflection and prototypes x2: `cli/src/node/plugin-runtime.effect.ts:15`, `cli/src/node/plugin-runtime.promise.ts:14`
- Dynamic typing x1: `cli/src/node/index.ts:5`
- Async and promises x1: `cli/src/node/index.ts:9`
- Exceptions x2: `cli/src/node/index.ts:6`, `cli/src/node/target.ts:7`

### `server/src/fetch.ts`

46 lines in 1 file, wave 5, priority 68, readiness 94, bridge **napi-rs**.

- 1 npm dependency not in the crate table: check it by hand.
- Imports `server/src/cors.ts`, `server/src/options.ts`, `server/src/request-site.ts`, `server/src/request-tracing.ts`, `server/src/routes.ts`: port them first, or port them together.
- 23 test files import it directly.
- Generators x7: `server/src/fetch.ts:22`, `server/src/fetch.ts:26`, `server/src/fetch.ts:27`
- Callback-shaped APIs x1: `server/src/fetch.ts:53`

### `core/src/oauth/`

260 lines in 2 files, wave 0, priority 68, readiness 87, bridge **napi-rs**.

- 1 npm dependency not in the crate table: check it by hand.
- Leaf: imports no other unit.
- 1 test file imports it directly.
- Generators x4: `core/src/oauth/redirect.ts:30`, `core/src/oauth/redirect.ts:32`, `core/src/oauth/redirect.ts:34`
- Dynamic typing x1: `core/src/oauth/redirect.ts:16`
- Callback-shaped APIs x1: `core/src/oauth/redirect.ts:11`
- JSON round-trips x1: `core/src/oauth/page.ts:137`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. reference (`.`, node, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `opentui-rust/scripts/` | blocked | 228 | 46 | napi-rs | Dynamic code (eval, code built at runtime, computed import) (8); String offsets and slicing (6) |

### 2. @opencode/core (`core`, node, 489 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `core/src/effect/client-tls/` | ready | 29 | 100 | napi-rs | Insertion-ordered maps and object keys (1); JSON round-trips (1) |
| 0 | `core/src/event/` | ready | 24 | 100 | napi-rs | - |
| 0 | `core/src/plugin/skill/opencode/` | ready | 70 | 100 | napi-rs | - |
| 0 | `core/src/space/` | ready | 22 | 100 | napi-rs | - |
| 0 | `core/src/integration/` | ready | 19 | 92 | napi-rs | - |
| 0 | `core/src/schema.ts` | ready | 19 | 91 | napi-rs | - |
| 0 | `core/src/mime.ts` | ready | 66 | 89 | napi-rs | Regex features the `regex` crate lacks (1); URL and encoding APIs (1) |
| 0 | `core/src/models-dev/` | ready | 185 | 87 | napi-rs | Insertion-ordered maps and object keys (8) |
| 0 | `core/src/oauth/` | ready | 260 | 87 | napi-rs | Generators (4); Dynamic typing (1) |
| 0 | `core/src/file-retention.ts` | ready | 21 | 85 | napi-rs | Generators (5); Clock and random numbers (1) |
| 0 | `core/src/flag/` | caution | 46 | 84 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (1) |
| 0 | `core/src/app.ts` | ready | 23 | 80 | napi-rs | Class inheritance (1) |
| 0 | `core/src/database/drizzle/internal/` | blocked | 130 | 80 | napi-rs | Dynamic code (eval, code built at runtime, computed import) (1); Insertion-ordered maps and object keys (5) |
| 0 | `core/src/effect/websocket-constructor/` | caution | 74 | 80 | napi-rs | Regex features the `regex` crate lacks (2); URL and encoding APIs (1) |
| 0 | `core/src/model-retry.ts` | caution | 99 | 77 | napi-rs | Generators (18); Insertion-ordered maps and object keys (2) |
| 0 | `core/src/vcs/` | ready | 85 | 77 | napi-rs | String offsets and slicing (10); Insertion-ordered maps and object keys (1) |
| 0 | `core/src/shared-cache.ts` | ready | 74 | 71 | napi-rs | String offsets and slicing (1); Generators (14) |
| 0 | `core/src/repository.ts` | ready | 169 | 69 | napi-rs | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 0 | `core/src/experimental/` | caution | 140 | 67 | napi-rs | Generators (7); Callback-shaped APIs (7) |
| 0 | `core/src/pty/` | ready | 175 | 61 | napi-rs | String offsets and slicing (1); Callback-shaped APIs (10) |
| 0 | `core/src/util/` | ready | 220 | 57 | napi-rs | String offsets and slicing (1); Regexes built at runtime (1) |
| 0 | `core/src/state.ts` | caution | 200 | 55 | napi-rs | Generators (25); Callback-shaped APIs (16) |
| 1 | `core/src/ripgrep/` | ready | 143 | 81 | napi-rs | Generators (25); Class inheritance (1) |
| 1 | `core/src/formatter/` | caution | 272 | 68 | napi-rs | String offsets and slicing (1); Generators (27) |
| 1 | `core/src/plugin/provider/claude-agent/language-model/` | ready | 410 | 65 | napi-rs | Date parsing (1); Insertion-ordered maps and object keys (3) |
| 1 | `core/src/blob-store.ts` | caution | 93 | 63 | napi-rs | Generators (15); Class inheritance (3) |
| 1 | `core/src/plugin/provider/claude-agent/sync/` | caution | 249 | 57 | napi-rs | String offsets and slicing (8); Generators (6) |
| 1 | `core/src/plugin/provider/claude-agent/tools/` | ready | 237 | 51 | napi-rs | String offsets and slicing (10); Async and promises (9) |
| 1 | `core/src/database/drizzle/sqlite-core/effect/` | caution | 1965 | 0 | napi-rs | Dynamic typing (106); Callback-shaped APIs (37) |
| 1 | `core/src/plugin/provider/claude-agent/claude/` | caution | 1174 | 0 | napi-rs | String offsets and slicing (4); Generators (117) |
| 2 | `core/src/database/drizzle/effect-sqlite/` | caution | 184 | 78 | napi-rs | Callback-shaped APIs (5); Generators (4) |
| 3 | `core/src/database/drizzle/` | ready | 4 | 100 | napi-rs | - |
| 4 | `core/src/credential/` | ready | 13 | 100 | napi-rs | - |
| 4 | `core/src/persistent-pty.ts` | ready | 1 | 99 | napi-rs | - |
| 4 | `core/src/console-access.ts` | caution | 14 | 96 | napi-rs | Regex features the `regex` crate lacks (1) |
| 4 | `core/src/kv/` | ready | 8 | 96 | napi-rs | - |
| 4 | `core/src/managed-policy.ts` | ready | 45 | 92 | napi-rs | Insertion-ordered maps and object keys (1) |
| 4 | `core/src/instance/` | caution | 15 | 86 | napi-rs | Callback-shaped APIs (3); Class inheritance (1) |
| 4 | `core/src/wellknown/` | ready | 34 | 86 | napi-rs | Generators (6); URL and encoding APIs (1) |
| 4 | `core/src/instance.ts` | caution | 171 | 85 | napi-rs | Clock and random numbers (2); Number semantics (1) |
| 4 | `core/src/modal/` | caution | 133 | 84 | napi-rs | Insertion-ordered maps and object keys (3); Generators (2) |
| 4 | `core/src/job/` | caution | 226 | 82 | napi-rs | Generators (2); Insertion-ordered maps and object keys (1) |
| 4 | `core/src/reference/` | caution | 72 | 78 | napi-rs | Intl and locale-aware strings (1); Generators (4) |
| 4 | `core/src/workspace/` | caution | 66 | 78 | napi-rs | Callback-shaped APIs (7); Class inheritance (3) |
| 4 | `core/src/formatter.ts` | caution | 96 | 75 | napi-rs | String offsets and slicing (1); Generators (10) |
| 4 | `core/src/location-services.ts` | caution | 242 | 75 | napi-rs | Generators (15); Insertion-ordered maps and object keys (2) |
| 4 | `core/src/location.ts` | caution | 39 | 74 | napi-rs | Generators (6); Class inheritance (1) |
| 4 | `core/src/usage-limits.ts` | caution | 171 | 73 | napi-rs | Generators (7); Class inheritance (2) |
| 4 | `core/src/aisdk-native.ts` | ready | 364 | 70 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (12) |
| 4 | `core/src/file-write.ts` | caution | 93 | 70 | napi-rs | Generators (19); Callback-shaped APIs (4) |
| 4 | `core/src/reference.ts` | caution | 125 | 70 | napi-rs | Generators (15); Callback-shaped APIs (5) |
| 4 | `core/src/repository-cache.ts` | caution | 203 | 69 | napi-rs | Generators (32); Class inheritance (8) |
| 4 | `core/src/effect/` | caution | 109 | 68 | napi-rs | Generators (10); Callback-shaped APIs (2) |
| 4 | `core/src/image.ts` | caution | 160 | 68 | napi-rs | Generators (14); Class inheritance (4) |
| 4 | `core/src/github-copilot/` | ready | 257 | 67 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 4 | `core/src/location-lifecycle.ts` | caution | 89 | 66 | napi-rs | Generators (17); Callback-shaped APIs (2) |
| 4 | `core/src/voice.ts` | caution | 167 | 66 | napi-rs | Intl and locale-aware strings (1); Generators (20) |
| 4 | `core/src/command.ts` | caution | 96 | 65 | napi-rs | Generators (5); Callback-shaped APIs (5) |
| 4 | `core/src/v1/config/` | ready | 571 | 65 | napi-rs | Insertion-ordered maps and object keys (21); JSON round-trips (1) |
| 4 | `core/src/instruction-discovery.ts` | ready | 138 | 60 | napi-rs | String offsets and slicing (2); Callback-shaped APIs (8) |
| 4 | `core/src/flag.ts` | caution | 71 | 59 | napi-rs | Generators (15); Callback-shaped APIs (3) |
| 4 | `core/src/snapshot.ts` | caution | 198 | 59 | napi-rs | Generators (46); Callback-shaped APIs (5) |
| 4 | `core/src/file-mutation.ts` | caution | 149 | 58 | napi-rs | Generators (22); Callback-shaped APIs (5) |
| 4 | `core/src/plugin/provider/claude-agent/` | caution | 442 | 58 | napi-rs | String offsets and slicing (1); Generators (63) |
| 4 | `core/src/variant.ts` | caution | 630 | 58 | napi-rs | Regex features the `regex` crate lacks (5); String offsets and slicing (3) |
| 4 | `core/src/vcs.ts` | caution | 263 | 58 | napi-rs | Generators (32); Callback-shaped APIs (7) |
| 4 | `core/src/agent.ts` | caution | 102 | 57 | napi-rs | Callback-shaped APIs (10); Generators (6) |
| 4 | `core/src/automation/` | ready | 376 | 57 | napi-rs | String offsets and slicing (1); Generators (53) |
| 4 | `core/src/image/` | ready | 289 | 57 | napi-rs | Generators (9); Async and promises (6) |
| 4 | `core/src/rpc.ts` | caution | 255 | 57 | napi-rs | Generators (24); Insertion-ordered maps and object keys (5) |
| 4 | `core/src/plugin.ts` | ready | 285 | 56 | napi-rs | String offsets and slicing (4); Generators (40) |
| 4 | `core/src/file-access.ts` | ready | 302 | 55 | napi-rs | String offsets and slicing (2); Generators (37) |
| 4 | `core/src/video-generation.ts` | caution | 288 | 55 | napi-rs | String offsets and slicing (1); Generators (58) |
| 4 | `core/src/worktree.ts` | caution | 328 | 55 | napi-rs | Generators (66); Class inheritance (5) |
| 4 | `core/src/worktree/` | caution | 136 | 55 | napi-rs | String offsets and slicing (1); Generators (25) |
| 4 | `core/src/kv.ts` | caution | 82 | 54 | napi-rs | String offsets and slicing (4); Generators (10) |
| 4 | `core/src/permission/` | ready | 323 | 54 | napi-rs | Generators (13); Insertion-ordered maps and object keys (5) |
| 4 | `core/src/wellknown.ts` | caution | 203 | 53 | napi-rs | Generators (47); Insertion-ordered maps and object keys (8) |
| 4 | `core/src/location-service-map.ts` | ready | 98 | 51 | napi-rs | String offsets and slicing (1); Callback-shaped APIs (15) |
| 4 | `core/src/ripgrep.ts` | caution | 293 | 51 | napi-rs | String offsets and slicing (4); Generators (14) |
| 4 | `core/src/skill/` | ready | 262 | 51 | napi-rs | Intl and locale-aware strings (1); Generators (34) |
| 4 | `core/src/session/execution/` | caution | 644 | 50 | napi-rs | Generators (106); Insertion-ordered maps and object keys (5) |
| 4 | `core/src/project/` | caution | 234 | 49 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 4 | `core/src/generate.ts` | caution | 352 | 46 | napi-rs | Generators (33); Callback-shaped APIs (8) |
| 4 | `core/src/credential.ts` | caution | 313 | 44 | napi-rs | Generators (58); Callback-shaped APIs (10) |
| 4 | `core/src/filesystem.ts` | caution | 190 | 44 | napi-rs | Intl and locale-aware strings (1); Date parsing (1) |
| 4 | `core/src/pty.ts` | caution | 285 | 43 | napi-rs | String offsets and slicing (4); Generators (36) |
| 4 | `core/src/instructions/` | caution | 364 | 41 | napi-rs | Date parsing (1); Callback-shaped APIs (14) |
| 4 | `core/src/workspace.ts` | caution | 501 | 41 | napi-rs | String offsets and slicing (1); Generators (111) |
| 4 | `core/src/websearch.ts` | caution | 219 | 40 | napi-rs | Intl and locale-aware strings (1); Date parsing (1) |
| 4 | `core/src/skill.ts` | caution | 283 | 35 | napi-rs | String offsets and slicing (6); Intl and locale-aware strings (1) |
| 4 | `core/src/tool-output.ts` | caution | 203 | 35 | napi-rs | String offsets and slicing (10); Intl and locale-aware strings (1) |
| 4 | `core/src/config.ts` | caution | 538 | 34 | napi-rs | Generators (97); Callback-shaped APIs (7) |
| 4 | `core/src/session.ts` | caution | 547 | 32 | napi-rs | Generators (98); Callback-shaped APIs (42) |
| 4 | `core/src/permission.ts` | caution | 349 | 31 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 4 | `core/src/plugin/websearch/` | caution | 543 | 31 | napi-rs | Regex features the `regex` crate lacks (4); Date parsing (2) |
| 4 | `core/src/project.ts` | caution | 497 | 29 | napi-rs | String offsets and slicing (2); Generators (81) |
| 4 | `core/src/model-resolver.ts` | caution | 591 | 27 | napi-rs | String offsets and slicing (1); Generators (45) |
| 4 | `core/src/database/migration/` | caution | 1688 | 26 | napi-rs | Generators (317); Insertion-ordered maps and object keys (2) |
| 4 | `core/src/model.ts` | caution | 329 | 26 | napi-rs | String offsets and slicing (4); Generators (16) |
| 4 | `core/src/form.ts` | caution | 318 | 25 | napi-rs | Regex features the `regex` crate lacks (2); Date parsing (2) |
| 4 | `core/src/tool.ts` | caution | 552 | 25 | napi-rs | String offsets and slicing (1); Generators (42) |
| 4 | `core/src/provider.ts` | caution | 494 | 22 | napi-rs | String offsets and slicing (1); Generators (22) |
| 4 | `core/src/bus.ts` | caution | 844 | 21 | napi-rs | String offsets and slicing (1); Generators (94) |
| 4 | `core/src/job.ts` | caution | 679 | 20 | napi-rs | String offsets and slicing (1); Generators (88) |
| 4 | `core/src/models-dev.ts` | caution | 783 | 19 | napi-rs | String offsets and slicing (7); Date parsing (1) |
| 4 | `core/src/artifact.ts` | caution | 570 | 10 | napi-rs | Intl and locale-aware strings (4); Generators (61) |
| 4 | `core/src/automation.ts` | caution | 1133 | 7 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 4 | `core/src/plugin/vcs/` | caution | 903 | 3 | napi-rs | String offsets and slicing (20); Intl and locale-aware strings (3) |
| 4 | `core/src/aisdk.ts` | caution | 964 | 2 | napi-rs | String offsets and slicing (4); Generators (25) |
| 4 | `core/src/integration.ts` | caution | 794 | 1 | napi-rs | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 4 | `core/src/codemode/` | caution | 2029 | 0 | napi-rs | String offsets and slicing (18); Regex features the `regex` crate lacks (1) |
| 4 | `core/src/config/` | caution | 1339 | 0 | napi-rs | String offsets and slicing (11); Regex features the `regex` crate lacks (5) |
| 4 | `core/src/config/plugin/` | caution | 1974 | 0 | napi-rs | String offsets and slicing (10); Regex features the `regex` crate lacks (4) |
| 4 | `core/src/database/` | caution | 2268 | 0 | napi-rs | String offsets and slicing (9); Intl and locale-aware strings (2) |
| 4 | `core/src/environment/` | caution | 924 | 0 | napi-rs | String offsets and slicing (10); Intl and locale-aware strings (1) |
| 4 | `core/src/filesystem/` | blocked | 887 | 0 | napi-rs | String offsets and slicing (2); Dynamic code (eval, code built at runtime, computed import) (1) |
| 4 | `core/src/git.ts` | caution | 1389 | 0 | napi-rs | String offsets and slicing (10); Regex features the `regex` crate lacks (4) |
| 4 | `core/src/machine/` | caution | 2544 | 0 | napi-rs | String offsets and slicing (8); Intl and locale-aware strings (2) |
| 4 | `core/src/mcp/` | caution | 4015 | 0 | napi-rs | Intl and locale-aware strings (13); String offsets and slicing (6) |
| 4 | `core/src/persistent-pty/` | caution | 1349 | 0 | napi-rs | String offsets and slicing (3); Generators (128) |
| 4 | `core/src/plugin/` | caution | 3626 | 0 | napi-rs | String offsets and slicing (30); Regex features the `regex` crate lacks (7) |
| 4 | `core/src/plugin/provider/` | caution | 6448 | 0 | napi-rs | String offsets and slicing (19); Regex features the `regex` crate lacks (18) |
| 4 | `core/src/session/` | caution | 10889 | 0 | napi-rs | String offsets and slicing (48); Regex features the `regex` crate lacks (9) |
| 4 | `core/src/session/runner/` | caution | 1960 | 0 | napi-rs | String offsets and slicing (3); Generators (281) |
| 4 | `core/src/shell.ts` | blocked | 1064 | 0 | napi-rs | String offsets and slicing (9); Dynamic code (eval, code built at runtime, computed import) (7) |
| 4 | `core/src/shell/` | caution | 3394 | 0 | napi-rs | String offsets and slicing (112); Regex features the `regex` crate lacks (63) |
| 4 | `core/src/tool/` | caution | 1481 | 0 | napi-rs | String offsets and slicing (13); Regex features the `regex` crate lacks (3) |
| 4 | `core/src/tool/plugin/` | caution | 4980 | 0 | napi-rs | String offsets and slicing (33); Regex features the `regex` crate lacks (6) |
| 5 | `core/src/account/` | ready | 31 | 100 | napi-rs | - |
| 5 | `core/src/event-logger.ts` | ready | 15 | 89 | napi-rs | Generators (4); Insertion-ordered maps and object keys (1) |
| 5 | `core/src/space.ts` | caution | 196 | 84 | napi-rs | Generators (9); Insertion-ordered maps and object keys (2) |
| 5 | `core/src/location-activity.ts` | caution | 146 | 75 | napi-rs | Generators (34); Insertion-ordered maps and object keys (3) |
| 5 | `core/src/push/` | caution | 873 | 21 | napi-rs | String offsets and slicing (4); Generators (144) |
| 5 | `core/perf/` | caution | 579 | 13 | napi-rs | String offsets and slicing (5); Async and promises (120) |
| 5 | `core/script/` | caution | 1520 | 0 | napi-rs | String offsets and slicing (10); Regex features the `regex` crate lacks (2) |

### 3. @opencode/data-core (`data/core`, node, 7 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `data/core/src/database/` | ready | 189 | 96 | napi-rs | - |
| 0 | `data/core/src/resource.ts` | ready | 56 | 88 | napi-rs | State outside the arguments (globals, environment) (4); Exceptions (1) |
| 1 | `data/core/src/config.ts` | caution | 18 | 93 | napi-rs | Class inheritance (2) |
| 1 | `data/core/src/database.ts` | caution | 60 | 88 | napi-rs | Class inheritance (4) |
| 1 | `data/core/src/ensure-unique-users.ts` | ready | 47 | 84 | napi-rs | Async and promises (11); State outside the arguments (globals, environment) (9) |
| 1 | `data/core/src/r2-sql.ts` | caution | 163 | 76 | napi-rs | String offsets and slicing (1); Generators (8) |
| 2 | `data/core/src/migrate.ts` | ready | 29 | 89 | napi-rs | Generators (7); Async and promises (1) |
| 2 | `data/core/src/domain/` | caution | 3254 | 0 | napi-rs | String offsets and slicing (28); Date parsing (23) |
| 3 | `data/core/src/runtime.ts` | ready | 16 | 98 | napi-rs | - |
| 3 | `data/core/src/sync-range.ts` | ready | 36 | 95 | napi-rs | Date parsing (7) |
| 3 | `data/core/src/honeycomb-backfill.ts` | caution | 916 | 20 | napi-rs | String offsets and slicing (6); Date parsing (5) |
| 4 | `data/core/src/stat-sync.ts` | caution | 271 | 71 | napi-rs | Date parsing (6); Generators (33) |
| 5 | `data/core/src/index.ts` | ready | 11 | 100 | napi-rs | - |

### 4. @opencode/data-server (`data/server`, node, 2 test files, uses @opencode/data-core)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `data/server/src/sync.ts` | ready | 7 | 98 | napi-rs | Async and promises (1) |
| 0 | `data/server/src/schedule.ts` | ready | 26 | 94 | napi-rs | String offsets and slicing (2); Date parsing (1) |
| 1 | `data/server/src/cron.ts` | ready | 48 | 95 | napi-rs | Date parsing (1); Async and promises (6) |
| 1 | `data/server/src/workflow.ts` | caution | 65 | 78 | napi-rs | String offsets and slicing (1); Date parsing (1) |
| 2 | `data/server/src/worker.ts` | ready | 2 | 100 | napi-rs | - |

### 5. @opentui/native (`opentui-native`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `opentui-native/scripts/` | caution | 441 | 45 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |

### 6. @opencode/protocol (`protocol`, portable, 18 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `protocol/src/errors.ts` | caution | 354 | 70 | wasm-bindgen | Class inheritance (43) |
| 0 | `protocol/src/simulation.ts` | caution | 619 | 69 | wasm-bindgen | Insertion-ordered maps and object keys (6); Generators (4) |
| 1 | `protocol/src/groups/experimental/` | ready | 33 | 98 | wasm-bindgen | - |
| 1 | `protocol/src/middleware/` | caution | 11 | 95 | wasm-bindgen | Class inheritance (2) |
| 1 | `protocol/src/groups/` | caution | 3954 | 0 | wasm-bindgen | Insertion-ordered maps and object keys (3); Class inheritance (2) |
| 2 | `protocol/src/api.ts` | caution | 253 | 92 | wasm-bindgen | - |
| 3 | `protocol/src/client.ts` | ready | 113 | 94 | wasm-bindgen | Insertion-ordered maps and object keys (3); Class inheritance (2) |
| 4 | `protocol/script/` | caution | 146 | 45 | napi-rs | Regex features the `regex` crate lacks (5); String offsets and slicing (4) |

### 7. @opencode/server (`server`, node, 68 test files, uses @opencode/core, @opencode/protocol)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `server/src/media-uri.ts` | caution | 7 | 100 | napi-rs | - |
| 0 | `server/src/request-tracing.ts` | caution | 7 | 100 | napi-rs | - |
| 0 | `server/src/service-status.ts` | ready | 25 | 100 | napi-rs | Generators (2) |
| 0 | `server/src/content-headers.ts` | ready | 23 | 99 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `server/src/options.ts` | ready | 63 | 97 | napi-rs | - |
| 0 | `server/src/range.ts` | ready | 14 | 94 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `server/src/cors.ts` | ready | 28 | 92 | napi-rs | URL and encoding APIs (1); Exceptions (1) |
| 0 | `server/src/auth.ts` | ready | 51 | 90 | napi-rs | Class inheritance (1); Clock and random numbers (2) |
| 0 | `server/src/pairing.ts` | caution | 28 | 81 | napi-rs | Generators (6); Callback-shaped APIs (2) |
| 0 | `server/src/event-feed.ts` | caution | 128 | 72 | napi-rs | Generators (16); Callback-shaped APIs (5) |
| 1 | `server/src/request-site.ts` | ready | 26 | 89 | napi-rs | Generators (3); URL and encoding APIs (1) |
| 1 | `server/src/server-info.ts` | ready | 36 | 82 | napi-rs | URL and encoding APIs (3); Insertion-ordered maps and object keys (2) |
| 1 | `server/src/space-store.ts` | caution | 278 | 49 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 2 | `server/src/api.ts` | ready | 9 | 100 | napi-rs | - |
| 2 | `server/src/location.ts` | caution | 77 | 78 | napi-rs | Generators (11); Class inheritance (1) |
| 2 | `server/src/handlers/experimental/` | ready | 196 | 70 | napi-rs | Generators (22); URL and encoding APIs (1) |
| 2 | `server/src/middleware/` | caution | 227 | 61 | napi-rs | String offsets and slicing (7); Regex features the `regex` crate lacks (1) |
| 2 | `server/src/handlers/` | caution | 3908 | 0 | napi-rs | String offsets and slicing (6); Date parsing (4) |
| 3 | `server/src/handlers.ts` | ready | 71 | 97 | napi-rs | - |
| 3 | `server/src/workerd-machine-link.ts` | caution | 271 | 73 | napi-rs | Generators (36); Callback-shaped APIs (15) |
| 4 | `server/src/routes.ts` | caution | 249 | 79 | napi-rs | Generators (3); Callback-shaped APIs (3) |
| 5 | `server/src/fetch.ts` | ready | 46 | 94 | napi-rs | Generators (7); Callback-shaped APIs (1) |
| 5 | `server/src/process.ts` | ready | 256 | 65 | napi-rs | Generators (46); Callback-shaped APIs (5) |
| 6 | `server/src/workerd.ts` | caution | 105 | 90 | napi-rs | Generators (7); Callback-shaped APIs (1) |
| 7 | `server/script/` | blocked | 488 | 15 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |

### 8. @opencode/sdk (`sdk`, portable, 12 test files, uses @opencode/core, @opencode/protocol, @opencode/server)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `sdk/src/tool.ts` | ready | 3 | 98 | wasm-bindgen | - |
| 0 | `sdk/src/contracts.ts` | ready | 26 | 96 | wasm-bindgen | - |
| 0 | `sdk/src/logging.ts` | caution | 63 | 91 | wasm-bindgen | Insertion-ordered maps and object keys (3); Callback-shaped APIs (1) |
| 0 | `sdk/script/` | ready | 266 | 55 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 1 | `sdk/src/opencode.ts` | caution | 31 | 88 | wasm-bindgen | Callback-shaped APIs (5); Async and promises (2) |
| 1 | `sdk/src/effect/` | caution | 108 | 87 | wasm-bindgen | Callback-shaped APIs (4); Class inheritance (1) |
| 1 | `sdk/src/internal/` | caution | 421 | 47 | wasm-bindgen | Generators (24); Async and promises (22) |
| 2 | `sdk/src/index.ts` | ready | 5 | 100 | wasm-bindgen | - |
| 2 | `sdk/src/workerd.ts` | caution | 40 | 100 | wasm-bindgen | Async and promises (4); Callback-shaped APIs (2) |

### 9. @opencode/ui (`ui`, portable, 58 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `ui/src/actions/split-button/` | keep | 96 | 100 | keep | - |
| 0 | `ui/src/components/app-icons/` | ready | 19 | 100 | wasm-bindgen | - |
| 0 | `ui/src/components/provider-icons/` | ready | 108 | 100 | wasm-bindgen | - |
| 0 | `ui/src/data-display/badge/` | keep | 87 | 100 | keep | - |
| 0 | `ui/src/data-display/diff-changes/` | keep | 89 | 100 | keep | - |
| 0 | `ui/src/feedback/progress-circle/` | keep | 111 | 100 | keep | - |
| 0 | `ui/src/forms/inline-input/` | keep | 48 | 100 | keep | - |
| 0 | `ui/src/layout/divider/` | keep | 51 | 100 | keep | - |
| 0 | `ui/src/navigation/` | keep | 57 | 100 | keep | - |
| 0 | `ui/src/typography/slash/` | keep | 35 | 100 | keep | - |
| 0 | `ui/src/typography/wordmark/` | keep | 87 | 100 | keep | - |
| 0 | `ui/src/forms/textarea/` | keep | 154 | 99 | keep | - |
| 0 | `ui/src/actions/icon-button/` | keep | 150 | 97 | keep | Insertion-ordered maps and object keys (1) |
| 0 | `ui/src/data-display/keybind/` | keep | 94 | 97 | keep | Regex features the `regex` crate lacks (1) |
| 0 | `ui/src/forms/switch/` | keep | 112 | 96 | keep | - |
| 0 | `ui/src/forms/checkbox/` | keep | 202 | 95 | keep | - |
| 0 | `ui/src/data-display/avatar/` | keep | 92 | 93 | keep | Intl and locale-aware strings (1); Dynamic typing (1) |
| 0 | `ui/src/forms/radio/` | keep | 219 | 93 | keep | - |
| 0 | `ui/src/data-display/accordion/` | keep | 154 | 92 | keep | String offsets and slicing (1) |
| 0 | `ui/src/storybook/` | keep | 102 | 91 | keep | Insertion-ordered maps and object keys (3); Callback-shaped APIs (1) |
| 0 | `ui/src/actions/button/` | keep | 190 | 90 | keep | String offsets and slicing (1); Insertion-ordered maps and object keys (1) |
| 0 | `ui/src/forms/field/` | keep | 344 | 89 | keep | Callback-shaped APIs (6); Exceptions (1) |
| 0 | `ui/src/overlays/mcp-sign-in/` | keep | 382 | 88 | keep | Callback-shaped APIs (7); Async and promises (6) |
| 0 | `ui/src/components/file-icons/` | ready | 1563 | 57 | wasm-bindgen | String offsets and slicing (1); Insertion-ordered maps and object keys (1) |
| 0 | `ui/src/overlays/tooltip/` | keep | 613 | 57 | keep | Reflection and prototypes (18); Callback-shaped APIs (4) |
| 0 | `ui/src/motion/` | keep | 654 | 51 | keep | Callback-shaped APIs (32); State outside the arguments (globals, environment) (4) |
| 0 | `ui/src/hooks/` | keep | 778 | 41 | keep | String offsets and slicing (2); Callback-shaped APIs (17) |
| 0 | `ui/src/i18n/` | caution | 25448 | 0 | wasm-bindgen | - |
| 1 | `ui/src/feedback/loader/` | keep | 69 | 100 | keep | - |
| 1 | `ui/src/typography/text-shimmer/` | keep | 179 | 95 | keep | Reflection and prototypes (8) |
| 1 | `ui/perf/` | caution | 21 | 94 | wasm-bindgen | Async and promises (2); State outside the arguments (globals, environment) (1) |
| 1 | `ui/src/motion-tuning.ts` | ready | 248 | 76 | wasm-bindgen | String offsets and slicing (3); Insertion-ordered maps and object keys (5) |
| 1 | `ui/src/icons/` | ready | 734 | 74 | wasm-bindgen | Insertion-ordered maps and object keys (9); Exceptions (2) |
| 1 | `ui/src/navigation/segmented-control/` | keep | 463 | 71 | keep | String offsets and slicing (1); Callback-shaped APIs (7) |
| 1 | `ui/src/context/` | keep | 1065 | 0 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (8) |
| 2 | `ui/src/motion-tuning-features.ts` | ready | 103 | 100 | wasm-bindgen | String offsets and slicing (1); Insertion-ordered maps and object keys (2) |
| 2 | `ui/src/motion-tuning-fields.ts` | caution | 25 | 99 | wasm-bindgen | - |
| 2 | `ui/src/forms/redirect-paste/` | keep | 161 | 97 | keep | Callback-shaped APIs (2) |
| 2 | `ui/src/forms/text-input/` | keep | 298 | 89 | keep | Callback-shaped APIs (3) |
| 2 | `ui/src/overlays/dialog/` | keep | 489 | 86 | keep | Callback-shaped APIs (1) |
| 2 | `ui/src/navigation/tabs/` | keep | 360 | 84 | keep | String offsets and slicing (1); Callback-shaped APIs (2) |
| 2 | `ui/src/feedback/toast/` | keep | 516 | 69 | keep | String offsets and slicing (1); Callback-shaped APIs (7) |
| 2 | `ui/src/theme/v2/` | ready | 775 | 66 | wasm-bindgen | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 2 | `ui/src/navigation/menu/` | keep | 913 | 56 | keep | String offsets and slicing (2); Reflection and prototypes (17) |
| 2 | `ui/src/theme/` | keep | 1550 | 13 | keep | String offsets and slicing (6); Intl and locale-aware strings (1) |
| 2 | `ui/src/components/` | keep | 8885 | 0 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (2) |
| 3 | `ui/src/feedback/activity-ring/` | keep | 30 | 100 | keep | - |
| 3 | `ui/src/forms/select/` | keep | 489 | 73 | keep | Callback-shaped APIs (9); Reflection and prototypes (6) |
| 3 | `ui/src/icons/icon/` | keep | 908 | 65 | keep | String offsets and slicing (1); Insertion-ordered maps and object keys (5) |
| 3 | `ui/src/forms/typeahead/` | keep | 539 | 60 | keep | String offsets and slicing (1); Callback-shaped APIs (11) |
| 3 | `ui/src/data-display/line-comment/` | keep | 1011 | 52 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (1) |
| 3 | `ui/script/` | caution | 253 | 45 | napi-rs | Regex features the `regex` crate lacks (4); String offsets and slicing (2) |
| 4 | `ui/src/forms/search-list/` | keep | 481 | 64 | keep | String offsets and slicing (7); Callback-shaped APIs (23) |
| 4 | `ui/src/data-display/project-avatar/` | keep | 6013 | 0 | keep | String offsets and slicing (68); Intl and locale-aware strings (1) |
| 5 | `ui/src/styles/` | keep | 191 | 97 | keep | Insertion-ordered maps and object keys (1) |

### 10. @opencode/app (`app`, portable, 488 test files, uses @opencode/ui)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `app/public/` | ready | 27 | 100 | wasm-bindgen | - |
| 0 | `app/src/providers/` | keep | 17 | 100 | keep | - |
| 0 | `app/vite.icons.ts` | caution | 57 | 100 | napi-rs | Insertion-ordered maps and object keys (1); URL and encoding APIs (1) |
| 0 | `app/happydom.ts` | ready | 72 | 98 | wasm-bindgen | - |
| 0 | `app/vite.pwa.ts` | ready | 55 | 88 | napi-rs | Regexes built at runtime (2); Regex features the `regex` crate lacks (1) |
| 0 | `app/vite.js` | ready | 105 | 84 | napi-rs | Regex features the `regex` crate lacks (1); URL and encoding APIs (3) |
| 0 | `app/src/runtime/` | keep | 462 | 55 | keep | String offsets and slicing (4); Reflection and prototypes (8) |
| 0 | `app/perf/` | caution | 1541 | 0 | napi-rs | String offsets and slicing (6); Async and promises (324) |
| 1 | `app/src/runtime/server/server-sync/` | keep | 119 | 100 | keep | Callback-shaped APIs (2) |
| 1 | `app/src/settings/experimental/` | keep | 91 | 100 | keep | - |
| 1 | `app/src/settings/notifications/` | keep | 150 | 99 | keep | - |
| 1 | `app/src/settings/appearance/` | keep | 162 | 98 | keep | - |
| 1 | `app/src/new-session/project/` | keep | 183 | 96 | keep | Callback-shaped APIs (3); Insertion-ordered maps and object keys (1) |
| 1 | `app/src/tips/` | keep | 162 | 92 | keep | Callback-shaped APIs (2); Clock and random numbers (4) |
| 1 | `app/src/composer/history/` | caution | 174 | 90 | wasm-bindgen | String offsets and slicing (1); Callback-shaped APIs (3) |
| 1 | `app/src/home/start/` | keep | 75 | 90 | keep | String offsets and slicing (1); Async and promises (2) |
| 1 | `app/src/shell/layout/` | keep | 254 | 83 | keep | Insertion-ordered maps and object keys (1) |
| 1 | `app/src/shell/deep-links/` | keep | 221 | 82 | keep | String offsets and slicing (3); Async and promises (4) |
| 1 | `app/src/settings/servers/` | keep | 524 | 80 | keep | Callback-shaped APIs (9); Insertion-ordered maps and object keys (2) |
| 1 | `app/src/servers/registry/` | keep | 448 | 75 | keep | String offsets and slicing (1); Callback-shaped APIs (11) |
| 1 | `app/src/settings/models/` | keep | 359 | 75 | keep | String offsets and slicing (2); Intl and locale-aware strings (2) |
| 1 | `app/src/settings/about/` | keep | 350 | 72 | keep | Regex features the `regex` crate lacks (1); Reflection and prototypes (4) |
| 1 | `app/src/composer/suggestions/` | caution | 436 | 70 | wasm-bindgen | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 1 | `app/src/session/header/` | keep | 409 | 70 | keep | Callback-shaped APIs (6); Reflection and prototypes (3) |
| 1 | `app/src/settings/about/notices/` | keep | 1030 | 68 | keep | Regex features the `regex` crate lacks (1); Insertion-ordered maps and object keys (3) |
| 1 | `app/src/workspaces/` | keep | 374 | 67 | keep | Async and promises (4); Callback-shaped APIs (3) |
| 1 | `app/src/usage/` | keep | 959 | 64 | keep | Intl and locale-aware strings (7); Callback-shaped APIs (2) |
| 1 | `app/src/new-session/location/` | keep | 878 | 59 | keep | String offsets and slicing (1); Callback-shaped APIs (7) |
| 1 | `app/src/providers/catalog/` | keep | 305 | 59 | keep | String offsets and slicing (2); Async and promises (9) |
| 1 | `app/src/shell/errors/` | keep | 606 | 55 | keep | String offsets and slicing (1); Async and promises (5) |
| 1 | `app/src/new-session/workspace/` | keep | 634 | 52 | keep | Reflection and prototypes (7); Callback-shaped APIs (6) |
| 1 | `app/src/runtime/platform/` | keep | 323 | 51 | keep | String offsets and slicing (2); Callback-shaped APIs (45) |
| 1 | `app/src/shell/routes/` | keep | 536 | 48 | keep | Async and promises (10); Insertion-ordered maps and object keys (8) |
| 1 | `app/src/settings/keybinds/` | keep | 616 | 45 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 1 | `app/src/home/` | keep | 894 | 42 | keep | Date parsing (3); String offsets and slicing (1) |
| 1 | `app/src/settings/general/` | keep | 1169 | 37 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 1 | `app/src/composer/attachments/` | keep | 650 | 34 | keep | String offsets and slicing (4); Callback-shaped APIs (32) |
| 1 | `app/src/runtime/server/global-sync/` | keep | 494 | 32 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 1 | `app/src/shell/notifications/` | keep | 923 | 20 | keep | String offsets and slicing (2); Async and promises (19) |
| 1 | `app/src/automations/` | keep | 766 | 15 | keep | Intl and locale-aware strings (6); Date parsing (3) |
| 1 | `app/src/servers/connect/` | keep | 1546 | 8 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 1 | `app/src/settings/providers/` | keep | 1670 | 8 | keep | String offsets and slicing (7); Intl and locale-aware strings (3) |
| 1 | `app/src/home/projects/` | keep | 1656 | 2 | keep | String offsets and slicing (1); Callback-shaped APIs (44) |
| 1 | `app/src/composer/` | keep | 5837 | 0 | keep | String offsets and slicing (20); Regex features the `regex` crate lacks (5) |
| 1 | `app/src/composer/editor/` | keep | 2984 | 0 | keep | String offsets and slicing (19); Regex features the `regex` crate lacks (3) |
| 1 | `app/src/home/sessions/` | keep | 2802 | 0 | keep | Date parsing (8); String offsets and slicing (5) |
| 1 | `app/src/lab/` | keep | 5040 | 0 | keep | String offsets and slicing (16); Intl and locale-aware strings (3) |
| 1 | `app/src/new-session/` | keep | 4555 | 0 | keep | String offsets and slicing (3); Callback-shaped APIs (47) |
| 1 | `app/src/providers/connect/` | keep | 5446 | 0 | keep | String offsets and slicing (8); Intl and locale-aware strings (6) |
| 1 | `app/src/providers/models/` | keep | 4060 | 0 | keep | String offsets and slicing (11); Intl and locale-aware strings (9) |
| 1 | `app/src/runtime/i18n/` | keep | 94491 | 0 | keep | Regex features the `regex` crate lacks (2); Intl and locale-aware strings (2) |
| 1 | `app/src/runtime/persistence/` | keep | 1958 | 0 | keep | String offsets and slicing (7); Async and promises (129) |
| 1 | `app/src/runtime/plugin/` | keep | 10190 | 0 | keep | String offsets and slicing (29); Regex features the `regex` crate lacks (6) |
| 1 | `app/src/runtime/server/` | keep | 3096 | 0 | keep | String offsets and slicing (13); Regex features the `regex` crate lacks (2) |
| 1 | `app/src/session/` | keep | 5630 | 0 | keep | String offsets and slicing (11); Date parsing (5) |
| 1 | `app/src/session/commands/` | keep | 1972 | 0 | keep | String offsets and slicing (8); Date parsing (5) |
| 1 | `app/src/session/composer/` | keep | 6276 | 0 | keep | String offsets and slicing (22); Date parsing (6) |
| 1 | `app/src/session/requests/` | keep | 3608 | 0 | keep | String offsets and slicing (6); Insertion-ordered maps and object keys (34) |
| 1 | `app/src/session/timeline/` | keep | 6933 | 0 | keep | String offsets and slicing (26); Regex features the `regex` crate lacks (4) |
| 1 | `app/src/settings/` | keep | 3663 | 0 | keep | Intl and locale-aware strings (6); String offsets and slicing (5) |
| 1 | `app/src/settings/workspaces/` | keep | 2572 | 0 | keep | String offsets and slicing (4); Date parsing (2) |
| 1 | `app/src/shell/` | keep | 1656 | 0 | keep | Date parsing (3); Intl and locale-aware strings (1) |
| 1 | `app/src/shell/commands/` | keep | 2432 | 0 | keep | String offsets and slicing (10); Intl and locale-aware strings (2) |
| 1 | `app/src/shell/state/` | keep | 1308 | 0 | keep | String offsets and slicing (20); Insertion-ordered maps and object keys (39) |
| 1 | `app/src/shell/tabs/` | keep | 1473 | 0 | keep | String offsets and slicing (6); Insertion-ordered maps and object keys (23) |
| 1 | `app/src/shell/titlebar/` | keep | 13663 | 0 | keep | String offsets and slicing (31); Intl and locale-aware strings (13) |
| 1 | `app/src/voice/` | keep | 2836 | 0 | keep | String offsets and slicing (13); Regex features the `regex` crate lacks (1) |
| 1 | `app/src/workspaces/files/` | keep | 1256 | 0 | keep | String offsets and slicing (21); Date parsing (1) |
| 1 | `app/src/workspaces/selection/` | keep | 2095 | 0 | keep | String offsets and slicing (38); Regex features the `regex` crate lacks (2) |
| 2 | `app/src/app.tsx` | keep | 126 | 80 | keep | Callback-shaped APIs (1) |
| 2 | `app/component-tests/` | keep | 1285 | 32 | keep | Async and promises (19); Insertion-ordered maps and object keys (16) |
| 3 | `app/src/desktop.ts` | ready | 13 | 100 | wasm-bindgen | - |
| 3 | `app/src/index.ts` | ready | 3 | 100 | wasm-bindgen | - |
| 3 | `app/src/entry.tsx` | keep | 98 | 87 | keep | URL and encoding APIs (2); Dynamic typing (1) |

### 11. @opencode/data-app (`data/app`, node, 11 test files, uses @opencode/data-core, @opencode/ui)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `data/app/src/routes/api/` | ready | 3 | 100 | napi-rs | Async and promises (1) |
| 0 | `data/app/src/entry-client.tsx` | keep | 4 | 99 | keep | Exceptions (1) |
| 0 | `data/app/src/stats-runtime.ts` | caution | 4 | 97 | napi-rs | - |
| 0 | `data/app/script/` | caution | 72 | 80 | napi-rs | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 1 | `data/app/src/routes/stats/api/` | ready | 1 | 100 | napi-rs | - |
| 1 | `data/app/src/context/` | keep | 72 | 88 | keep | - |
| 1 | `data/app/src/i18n.ts` | caution | 460 | 69 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (2) |
| 1 | `data/app/src/og/` | caution | 392 | 49 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 1 | `data/app/src/component/` | keep | 1348 | 0 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (4) |
| 1 | `data/app/src/i18n/` | caution | 6827 | 0 | napi-rs | - |
| 1 | `data/app/src/lib/` | keep | 1943 | 0 | keep | String offsets and slicing (28); Date parsing (15) |
| 1 | `data/app/src/routes/` | keep | 4095 | 0 | keep | String offsets and slicing (25); Intl and locale-aware strings (10) |
| 1 | `data/app/src/share/` | keep | 4495 | 0 | keep | String offsets and slicing (47); Intl and locale-aware strings (16) |
| 2 | `data/app/src/routes/compare/[firstLab]/[firstModel]/[secondLab]/` | keep | 1 | 100 | keep | - |
| 2 | `data/app/src/entry-server.tsx` | keep | 48 | 95 | keep | - |
| 2 | `data/app/src/routes/compare/[firstFamily]/` | keep | 46 | 95 | keep | - |
| 2 | `data/app/src/app.tsx` | keep | 35 | 91 | keep | - |
| 2 | `data/app/src/middleware.ts` | ready | 132 | 81 | napi-rs | Date parsing (1); Async and promises (15) |
| 2 | `data/app/src/routes/embed/` | keep | 123 | 77 | keep | String offsets and slicing (1); Async and promises (2) |
| 2 | `data/app/src/routes/compare/` | keep | 564 | 32 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 2 | `data/app/src/routes/[lab]/` | keep | 2388 | 0 | keep | String offsets and slicing (26); Intl and locale-aware strings (13) |

### 12. @opencode/tui (`tui`, node, 239 test files, uses @opencode/core, @opencode/ui)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `tui/src/attention-sounds.bun.ts` | ready | 6 | 100 | napi-rs | - |
| 0 | `tui/src/attention-sounds.node.ts` | ready | 14 | 100 | napi-rs | State outside the arguments (globals, environment) (2) |
| 0 | `tui/src/devtools/` | keep | 34 | 100 | keep | - |
| 0 | `tui/src/editor-zed-sqlite.bun.ts` | ready | 1 | 100 | napi-rs | - |
| 0 | `tui/src/editor-zed-sqlite.node.ts` | ready | 17 | 100 | napi-rs | - |
| 0 | `tui/src/parsers-config.ts` | ready | 355 | 100 | napi-rs | - |
| 0 | `tui/src/simulation/` | ready | 8 | 100 | napi-rs | Reflection and prototypes (2); Callback-shaped APIs (1) |
| 0 | `tui/src/logo.ts` | ready | 8 | 99 | napi-rs | - |
| 0 | `tui/src/audio.ts` | ready | 44 | 88 | napi-rs | State outside the arguments (globals, environment) (3); Insertion-ordered maps and object keys (1) |
| 0 | `tui/src/routes/session/grouping/` | ready | 233 | 85 | napi-rs | String offsets and slicing (6); Insertion-ordered maps and object keys (1) |
| 0 | `tui/src/config/v1/` | keep | 570 | 70 | keep | String offsets and slicing (1); Insertion-ordered maps and object keys (11) |
| 0 | `tui/src/theme/` | keep | 448 | 55 | keep | Insertion-ordered maps and object keys (7); Dynamic typing (4) |
| 1 | `tui/src/runtime.tsx` | keep | 1 | 100 | keep | - |
| 1 | `tui/src/feature-plugins/home/` | keep | 104 | 98 | keep | - |
| 1 | `tui/src/clipboard.ts` | caution | 63 | 92 | napi-rs | Async and promises (4); Callback-shaped APIs (1) |
| 1 | `tui/src/editor.ts` | caution | 81 | 87 | napi-rs | String offsets and slicing (1); Async and promises (8) |
| 1 | `tui/src/feature-plugins/sidebar/` | keep | 364 | 83 | keep | Intl and locale-aware strings (2) |
| 1 | `tui/src/model-preference.ts` | ready | 184 | 72 | napi-rs | String offsets and slicing (3); Async and promises (8) |
| 1 | `tui/src/attention.ts` | caution | 169 | 68 | napi-rs | String offsets and slicing (2); Callback-shaped APIs (6) |
| 1 | `tui/src/feature-plugins/prompt/` | keep | 525 | 67 | keep | Regex features the `regex` crate lacks (1); Intl and locale-aware strings (1) |
| 1 | `tui/src/editor-zed.ts` | caution | 240 | 65 | napi-rs | String offsets and slicing (3); Intl and locale-aware strings (1) |
| 1 | `tui/src/routes/session/composer/` | keep | 880 | 50 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 1 | `tui/src/config/` | keep | 756 | 31 | keep | String offsets and slicing (1); Insertion-ordered maps and object keys (11) |
| 1 | `tui/src/feature-plugins/system/storybook/` | keep | 1879 | 10 | keep | String offsets and slicing (12); Insertion-ordered maps and object keys (3) |
| 1 | `tui/src/component/` | keep | 11693 | 0 | keep | String offsets and slicing (40); Intl and locale-aware strings (10) |
| 1 | `tui/src/component/prompt/` | keep | 3365 | 0 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (6) |
| 1 | `tui/src/context/` | keep | 3786 | 0 | keep | String offsets and slicing (12); Regex features the `regex` crate lacks (2) |
| 1 | `tui/src/feature-plugins/system/` | keep | 2553 | 0 | keep | String offsets and slicing (9); Intl and locale-aware strings (5) |
| 1 | `tui/src/mini/` | keep | 16564 | 0 | keep | String offsets and slicing (60); Regex features the `regex` crate lacks (5) |
| 1 | `tui/src/plugin/` | keep | 1532 | 0 | keep | String offsets and slicing (5); Intl and locale-aware strings (1) |
| 1 | `tui/src/prompt/` | keep | 876 | 0 | keep | String offsets and slicing (43); Regex features the `regex` crate lacks (6) |
| 1 | `tui/src/routes/session/` | keep | 8196 | 0 | keep | String offsets and slicing (33); Intl and locale-aware strings (12) |
| 1 | `tui/src/ui/` | keep | 3360 | 0 | keep | String offsets and slicing (19); Regex features the `regex` crate lacks (2) |
| 1 | `tui/src/util/` | keep | 1667 | 0 | keep | String offsets and slicing (39); Date parsing (11) |
| 2 | `tui/src/routes/` | keep | 163 | 94 | keep | - |
| 3 | `tui/src/app.tsx` | keep | 1469 | 9 | keep | String offsets and slicing (1); Async and promises (23) |
| 4 | `tui/src/index.tsx` | keep | 2 | 100 | keep | - |

### 13. @opencode/cli (`cli`, node, 75 test files, uses @opencode/protocol, @opencode/server, @opencode/tui)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `cli/src/app-archive.ts` | ready | 29 | 95 | napi-rs | Insertion-ordered maps and object keys (2); URL and encoding APIs (2) |
| 0 | `cli/src/env.ts` | caution | 14 | 93 | napi-rs | Insertion-ordered maps and object keys (2); State outside the arguments (globals, environment) (1) |
| 0 | `cli/src/version.ts` | ready | 24 | 93 | napi-rs | - |
| 0 | `cli/src/shutdown-deadline.ts` | ready | 57 | 91 | napi-rs | Generators (9); Number semantics (1) |
| 0 | `cli/bin/` | ready | 129 | 89 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `cli/src/heap.ts` | ready | 26 | 88 | napi-rs | Generators (5) |
| 0 | `cli/src/cpu-profile.ts` | ready | 67 | 86 | napi-rs | Generators (15); Async and promises (2) |
| 0 | `cli/src/util/` | ready | 49 | 82 | napi-rs | Async and promises (2); Dynamic typing (1) |
| 0 | `cli/src/ssh-askpass.ts` | ready | 32 | 75 | napi-rs | String offsets and slicing (1); Generators (12) |
| 0 | `cli/src/config/` | caution | 420 | 25 | napi-rs | String offsets and slicing (16); Generators (44) |
| 1 | `cli/src/database-path.ts` | caution | 12 | 97 | napi-rs | State outside the arguments (globals, environment) (3) |
| 1 | `cli/src/app-assets.ts` | ready | 53 | 83 | napi-rs | Generators (10); Insertion-ordered maps and object keys (2) |
| 1 | `cli/src/session-target.ts` | caution | 184 | 80 | napi-rs | Async and promises (17); Dynamic typing (1) |
| 1 | `cli/src/mini-host.ts` | caution | 160 | 76 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 1 | `cli/src/ui/` | keep | 326 | 44 | keep | String offsets and slicing (1); Async and promises (23) |
| 1 | `cli/src/acp/` | caution | 3392 | 0 | napi-rs | String offsets and slicing (15); Regex features the `regex` crate lacks (3) |
| 2 | `cli/src/claude-folder-worker.ts` | ready | 1 | 100 | napi-rs | - |
| 2 | `cli/src/mini.ts` | ready | 203 | 79 | napi-rs | Async and promises (14); Callback-shaped APIs (3) |
| 2 | `cli/src/commands/` | ready | 618 | 76 | napi-rs | - |
| 2 | `cli/src/framework/` | ready | 172 | 52 | napi-rs | String offsets and slicing (1); Callback-shaped APIs (12) |
| 2 | `cli/src/services/` | keep | 1951 | 0 | keep | String offsets and slicing (15); Regex features the `regex` crate lacks (8) |
| 3 | `cli/src/commands/handlers/service/` | ready | 85 | 83 | napi-rs | Generators (19) |
| 3 | `cli/src/commands/handlers/debug/` | ready | 133 | 62 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 3 | `cli/src/commands/handlers/machine/` | ready | 201 | 62 | napi-rs | String offsets and slicing (3); Intl and locale-aware strings (1) |
| 3 | `cli/src/server-process.ts` | ready | 235 | 51 | napi-rs | Generators (28); State outside the arguments (globals, environment) (26) |
| 3 | `cli/src/commands/handlers/session/` | caution | 271 | 40 | napi-rs | Intl and locale-aware strings (2); Date parsing (2) |
| 3 | `cli/src/run/` | caution | 839 | 26 | napi-rs | String offsets and slicing (4); Async and promises (75) |
| 3 | `cli/src/commands/handlers/auth/` | caution | 841 | 1 | napi-rs | String offsets and slicing (8); Regex features the `regex` crate lacks (2) |
| 4 | `cli/src/commands/handlers/mcp/` | caution | 250 | 47 | napi-rs | String offsets and slicing (3); Intl and locale-aware strings (3) |
| 4 | `cli/src/commands/handlers/` | caution | 1124 | 0 | napi-rs | String offsets and slicing (13); Date parsing (11) |
| 5 | `cli/src/photon-worker.ts` | ready | 1 | 100 | napi-rs | - |
| 5 | `cli/src/commands/handlers/plugin/` | caution | 391 | 36 | napi-rs | String offsets and slicing (4); Intl and locale-aware strings (2) |
| 6 | `cli/src/index.ts` | ready | 177 | 55 | napi-rs | String offsets and slicing (1); State outside the arguments (globals, environment) (11) |
| 7 | `cli/src/node/` | ready | 95 | 90 | napi-rs | Reflection and prototypes (2); Dynamic typing (1) |
| 7 | `cli/dev/` | keep | 356 | 37 | keep | Async and promises (17); Generators (7) |
| 8 | `cli/script/` | blocked | 1339 | 0 | napi-rs | String offsets and slicing (8); Regex features the `regex` crate lacks (4) |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `vite` | 1 | - | none | Dev server or UI framework: keep in JS. |
| `effect` | 185 | ? | unknown |  |
| `@opencode/util` | 121 | ? | unknown |  |
| `@opencode/schema` | 99 | ? | unknown |  |
| `@opencode/ai` | 19 | ? | unknown |  |
| `@opencode/client` | 16 | ? | unknown |  |
| `@opencode/plugin` | 11 | ? | unknown |  |
| `@effect/platform-node` | 8 | ? | unknown |  |
| `@opencode/script` | 6 | ? | unknown |  |
| `bun` | 6 | ? | unknown |  |
| `immer` | 5 | ? | unknown |  |
| `@clack/prompts` | 4 | ? | unknown |  |
| `@planetscale/database` | 4 | ? | unknown |  |
| `prettier` | 4 | ? | unknown |  |
| `@hona/strobe` | 3 | ? | unknown |  |
| `@opencode/codemode` | 3 | ? | unknown |  |
| `@opentui/core` | 3 | ? | unknown |  |
| `mime-types` | 3 | ? | unknown |  |
| `@agentclientprotocol/sdk` | 2 | ? | unknown |  |
| `@effect/platform-node-shared` | 2 | ? | unknown |  |
| `@opencode/plugin-browser` | 2 | ? | unknown |  |
| `htmlparser2` | 2 | ? | unknown |  |
| `@ai-sdk/provider` | 1 | ? | unknown |  |
| `@anthropic-ai/claude-agent-sdk` | 1 | ? | unknown |  |
| `@effect/sql-sqlite-bun` | 1 | ? | unknown |  |
| `@effect/sql-sqlite-node` | 1 | ? | unknown |  |
| `@ff-labs/fff-bun` | 1 | ? | unknown |  |
| `@ff-labs/fff-node` | 1 | ? | unknown |  |
| `@happy-dom/global-registrator` | 1 | ? | unknown |  |
| `@modelcontextprotocol/client` | 1 | ? | unknown |  |
| `@modelcontextprotocol/core` | 1 | ? | unknown |  |
| `@modelcontextprotocol/server` | 1 | ? | unknown |  |
| `@opencode/pty` | 1 | ? | unknown |  |
| `@opencode/simulation` | 1 | ? | unknown |  |
| `@opentui/solid` | 1 | ? | unknown |  |
| `@parcel/watcher` | 1 | ? | unknown |  |
| `@resvg/resvg-wasm` | 1 | ? | unknown |  |
| `@silvia-odwyer/photon-node` | 1 | ? | unknown |  |
| `@solidjs/start` | 1 | ? | unknown |  |
| `@tailwindcss/vite` | 1 | ? | unknown |  |
| `bun-pty` | 1 | ? | unknown |  |
| `fuzzysort` | 1 | ? | unknown |  |
| `gitlab-ai-provider` | 1 | ? | unknown |  |
| `gray-matter` | 1 | ? | unknown |  |
| `http-proxy-agent` | 1 | ? | unknown |  |
| `https-proxy-agent` | 1 | ? | unknown |  |
| `knobs` | 1 | ? | unknown |  |
| `satori` | 1 | ? | unknown |  |
| `solid-js` | 1 | ? | unknown |  |
| `strip-ansi` | 1 | ? | unknown |  |
| `vite-plugin-pwa` | 1 | ? | unknown |  |
| `vite-plugin-solid` | 1 | ? | unknown |  |
| `wawoff2` | 1 | ? | unknown |  |
| `which` | 1 | ? | unknown |  |
| `drizzle-orm` | 36 | sqlx, diesel, sea-orm | partial | an ORM's dynamic queries need redesign |
| `typescript` | 1 | oxc | partial | Parsing is covered. Type checking has no Rust equivalent. |
| `zod` | 1 | serde, garde | partial | Schemas become types plus validation; error messages will differ. |
| `jsonc-parser` | 5 | jsonc-parser | good | dprint's crate, with a CST for edits. |
| `diff` | 4 | similar | good |  |
| `jose` | 1 | jsonwebtoken | good |  |
| `undici` | 1 | reqwest | good |  |

## Blocked

- `cli/script/`: `vite` has no Rust equivalent.
- `core/src/database/drizzle/internal/`: Uses dynamic code (eval, code built at runtime or computed imports).
- `core/src/filesystem/`: Uses dynamic code (eval, code built at runtime or computed imports).
- `core/src/shell.ts`: Uses dynamic code (eval, code built at runtime or computed imports).
- `opentui-rust/scripts/`: Uses dynamic code (eval, code built at runtime or computed imports).
- `server/script/`: Uses dynamic code (eval, code built at runtime or computed imports).

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic code (eval, code built at runtime, computed import)** (High): eval, code built and run at runtime, and computed imports have no Rust equivalent. Keep this part in the original language or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **Intl and locale-aware strings** (High): `Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) covers them, but engines still differ at the edges: V8 splits a katakana compound such as "ドラゴンクエスト" with its CJK dictionary where ICU4X keeps it whole. Record CJK, Thai and accented inputs, and list a difference you accept in `known-diffs.jsonl`.
- **Date parsing** (High): `Date.parse` and `new Date(string)` accept implementation-defined formats: V8 takes `Wed, 25 Nov 2026 10:00:00 GMT`, `May 1, 21` and `Wed Sep 1 2021 08:43:51 (Coordinated Universal Time)`, rolls `2026-02-30` over to 2 March, and reads a date-time without a zone in local time. No crate parses the same set. Port the formats the data really holds, and test them with a generator of date strings, not only the recorded cases: dates inside other encodings rarely come out of `record` or `fuzz`.
- **URL and encoding APIs** (Medium): `new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for `searchParams`). `atob` validates its input before decoding, `TextDecoder` replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each exactly, and record malformed inputs.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| `app/src/new-session/location/dialog.tsx` | server | `.listen(` at app/src/new-session/location/dialog.tsx:150 |
| `app/src/new-session/workspace/controller.ts` | server | `.listen(` at app/src/new-session/workspace/controller.ts:102 |
| `app/src/runtime/server/client.tsx` | server | `.listen(` at app/src/runtime/server/client.tsx:40 |
| `app/src/runtime/server/runtime.tsx` | server | `.listen(` at app/src/runtime/server/runtime.tsx:219 |
| `app/src/runtime/server/sync.tsx` | server | `.listen(` at app/src/runtime/server/sync.tsx:151 |
| `app/src/session/requests/websearch.ts` | server | `.listen(` at app/src/session/requests/websearch.ts:67 |
| `app/src/shell/notifications/notification.tsx` | server | `.listen(` at app/src/shell/notifications/notification.tsx:451 |
| `app/src/shell/titlebar/recent-sessions.tsx` | server | `.listen(` at app/src/shell/titlebar/recent-sessions.tsx:510 |
| `app/src/shell/titlebar/sidebar-customized.tsx` | server | `.listen(` at app/src/shell/titlebar/sidebar-customized.tsx:733 |
| `cli/bin/opencode.cjs` | cli | `#!/usr/bin/env node` at cli/bin/opencode.cjs:1 |
| `cli/bin/opencode2.cjs` | cli | `#!/usr/bin/env node` at cli/bin/opencode2.cjs:1 |
| `cli/dev/tui.ts` | server | `createServer(` at cli/dev/tui.ts:47 |
| `cli/script/postinstall.mjs` | cli | `#!/usr/bin/env node` at cli/script/postinstall.mjs:1 |
| `core/src/event-logger.ts` | server | `.listen(` at core/src/event-logger.ts:12 |
| `core/src/location-activity.ts` | server | `.listen(` at core/src/location-activity.ts:85 |
| `core/src/location-lifecycle.ts` | server | `.listen(` at core/src/location-lifecycle.ts:47 |
| `core/src/mcp/client.ts` | server | `.listen(` at core/src/mcp/client.ts:1006 |
| `core/src/mcp/oauth.ts` | server | `createServer(` at core/src/mcp/oauth.ts:509 |
| `core/src/plugin/provider/chatgpt.ts` | server | `createServer(` at core/src/plugin/provider/chatgpt.ts:142 |
| `core/src/plugin/provider/digitalocean.ts` | server | `createServer(` at core/src/plugin/provider/digitalocean.ts:57 |
| `core/src/plugin/provider/gitlab.ts` | server | `createServer(` at core/src/plugin/provider/gitlab.ts:196 |
| `core/src/plugin/provider/openai.ts` | server | `createServer(` at core/src/plugin/provider/openai.ts:73 |
| `core/src/plugin/provider/poe.ts` | server | `createServer(` at core/src/plugin/provider/poe.ts:53 |
| `core/src/plugin/provider/snowflake-cortex.ts` | server | `createServer(` at core/src/plugin/provider/snowflake-cortex.ts:116 |
| `server/src/handlers/machine.ts` | server | `.listen(` at server/src/handlers/machine.ts:283 |
| `server/src/process.ts` | server | `createServer(` at server/src/process.ts:188 |
| `tui/src/component/dialog-open.tsx` | server | `.listen(` at tui/src/component/dialog-open.tsx:59 |
| `tui/src/context/event.ts` | server | `.listen(` at tui/src/context/event.ts:13 |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `vite` | yes | 2 | - | none | Dev server or UI framework: keep in JS. |
| `effect` | yes | 227 | ? | unknown |  |
| `@opencode/util` | yes | 163 | ? | unknown |  |
| `@opencode/schema` | yes | 112 | ? | unknown |  |
| `solid-js` | yes | 69 | ? | unknown |  |
| `@opencode/client` | yes | 33 | ? | unknown |  |
| `@solidjs/router` | yes | 29 | ? | unknown |  |
| `@solid-primitives/event-listener` | yes | 27 | ? | unknown |  |
| `@opencode/plugin` | yes | 22 | ? | unknown |  |
| `@opentui/core` | yes | 21 | ? | unknown |  |
| `@opentui/solid` | yes | 20 | ? | unknown |  |
| `@kobalte/core` | yes | 19 | ? | unknown |  |
| `@opencode/ai` | yes | 19 | ? | unknown |  |
| `@opencode/session-ui` | yes | 16 | ? | unknown |  |
| `@solid-primitives/resize-observer` | yes | 15 | ? | unknown |  |
| `@solid-primitives/media` | yes | 12 | ? | unknown |  |
| `@tanstack/solid-query` | yes | 12 | ? | unknown |  |
| `fuzzysort` | yes | 11 | ? | unknown |  |
| `@solidjs/meta` | yes | 10 | ? | unknown |  |
| `@effect/platform-node` | yes | 8 | ? | unknown |  |
| `bun` | no | 7 | ? | unknown |  |
| `@opencode/script` | no | 6 | ? | unknown |  |
| `@solid-primitives/keyed` | yes | 6 | ? | unknown |  |
| `@clack/prompts` | yes | 5 | ? | unknown |  |
| `@solidjs/start` | yes | 5 | ? | unknown |  |
| `immer` | yes | 5 | ? | unknown |  |
| `remeda` | yes | 5 | ? | unknown |  |
| `strip-ansi` | yes | 5 | ? | unknown |  |
| `@opencode/theme` | yes | 4 | ? | unknown |  |
| `@opentui/keymap` | yes | 4 | ? | unknown |  |
| `@planetscale/database` | yes | 4 | ? | unknown |  |
| `prettier` | no | 4 | ? | unknown |  |
| `@dnd-kit/solid` | yes | 3 | ? | unknown |  |
| `@hona/strobe` | no | 3 | ? | unknown |  |
| `@opencode/codemode` | yes | 3 | ? | unknown |  |
| `@sentry/solid` | yes | 3 | ? | unknown |  |
| `mime-types` | yes | 3 | ? | unknown |  |
| `@agentclientprotocol/sdk` | yes | 2 | ? | unknown |  |
| `@dnd-kit/abstract` | yes | 2 | ? | unknown |  |
| `@dnd-kit/dom` | yes | 2 | ? | unknown |  |
| `@effect/platform-node-shared` | yes | 2 | ? | unknown |  |
| `@kitlangton/solid-motion` | yes | 2 | ? | unknown |  |
| `@opencode/plugin-browser` | yes | 2 | ? | unknown |  |
| `@opencode/simulation` | yes | 2 | ? | unknown |  |
| `@solid-primitives/event-bus` | yes | 2 | ? | unknown |  |
| `d3-scale` | yes | 2 | ? | unknown |  |
| `htmlparser2` | yes | 2 | ? | unknown |  |
| `i18n-iso-countries` | yes | 2 | ? | unknown |  |
| `knobs` | yes | 2 | ? | unknown |  |
| `vite-plugin-solid` | no | 2 | ? | unknown |  |
| `wawoff2` | no | 2 | ? | unknown |  |
| `@ai-sdk/provider` | yes | 1 | ? | unknown |  |
| `@anthropic-ai/claude-agent-sdk` | yes | 1 | ? | unknown |  |
| `@clack/core` | yes | 1 | ? | unknown |  |
| `@corvu/drawer` | yes | 1 | ? | unknown |  |
| `@effect/sql-sqlite-bun` | yes | 1 | ? | unknown |  |
| `@effect/sql-sqlite-node` | yes | 1 | ? | unknown |  |
| `@ff-labs/fff-bun` | yes | 1 | ? | unknown |  |
| `@ff-labs/fff-node` | yes | 1 | ? | unknown |  |
| `@happy-dom/global-registrator` | no | 1 | ? | unknown |  |
| `@modelcontextprotocol/client` | yes | 1 | ? | unknown |  |
| `@modelcontextprotocol/core` | yes | 1 | ? | unknown |  |
| `@modelcontextprotocol/server` | yes | 1 | ? | unknown |  |
| `@opencode/gui-plugins` | yes | 1 | ? | unknown |  |
| `@opencode/latex` | yes | 1 | ? | unknown |  |
| `@opencode/locale` | yes | 1 | ? | unknown |  |
| `@opencode/merman` | yes | 1 | ? | unknown |  |
| `@opencode/nav-menus` | yes | 1 | ? | unknown |  |
| `@opencode/pty` | yes | 1 | ? | unknown |  |
| `@opentunnel/client` | yes | 1 | ? | unknown |  |
| `@parcel/watcher` | yes | 1 | ? | unknown |  |
| `@pierre/highlights` | yes | 1 | ? | unknown |  |
| `@pierre/trees` | yes | 1 | ? | unknown |  |
| `@resvg/resvg-wasm` | yes | 1 | ? | unknown |  |
| `@silvia-odwyer/photon-node` | yes | 1 | ? | unknown |  |
| `@solid-primitives/storage` | yes | 1 | ? | unknown |  |
| `@tailwindcss/vite` | no | 1 | ? | unknown |  |
| `@tanstack/solid-virtual` | yes | 1 | ? | unknown |  |
| `bun-pty` | yes | 1 | ? | unknown |  |
| `get-east-asian-width` | yes | 1 | ? | unknown |  |
| `gitlab-ai-provider` | yes | 1 | ? | unknown |  |
| `gray-matter` | yes | 1 | ? | unknown |  |
| `http-proxy-agent` | yes | 1 | ? | unknown |  |
| `https-proxy-agent` | yes | 1 | ? | unknown |  |
| `katex` | yes | 1 | ? | unknown |  |
| `qr-scanner` | yes | 1 | ? | unknown |  |
| `satori` | yes | 1 | ? | unknown |  |
| `solid-refresh` | no | 1 | ? | unknown |  |
| `solid-sonner` | yes | 1 | ? | unknown |  |
| `string-width` | yes | 1 | ? | unknown |  |
| `vite-plugin-pwa` | no | 1 | ? | unknown |  |
| `which` | yes | 1 | ? | unknown |  |
| `@lydell/node-pty` | yes | 0 | ? | unknown |  |
| `@number0/iroh` | yes | 0 | ? | unknown |  |
| `@pierre/diffs` | yes | 0 | ? | unknown |  |
| `@standard-schema/spec` | yes | 0 | ? | unknown |  |
| `nitro` | yes | 0 | ? | unknown |  |
| `solid-list` | yes | 0 | ? | unknown |  |
| `web-tree-sitter` | yes | 0 | ? | unknown |  |
| `drizzle-orm` | yes | 36 | sqlx, diesel, sea-orm | partial | an ORM's dynamic queries need redesign |
| `marked` | yes | 1 | pulldown-cmark, comrak | partial | The HTML differs by flavour and plugins: compare on your own documents. |
| `typescript` | no | 1 | oxc | partial | Parsing is covered. Type checking has no Rust equivalent. |
| `zod` | yes | 1 | serde, garde | partial | Schemas become types plus validation; error messages will differ. |
| `jsonc-parser` | yes | 6 | jsonc-parser | good | dprint's crate, with a CST for edits. |
| `diff` | yes | 4 | similar | good |  |
| `jose` | yes | 1 | jsonwebtoken | good |  |
| `picocolors` | yes | 1 | owo-colors, anstream | good |  |
| `undici` | yes | 1 | reqwest | good |  |
| `ws` | yes | 0 | tokio-tungstenite | good |  |

### Pieces, in port order

- wave 0: `app/happydom.ts` (72 lines)
- wave 0: `app/perf/` (1541 lines)
- wave 0: `app/public/` (27 lines)
- wave 0: `app/vite.icons.ts` (57 lines)
- wave 0: `app/vite.js` (105 lines)
- wave 0: `app/vite.pwa.ts` (55 lines)
- wave 0: `cli/bin/` (129 lines)
- wave 0: `cli/src/app-archive.ts` (29 lines)
- wave 0: `cli/src/config/` (420 lines)
- wave 0: `cli/src/cpu-profile.ts` (67 lines)
- wave 0: `cli/src/env.ts` (14 lines)
- wave 0: `cli/src/heap.ts` (26 lines)
- wave 0: `cli/src/shutdown-deadline.ts` (57 lines)
- wave 0: `cli/src/ssh-askpass.ts` (32 lines)
- wave 0: `cli/src/util/` (49 lines)
- wave 0: `cli/src/version.ts` (24 lines)
- wave 0: `core/src/app.ts` (23 lines)
- wave 0: `core/src/database/drizzle/internal/` (130 lines)
- wave 0: `core/src/effect/client-tls/` (29 lines)
- wave 0: `core/src/effect/websocket-constructor/` (74 lines)
- wave 0: `core/src/event/` (24 lines)
- wave 0: `core/src/experimental/` (140 lines)
- wave 0: `core/src/file-retention.ts` (21 lines)
- wave 0: `core/src/flag/` (46 lines)
- wave 0: `core/src/integration/` (19 lines)
- wave 0: `core/src/mime.ts` (66 lines)
- wave 0: `core/src/model-retry.ts` (99 lines)
- wave 0: `core/src/models-dev/` (185 lines)
- wave 0: `core/src/oauth/` (260 lines)
- wave 0: `core/src/plugin/skill/opencode/` (70 lines)
- wave 0: `core/src/pty/` (175 lines)
- wave 0: `core/src/repository.ts` (169 lines)
- wave 0: `core/src/schema.ts` (19 lines)
- wave 0: `core/src/shared-cache.ts` (74 lines)
- wave 0: `core/src/space/` (22 lines)
- wave 0: `core/src/state.ts` (200 lines)
- wave 0: `core/src/util/` (220 lines)
- wave 0: `core/src/vcs/` (85 lines)
- wave 0: `data/app/script/` (72 lines)
- wave 0: `data/app/src/routes/api/` (3 lines)
- wave 0: `data/app/src/stats-runtime.ts` (4 lines)
- wave 0: `data/core/src/database/` (189 lines)
- wave 0: `data/core/src/resource.ts` (56 lines)
- wave 0: `data/server/src/schedule.ts` (26 lines)
- wave 0: `data/server/src/sync.ts` (7 lines)
- wave 0: `opentui-native/scripts/` (441 lines)
- wave 0: `opentui-rust/scripts/` (228 lines)
- wave 0: `protocol/src/errors.ts` (354 lines)
- wave 0: `protocol/src/simulation.ts` (619 lines)
- wave 0: `sdk/script/` (266 lines)
- wave 0: `sdk/src/contracts.ts` (26 lines)
- wave 0: `sdk/src/logging.ts` (63 lines)
- wave 0: `sdk/src/tool.ts` (3 lines)
- wave 0: `server/src/auth.ts` (51 lines)
- wave 0: `server/src/content-headers.ts` (23 lines)
- wave 0: `server/src/cors.ts` (28 lines)
- wave 0: `server/src/event-feed.ts` (128 lines)
- wave 0: `server/src/media-uri.ts` (7 lines)
- wave 0: `server/src/options.ts` (63 lines)
- wave 0: `server/src/pairing.ts` (28 lines)
- wave 0: `server/src/range.ts` (14 lines)
- wave 0: `server/src/request-tracing.ts` (7 lines)
- wave 0: `server/src/service-status.ts` (25 lines)
- wave 0: `tui/src/attention-sounds.bun.ts` (6 lines)
- wave 0: `tui/src/attention-sounds.node.ts` (14 lines)
- wave 0: `tui/src/audio.ts` (44 lines)
- wave 0: `tui/src/editor-zed-sqlite.bun.ts` (1 line)
- wave 0: `tui/src/editor-zed-sqlite.node.ts` (17 lines)
- wave 0: `tui/src/logo.ts` (8 lines)
- wave 0: `tui/src/parsers-config.ts` (355 lines)
- wave 0: `tui/src/routes/session/grouping/` (233 lines)
- wave 0: `tui/src/simulation/` (8 lines)
- wave 0: `ui/src/components/app-icons/` (19 lines)
- wave 0: `ui/src/components/file-icons/` (1563 lines)
- wave 0: `ui/src/components/provider-icons/` (108 lines)
- wave 0: `ui/src/i18n/` (25448 lines)
- wave 1: `app/src/composer/history/` (174 lines)
- wave 1: `app/src/composer/suggestions/` (436 lines)
- wave 1: `cli/src/acp/` (3392 lines)
- wave 1: `cli/src/app-assets.ts` (53 lines)
- wave 1: `cli/src/database-path.ts` (12 lines)
- wave 1: `cli/src/mini-host.ts` (160 lines)
- wave 1: `cli/src/session-target.ts` (184 lines)
- wave 1: `core/src/blob-store.ts` (93 lines)
- wave 1: `core/src/database/drizzle/sqlite-core/effect/` (1965 lines)
- wave 1: `core/src/formatter/` (272 lines)
- wave 1: `core/src/plugin/provider/claude-agent/claude/`, `core/src/plugin/provider/claude-agent/language-model/`, `core/src/plugin/provider/claude-agent/sync/`, `core/src/plugin/provider/claude-agent/tools/`, tangled: one piece (2070 lines)
- wave 1: `core/src/ripgrep/` (143 lines)
- wave 1: `data/app/src/i18n.ts`, `data/app/src/i18n/`, tangled: one piece (7287 lines)
- wave 1: `data/app/src/og/` (392 lines)
- wave 1: `data/app/src/routes/stats/api/` (1 line)
- wave 1: `data/core/src/config.ts` (18 lines)
- wave 1: `data/core/src/database.ts` (60 lines)
- wave 1: `data/core/src/ensure-unique-users.ts` (47 lines)
- wave 1: `data/core/src/r2-sql.ts` (163 lines)
- wave 1: `data/server/src/cron.ts` (48 lines)
- wave 1: `data/server/src/workflow.ts` (65 lines)
- wave 1: `protocol/src/groups/`, `protocol/src/groups/experimental/`, tangled: one piece (3987 lines)
- wave 1: `protocol/src/middleware/` (11 lines)
- wave 1: `sdk/src/effect/`, `sdk/src/internal/`, `sdk/src/opencode.ts`, tangled: one piece (560 lines)
- wave 1: `server/src/request-site.ts` (26 lines)
- wave 1: `server/src/server-info.ts` (36 lines)
- wave 1: `server/src/space-store.ts` (278 lines)
- wave 1: `tui/src/attention.ts` (169 lines)
- wave 1: `tui/src/clipboard.ts` (63 lines)
- wave 1: `tui/src/editor-zed.ts` (240 lines)
- wave 1: `tui/src/editor.ts` (81 lines)
- wave 1: `tui/src/model-preference.ts` (184 lines)
- wave 1: `ui/perf/` (21 lines)
- wave 1: `ui/src/icons/` (734 lines)
- wave 1: `ui/src/motion-tuning.ts` (248 lines)
- wave 2: `cli/src/claude-folder-worker.ts` (1 line)
- wave 2: `cli/src/commands/`, `cli/src/framework/`, tangled: one piece (790 lines)
- wave 2: `cli/src/mini.ts` (203 lines)
- wave 2: `core/src/database/drizzle/effect-sqlite/` (184 lines)
- wave 2: `data/app/src/middleware.ts` (132 lines)
- wave 2: `data/core/src/domain/` (3254 lines)
- wave 2: `data/core/src/migrate.ts` (29 lines)
- wave 2: `data/server/src/worker.ts` (2 lines)
- wave 2: `protocol/src/api.ts` (253 lines)
- wave 2: `sdk/src/index.ts` (5 lines)
- wave 2: `sdk/src/workerd.ts` (40 lines)
- wave 2: `server/src/api.ts`, `server/src/handlers/`, `server/src/handlers/experimental/`, `server/src/location.ts`, `server/src/middleware/`, tangled: one piece (4417 lines)
- wave 2: `ui/src/motion-tuning-features.ts` (103 lines)
- wave 2: `ui/src/motion-tuning-fields.ts` (25 lines)
- wave 2: `ui/src/theme/v2/` (775 lines)
- wave 3: `app/src/desktop.ts` (13 lines)
- wave 3: `app/src/index.ts` (3 lines)
- wave 3: `cli/src/commands/handlers/auth/` (841 lines)
- wave 3: `cli/src/commands/handlers/debug/` (133 lines)
- wave 3: `cli/src/commands/handlers/machine/` (201 lines)
- wave 3: `cli/src/commands/handlers/service/` (85 lines)
- wave 3: `cli/src/commands/handlers/session/` (271 lines)
- wave 3: `cli/src/run/` (839 lines)
- wave 3: `cli/src/server-process.ts` (235 lines)
- wave 3: `core/src/database/drizzle/` (4 lines)
- wave 3: `data/core/src/honeycomb-backfill.ts` (916 lines)
- wave 3: `data/core/src/runtime.ts` (16 lines)
- wave 3: `data/core/src/sync-range.ts` (36 lines)
- wave 3: `protocol/src/client.ts` (113 lines)
- wave 3: `server/src/handlers.ts` (71 lines)
- wave 3: `server/src/workerd-machine-link.ts` (271 lines)
- wave 3: `ui/script/` (253 lines)
- wave 4: `cli/src/commands/handlers/` (1124 lines)
- wave 4: `cli/src/commands/handlers/mcp/` (250 lines)
- wave 4: `core/src/agent.ts`, `core/src/aisdk-native.ts`, `core/src/aisdk.ts`, `core/src/artifact.ts`, `core/src/automation.ts`, `core/src/automation/`, `core/src/bus.ts`, `core/src/codemode/`, `core/src/command.ts`, `core/src/config.ts`, `core/src/config/`, `core/src/config/plugin/`, `core/src/console-access.ts`, `core/src/credential.ts`, `core/src/credential/`, `core/src/database/`, `core/src/database/migration/`, `core/src/effect/`, `core/src/environment/`, `core/src/file-access.ts`, `core/src/file-mutation.ts`, `core/src/file-write.ts`, `core/src/filesystem.ts`, `core/src/filesystem/`, `core/src/flag.ts`, `core/src/form.ts`, `core/src/formatter.ts`, `core/src/generate.ts`, `core/src/git.ts`, `core/src/github-copilot/`, `core/src/image.ts`, `core/src/image/`, `core/src/instance.ts`, `core/src/instance/`, `core/src/instruction-discovery.ts`, `core/src/instructions/`, `core/src/integration.ts`, `core/src/job.ts`, `core/src/job/`, `core/src/kv.ts`, `core/src/kv/`, `core/src/location-lifecycle.ts`, `core/src/location-service-map.ts`, `core/src/location-services.ts`, `core/src/location.ts`, `core/src/machine/`, `core/src/managed-policy.ts`, `core/src/mcp/`, `core/src/modal/`, `core/src/model-resolver.ts`, `core/src/model.ts`, `core/src/models-dev.ts`, `core/src/permission.ts`, `core/src/permission/`, `core/src/persistent-pty.ts`, `core/src/persistent-pty/`, `core/src/plugin.ts`, `core/src/plugin/`, `core/src/plugin/provider/`, `core/src/plugin/provider/claude-agent/`, `core/src/plugin/vcs/`, `core/src/plugin/websearch/`, `core/src/project.ts`, `core/src/project/`, `core/src/provider.ts`, `core/src/pty.ts`, `core/src/reference.ts`, `core/src/reference/`, `core/src/repository-cache.ts`, `core/src/ripgrep.ts`, `core/src/rpc.ts`, `core/src/session.ts`, `core/src/session/`, `core/src/session/execution/`, `core/src/session/runner/`, `core/src/shell.ts`, `core/src/shell/`, `core/src/skill.ts`, `core/src/skill/`, `core/src/snapshot.ts`, `core/src/tool-output.ts`, `core/src/tool.ts`, `core/src/tool/`, `core/src/tool/plugin/`, `core/src/usage-limits.ts`, `core/src/v1/config/`, `core/src/variant.ts`, `core/src/vcs.ts`, `core/src/video-generation.ts`, `core/src/voice.ts`, `core/src/websearch.ts`, `core/src/wellknown.ts`, `core/src/wellknown/`, `core/src/workspace.ts`, `core/src/workspace/`, `core/src/worktree.ts`, `core/src/worktree/`, tangled: one piece (78357 lines)
- wave 4: `data/core/src/stat-sync.ts` (271 lines)
- wave 4: `protocol/script/` (146 lines)
- wave 4: `server/src/routes.ts` (249 lines)
- wave 5: `cli/src/commands/handlers/plugin/` (391 lines)
- wave 5: `cli/src/photon-worker.ts` (1 line)
- wave 5: `core/perf/` (579 lines)
- wave 5: `core/script/` (1520 lines)
- wave 5: `core/src/account/` (31 lines)
- wave 5: `core/src/event-logger.ts` (15 lines)
- wave 5: `core/src/location-activity.ts` (146 lines)
- wave 5: `core/src/push/` (873 lines)
- wave 5: `core/src/space.ts` (196 lines)
- wave 5: `data/core/src/index.ts` (11 lines)
- wave 5: `server/src/fetch.ts` (46 lines)
- wave 5: `server/src/process.ts` (256 lines)
- wave 6: `cli/src/index.ts` (177 lines)
- wave 6: `server/src/workerd.ts` (105 lines)
- wave 7: `cli/src/node/` (95 lines)
- wave 7: `server/script/` (488 lines)
- wave 8: `cli/script/` (1339 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through app/src/new-session/location/dialog.tsx, app/src/new-session/workspace/controller.ts, app/src/runtime/server/client.tsx, app/src/runtime/server/runtime.tsx, app/src/runtime/server/sync.tsx, app/src/session/requests/websearch.ts, app/src/shell/notifications/notification.tsx, app/src/shell/titlebar/recent-sessions.tsx, app/src/shell/titlebar/sidebar-customized.tsx, cli/bin/opencode.cjs, cli/bin/opencode2.cjs, cli/dev/tui.ts, cli/script/postinstall.mjs, core/src/event-logger.ts, core/src/location-activity.ts, core/src/location-lifecycle.ts, core/src/mcp/client.ts, core/src/mcp/oauth.ts, core/src/plugin/provider/chatgpt.ts, core/src/plugin/provider/digitalocean.ts, core/src/plugin/provider/gitlab.ts, core/src/plugin/provider/openai.ts, core/src/plugin/provider/poe.ts, core/src/plugin/provider/snowflake-cortex.ts, server/src/handlers/machine.ts, server/src/process.ts, tui/src/component/dialog-open.tsx, tui/src/context/event.ts. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (keep app/component-tests/): app/component-tests/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D3** (keep app/src/app.tsx): app/src/app.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D4** (keep app/src/automations/): app/src/automations/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D5** (keep app/src/composer/): app/src/composer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D6** (keep app/src/composer/attachments/): app/src/composer/attachments/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D7** (keep app/src/composer/editor/): app/src/composer/editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D8** (keep app/src/entry.tsx): app/src/entry.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D9** (keep app/src/home/): app/src/home/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D10** (keep app/src/home/projects/): app/src/home/projects/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D11** (keep app/src/home/sessions/): app/src/home/sessions/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D12** (keep app/src/home/start/): app/src/home/start/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D13** (keep app/src/lab/): app/src/lab/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D14** (keep app/src/new-session/): app/src/new-session/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D15** (keep app/src/new-session/location/): app/src/new-session/location/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D16** (keep app/src/new-session/project/): app/src/new-session/project/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D17** (keep app/src/new-session/workspace/): app/src/new-session/workspace/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D18** (keep app/src/providers/): app/src/providers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D19** (keep app/src/providers/catalog/): app/src/providers/catalog/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D20** (keep app/src/providers/connect/): app/src/providers/connect/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D21** (keep app/src/providers/models/): app/src/providers/models/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D22** (keep app/src/runtime/): app/src/runtime/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D23** (keep app/src/runtime/i18n/): app/src/runtime/i18n/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D24** (keep app/src/runtime/persistence/): app/src/runtime/persistence/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D25** (keep app/src/runtime/platform/): app/src/runtime/platform/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D26** (keep app/src/runtime/plugin/): app/src/runtime/plugin/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D27** (keep app/src/runtime/server/): app/src/runtime/server/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D28** (keep app/src/runtime/server/global-sync/): app/src/runtime/server/global-sync/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D29** (keep app/src/runtime/server/server-sync/): app/src/runtime/server/server-sync/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D30** (keep app/src/servers/connect/): app/src/servers/connect/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D31** (keep app/src/servers/registry/): app/src/servers/registry/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D32** (keep app/src/session/): app/src/session/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D33** (keep app/src/session/commands/): app/src/session/commands/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D34** (keep app/src/session/composer/): app/src/session/composer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D35** (keep app/src/session/header/): app/src/session/header/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D36** (keep app/src/session/requests/): app/src/session/requests/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D37** (keep app/src/session/timeline/): app/src/session/timeline/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D38** (keep app/src/settings/): app/src/settings/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D39** (keep app/src/settings/about/): app/src/settings/about/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D40** (keep app/src/settings/about/notices/): app/src/settings/about/notices/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D41** (keep app/src/settings/appearance/): app/src/settings/appearance/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D42** (keep app/src/settings/experimental/): app/src/settings/experimental/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D43** (keep app/src/settings/general/): app/src/settings/general/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D44** (keep app/src/settings/keybinds/): app/src/settings/keybinds/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D45** (keep app/src/settings/models/): app/src/settings/models/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D46** (keep app/src/settings/notifications/): app/src/settings/notifications/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D47** (keep app/src/settings/providers/): app/src/settings/providers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D48** (keep app/src/settings/servers/): app/src/settings/servers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D49** (keep app/src/settings/workspaces/): app/src/settings/workspaces/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D50** (keep app/src/shell/): app/src/shell/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D51** (keep app/src/shell/commands/): app/src/shell/commands/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D52** (keep app/src/shell/deep-links/): app/src/shell/deep-links/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D53** (keep app/src/shell/errors/): app/src/shell/errors/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D54** (keep app/src/shell/layout/): app/src/shell/layout/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D55** (keep app/src/shell/notifications/): app/src/shell/notifications/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D56** (keep app/src/shell/routes/): app/src/shell/routes/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D57** (keep app/src/shell/state/): app/src/shell/state/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D58** (keep app/src/shell/tabs/): app/src/shell/tabs/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D59** (keep app/src/shell/titlebar/): app/src/shell/titlebar/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D60** (keep app/src/tips/): app/src/tips/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D61** (keep app/src/usage/): app/src/usage/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D62** (keep app/src/voice/): app/src/voice/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D63** (keep app/src/workspaces/): app/src/workspaces/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D64** (keep app/src/workspaces/files/): app/src/workspaces/files/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D65** (keep app/src/workspaces/selection/): app/src/workspaces/selection/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D66** (keep cli/dev/): cli/dev/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D67** (keep cli/src/services/): cli/src/services/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D68** (keep cli/src/ui/): cli/src/ui/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D69** (keep data/app/src/app.tsx): data/app/src/app.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D70** (keep data/app/src/component/): data/app/src/component/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D71** (keep data/app/src/context/): data/app/src/context/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D72** (keep data/app/src/entry-client.tsx): data/app/src/entry-client.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D73** (keep data/app/src/entry-server.tsx): data/app/src/entry-server.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D74** (keep data/app/src/lib/): data/app/src/lib/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D75** (keep data/app/src/routes/): data/app/src/routes/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D76** (keep data/app/src/routes/[lab]/): data/app/src/routes/[lab]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D77** (keep data/app/src/routes/compare/): data/app/src/routes/compare/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D78** (keep data/app/src/routes/compare/[firstFamily]/): data/app/src/routes/compare/[firstFamily]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D79** (keep data/app/src/routes/compare/[firstLab]/[firstModel]/[secondLab]/): data/app/src/routes/compare/[firstLab]/[firstModel]/[secondLab]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D80** (keep data/app/src/routes/embed/): data/app/src/routes/embed/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D81** (keep data/app/src/share/): data/app/src/share/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D82** (keep tui/src/app.tsx): tui/src/app.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D83** (keep tui/src/component/): tui/src/component/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D84** (keep tui/src/component/prompt/): tui/src/component/prompt/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D85** (keep tui/src/config/): tui/src/config/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D86** (keep tui/src/config/v1/): tui/src/config/v1/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D87** (keep tui/src/context/): tui/src/context/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D88** (keep tui/src/devtools/): tui/src/devtools/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D89** (keep tui/src/feature-plugins/home/): tui/src/feature-plugins/home/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D90** (keep tui/src/feature-plugins/prompt/): tui/src/feature-plugins/prompt/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D91** (keep tui/src/feature-plugins/sidebar/): tui/src/feature-plugins/sidebar/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D92** (keep tui/src/feature-plugins/system/): tui/src/feature-plugins/system/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D93** (keep tui/src/feature-plugins/system/storybook/): tui/src/feature-plugins/system/storybook/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D94** (keep tui/src/index.tsx): tui/src/index.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D95** (keep tui/src/mini/): tui/src/mini/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D96** (keep tui/src/plugin/): tui/src/plugin/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D97** (keep tui/src/prompt/): tui/src/prompt/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D98** (keep tui/src/routes/): tui/src/routes/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D99** (keep tui/src/routes/session/): tui/src/routes/session/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D100** (keep tui/src/routes/session/composer/): tui/src/routes/session/composer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D101** (keep tui/src/runtime.tsx): tui/src/runtime.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D102** (keep tui/src/theme/): tui/src/theme/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D103** (keep tui/src/ui/): tui/src/ui/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D104** (keep tui/src/util/): tui/src/util/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D105** (keep ui/src/actions/button/): ui/src/actions/button/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D106** (keep ui/src/actions/icon-button/): ui/src/actions/icon-button/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D107** (keep ui/src/actions/split-button/): ui/src/actions/split-button/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D108** (keep ui/src/components/): ui/src/components/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D109** (keep ui/src/context/): ui/src/context/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D110** (keep ui/src/data-display/accordion/): ui/src/data-display/accordion/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D111** (keep ui/src/data-display/avatar/): ui/src/data-display/avatar/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D112** (keep ui/src/data-display/badge/): ui/src/data-display/badge/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D113** (keep ui/src/data-display/diff-changes/): ui/src/data-display/diff-changes/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D114** (keep ui/src/data-display/keybind/): ui/src/data-display/keybind/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D115** (keep ui/src/data-display/line-comment/): ui/src/data-display/line-comment/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D116** (keep ui/src/data-display/project-avatar/): ui/src/data-display/project-avatar/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D117** (keep ui/src/feedback/activity-ring/): ui/src/feedback/activity-ring/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D118** (keep ui/src/feedback/loader/): ui/src/feedback/loader/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D119** (keep ui/src/feedback/progress-circle/): ui/src/feedback/progress-circle/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D120** (keep ui/src/feedback/toast/): ui/src/feedback/toast/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D121** (keep ui/src/forms/checkbox/): ui/src/forms/checkbox/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D122** (keep ui/src/forms/field/): ui/src/forms/field/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D123** (keep ui/src/forms/inline-input/): ui/src/forms/inline-input/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D124** (keep ui/src/forms/radio/): ui/src/forms/radio/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D125** (keep ui/src/forms/redirect-paste/): ui/src/forms/redirect-paste/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D126** (keep ui/src/forms/search-list/): ui/src/forms/search-list/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D127** (keep ui/src/forms/select/): ui/src/forms/select/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D128** (keep ui/src/forms/switch/): ui/src/forms/switch/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D129** (keep ui/src/forms/text-input/): ui/src/forms/text-input/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D130** (keep ui/src/forms/textarea/): ui/src/forms/textarea/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D131** (keep ui/src/forms/typeahead/): ui/src/forms/typeahead/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D132** (keep ui/src/hooks/): ui/src/hooks/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D133** (keep ui/src/icons/icon/): ui/src/icons/icon/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D134** (keep ui/src/layout/divider/): ui/src/layout/divider/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D135** (keep ui/src/motion/): ui/src/motion/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D136** (keep ui/src/navigation/): ui/src/navigation/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D137** (keep ui/src/navigation/menu/): ui/src/navigation/menu/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D138** (keep ui/src/navigation/segmented-control/): ui/src/navigation/segmented-control/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D139** (keep ui/src/navigation/tabs/): ui/src/navigation/tabs/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D140** (keep ui/src/overlays/dialog/): ui/src/overlays/dialog/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D141** (keep ui/src/overlays/mcp-sign-in/): ui/src/overlays/mcp-sign-in/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D142** (keep ui/src/overlays/tooltip/): ui/src/overlays/tooltip/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D143** (keep ui/src/storybook/): ui/src/storybook/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D144** (keep ui/src/styles/): ui/src/styles/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D145** (keep ui/src/theme/): ui/src/theme/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D146** (keep ui/src/typography/slash/): ui/src/typography/slash/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D147** (keep ui/src/typography/text-shimmer/): ui/src/typography/text-shimmer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D148** (keep ui/src/typography/wordmark/): ui/src/typography/wordmark/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D149** (blocked cli/script/): cli/script/ is blocked: `vite` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D150** (blocked core/src/database/drizzle/internal/): core/src/database/drizzle/internal/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D151** (blocked core/src/filesystem/): core/src/filesystem/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D152** (blocked core/src/shell.ts): core/src/shell.ts is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D153** (blocked opentui-rust/scripts/): opentui-rust/scripts/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D154** (blocked server/script/): server/script/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D155** (dependency vite): No crate does what vite does (used by 2 units; Dev server or UI framework: keep in JS). Reimplement what the app uses, or drop the feature?

> Reimplement only the part the app uses, proved by its recorded cases

**D156** (dependency effect): Which crate replaces effect (used by 227 units)?

> Research it against primary sources into rust/research/effect.md before porting what uses it

**D157** (dependency @opencode/util): Which crate replaces @opencode/util (used by 163 units)?

> Research it against primary sources into rust/research/@opencode-util.md before porting what uses it

**D158** (dependency @opencode/schema): Which crate replaces @opencode/schema (used by 112 units)?

> Research it against primary sources into rust/research/@opencode-schema.md before porting what uses it

**D159** (dependency solid-js): Which crate replaces solid-js (used by 69 units)?

> Research it against primary sources into rust/research/solid-js.md before porting what uses it

**D160** (dependency @opencode/client): Which crate replaces @opencode/client (used by 33 units)?

> Research it against primary sources into rust/research/@opencode-client.md before porting what uses it

**D161** (dependency @solidjs/router): Which crate replaces @solidjs/router (used by 29 units)?

> Research it against primary sources into rust/research/@solidjs-router.md before porting what uses it

**D162** (dependency @solid-primitives/event-listener): Which crate replaces @solid-primitives/event-listener (used by 27 units)?

> Research it against primary sources into rust/research/@solid-primitives-event-listener.md before porting what uses it

**D163** (dependency @opencode/plugin): Which crate replaces @opencode/plugin (used by 22 units)?

> Research it against primary sources into rust/research/@opencode-plugin.md before porting what uses it

**D164** (dependency @opentui/core): Which crate replaces @opentui/core (used by 21 units)?

> Research it against primary sources into rust/research/@opentui-core.md before porting what uses it

**D165** (dependency @opentui/solid): Which crate replaces @opentui/solid (used by 20 units)?

> Research it against primary sources into rust/research/@opentui-solid.md before porting what uses it

**D166** (dependency @kobalte/core): Which crate replaces @kobalte/core (used by 19 units)?

> Research it against primary sources into rust/research/@kobalte-core.md before porting what uses it

**D167** (dependency @opencode/ai): Which crate replaces @opencode/ai (used by 19 units)?

> Research it against primary sources into rust/research/@opencode-ai.md before porting what uses it

**D168** (dependency @opencode/session-ui): Which crate replaces @opencode/session-ui (used by 16 units)?

> Research it against primary sources into rust/research/@opencode-session-ui.md before porting what uses it

**D169** (dependency @solid-primitives/resize-observer): Which crate replaces @solid-primitives/resize-observer (used by 15 units)?

> Research it against primary sources into rust/research/@solid-primitives-resize-observer.md before porting what uses it

**D170** (dependency @solid-primitives/media): Which crate replaces @solid-primitives/media (used by 12 units)?

> Research it against primary sources into rust/research/@solid-primitives-media.md before porting what uses it

**D171** (dependency @tanstack/solid-query): Which crate replaces @tanstack/solid-query (used by 12 units)?

> Research it against primary sources into rust/research/@tanstack-solid-query.md before porting what uses it

**D172** (dependency fuzzysort): Which crate replaces fuzzysort (used by 11 units)?

> Research it against primary sources into rust/research/fuzzysort.md before porting what uses it

**D173** (dependency @solidjs/meta): Which crate replaces @solidjs/meta (used by 10 units)?

> Research it against primary sources into rust/research/@solidjs-meta.md before porting what uses it

**D174** (dependency @effect/platform-node): Which crate replaces @effect/platform-node (used by 8 units)?

> Research it against primary sources into rust/research/@effect-platform-node.md before porting what uses it

**D175** (dependency bun): Which crate replaces bun (used by 7 units)?

> Research it against primary sources into rust/research/bun.md before porting what uses it

**D176** (dependency @opencode/script): Which crate replaces @opencode/script (used by 6 units)?

> Research it against primary sources into rust/research/@opencode-script.md before porting what uses it

**D177** (dependency @solid-primitives/keyed): Which crate replaces @solid-primitives/keyed (used by 6 units)?

> Research it against primary sources into rust/research/@solid-primitives-keyed.md before porting what uses it

**D178** (dependency @clack/prompts): Which crate replaces @clack/prompts (used by 5 units)?

> Research it against primary sources into rust/research/@clack-prompts.md before porting what uses it

**D179** (dependency @solidjs/start): Which crate replaces @solidjs/start (used by 5 units)?

> Research it against primary sources into rust/research/@solidjs-start.md before porting what uses it

**D180** (dependency immer): Which crate replaces immer (used by 5 units)?

> Research it against primary sources into rust/research/immer.md before porting what uses it

**D181** (dependency remeda): Which crate replaces remeda (used by 5 units)?

> Research it against primary sources into rust/research/remeda.md before porting what uses it

**D182** (dependency strip-ansi): Which crate replaces strip-ansi (used by 5 units)?

> Research it against primary sources into rust/research/strip-ansi.md before porting what uses it

**D183** (dependency @opencode/theme): Which crate replaces @opencode/theme (used by 4 units)?

> Research it against primary sources into rust/research/@opencode-theme.md before porting what uses it

**D184** (dependency @opentui/keymap): Which crate replaces @opentui/keymap (used by 4 units)?

> Research it against primary sources into rust/research/@opentui-keymap.md before porting what uses it

**D185** (dependency @planetscale/database): Which crate replaces @planetscale/database (used by 4 units)?

> Research it against primary sources into rust/research/@planetscale-database.md before porting what uses it

**D186** (dependency prettier): Which crate replaces prettier (used by 4 units)?

> Research it against primary sources into rust/research/prettier.md before porting what uses it

**D187** (dependency @dnd-kit/solid): Which crate replaces @dnd-kit/solid (used by 3 units)?

> Research it against primary sources into rust/research/@dnd-kit-solid.md before porting what uses it

**D188** (dependency @hona/strobe): Which crate replaces @hona/strobe (used by 3 units)?

> Research it against primary sources into rust/research/@hona-strobe.md before porting what uses it

**D189** (dependency @opencode/codemode): Which crate replaces @opencode/codemode (used by 3 units)?

> Research it against primary sources into rust/research/@opencode-codemode.md before porting what uses it

**D190** (dependency @sentry/solid): Which crate replaces @sentry/solid (used by 3 units)?

> Research it against primary sources into rust/research/@sentry-solid.md before porting what uses it

**D191** (dependency mime-types): Which crate replaces mime-types (used by 3 units)?

> Research it against primary sources into rust/research/mime-types.md before porting what uses it

**D192** (dependency @agentclientprotocol/sdk): Which crate replaces @agentclientprotocol/sdk (used by 2 units)?

> Research it against primary sources into rust/research/@agentclientprotocol-sdk.md before porting what uses it

**D193** (dependency @dnd-kit/abstract): Which crate replaces @dnd-kit/abstract (used by 2 units)?

> Research it against primary sources into rust/research/@dnd-kit-abstract.md before porting what uses it

**D194** (dependency @dnd-kit/dom): Which crate replaces @dnd-kit/dom (used by 2 units)?

> Research it against primary sources into rust/research/@dnd-kit-dom.md before porting what uses it

**D195** (dependency @effect/platform-node-shared): Which crate replaces @effect/platform-node-shared (used by 2 units)?

> Research it against primary sources into rust/research/@effect-platform-node-shared.md before porting what uses it

**D196** (dependency @kitlangton/solid-motion): Which crate replaces @kitlangton/solid-motion (used by 2 units)?

> Research it against primary sources into rust/research/@kitlangton-solid-motion.md before porting what uses it

**D197** (dependency @opencode/plugin-browser): Which crate replaces @opencode/plugin-browser (used by 2 units)?

> Research it against primary sources into rust/research/@opencode-plugin-browser.md before porting what uses it

**D198** (dependency @opencode/simulation): Which crate replaces @opencode/simulation (used by 2 units)?

> Research it against primary sources into rust/research/@opencode-simulation.md before porting what uses it

**D199** (dependency @solid-primitives/event-bus): Which crate replaces @solid-primitives/event-bus (used by 2 units)?

> Research it against primary sources into rust/research/@solid-primitives-event-bus.md before porting what uses it

**D200** (dependency d3-scale): Which crate replaces d3-scale (used by 2 units)?

> Research it against primary sources into rust/research/d3-scale.md before porting what uses it

**D201** (dependency htmlparser2): Which crate replaces htmlparser2 (used by 2 units)?

> Research it against primary sources into rust/research/htmlparser2.md before porting what uses it

**D202** (dependency i18n-iso-countries): Which crate replaces i18n-iso-countries (used by 2 units)?

> Research it against primary sources into rust/research/i18n-iso-countries.md before porting what uses it

**D203** (dependency knobs): Which crate replaces knobs (used by 2 units)?

> Research it against primary sources into rust/research/knobs.md before porting what uses it

**D204** (dependency vite-plugin-solid): Which crate replaces vite-plugin-solid (used by 2 units)?

> Research it against primary sources into rust/research/vite-plugin-solid.md before porting what uses it

**D205** (dependency wawoff2): Which crate replaces wawoff2 (used by 2 units)?

> Research it against primary sources into rust/research/wawoff2.md before porting what uses it

**D206** (dependency @ai-sdk/provider): Which crate replaces @ai-sdk/provider (used by 1 unit)?

> Research it against primary sources into rust/research/@ai-sdk-provider.md before porting what uses it

**D207** (dependency @anthropic-ai/claude-agent-sdk): Which crate replaces @anthropic-ai/claude-agent-sdk (used by 1 unit)?

> Research it against primary sources into rust/research/@anthropic-ai-claude-agent-sdk.md before porting what uses it

**D208** (dependency @clack/core): Which crate replaces @clack/core (used by 1 unit)?

> Research it against primary sources into rust/research/@clack-core.md before porting what uses it

**D209** (dependency @corvu/drawer): Which crate replaces @corvu/drawer (used by 1 unit)?

> Research it against primary sources into rust/research/@corvu-drawer.md before porting what uses it

**D210** (dependency @effect/sql-sqlite-bun): Which crate replaces @effect/sql-sqlite-bun (used by 1 unit)?

> Research it against primary sources into rust/research/@effect-sql-sqlite-bun.md before porting what uses it

**D211** (dependency @effect/sql-sqlite-node): Which crate replaces @effect/sql-sqlite-node (used by 1 unit)?

> Research it against primary sources into rust/research/@effect-sql-sqlite-node.md before porting what uses it

**D212** (dependency @ff-labs/fff-bun): Which crate replaces @ff-labs/fff-bun (used by 1 unit)?

> Research it against primary sources into rust/research/@ff-labs-fff-bun.md before porting what uses it

**D213** (dependency @ff-labs/fff-node): Which crate replaces @ff-labs/fff-node (used by 1 unit)?

> Research it against primary sources into rust/research/@ff-labs-fff-node.md before porting what uses it

**D214** (dependency @happy-dom/global-registrator): Which crate replaces @happy-dom/global-registrator (used by 1 unit)?

> Research it against primary sources into rust/research/@happy-dom-global-registrator.md before porting what uses it

**D215** (dependency @modelcontextprotocol/client): Which crate replaces @modelcontextprotocol/client (used by 1 unit)?

> Research it against primary sources into rust/research/@modelcontextprotocol-client.md before porting what uses it

**D216** (dependency @modelcontextprotocol/core): Which crate replaces @modelcontextprotocol/core (used by 1 unit)?

> Research it against primary sources into rust/research/@modelcontextprotocol-core.md before porting what uses it

**D217** (dependency @modelcontextprotocol/server): Which crate replaces @modelcontextprotocol/server (used by 1 unit)?

> Research it against primary sources into rust/research/@modelcontextprotocol-server.md before porting what uses it

**D218** (dependency @opencode/gui-plugins): Which crate replaces @opencode/gui-plugins (used by 1 unit)?

> Research it against primary sources into rust/research/@opencode-gui-plugins.md before porting what uses it

**D219** (dependency @opencode/latex): Which crate replaces @opencode/latex (used by 1 unit)?

> Research it against primary sources into rust/research/@opencode-latex.md before porting what uses it

**D220** (dependency @opencode/locale): Which crate replaces @opencode/locale (used by 1 unit)?

> Research it against primary sources into rust/research/@opencode-locale.md before porting what uses it

**D221** (dependency @opencode/merman): Which crate replaces @opencode/merman (used by 1 unit)?

> Research it against primary sources into rust/research/@opencode-merman.md before porting what uses it

**D222** (dependency @opencode/nav-menus): Which crate replaces @opencode/nav-menus (used by 1 unit)?

> Research it against primary sources into rust/research/@opencode-nav-menus.md before porting what uses it

**D223** (dependency @opencode/pty): Which crate replaces @opencode/pty (used by 1 unit)?

> Research it against primary sources into rust/research/@opencode-pty.md before porting what uses it

**D224** (dependency @opentunnel/client): Which crate replaces @opentunnel/client (used by 1 unit)?

> Research it against primary sources into rust/research/@opentunnel-client.md before porting what uses it

**D225** (dependency @parcel/watcher): Which crate replaces @parcel/watcher (used by 1 unit)?

> Research it against primary sources into rust/research/@parcel-watcher.md before porting what uses it

**D226** (dependency @pierre/highlights): Which crate replaces @pierre/highlights (used by 1 unit)?

> Research it against primary sources into rust/research/@pierre-highlights.md before porting what uses it

**D227** (dependency @pierre/trees): Which crate replaces @pierre/trees (used by 1 unit)?

> Research it against primary sources into rust/research/@pierre-trees.md before porting what uses it

**D228** (dependency @resvg/resvg-wasm): Which crate replaces @resvg/resvg-wasm (used by 1 unit)?

> Research it against primary sources into rust/research/@resvg-resvg-wasm.md before porting what uses it

**D229** (dependency @silvia-odwyer/photon-node): Which crate replaces @silvia-odwyer/photon-node (used by 1 unit)?

> Research it against primary sources into rust/research/@silvia-odwyer-photon-node.md before porting what uses it

**D230** (dependency @solid-primitives/storage): Which crate replaces @solid-primitives/storage (used by 1 unit)?

> Research it against primary sources into rust/research/@solid-primitives-storage.md before porting what uses it

**D231** (dependency @tailwindcss/vite): Which crate replaces @tailwindcss/vite (used by 1 unit)?

> Research it against primary sources into rust/research/@tailwindcss-vite.md before porting what uses it

**D232** (dependency @tanstack/solid-virtual): Which crate replaces @tanstack/solid-virtual (used by 1 unit)?

> Research it against primary sources into rust/research/@tanstack-solid-virtual.md before porting what uses it

**D233** (dependency bun-pty): Which crate replaces bun-pty (used by 1 unit)?

> Research it against primary sources into rust/research/bun-pty.md before porting what uses it

**D234** (dependency get-east-asian-width): Which crate replaces get-east-asian-width (used by 1 unit)?

> Research it against primary sources into rust/research/get-east-asian-width.md before porting what uses it

**D235** (dependency gitlab-ai-provider): Which crate replaces gitlab-ai-provider (used by 1 unit)?

> Research it against primary sources into rust/research/gitlab-ai-provider.md before porting what uses it

**D236** (dependency gray-matter): Which crate replaces gray-matter (used by 1 unit)?

> Research it against primary sources into rust/research/gray-matter.md before porting what uses it

**D237** (dependency http-proxy-agent): Which crate replaces http-proxy-agent (used by 1 unit)?

> Research it against primary sources into rust/research/http-proxy-agent.md before porting what uses it

**D238** (dependency https-proxy-agent): Which crate replaces https-proxy-agent (used by 1 unit)?

> Research it against primary sources into rust/research/https-proxy-agent.md before porting what uses it

**D239** (dependency katex): Which crate replaces katex (used by 1 unit)?

> Research it against primary sources into rust/research/katex.md before porting what uses it

**D240** (dependency qr-scanner): Which crate replaces qr-scanner (used by 1 unit)?

> Research it against primary sources into rust/research/qr-scanner.md before porting what uses it

**D241** (dependency satori): Which crate replaces satori (used by 1 unit)?

> Research it against primary sources into rust/research/satori.md before porting what uses it

**D242** (dependency solid-refresh): Which crate replaces solid-refresh (used by 1 unit)?

> Research it against primary sources into rust/research/solid-refresh.md before porting what uses it

**D243** (dependency solid-sonner): Which crate replaces solid-sonner (used by 1 unit)?

> Research it against primary sources into rust/research/solid-sonner.md before porting what uses it

**D244** (dependency string-width): Which crate replaces string-width (used by 1 unit)?

> Research it against primary sources into rust/research/string-width.md before porting what uses it

**D245** (dependency vite-plugin-pwa): Which crate replaces vite-plugin-pwa (used by 1 unit)?

> Research it against primary sources into rust/research/vite-plugin-pwa.md before porting what uses it

**D246** (dependency which): Which crate replaces which (used by 1 unit)?

> Research it against primary sources into rust/research/which.md before porting what uses it

**D247** (dependency @lydell/node-pty): Which crate replaces @lydell/node-pty (declared, no unit imports it)?

> Research it against primary sources into rust/research/@lydell-node-pty.md before porting what uses it

**D248** (dependency @number0/iroh): Which crate replaces @number0/iroh (declared, no unit imports it)?

> Research it against primary sources into rust/research/@number0-iroh.md before porting what uses it

**D249** (dependency @pierre/diffs): Which crate replaces @pierre/diffs (declared, no unit imports it)?

> Research it against primary sources into rust/research/@pierre-diffs.md before porting what uses it

**D250** (dependency @standard-schema/spec): Which crate replaces @standard-schema/spec (declared, no unit imports it)?

> Research it against primary sources into rust/research/@standard-schema-spec.md before porting what uses it

**D251** (dependency nitro): Which crate replaces nitro (declared, no unit imports it)?

> Research it against primary sources into rust/research/nitro.md before porting what uses it

**D252** (dependency solid-list): Which crate replaces solid-list (declared, no unit imports it)?

> Research it against primary sources into rust/research/solid-list.md before porting what uses it

**D253** (dependency web-tree-sitter): Which crate replaces web-tree-sitter (declared, no unit imports it)?

> Research it against primary sources into rust/research/web-tree-sitter.md before porting what uses it

**D254** (dependency drizzle-orm): drizzle-orm maps to sqlx, diesel, sea-orm only in part (used by 36 units; an ORM's dynamic queries need redesign). Use it?

> Use sqlx, diesel, sea-orm, and record cases for the behavior it does not cover

**D255** (dependency marked): marked maps to pulldown-cmark, comrak only in part (used by 1 unit; The HTML differs by flavour and plugins: compare on your own documents). Use it?

> Use pulldown-cmark, comrak, and record cases for the behavior it does not cover

**D256** (dependency typescript): typescript maps to oxc only in part (used by 1 unit; Parsing is covered. Type checking has no Rust equivalent). Use it?

> Use oxc, and record cases for the behavior it does not cover

**D257** (dependency zod): zod maps to serde, garde only in part (used by 1 unit; Schemas become types plus validation; error messages will differ). Use it?

> Use serde, garde, and record cases for the behavior it does not cover

**D258** (tangled units): core/src/plugin/provider/claude-agent/claude/, core/src/plugin/provider/claude-agent/language-model/, core/src/plugin/provider/claude-agent/sync/, core/src/plugin/provider/claude-agent/tools/ import each other (2070 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D259** (tangled units): data/app/src/i18n.ts, data/app/src/i18n/ import each other (7287 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D260** (tangled units): protocol/src/groups/, protocol/src/groups/experimental/ import each other (3987 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D261** (tangled units): sdk/src/effect/, sdk/src/internal/, sdk/src/opencode.ts import each other (560 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D262** (tangled units): cli/src/commands/, cli/src/framework/ import each other (790 lines). Port them as one piece?

> Yes: one piece in wave 2, no glue between its parts

**D263** (tangled units): server/src/api.ts, server/src/handlers/, server/src/handlers/experimental/, server/src/location.ts, server/src/middleware/ import each other (4417 lines). Port them as one piece?

> Yes: one piece in wave 2, no glue between its parts

**D264** (tangled units): core/src/agent.ts, core/src/aisdk-native.ts, core/src/aisdk.ts, core/src/artifact.ts, core/src/automation.ts, core/src/automation/, core/src/bus.ts, core/src/codemode/, core/src/command.ts, core/src/config.ts, core/src/config/, core/src/config/plugin/, core/src/console-access.ts, core/src/credential.ts, core/src/credential/, core/src/database/, core/src/database/migration/, core/src/effect/, core/src/environment/, core/src/file-access.ts, core/src/file-mutation.ts, core/src/file-write.ts, core/src/filesystem.ts, core/src/filesystem/, core/src/flag.ts, core/src/form.ts, core/src/formatter.ts, core/src/generate.ts, core/src/git.ts, core/src/github-copilot/, core/src/image.ts, core/src/image/, core/src/instance.ts, core/src/instance/, core/src/instruction-discovery.ts, core/src/instructions/, core/src/integration.ts, core/src/job.ts, core/src/job/, core/src/kv.ts, core/src/kv/, core/src/location-lifecycle.ts, core/src/location-service-map.ts, core/src/location-services.ts, core/src/location.ts, core/src/machine/, core/src/managed-policy.ts, core/src/mcp/, core/src/modal/, core/src/model-resolver.ts, core/src/model.ts, core/src/models-dev.ts, core/src/permission.ts, core/src/permission/, core/src/persistent-pty.ts, core/src/persistent-pty/, core/src/plugin.ts, core/src/plugin/, core/src/plugin/provider/, core/src/plugin/provider/claude-agent/, core/src/plugin/vcs/, core/src/plugin/websearch/, core/src/project.ts, core/src/project/, core/src/provider.ts, core/src/pty.ts, core/src/reference.ts, core/src/reference/, core/src/repository-cache.ts, core/src/ripgrep.ts, core/src/rpc.ts, core/src/session.ts, core/src/session/, core/src/session/execution/, core/src/session/runner/, core/src/shell.ts, core/src/shell/, core/src/skill.ts, core/src/skill/, core/src/snapshot.ts, core/src/tool-output.ts, core/src/tool.ts, core/src/tool/, core/src/tool/plugin/, core/src/usage-limits.ts, core/src/v1/config/, core/src/variant.ts, core/src/vcs.ts, core/src/video-generation.ts, core/src/voice.ts, core/src/websearch.ts, core/src/wellknown.ts, core/src/wellknown/, core/src/workspace.ts, core/src/workspace/, core/src/worktree.ts, core/src/worktree/ import each other (78357 lines). Port them as one piece?

> Yes: one piece in wave 4, no glue between its parts

