#!/usr/bin/env bash
# Install the native aarch64-bionic opencode-rust ELF in an isolated directory.
# Usage: scripts/termux-install-donor.sh <opencode-rust-android-*.tar.zst> [dest]
set -euo pipefail

TARBALL="${1:?usage: $0 <opencode-rust-android-*.tar.zst> [dest]}"
DEST="${2:-$HOME/opencode-rust-final}"
test -f "$TARBALL"

mkdir -p "$DEST"/{bin,home,config,data,cache,state,tmp,logs}
TMP="$(mktemp -d "$PREFIX/tmp/opencode-install.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
tar --zstd -xf "$TARBALL" -C "$TMP"
BIN="$(find "$TMP" -maxdepth 2 -type f -name 'opencode-rust-android' | head -1)"
test -n "$BIN"
install -m 755 "$BIN" "$DEST/bin/opencode-rust"

cat > "$DEST/bin/opencode-rust-wrapper" <<EOF
#!/data/data/com.termux/files/usr/bin/bash
set -euo pipefail
export HOME="$DEST/home"
export XDG_CONFIG_HOME="$DEST/config"
export XDG_DATA_HOME="$DEST/data"
export XDG_CACHE_HOME="$DEST/cache"
export XDG_STATE_HOME="$DEST/state"
export TMPDIR="$DEST/tmp"
export OC_PTY_DAEMON=0
export OPENCODE_DISABLE_AUTOUPDATE=1
if [ -f "\${PREFIX:-/data/data/com.termux/files/usr}/etc/tls/cert.pem" ]; then
  export SSL_CERT_FILE="\${SSL_CERT_FILE:-\${PREFIX:-/data/data/com.termux/files/usr}/etc/tls/cert.pem}"
fi
exec "$DEST/bin/opencode-rust" "\$@"
EOF
chmod +x "$DEST/bin/opencode-rust-wrapper"
ln -sf "$DEST/bin/opencode-rust-wrapper" "$DEST/bin/opencode-rust-isolated"
mkdir -p "$HOME/.local/bin"
ln -sf "$DEST/bin/opencode-rust-wrapper" "$HOME/.local/bin/opencode-rust"

echo "installed: $DEST/bin/opencode-rust"
echo "command:   opencode-rust (isolated HOME=$DEST/home)"
"$DEST/bin/opencode-rust-wrapper" --version || true
