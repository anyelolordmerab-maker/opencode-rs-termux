# Translation preflight — 2.4.3

## Profile (hot functions)
node:internal/modules/cjs/loader:1433
  throw err;
  ^

Error: Cannot find module '/home/runner/work/opencode-rs-termux/opencode-rs-termux/upstream/2.4.3/scripts/ci/bench.mjs'
    at Function._resolveFilename (node:internal/modules/cjs/loader:1430:15)
    at defaultResolveImpl (node:internal/modules/cjs/loader:1040:19)
    at resolveForCJSWithHooks (node:internal/modules/cjs/loader:1045:22)
    at Function._load (node:internal/modules/cjs/loader:1216:25)
    at wrapModuleLoad (node:internal/modules/cjs/loader:254:19)
    at Function.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:171:5)
    at node:internal/main/run_main_module:36:49 {
  code: 'MODULE_NOT_FOUND',
  requireStack: []
}

Node.js v22.23.5
error: the workload failed (exit status: 1)

## Lift report (all gates, obligations, wired units)
{
  "lifted": false,
  "blockers": [
    "no unit is wired yet: run `rust-anything app wire` first",
    "2 of 2 cases still fall back to the original (example-001-get-root, trap-001-get-rust-anything-missin): wire units for them",
    "16800 obligations no recorded case exercises: export 14916, flag 30, route 7, env 224, error-path 1623 (export:packages/ai/src/ai-client.ts#layer, export:packages/ai/src/ai-client.ts#layerWith, export:packages/ai/src/cache-policy.ts#applyCachePolicy, export:packages/ai/src/cache-policy.ts#placesMarkers, export:packages/ai/src/cache-policy.ts#requestTTL, export:packages/ai/src/decision-client.ts#DecisionClient, export:packages/ai/src/decision-client.ts#Service, export:packages/ai/src/decision-client.ts#fetchLayer, export:packages/ai/src/decision-client.ts#generate, export:packages/ai/src/decision-client.ts#layer and 16790 more): record a case for each, name the case that does in rust/obligations-bindings.toml, or `rust-anything obligations waive <id>... --reason \"<why>\" --repo upstream/2.4.3` (an id or a pattern such as 'flag:*'); `rust-anything obligations upstream/2.4.3 --check` lists them all",
    "6 families the ledger cannot prove complete and nobody attested: `rust-anything obligations attest export command flag route env error-path --reason \"<why>\" --repo upstream/2.4.3`; `rust-anything obligations upstream/2.4.3 --check` lists them all"
  ],
  "checklist": [],
  "units": [],
  "removed": [],
  "binary": null,
  "replay": null,
  "stage": null
}

## Build/artifacts
ls: cannot access 'upstream/2.4.3/rust/target/release/opencode': No such file or directory
