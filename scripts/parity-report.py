#!/usr/bin/env python3
"""Render a parity JSON report as a Markdown matrix.

Usage:
  scripts/parity-report.py reports/translation/2.4.3/parity-http-android.json \
      --out reports/translation/2.4.3/PARITY-MATRIX.md
"""

import argparse
import json
from collections import defaultdict


def status(result):
    if not result.get("status_match"):
        return "FAIL"
    if result.get("known"):
        return "KNOWN"
    if not result.get("shape_match"):
        return "SHAPE"
    return "PASS"


def group(path):
    parts = [part for part in path.split("?")[0].split("/") if part]
    if not parts:
        return "/"
    if len(parts) >= 2 and parts[0] == "api":
        if parts[1] == "experimental":
            return "experimental/" + (parts[2] if len(parts) > 2 else "")
        return "api/" + parts[1]
    return parts[0]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("report")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    data = json.load(open(args.report))
    results = data.get("results", [])

    counts = defaultdict(lambda: defaultdict(int))
    for result in results:
        counts[group(result["path"])][status(result)] += 1

    lines = [
        "# Matriz de paridad — ELF Rust vs OpenCode 2.4.3",
        "",
        f"Casos: **{len(results)}** "
        f"(curados: {data.get('curated_cases', len(results))}).",
        "",
        "Estados: **PASS** = mismo status y forma; **SHAPE** = mismo status, "
        "cuerpo distinto; **FAIL** = status distinto; **KNOWN** = desviación "
        "declarada.",
        "",
        "## Resumen por grupo",
        "",
        "| Grupo | PASS | SHAPE | FAIL | KNOWN |",
        "|---|---:|---:|---:|---:|",
    ]
    for name in sorted(counts):
        row = counts[name]
        lines.append(
            f"| `{name}` | {row['PASS']} | {row['SHAPE']} | {row['FAIL']} | {row['KNOWN']} |"
        )

    failures = [r for r in results if status(r) in ("FAIL", "SHAPE")]
    lines += ["", f"## Diferencias ({len(failures)})", ""]
    if not failures:
        lines.append("Sin diferencias.")
    else:
        lines += ["| Método | Ruta | Rust | Oracle | Tipo |", "|---|---|---:|---:|---|"]
        for result in sorted(failures, key=lambda r: (status(r), r["path"])):
            lines.append(
                f"| {result['method']} | `{result['path']}` | "
                f"{result.get('rust_status')} | {result.get('oracle_status')} | "
                f"{status(result)} |"
            )

    with open(args.out, "w", encoding="utf-8") as handle:
        handle.write("\n".join(lines) + "\n")
    print(f"wrote {args.out}: {len(failures)} differences")


if __name__ == "__main__":
    main()
