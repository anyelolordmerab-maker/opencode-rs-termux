#!/usr/bin/env python3
"""Remove git2 from the MCP id path (libgit2-sys elimination, step 1).

`integration_suffix` only needs a SHA-1 blob hash, which `oc-util::sha1_hex`
already implements in pure Rust. This removes one production `git2` call.

Usage: patch-gix-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = '''    let oid = git2::Oid::hash_object(git2::ObjectType::Blob, &payload)
        .expect("SHA-1 blob hash is infallible");
    let hex = oid.to_string();
    format!("mcp_{}", &hex[..16])'''

NEW = '''    let hex = oc_util::hash::sha1_hex(&payload);
    format!("mcp_{}", &hex[..16])'''


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-gix-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-core/src/mcp/registry.rs"
    text = target.read_text()
    if NEW in text:
        print("gix: mcp sha1 already pure Rust")
        return
    if OLD not in text:
        raise SystemExit(f"{target}: git2 hash anchor not found")
    target.write_text(text.replace(OLD, NEW, 1))
    print("gix: mcp integration_suffix no longer uses git2")


if __name__ == "__main__":
    main()
