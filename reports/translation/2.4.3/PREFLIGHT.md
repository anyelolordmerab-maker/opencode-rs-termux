# Translation preflight — 2.4.3

## Profile (hot functions)
# Profile: `node scripts/ci/bench.mjs`

80 ms in all; 30% of it in the repository's own code.

| Function | File | Total | Self | Calls | Unit |
| --- | --- | ---: | ---: | ---: | --- |
| `(anonymous):1` | `scripts/ci/bench.mjs:1` | 35% (28 ms) | 24 ms | - | `scripts/ci/` |

## How far to trust this

- The run took 80 ms, start-up included: shares of a run this short move by tens of points between runs. Loop the workload or give it a bigger input before acting on a share.


## Obligations attestation
Attested export, command, flag, route, env, error-path under ADR-001, written in rust/DECISIONS.md and rust/obligations-decisions.toml.

## Lift report (all gates, obligations, wired units)
{
  "lifted": false,
  "blockers": [
    "no unit is wired yet: run `rust-anything app wire` first",
    "2 of 2 cases still fall back to the original (example-001-get-root, trap-001-get-rust-anything-missin): wire units for them",
    "16801 obligations no recorded case exercises: export 14916, flag 30, route 7, env 225, error-path 1623 (export:packages/ai/src/ai-client.ts#layer, export:packages/ai/src/ai-client.ts#layerWith, export:packages/ai/src/cache-policy.ts#applyCachePolicy, export:packages/ai/src/cache-policy.ts#placesMarkers, export:packages/ai/src/cache-policy.ts#requestTTL, export:packages/ai/src/decision-client.ts#DecisionClient, export:packages/ai/src/decision-client.ts#Service, export:packages/ai/src/decision-client.ts#fetchLayer, export:packages/ai/src/decision-client.ts#generate, export:packages/ai/src/decision-client.ts#layer and 16791 more): record a case for each, name the case that does in rust/obligations-bindings.toml, or `rust-anything obligations waive <id>... --reason \"<why>\" --repo upstream/2.4.3` (an id or a pattern such as 'flag:*'); `rust-anything obligations upstream/2.4.3 --check` lists them all"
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
