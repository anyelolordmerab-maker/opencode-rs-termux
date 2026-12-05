#!/usr/bin/env bash
# Build the full Rust opencode ELF (CLI + TUI + server) for aarch64-bionic.
#
# Usage:
#   scripts/build-termux-elf.sh [--donor-ref <commit>] [--out dist]
#
# Works in GitHub Actions (ANDROID_NDK_HOME / ANDROID_NDK_ROOT) and on Termux
# (uses the local clang with --target=aarch64-linux-android24).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DONOR_REF="${ETERNAL130_REF:-cf5d0754c359660e43cc2036bed41fc8ced8066b}"
OUT="$ROOT/dist"

while [ $# -gt 0 ]; do
  case "$1" in
    --donor-ref) DONOR_REF="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    -h|--help) sed -n '1,20p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [ -z "$NDK" ] || [ ! -d "$NDK" ]; then
  NDK="$(find "$HOME/toolchains" -maxdepth 2 -type d -name 'android-ndk*' 2>/dev/null | head -1)"
fi

mkdir -p "$ROOT/android-libs"
printf 'INPUT(-lc)\n' > "$ROOT/android-libs/libpthread.so"

CLANG=""
for candidate in \
  "${NDK:-}/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" \
  "${NDK:-}/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang.sh"; do
  if [ -n "$candidate" ] && [ -x "$candidate" ]; then CLANG="$candidate"; break; fi
done
if [ -z "$CLANG" ]; then
  CLANG="$ROOT/android-libs/aarch64-linux-android24-clang"
  cat > "$CLANG" <<'EOF'
#!/usr/bin/env bash
exec clang --target=aarch64-linux-android24 "$@"
EOF
  chmod +x "$CLANG"
fi
AR="$(dirname "$CLANG")/llvm-ar"
STRIP="$(dirname "$CLANG")/llvm-strip"
[ -x "$AR" ] || AR=llvm-ar
[ -x "$STRIP" ] || STRIP=llvm-strip

echo "== donor $DONOR_REF"
ETERNAL130_REF="$DONOR_REF" "$ROOT/scripts/fetch-eternal130.sh" "$ROOT/vendor/eternal130"
"$ROOT/scripts/patch-donor-android.sh" "$ROOT/vendor/eternal130"

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CLANG"
export CC_aarch64_linux_android="$CLANG"
export CXX_aarch64_linux_android="${CLANG}++"
export AR_aarch64_linux_android="$AR"
export RANLIB_aarch64_linux_android="${AR/llvm-ar/llvm-ranlib}"
export CFLAGS_aarch64_linux_android="-O2 -fPIC"
export CXXFLAGS_aarch64_linux_android="-O2 -fPIC"
export RUSTFLAGS="-C link-arg=-L$ROOT/android-libs"

echo "== build"
cargo build --manifest-path "$ROOT/vendor/eternal130/Cargo.toml" \
  --release -p oc-server --bin opencode-rust --target aarch64-linux-android

BIN="$ROOT/vendor/eternal130/target/aarch64-linux-android/release/opencode-rust"
test -x "$BIN"
mkdir -p "$OUT"
cp "$BIN" "$OUT/opencode-rust-android"
"$STRIP" --strip-unneeded "$OUT/opencode-rust-android"
SHA="$(git -C "$ROOT/vendor/eternal130" rev-parse --short=12 HEAD)"
tar -C "$OUT" -I 'zstd -19 -T0' -cf "$OUT/opencode-rust-android-${SHA}.tar.zst" opencode-rust-android
sha256sum "$OUT/opencode-rust-android-${SHA}.tar.zst" > "$OUT/opencode-rust-android-${SHA}.tar.zst.sha256"
file "$OUT/opencode-rust-android"
ls -lh "$OUT"
