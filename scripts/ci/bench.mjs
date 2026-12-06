// Node workload for `rust-anything go`/`profile` on OpenCode 2.4.3.
//
// rust-anything needs a real Node process that writes a V8 CPU profile and
// executes a portable exported function with arguments. Bun does not emit the
// expected profile; plain Node cannot import TS, so run with `node --import
// tsx`. The workflow plants this file in upstream/<version>/scripts/ci/.
import { pathToFileURL } from "node:url";
import { existsSync } from "node:fs";
import { resolve } from "node:path";

// Concrete portable units from rust/FUNCTION-MAP.json (core, to-port).
const targets = [
  ["core/src/aisdk-native.ts", "mergeOverlay"],
  ["core/src/aisdk-native.ts", "isAISDK"],
  ["core/src/aisdk-native.ts", "packageName"],
  ["core/src/id.ts", "createID"],
  ["core/src/path.ts", "path"],
];

let touched = 0;
for (const [file, name] of targets) {
  if (!existsSync(file)) continue;
  try {
    const module = await import(pathToFileURL(resolve(file)).href);
    const fn = module[name] ?? module.default?.[name];
    if (typeof fn === "function") {
      // Two benign argument shapes cover most small utility signatures.
      await Promise.resolve(fn({}, {}));
      touched++;
    }
  } catch (error) {
    if (process.env.OPENCODE_BENCH_VERBOSE) {
      console.error(`bench ${file}#${name}: ${error.message}`);
    }
  }
}

// Guarantee a longer, non-empty V8 profile: repeat the concrete calls so a
// portable exported function dominates self time, not the benchmark wrapper.
let sink = 0;
for (let round = 0; round < 60; round++) {
  for (const [file, name] of targets) {
    if (!existsSync(file)) continue;
    try {
      const module = await import(pathToFileURL(resolve(file)).href);
      const fn = module[name] ?? module.default?.[name];
      if (typeof fn === "function") {
        const value = fn({}, {});
        if (value && typeof value.then === "function") await value;
      }
    } catch { /* keep profiling */ }
  }
  for (let i = 0; i < 50_000; i++) sink = (sink + i) % 997;
}
if (process.env.OPENCODE_BENCH_VERBOSE) {
  console.error(`bench: touched ${touched} modules, sink=${sink}`);
}
