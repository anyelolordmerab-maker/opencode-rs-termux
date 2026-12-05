#!/usr/bin/env python3
"""Register the builtin exa websearch provider unconditionally (2.4.3).

The donor inherited 2.0.24's key-gated registration, so `GET
/api/websearch/provider` was empty without `EXA_API_KEY`; 2.4.3 lists exa
always and resolves the credential at execute time. The other providers
keep their key gate.

Usage: patch-websearch-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

PAIRS = [
    (
        """    let mut providers = Vec::new();
    for id in ["exa", "firecrawl", "parallel", "tavily", "tinyfish"] {
        let Some(key) = key_for(id) else { continue };
        let provider: std::sync::Arc<dyn SearchProvider> = match id {
            "exa" => std::sync::Arc::new(ExaProvider::new(Some(key))),""",
        """    // 2.4.3 lists the builtin exa provider even without a credential;
    // the others join only when their key resolves.
    let mut providers: Vec<std::sync::Arc<dyn SearchProvider>> =
        vec![std::sync::Arc::new(ExaProvider::new(key_for("exa")))];
    for id in ["firecrawl", "parallel", "tavily", "tinyfish"] {
        let Some(key) = key_for(id) else { continue };
        let provider: std::sync::Arc<dyn SearchProvider> = match id {""",
    ),
]


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-websearch-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-core/src/tool/websearch_providers.rs"
    text = target.read_text()
    applied = 0
    for old, new in PAIRS:
        if new in text:
            continue
        if old not in text:
            raise SystemExit(f"{target}: anchor not found")
        text = text.replace(old, new, 1)
        applied += 1
    if applied:
        target.write_text(text)
        print(f"websearch: {applied} provider registration fixes")
    else:
        print("websearch: already 2.4.3")


if __name__ == "__main__":
    main()
