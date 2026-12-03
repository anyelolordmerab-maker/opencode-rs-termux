#!/usr/bin/env python3
"""Extract a normalized HTTP contract from an OpenCode checkout.

Inputs are discovered, not hard-coded:
  * OpenAPI JSON/YAML files (``openapi.json``, ``openapi.yaml``, ...)
  * TypeScript route registrations (``server.get("/api/...")``, ``router.post`` ...)
  * the Rust contract table (``rust/crates/server/src/endpoints.rs``)

The output is the version-independent input for the translation pipeline:

    {
      "version": "2.5.0",
      "endpoints": [
        {"method": "GET", "path": "/api/info", "kind": "core", "source": "..."}
      ]
    }
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import re
import sys

METHODS = ("GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS")
PARAM_RE = re.compile(r":([A-Za-z_][A-Za-z0-9_]*)")
ROUTE_RE = re.compile(
    r"\.(get|post|put|patch|delete|head|options)\(\s*['\"`]([^'\"`]+)['\"`]",
    re.IGNORECASE,
)
ROUTE_OBJECT_RE = re.compile(
    r"method\s*:\s*['\"](GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS)['\"]\s*,\s*"
    r"path\s*:\s*['\"]([^'\"]+)['\"]",
    re.IGNORECASE,
)
ENDPOINT_RE = re.compile(
    r'method:\s*"([A-Z]+)"\s*,\s*path:\s*"([^"]+)"',
)


def normalize_path(path: str) -> str:
    path = PARAM_RE.sub(r"{\1}", path)
    path = re.sub(r"\{([A-Za-z_][A-Za-z0-9_]*)\}", r"{\1}", path)
    if not path.startswith("/"):
        path = "/" + path
    return path


def kind(path: str) -> str:
    return "experimental" if "experimental" in path else "core"


def add(found: dict[tuple[str, str], dict], method: str, path: str, source: str) -> None:
    method = method.upper()
    path = normalize_path(path)
    if method not in METHODS or not path.startswith("/"):
        return
    found.setdefault((method, path), {"method": method, "path": path, "kind": kind(path), "source": source})


def from_openapi(root: pathlib.Path, found: dict) -> list[str]:
    sources = []
    for path in sorted(root.rglob("*")):
        if not path.is_file() or path.name.lower() not in {
            "openapi.json", "openapi.yaml", "openapi.yml", "swagger.json", "swagger.yaml"
        }:
            continue
        sources.append(str(path.relative_to(root)))
        try:
            if path.suffix == ".json":
                data = json.loads(path.read_text())
            else:
                import yaml  # type: ignore

                data = yaml.safe_load(path.read_text())
        except Exception as exc:  # pragma: no cover - malformed vendor files
            print(f"warning: {path}: {exc}", file=sys.stderr)
            continue
        for route, item in (data.get("paths") or {}).items():
            if not isinstance(item, dict):
                continue
            for method in item:
                if method.upper() in METHODS:
                    add(found, method, route, str(path.relative_to(root)))
    return sources


def from_typescript(root: pathlib.Path, found: dict) -> list[str]:
    sources = []
    allowed_prefixes = ("/api/", "/auth/", "/global/", "/experimental/", "/doc", "/openapi", "/session")
    for path in sorted(root.rglob("*.ts")):
        if any(part in {".git", "node_modules", "dist", "build", "test", "tests", "e2e"} for part in path.parts):
            continue
        rel = str(path.relative_to(root))
        if not any(part in rel.lower() for part in ("server", "route", "api")):
            continue
        try:
            text = path.read_text(errors="ignore")
        except OSError:
            continue
        before = len(found)
        for match in ROUTE_RE.finditer(text):
            if match.group(2).startswith(allowed_prefixes):
                add(found, match.group(1), match.group(2), rel)
        for match in ROUTE_OBJECT_RE.finditer(text):
            if match.group(2).startswith(allowed_prefixes):
                add(found, match.group(1), match.group(2), rel)
        if len(found) > before:
            sources.append(rel)
    return sources


def from_rust_contract(root: pathlib.Path, found: dict) -> list[str]:
    path = root / "rust/crates/server/src/endpoints.rs"
    if not path.is_file():
        return []
    text = path.read_text()
    start = text.find("ENDPOINTS")
    body = text[start:] if start >= 0 else text
    for match in ENDPOINT_RE.finditer(body):
        add(found, match.group(1), match.group(2), str(path.relative_to(root)))
    return [str(path.relative_to(root))]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("root", nargs="?", default=".")
    ap.add_argument("--version", default="unknown")
    ap.add_argument("--prefer", choices=("auto", "openapi", "rust", "ts"), default="auto")
    ap.add_argument("-o", "--out", default="-")
    ap.add_argument("--deterministic", action="store_true", help="omit generated_at")
    args = ap.parse_args()

    root = pathlib.Path(args.root).resolve()
    if not root.is_dir():
        raise SystemExit(f"not a directory: {root}")

    found: dict[tuple[str, str], dict] = {}
    sources = []
    if args.prefer == "rust":
        sources += from_rust_contract(root, found)
    elif args.prefer == "ts":
        sources += from_typescript(root, found)
    elif args.prefer == "openapi":
        sources += from_openapi(root, found)
    else:
        sources += from_openapi(root, found)
        if not found:
            sources += from_rust_contract(root, found)
        if not found:
            sources += from_typescript(root, found)
    if not found:
        raise SystemExit(f"no endpoints found under {root}")

    endpoints = sorted(found.values(), key=lambda e: (e["path"], e["method"]))
    report = {
        "version": args.version,
        "sources": sorted(set(sources)),
        "count": len(endpoints),
        "core": sum(1 for e in endpoints if e["kind"] == "core"),
        "experimental": sum(1 for e in endpoints if e["kind"] == "experimental"),
        "endpoints": endpoints,
    }
    if not args.deterministic:
        report["generated_at"] = dt.datetime.now(dt.timezone.utc).isoformat()
    text = json.dumps(report, indent=2) + "\n"
    if args.out == "-":
        sys.stdout.write(text)
    else:
        pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        pathlib.Path(args.out).write_text(text)
        print(f"{report['count']} endpoints ({report['core']} core, {report['experimental']} experimental) -> {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
