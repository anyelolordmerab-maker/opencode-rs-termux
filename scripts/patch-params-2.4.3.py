#!/usr/bin/env python3
"""Validate requests before the location middleware (2.4.3 behaviour).

The donor inherited 2.0.24's ordering and a hardcoded `ENFORCED_OPS` list:

* an invalid path id on a location-first route answered 404, but 2.4.3
  answers 400 (probe: GET /api/pty/missing);
* query and body validation were skipped for location-first routes and
  for every operation missing from the 2.0.24 list, but 2.4.3 decodes the
  whole request (Params -> Query -> Payload) from its generated table.

Usage: patch-params-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

REPLACEMENTS = [
    (
        """pub fn enforces_params(operation_id: &str) -> bool {
    !validation_gen::path_params(operation_id).is_empty() && !location_first(operation_id)
}""",
        """pub fn enforces_params(operation_id: &str) -> bool {
    // 2.4.3 validates the id format before the location middleware: an
    // invalid id answers 400, not 404 (probe: GET /api/pty/missing).
    !validation_gen::path_params(operation_id).is_empty()
}""",
    ),
    (
        """pub fn enforces(operation_id: &str) -> bool {
    ENFORCED_OPS.binary_search(&operation_id).is_ok()
}""",
        """/// 2.4.3 decodes the whole request (Params -> Query -> Payload) before the
/// location middleware, and every operation with a generated body schema is
/// enforced (the donor's 2.0.24 list misses the new routes).
pub fn enforces(operation_id: &str) -> bool {
    validation_gen::body_node(operation_id).is_some()
}""",
    ),
    (
        """pub fn enforces_query(operation_id: &str) -> bool {
    validation_gen::query_node(operation_id).is_some() && !location_first(operation_id)
}""",
        """/// Same rule for query strings: the generated 2.4.3 table decides.
pub fn enforces_query(operation_id: &str) -> bool {
    validation_gen::query_node(operation_id).is_some()
}""",
    ),
]


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-params-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-server/src/request_validation.rs"
    text = target.read_text()
    applied = 0
    for old, new in REPLACEMENTS:
        if new in text:
            continue
        if old not in text:
            raise SystemExit(f"{target}: anchor not found:\n{old}")
        text = text.replace(old, new, 1)
        applied += 1
    if applied:
        target.write_text(text)
        print(f"request validation: {applied} ordering fixes")
    else:
        print("request validation: already 2.4.3")


if __name__ == "__main__":
    main()
