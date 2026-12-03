#!/usr/bin/env python3
"""Diff two normalized contracts produced by contract-extract.py.

Exit code is 0 when the new contract is a superset of the old one (no removed
endpoints), 1 when endpoints were removed.  Added endpoints are always reported
and are the translation work queue for a new version.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import sys


def load(path: str) -> dict:
    data = json.loads(pathlib.Path(path).read_text())
    return {(e["method"].upper(), e["path"]): e for e in data.get("endpoints", [])}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("old")
    ap.add_argument("new")
    ap.add_argument("--json-out")
    ap.add_argument("--md-out")
    args = ap.parse_args()

    old = load(args.old)
    new = load(args.new)
    added = sorted(set(new) - set(old))
    removed = sorted(set(old) - set(new))
    common = set(old) & set(new)

    report = {
        "old_count": len(old),
        "new_count": len(new),
        "common": len(common),
        "added": [new[k] for k in added],
        "removed": [old[k] for k in removed],
    }

    lines = [
        "# Contract diff",
        "",
        f"- old: **{len(old)}** endpoints",
        f"- new: **{len(new)}** endpoints",
        f"- common: **{len(common)}**",
        f"- added: **{len(added)}**",
        f"- removed: **{len(removed)}**",
        "",
        "## Added (port these first)",
        "",
    ]
    if added:
        lines += [f"- `{m} {p}` ({new[(m, p)]['kind']})" for m, p in added]
    else:
        lines.append("- none")
    lines += ["", "## Removed (delete or keep as compatibility aliases)", ""]
    if removed:
        lines += [f"- `{m} {p}` ({old[(m, p)]['kind']})" for m, p in removed]
    else:
        lines.append("- none")
    lines.append("")

    if args.json_out:
        pathlib.Path(args.json_out).parent.mkdir(parents=True, exist_ok=True)
        pathlib.Path(args.json_out).write_text(json.dumps(report, indent=2) + "\n")
    if args.md_out:
        pathlib.Path(args.md_out).parent.mkdir(parents=True, exist_ok=True)
        pathlib.Path(args.md_out).write_text("\n".join(lines))
    if not args.json_out and not args.md_out:
        print("\n".join(lines))

    return 1 if removed else 0


if __name__ == "__main__":
    raise SystemExit(main())
