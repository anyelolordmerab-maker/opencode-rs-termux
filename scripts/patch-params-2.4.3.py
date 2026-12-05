#!/usr/bin/env python3
"""Validate path params before the location middleware (2.4.3 behaviour).

The donor inherited 2.0.24's ordering, where a location-first route resolves
the resource (404) before checking the id format. 2.4.3 answers 400 for an
invalid id on those routes (probe: GET /api/pty/missing).

Usage: patch-params-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = """pub fn enforces_params(operation_id: &str) -> bool {
    !validation_gen::path_params(operation_id).is_empty() && !location_first(operation_id)
}"""

NEW = """pub fn enforces_params(operation_id: &str) -> bool {
    // 2.4.3 validates the id format before the location middleware: an
    // invalid id answers 400, not 404 (probe: GET /api/pty/missing).
    !validation_gen::path_params(operation_id).is_empty()
}"""


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-params-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-server/src/request_validation.rs"
    text = target.read_text()
    if NEW in text:
        print("params: already 2.4.3-first")
        return
    if OLD not in text:
        raise SystemExit(f"{target}: enforces_params anchor not found")
    target.write_text(text.replace(OLD, NEW, 1))
    print("params: validated before location")


if __name__ == "__main__":
    main()
