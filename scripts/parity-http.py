#!/usr/bin/env python3
"""Differential HTTP parity check: Rust build vs official OpenCode v2.4.3.

Both servers must be running with the same OPENCODE_SERVER_PASSWORD.  The
check compares status codes and JSON *shapes* (keys + value types), not dynamic
values such as ids, timestamps or random slugs.  It writes a machine-readable
report so CI can gate on it.
"""
from __future__ import annotations

import argparse
import base64
import json
import os
import re
import urllib.error
import urllib.request
from pathlib import Path

SAFE_GETS = [
    "/api/info",
    "/api/config",
    "/api/config/provider",
    "/api/project",
    "/api/provider",
    "/api/model",
    "/api/session",
    "/api/message",
    "/api/tool",
    "/api/mcp",
    "/api/permission",
    "/api/plugin",
    "/api/plugin/gui?id=__missing__",
    "/api/debug/location",
    "/api/integration",
    "/api/artifact",
    "/api/experimental/artifact",
    "/api/experimental/machine",
    "/api/experimental/usage/limits",
    "/api/experimental/flag",
]


def fetch(base: str, path: str, method: str = "GET", body=None) -> tuple[int, str]:
    url = base.rstrip("/") + path
    password = os.environ.get("OPENCODE_SERVER_PASSWORD", "opencode")
    token = base64.b64encode(f"opencode:{password}".encode()).decode()
    data = None
    headers = {"Authorization": f"Basic {token}"}
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=15) as response:
            return response.status, response.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as error:
        return error.code, error.read().decode("utf-8", "replace")
    except Exception as error:  # network / timeout
        return 0, f"__transport__{type(error).__name__}: {error}"


KNOWN_DEVIATIONS: dict[str, str] = {}

# Streaming endpoints never terminate, so the shape comparison would hang.
SKIP_CONTRACT = {
    # streaming endpoints never terminate
    "/api/event",
    "/api/global/event",
    "/api/session/:sessionID/event",
    "/api/pty/:ptyID/connect",
    "/api/experimental/persistent-pty/:ptyID/connect",
}


def shape(value, key=None):
    if isinstance(value, str) and key in {"hostname", "version"}:
        return "string"
    if isinstance(value, str) and key == "directory":
        return "path"
    if key == "message" and isinstance(value, str):
        return "message"
    if isinstance(value, dict):
        return {k: shape(item, k) for k, item in sorted(value.items())}
    if isinstance(value, list):
        return [shape(value[0])] if value else []
    if isinstance(value, bool):
        return "bool"
    if isinstance(value, (int, float)):
        return "number"
    if value is None:
        return "null"
    text = str(value)
    # Normalize volatile values so ids/timestamps do not create false diffs.
    if re.fullmatch(r"[0-9a-f]{8,}", text):
        return "hex"
    if text.startswith("/") or re.fullmatch(r"[A-Za-z]:\\.*", text):
        return "path"
    if text.startswith("http://") or text.startswith("https://"):
        return "url"
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}T.*", text):
        return "timestamp"
    if len(text) > 120:
        return "string"
    return text


def decode(raw: str):
    try:
        return json.loads(raw)
    except Exception:
        return raw


def canonical(route: str) -> str:
    """The contract mixes `{name}` and `:name`; compare normalized."""
    return re.sub(r"\{([^}]+)\}", r":\1", route)


def contract_cases(path: str, mutating: bool) -> list[tuple[str, str]]:
    """Every endpoint in the frozen contract, with params filled in."""
    data = json.loads(Path(path).read_text())
    out: list[tuple[str, str]] = []
    for endpoint in data.get("endpoints", []):
        method = str(endpoint.get("method", "")).upper()
        route = endpoint.get("path", "")
        if not route:
            continue
        if method != "GET" and not mutating:
            continue
        route = canonical(route)
        if route in SKIP_CONTRACT:
            continue
        filled = re.sub(r"[:{][^/{}:]+[}]?", "missing", route)
        out.append((method, filled))
    seen = set()
    unique = []
    for case in out:
        if case not in seen:
            seen.add(case)
            unique.append(case)
    # Read-only first: mutation must not perturb the GET comparison.
    unique.sort(key=lambda case: (case[0] != "GET", case[1]))
    return unique


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust", required=True)
    parser.add_argument("--oracle", required=True)
    parser.add_argument("--contract", default="")
    parser.add_argument(
        "--mutating",
        action="store_true",
        help="also probe POST/PUT/PATCH/DELETE with an empty JSON body",
    )
    parser.add_argument("--out", default="reports/translation/2.4.3/parity-http.json")
    args = parser.parse_args()

    cases = []
    for path in SAFE_GETS:
        cases.append(("GET", path, None))
    cases += [
        ("PATCH", "/api/permission/saved/__missing__", {}),
        ("POST", "/api/integration/__missing__/connect/external", {"methodID": "missing"}),
        ("POST", "/api/plugin/install", {}),
    ]
    curated = len(cases)
    contract_total = 0
    if args.contract:
        contract = json.loads(Path(args.contract).read_text())
        contract_total = len(contract["endpoints"])
        swept = contract_cases(args.contract, args.mutating)
        # A silent filter here is how 23 cases once passed as a full sweep.
        # SKIP_CONTRACT is explicit; nothing else may be dropped.
        covered = len(swept) + len({
            canonical(e["path"])
            for e in contract["endpoints"]
            if canonical(e["path"]) in SKIP_CONTRACT
        })
        if args.mutating and covered != contract_total:
            print(f"contract sweep incomplete: {covered}/{contract_total}")
            return 2
        for method, route in swept:
            body = None if method == "GET" else {}
            cases.append((method, route, body))

    results = []
    for method, path, body in cases:
        rust_status, rust_raw = fetch(args.rust, path, method, body)
        oracle_status, oracle_raw = fetch(args.oracle, path, method, body)
        rust_shape = shape(decode(rust_raw))
        oracle_shape = shape(decode(oracle_raw))
        status_ok = rust_status == oracle_status
        shape_ok = rust_shape == oracle_shape
        known = path.split("?")[0] in KNOWN_DEVIATIONS
        if known:
            shape_ok = True
        results.append({
            "method": method,
            "path": path,
            "rust_status": rust_status,
            "oracle_status": oracle_status,
            "status_match": status_ok,
            "shape_match": shape_ok,
            "rust_shape": rust_shape,
            "oracle_shape": oracle_shape,
            "rust_body": None if status_ok and shape_ok else rust_raw[:500],
            "oracle_body": None if status_ok and shape_ok else oracle_raw[:500],
        })
        label = "KNOWN" if known else ("OK  " if status_ok and shape_ok else "DIFF")
        print(
            f"{label} {method:6} {path:52} rust={rust_status} oracle={oracle_status}"
        )

    report = {
        "case_count": len(results),
        "curated_cases": curated,
        "status_matches": sum(item["status_match"] for item in results),
        "shape_matches": sum(item["shape_match"] for item in results),
        "contract_total": contract_total,
        "known_deviations": KNOWN_DEVIATIONS,
        "results": results,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n")
    print(f"report: {out}")
    return 0 if report["status_matches"] == len(results) and report["shape_matches"] == len(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
