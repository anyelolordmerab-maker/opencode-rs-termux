#!/usr/bin/env python3
"""Remove the Bun/Node download path from the plugin host (pure-Rust build).

The shipped Termux binary must never spawn Bun/Node or download a runtime.
The Boa-backed `oc-js-plugin` executes plugin JS in-process. This patch makes
the host's runtime resolution return `None` instead of bootstrapping Bun, and
documents the seam where Boa is wired in.

Usage: patch-no-bun.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = '''            None => match self.bootstrap_bun() {
                Some(bun) => bun::GuestRuntime::Bun(bun),
                None => return self,
            },'''

NEW = '''            // Pure-Rust build: never download or spawn Bun/Node. Plugin JS
            // runs in-process through the Boa dispatcher (oc-js-plugin).
            None => {
                stderrln!(
                    "opencode plugin-host: no Bun/Node runtime (by design); use the Boa dispatcher"
                );
                return self;
            }'''


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-no-bun.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-plugin-host/src/lib.rs"
    text = target.read_text()
    if 'no Bun/Node runtime (by design)' in text:
        print("no-bun: already applied")
        return
    if OLD not in text:
        raise SystemExit(f"{target}: bootstrap_bun anchor not found")
    target.write_text(text.replace(OLD, NEW, 1))
    print("no-bun: bootstrap download path removed")


if __name__ == "__main__":
    main()
