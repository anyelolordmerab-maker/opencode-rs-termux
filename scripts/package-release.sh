#!/bin/sh
# Package the single Termux ELF as the release artifact.
#
# Usage: package-release.sh <elf> <version> [outdir]
# Produces <outdir>/opencode-<version>-aarch64-android.tar.zst (+ .sha256).
set -eu

elf=${1:?usage: package-release.sh <elf> <version> [outdir]}
version=${2:?usage: package-release.sh <elf> <version> [outdir]}
outdir=${3:-dist}

[ -f "$elf" ] || { echo "no such ELF: $elf" >&2; exit 1; }
command -v zstd >/dev/null 2>&1 || { echo "zstd is required" >&2; exit 1; }

mkdir -p "$outdir"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp "$elf" "$stage/opencode"
chmod 755 "$stage/opencode"

archive="$outdir/opencode-$version-aarch64-android.tar.zst"
tar --zstd -cf "$archive" -C "$stage" opencode
( cd "$outdir" && sha256sum "$(basename "$archive")" > "$(basename "$archive").sha256" )

echo "$archive"
cat "$archive.sha256"
