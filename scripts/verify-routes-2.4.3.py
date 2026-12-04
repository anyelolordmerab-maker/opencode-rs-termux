#!/usr/bin/env python3
"""Fail unless the generated route table covers the frozen 2.4.3 contract.

The donor's dispatch gate is `routes.gen.rs`: a path absent from it answers
404 before the axum router is consulted, even when the handler exists. This
check is the guard that keeps the table and `contracts/2.4.3.json` in sync.

Usage:
    scripts/verify-routes-2.4.3.py <routes.gen.rs> <contracts/2.4.3.json>
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path


def normalize(path: str) -> str:
    path = re.sub(r"\{([^}]+)\}", r":\1", path)
    # The contract spells wildcards `*`; axum spells them `*name`.
    return re.sub(r"\*[A-Za-z0-9_]*$", "*", path)


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit("usage: verify-routes-2.4.3.py <routes.gen.rs> <contract.json>")
    table = Path(sys.argv[1]).read_text()
    contract = json.loads(Path(sys.argv[2]).read_text())
    wanted = {
        (endpoint["method"].upper(), normalize(endpoint["path"]))
        for endpoint in contract["endpoints"]
    }
    have: set[tuple[str, str]] = set()
    for match in re.finditer(
        r"method:\s*Method::(\w+)\s*,\s*path:\s*\"([^\"]+)\"", table
    ):
        have.add((match.group(1).upper(), normalize(match.group(2))))
    missing = sorted(wanted - have)
    if missing:
        print(f"routes.gen.rs: faltan {len(missing)} rutas del contrato 2.4.3")
        for method, path in missing:
            print(f"  {method:6} {path}")
        raise SystemExit(1)
    extra = sorted(have - wanted)
    if extra:
        print(f"aviso: {len(extra)} rutas fuera del contrato (se conservan)")
        for method, path in extra:
            print(f"  {method:6} {path}")
    print(f"rutas 2.4.3 OK: {len(wanted)}/{len(wanted)}")


if __name__ == "__main__":
    main()
