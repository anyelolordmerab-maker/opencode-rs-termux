#!/usr/bin/env python3
"""Compare community Rust OpenCode servers against the v2.4.3 endpoint contract.

The script is intentionally dependency-free. It reads:
  - rust/crates/server/src/endpoints.rs  (our v2.4.3 contract)
  - community/eternal/tools/openapi-gen/openapi.json
  - community/vakandi/crates/opencode-server/src/routes.rs
  - community/chris/crates/opencode-server/src/routes.rs

It writes:
  - reports/COMMUNITY-RUST-COVERAGE.md
  - reports/COMMUNITY-RUST-COVERAGE.json
"""

from __future__ import annotations

import json
import os
import re
import subprocess
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMMUNITY = Path(os.environ.get("COMMUNITY", ROOT / "community"))
REPORTS = ROOT / "reports"
HTTP_METHODS = {"get", "post", "put", "patch", "delete", "head", "options"}


def git_head(path: Path) -> str:
    try:
        return subprocess.check_output(
            ["git", "-C", str(path), "rev-parse", "HEAD"], text=True
        ).strip()
    except Exception:
        return "unknown"


def rust_stats(path: Path) -> dict:
    files = list(path.rglob("*.rs")) if path.exists() else []
    crates = sorted(
        p.name for p in (path / "crates").glob("*") if p.is_dir()
    ) if (path / "crates").exists() else []
    return {
        "rust_files": len(files),
        "rust_bytes": sum(p.stat().st_size for p in files),
        "crates": crates,
    }


def parse_contract(path: Path) -> list[tuple[str, str]]:
    """Read the canonical contract JSON, falling back to the Rust table."""
    if path.suffix == ".json":
        data = json.loads(path.read_text(encoding="utf-8"))
        return sorted(
            {
                (entry["method"].upper(), entry["path"])
                for entry in data.get("endpoints", [])
                if entry.get("method") and entry.get("path")
            }
        )
    text = path.read_text(encoding="utf-8")
    result: list[tuple[str, str]] = []
    for block in re.findall(r"Endpoint\s*\{(.*?)\}", text, re.S):
        method = re.search(r'method:\s*"([^"]+)"', block)
        route = re.search(r'path:\s*"([^"]+)"', block)
        if method and route:
            result.append((method.group(1).upper(), route.group(1)))
    return sorted(set(result))


def parse_openapi(path: Path) -> list[tuple[str, str]]:
    if not path.exists():
        return []
    data = json.loads(path.read_text(encoding="utf-8"))
    result: list[tuple[str, str]] = []
    for route, operations in data.get("paths", {}).items():
        for method in operations:
            if method.lower() in HTTP_METHODS:
                result.append((method.upper(), route))
    return sorted(set(result))


def normalize(route: str) -> str:
    route = re.sub(r":[A-Za-z0-9_]+", "{}", route)
    route = re.sub(r"\{[^}]+\}", "{}", route)
    route = re.sub(r"\*$", "{}", route)
    return route


def normalized(pairs: list[tuple[str, str]]) -> set[tuple[str, str]]:
    return {(method, normalize(route)) for method, route in pairs}


def route_definitions(path: Path) -> int:
    if not path.exists():
        return 0
    return len(re.findall(r"\.route\s*\(", path.read_text(encoding="utf-8")))


def format_bytes(value: int) -> str:
    return f"{value / (1024 * 1024):.2f} MiB"


def main() -> int:
    canonical = ROOT / "contracts/2.4.3.json"
    fallback = ROOT / "rust/crates/server/src/endpoints.rs"
    contract_path = canonical if canonical.exists() else fallback
    contract = parse_contract(contract_path)
    contract_n = normalized(contract)
    core = {item for item in contract_n if "/experimental/" not in item[1]}
    experimental = contract_n - core

    eternal_dir = COMMUNITY / "eternal"
    vakandi_dir = COMMUNITY / "vakandi"
    chris_dir = COMMUNITY / "chris"

    eternal = parse_openapi(eternal_dir / "tools/openapi-gen/openapi.json")
    eternal_n = normalized(eternal)
    covered = contract_n & eternal_n
    missing = sorted(contract_n - eternal_n)
    extra = sorted(eternal_n - contract_n)
    missing_core = sorted(item for item in missing if "/experimental/" not in item[1])
    missing_exp = sorted(item for item in missing if "/experimental/" in item[1])

    stats = {
        "eternal": rust_stats(eternal_dir),
        "vakandi": rust_stats(vakandi_dir),
        "chris": rust_stats(chris_dir),
    }

    summary = {
        "contract_operations": len(contract_n),
        "contract_core": len(core),
        "contract_experimental": len(experimental),
        "eternal_operations": len(eternal_n),
        "eternal_covered": len(covered),
        "eternal_missing": len(missing),
        "eternal_missing_core": len(missing_core),
        "eternal_missing_experimental": len(missing_exp),
        "eternal_extra": len(extra),
        "core_coverage_pct": round(100 * len(core & eternal_n) / len(core), 1) if core else 0,
        "experimental_coverage_pct": round(
            100 * len(experimental & eternal_n) / len(experimental), 1
        ) if experimental else 0,
        "total_coverage_pct": round(100 * len(covered) / len(contract_n), 1),
        "eternal_git": git_head(eternal_dir),
        "vakandi_git": git_head(vakandi_dir),
        "chris_git": git_head(chris_dir),
    }

    REPORTS.mkdir(exist_ok=True)
    (REPORTS / "COMMUNITY-RUST-COVERAGE.json").write_text(
        json.dumps(
            {
                "summary": summary,
                "stats": stats,
                "missing_core": [list(x) for x in missing_core],
                "missing_experimental": [list(x) for x in missing_exp],
                "eternal_extra": [list(x) for x in extra],
                "vakandi_route_definitions": route_definitions(
                    vakandi_dir / "crates/opencode-server/src/routes.rs"
                ),
                "chris_route_definitions": route_definitions(
                    chris_dir / "crates/opencode-server/src/routes.rs"
                ),
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )

    exp_prefixes = Counter("/".join(route.split("/")[:4]) for _, route in missing_exp)
    lines: list[str] = []
    lines.append("# Community Rust coverage against OpenCode v2.4.3\n")
    lines.append("Generated by `scripts/compare-community-rust.py`.\n")
    lines.append("## Summary\n")
    lines.append("| Metric | Value |")
    lines.append("|---|---:|")
    lines.append(f"| v2.4.3 contract operations | {summary['contract_operations']} |")
    lines.append(f"| Core operations | {summary['contract_core']} |")
    lines.append(f"| Experimental operations | {summary['contract_experimental']} |")
    lines.append(f"| Eternal130 operations | {summary['eternal_operations']} |")
    lines.append(f"| Covered by Eternal130 | {summary['eternal_covered']} |")
    lines.append(f"| Total coverage | {summary['total_coverage_pct']}% |")
    lines.append(f"| Core coverage | {summary['core_coverage_pct']}% |")
    lines.append(f"| Experimental coverage | {summary['experimental_coverage_pct']}% |")
    lines.append(f"| Missing core | {summary['eternal_missing_core']} |")
    lines.append(f"| Missing experimental | {summary['eternal_missing_experimental']} |")
    lines.append(f"| Eternal130 extra operations | {summary['eternal_extra']} |")
    lines.append("")
    lines.append("## Repositories\n")
    lines.append("| Repo | Rust files | Rust size | Crates | Role |")
    lines.append("|---|---:|---:|---:|---|")
    lines.append(
        f"| Eternal130/OpenCode-Rust | {stats['eternal']['rust_files']} | "
        f"{format_bytes(stats['eternal']['rust_bytes'])} | {len(stats['eternal']['crates'])} | "
        "primary donor; v2.0.24 parity claim |"
    )
    lines.append(
        f"| vakandi/opencode-rust | {stats['vakandi']['rust_files']} | "
        f"{format_bytes(stats['vakandi']['rust_bytes'])} | {len(stats['vakandi']['crates'])} | "
        "legacy `/session` HTTP surface; architecture/session/storage/MCP/LSP donor |"
    )
    lines.append(
        f"| ChrisFeldmeier/OpenCodeRust | {stats['chris']['rust_files']} | "
        f"{format_bytes(stats['chris']['rust_bytes'])} | {len(stats['chris']['crates'])} | "
        "similar legacy surface; secondary reference |"
    )
    lines.append("")
    lines.append("## Missing core operations\n")
    if missing_core:
        for method, route in missing_core:
            lines.append(f"- `{method} {route}`")
    else:
        lines.append("- None.")
    lines.append("")
    lines.append("## Missing experimental operations by prefix\n")
    for prefix, count in exp_prefixes.most_common():
        lines.append(f"- `{prefix}`: {count}")
    lines.append("")
    lines.append("## Eternal130 operations not present in v2.4.3\n")
    if extra:
        for method, route in extra:
            lines.append(f"- `{method} {route}`")
    else:
        lines.append("- None.")
    lines.append("")
    lines.append("## Decision\n")
    lines.append(
        "Use Eternal130 as the primary donor for the server core. It already covers "
        "the non-experimental v2.4.3 surface almost completely. Port the four missing "
        "core operations and the experimental surface explicitly. Use vakandi/Chris "
        "for architecture and crate patterns, not as a drop-in v2.4.3 HTTP server."
    )
    (REPORTS / "COMMUNITY-RUST-COVERAGE.md").write_text(
        "\n".join(lines) + "\n", encoding="utf-8"
    )

    print(json.dumps(summary, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
