#!/usr/bin/env python3
"""Verify a frozen version lock against its contract file.

Usage: scripts/verify-freeze.py 2.4.3
Exit 0 only when the SHA-256 and operation counts match the lock.
"""
from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: verify-freeze.py <version>", file=sys.stderr)
        return 2
    version = sys.argv[1]
    lock_path = ROOT / "versions" / f"{version}.lock.json"
    if not lock_path.exists():
        print(f"missing lock: {lock_path}", file=sys.stderr)
        return 1
    lock = json.loads(lock_path.read_text(encoding="utf-8"))
    contract_path = ROOT / lock["contract"]["path"]
    if not contract_path.exists():
        print(f"missing contract: {contract_path}", file=sys.stderr)
        return 1
    digest = hashlib.sha256(contract_path.read_bytes()).hexdigest()
    contract = json.loads(contract_path.read_text(encoding="utf-8"))
    errors = []
    if digest != lock["contract"]["sha256"]:
        errors.append(f"sha256 {digest} != {lock['contract']['sha256']}")
    if contract["count"] != lock["contract"]["operations"]:
        errors.append(f"operations {contract['count']} != {lock['contract']['operations']}")
    if contract["core"] != lock["contract"]["core"]:
        errors.append(f"core {contract['core']} != {lock['contract']['core']}")
    if contract["experimental"] != lock["contract"]["experimental"]:
        errors.append(
            f"experimental {contract['experimental']} != {lock['contract']['experimental']}"
        )
    if errors:
        for error in errors:
            print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print(
        f"OK {version}: {contract['count']} ops "
        f"({contract['core']} core, {contract['experimental']} experimental), "
        f"sha256 {digest}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
