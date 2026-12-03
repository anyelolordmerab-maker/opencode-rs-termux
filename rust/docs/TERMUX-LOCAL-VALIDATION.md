# Termux local validation and toolchains

Date: 2026-12-03  
Device target: Android 14, aarch64, Termux, Bionic

## Isolated OpenCode 2.4.3

Installed under `~/opencode-243-isolated/`, separate from:

- `$PREFIX/bin/opencode` (2.0.31)
- `~/.local/opencode-241/opencode-embedded` (2.4.1)

Wrapper: `~/opencode-243-isolated/bin/opencode-243`.

It clears `OPENTUI_*`, `LD_LIBRARY_PATH`, `OPENCODE_CONFIG*`, `OPENCODE_SESSION_ID`
and `OPENCODE_SERVER`, then exports isolated `HOME`, `XDG_*`, `TMPDIR` and
`OPENCODE_CONFIG_DIR`.

Validated:

- `--version` -> `2.4.3`
- `api --standalone GET /api/info`
- `api --standalone GET /api/session`
- `api --standalone POST /api/session`
- `api --standalone DELETE /api/session/<id>`
- `api --standalone GET /api/config`
- `serve` on `127.0.0.1:4097`
- `debug paths` stays inside the isolated directory

The `/global/health` and `/doc` paths are web routes, not the JSON API. Use
`/api/info` and the `/api/...` contract for server tests.

## Native Rust

- System Rust: 1.98.1, target `aarch64-linux-android`
- Isolated Rust 1.100.1: `~/toolchains/termux-rust/1.100.1/`
- Rust 1.100.1 needs `LD_LIBRARY_PATH` to its own `lib`; wrappers handle it.
- `rust-std-aarch64-linux-android-1.100.1` extracted in the same tree.
- Smoke test compiles an AArch64 PIE ELF with `/system/bin/linker64`.

## Native NDK/sysroot

Termux already provides the NDK sysroot in `$PREFIX/include` and `$PREFIX/lib`.
`~/toolchains/android-ndk-termux/` exposes it with symlinks:

- `sysroot/include`
- `sysroot/lib`
- `bin/clang` (clang 21.1.8)
- `bin/clang++`

A C smoke test compiles and runs natively for Android 24/AArch64.

The official Google NDK for Linux x86_64 is not used because it cannot run
natively on an aarch64 phone. `ndk-sysroot` and `ndk-multilib` packages were
downloaded to `~/toolchains/android-ndk-termux/download/` for reference.

## Why this matters for the Rust port

The local toolchain can now build and smoke-test Rust/C for Termux without
touching the working OpenCode 2.0.31/2.4.1 installations. The next gate is not
toolchain availability; it is behavioral parity of the Rust server against the
native 2.4.3 binary.
