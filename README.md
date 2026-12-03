# opencode-rs-termux

Native aarch64-bionic Rust rewrite of OpenCode, with a reproducible pipeline for
future upstream versions.

## Start here

- **Termux scope:** `rust/docs/TERMUX-SCOPE.md`
- **Artifact verification:** `reports/ARTIFACT-VERIFICATION.md`
- **Frozen target:** `reports/FREEZE-2.4.3.md` and `versions/2.4.3.lock.json`
- **Source-code coverage audit:** `reports/SOURCE-CODE-COVERAGE.md`
- **Coverage audit (v2.4.3 vs Rust repos):** `reports/COVERAGE-AUDIT.md`
- **Reproducible rewrite recipe (any version):** `rust/docs/REWRITE-PIPELINE.md`
- **Community donor integration:** `rust/docs/COMMUNITY-RUST-INTEGRATION.md`
- **Termux validation evidence:** `rust/docs/TERMUX-LOCAL-VALIDATION.md`
- **Third-party notices:** `THIRD_PARTY.md`

## Current state

- The HTTP contract v2.4.3 has **195 operations** (116 core, 79 experimental).
- `Eternal130/OpenCode-Rust` covers **141/195** before patches; **195/195 routes (100 %)** after
  `donor-core-gaps.patch` + `donor-experimental.patch`. Core: **116/116**.
  `donor-size-opt.patch` shrinks the ELF with fat LTO, `opt-level="z"` and full strip.
- The donor is MIT, pinned at `cf5d0754c359660e43cc2036bed41fc8ced8066b`.
- A native `aarch64-linux-android` `opencode-rust` ELF (CLI + TUI + server) is
  built by `build-donor-server-android.yml` and uploaded as a GitHub artifact.
- Upstream 2.4.x also ships `packages/cli-rs`, a Rust CLI + TUI client; it is
  the base for the client layers, while the donor is the base for the server.
- Nothing is downloaded to the phone automatically; installation is explicit.

## Close the core gaps

`patches/donor-core-gaps.patch` adds the 4 missing core endpoints. It is applied
by `scripts/patch-donor-android.sh` on every build. Details:
`reports/translation/2.4.3/CORE-GAPS.md`.

## Reproduce a new version

```bash
scripts/translate-version.sh 2.5.0 --base 2.4.3
# follow reports/translation/2.5.0/PLAN.md
```

## Build the Termux ELF

```bash
scripts/build-termux-elf.sh --donor-ref <commit> --out dist
scripts/verify-elf.sh dist/opencode-rust-android
```

## Install on Termux (only when authorized)

```bash
scripts/termux-install-donor.sh dist/opencode-rust-android-<sha>.tar.zst
scripts/termux-test-donor.sh
python3 scripts/termux-test-tui.py
```
