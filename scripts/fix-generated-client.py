#!/usr/bin/env python3
"""Patch the donor client for the 2.4.3 query-union shapes.

2.4.3 has three query params the 2.0.24 generator emits as `v.clone()` into a
`String` pair:

* `types` on `/api/event` and `/api/model` (enum | string | array),
* `parentID` on `/api/session` (`Session.ID` | `"null"`).

The wire helpers live in `crates/oc-client/src/query_ext.rs`. This script
adds the module, routes the two `types` sites through `query_values()`, the
`parentID` site through `query_value()`, and gives `event_ext` the query
argument the generated `subscribe` now requires.

It is idempotent and must run twice: after `apply-overlays.sh` (for builds
that use the committed generated file) and again after `openapi-gen`
regenerates `methods.gen.rs`.

Usage: fix-generated-client.py <donor-root>
"""

from __future__ import annotations

import re
import sys
from pathlib import Path


def patch_module(client: Path) -> None:
    lib = client / "lib.rs"
    text = lib.read_text()
    if "pub mod query_ext;" in text:
        return
    anchor = "pub mod event_ext;"
    if anchor not in text:
        raise SystemExit(f"{lib}: missing {anchor!r}")
    lib.write_text(text.replace(anchor, anchor + "\npub mod query_ext;", 1))


def patch_event_ext(client: Path) -> None:
    path = client / "event_ext.rs"
    text = path.read_text()
    if "EventSubscribeQuery::default()" in text:
        return
    updated, count = re.subn(
        r"(\n\s*\.event\(\)\s*\n\s*)\.subscribe\(\)",
        r"\1.subscribe(&crate::types::EventSubscribeQuery::default())",
        text,
    )
    if count != 2:
        raise SystemExit(f"{path}: expected 2 event().subscribe() sites, found {count}")
    path.write_text(updated)


def patch_methods(client: Path) -> None:
    path = client / "methods.gen.rs"
    text = path.read_text()
    if "query_values()" in text and "query_value()" in text:
        return
    text, types_count = re.subn(
        r'pairs\.push\(\("types"\.to_owned\(\), v\.clone\(\)\)\);',
        'pairs.extend(v.query_values().into_iter().map(|value| ("types".to_owned(), value)));',
        text,
    )
    text, parent_count = re.subn(
        r'pairs\.push\(\("parentID"\.to_owned\(\), v\.clone\(\)\)\);',
        'pairs.push(("parentID".to_owned(), v.query_value()));',
        text,
    )
    if (types_count, parent_count) != (2, 1):
        raise SystemExit(
            f"{path}: expected 2 types + 1 parentID sites, found {types_count} + {parent_count}"
        )
    path.write_text(text)


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: fix-generated-client.py <donor-root>")
    client = Path(sys.argv[1]) / "crates/oc-client/src"
    patch_module(client)
    patch_event_ext(client)
    patch_methods(client)
    print("oc-client: 2.4.3 query unions patched")


if __name__ == "__main__":
    main()
