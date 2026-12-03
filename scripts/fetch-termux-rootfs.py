#!/usr/bin/env python3
"""Extract a Termux aarch64 rootfs without Docker.

Pulls the OCI image `termux/termux-docker:aarch64` straight from the registry
(token -> manifest -> layers) and untars each layer into --dest. Only `curl`
and `tar` are required, so it also works where Docker is unavailable.

The phone never runs this: it is a CI helper that builds the rootfs used by
qemu to execute the Android ELF exactly as Termux would.
"""

import argparse
import json
import os
import subprocess
import sys
import urllib.parse
import urllib.request

REGISTRY = "https://registry-1.docker.io"
AUTH = "https://auth.docker.io/token"
REPO = "termux/termux-docker"
ACCEPT = ", ".join(
    [
        "application/vnd.oci.image.index.v1+json",
        "application/vnd.docker.distribution.manifest.list.v2+json",
        "application/vnd.oci.image.manifest.v1+json",
        "application/vnd.docker.distribution.manifest.v2+json",
    ]
)


def get_json(url: str, token: str | None = None) -> dict:
    request = urllib.request.Request(url)
    request.add_header("Accept", ACCEPT)
    if token:
        request.add_header("Authorization", f"Bearer {token}")
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.load(response)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--tag", default="aarch64")
    parser.add_argument("--dest", required=True)
    parser.add_argument("--arch", default="arm64")
    args = parser.parse_args()

    token_url = f"{AUTH}?service=registry.docker.io&scope=repository:{REPO}:pull"
    token = get_json(token_url)["token"]

    reference = urllib.parse.quote(args.tag, safe="")
    manifest = get_json(f"{REGISTRY}/v2/{REPO}/manifests/{reference}", token)

    if "manifests" in manifest:
        chosen = None
        for entry in manifest["manifests"]:
            platform = entry.get("platform") or {}
            if platform.get("os") == "linux" and platform.get("architecture") == args.arch:
                chosen = entry
                break
        if chosen is None:
            print(f"no {args.arch}/linux manifest in {args.tag}", file=sys.stderr)
            return 1
        manifest = get_json(
            f"{REGISTRY}/v2/{REPO}/manifests/{chosen['digest']}", token
        )

    layers = [layer["digest"] for layer in manifest.get("layers", [])]
    if not layers:
        print("image has no layers", file=sys.stderr)
        return 1

    os.makedirs(args.dest, exist_ok=True)
    for index, digest in enumerate(layers, 1):
        url = f"{REGISTRY}/v2/{REPO}/blobs/{digest}"
        print(f"layer {index}/{len(layers)} {digest[:19]}", flush=True)
        curl = subprocess.Popen(
            ["curl", "-fsSL", "-H", f"Authorization: Bearer {token}", url],
            stdout=subprocess.PIPE,
        )
        tar = subprocess.Popen(
            ["tar", "-xz", "-C", args.dest, "--warning=no-unknown-keyword"],
            stdin=curl.stdout,
        )
        assert curl.stdout is not None
        curl.stdout.close()
        if tar.wait() != 0:
            print(f"tar failed for {digest}", file=sys.stderr)
            return 1
        if curl.wait() != 0:
            print(f"download failed for {digest}", file=sys.stderr)
            return 1

    print("rootfs ready:", args.dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
