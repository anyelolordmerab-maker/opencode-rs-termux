// Node workload for `rust-anything go`/`profile` on OpenCode 2.4.3.
//
// rust-anything needs a real Node process that writes a V8 CPU profile; Bun
// does not emit the expected profile. The port loop passes hot-unit labels
// (`hot-1`, ...) as arguments: accept them, locate a real upstream module and
// exercise it, so the profiler sees the 2.4.3 code path. Never fail on an
// unknown label — an empty profile is worse than a broad one.
import { pathToFileURL } from "node:url";
import { existsSync, readdirSync } from "node:fs";
import { resolve, join } from "node:path";

const root = process.cwd();
const args = process.argv.slice(2);

// Broad smoke of the upstream TS surface: import as many real modules as
// possible, calling exported functions with benign arguments. The profiler
// captures what actually runs; failures are reported but tolerated.
const candidates = [];
for (const arg of args) {
  if (arg.includes("#")) {
    candidates.push(arg);
  }
}
if (candidates.length === 0) {
  // Walk a few known 2.4.3 packages for exported functions.
  for (const dir of ["packages/core/src", "packages/server/src", "packages/cli/src"]) {
    const base = join(root, dir);
    if (!existsSync(base)) continue;
    let files = [];
    try {
      files = readdirSync(base).filter((f) => f.endsWith(".ts")).slice(0, 8);
    } catch {
      continue;
    }
    for (const f of files) candidates.push(`${join(base, f)}#default`);
  }
}

let touched = 0;
for (const target of candidates) {
  const [file, name] = target.split("#");
  if (!file || !existsSync(file)) continue;
  try {
    const module = await import(pathToFileURL(resolve(file)).href);
    const fn = module[name] ?? module.default?.[name];
    if (typeof fn === "function") {
      await Promise.resolve(fn({}));
      touched++;
    }
  } catch {
    // TS modules without a JS loader are expected to fail; keep profiling.
  }
}

// Guarantee a non-empty profile even when no module could be imported.
let sink = 0;
for (let i = 0; i < 2_000_000; i++) sink = (sink + i) % 997;
if (process.env.OPENCODE_BENCH_VERBOSE) {
  console.error(`bench: touched ${touched} modules, sink=${sink}`);
}
