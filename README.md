# opencode-rs-termux

Native aarch64-bionic Rust rewrite of OpenCode, with a reproducible pipeline for
future upstream versions.

## Start here

- **Coverage audit (v2.4.3 vs Rust repos):** `reports/COVERAGE-AUDIT.md`
- **Reproducible rewrite recipe (any version):** `rust/docs/REWRITE-PIPELINE.md`
- **Community donor integration:** `rust/docs/COMMUNITY-RUST-INTEGRATION.md`
- **Termux validation evidence:** `rust/docs/TERMUX-LOCAL-VALIDATION.md`
- **Third-party notices:** `THIRD_PARTY.md`

## Current state

- The HTTP contract v2.4.3 has **190 operations** (115 core, 75 experimental).
- `Eternal130/OpenCode-Rust` covers **138/190 (72.6 %)**, **111/115 core
  (96.5 %)**, **27/75 experimental (36 %)**.
- The donor is MIT, pinned at `cf5d0754c359660e43cc2036bed41fc8ced8066b`.
- A native `aarch64-linux-android` `opencode-rust` ELF (CLI + TUI + server) is
  built by `build-donor-server-android.yml` and uploaded as a GitHub artifact.
- Nothing is downloaded to the phone automatically; installation is explicit.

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
