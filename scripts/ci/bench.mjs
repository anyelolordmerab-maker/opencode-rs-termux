// Node workload for `rust-anything go`/`profile` on OpenCode 2.4.3.
//
// rust-anything needs a real Node process to write a CPU profile; Bun does
// not emit the profile format it expects. Run from the repository root:
//
//   node scripts/ci/bench.mjs <unit>...
//
// Each argument is a `file.js#export` pair. We import the module and call the
// named export with benign inputs, enough to exercise the hot path. Failures
// are reported but do not abort the profile: the profiler wants coverage, not
// a passing test suite.
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const targets = process.argv.slice(2);
if (targets.length === 0) {
  console.error("usage: node scripts/ci/bench.mjs <file.js#export> ...");
  process.exit(2);
}

const benign = (value) => {
  if (value === undefined) return {};
  return value;
};

for (const target of targets) {
  const [file, name] = target.split("#");
  if (!file || !name) continue;
  try {
    const url = pathToFileURL(resolve(process.cwd(), file)).href;
    const module = await import(url);
    const fn = module[name] ?? module.default?.[name];
    if (typeof fn === "function") {
      await Promise.resolve(fn(benign(fn.length)));
    }
  } catch (error) {
    console.error(`bench ${target}: ${error.message}`);
  }
}
