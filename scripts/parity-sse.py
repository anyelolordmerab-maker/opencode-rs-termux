#!/usr/bin/env python3
"""Differential SSE parity: Rust server vs official OpenCode 2.4.3.

Both servers must be running with the same OPENCODE_SERVER_PASSWORD.  The
check opens `/api/event` on each, triggers a session creation, collects the
events for a bounded window and compares:

* the SSE status (200 on both),
* the ordered event types,
* the JSON shape of the first event of each type (ids/timestamps normalized).

Streaming payloads are dynamic, so values are compared by shape, not equality.

Usage:
    parity-sse.py --rust http://127.0.0.1:4098 --oracle http://127.0.0.1:4099 \
        --out reports/translation/2.4.3/parity-sse-android.json
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import re
import threading
import time
import urllib.parse
import urllib.request
from pathlib import Path


def auth_header() -> str:
    password = os.environ.get("OPENCODE_SERVER_PASSWORD", "opencode")
    token = base64.b64encode(f"opencode:{password}".encode()).decode()
    return f"Basic {token}"


def split_base(base: str) -> tuple[str, int]:
    parsed = urllib.parse.urlsplit(base)
    return parsed.hostname or "127.0.0.1", parsed.port or 80


def shape(value, key: str | None = None):
    if key == "slug":
        return "slug"
    if key == "stream":
        return "stream"
    if key and (key == "id" or key.endswith("ID") or key.endswith("Id")):
        return "id"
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
    if re.fullmatch(r"[0-9a-f]{8,}", text):
        return "hex"
    if text.startswith("/"):
        return "path"
    if text.startswith("http://") or text.startswith("https://"):
        return "url"
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}T.*", text):
        return "timestamp"
    if len(text) > 120:
        return "string"
    return text


def post_session(base: str) -> int:
    request = urllib.request.Request(
        base.rstrip("/") + "/api/session",
        data=b"{}",
        headers={"Authorization": auth_header(), "Content-Type": "application/json"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(request, timeout=15) as response:
            response.read()
            return response.status
    except Exception:
        return 0


def collect_sse(base: str, seconds: float) -> dict:
    host, port = split_base(base)
    result: dict = {"status": 0, "types": [], "events": [], "error": None}
    stop = threading.Event()

    def reader() -> None:
        import http.client

        conn = http.client.HTTPConnection(host, port, timeout=2)
        try:
            conn.request(
                "GET",
                "/api/event",
                headers={
                    "Authorization": auth_header(),
                    "Accept": "text/event-stream",
                },
            )
            response = conn.getresponse()
            result["status"] = response.status
            if response.status != 200:
                return
            deadline = time.time() + seconds
            while not stop.is_set() and time.time() < deadline:
                try:
                    line = response.readline()
                except TimeoutError:
                    continue
                if not line:
                    break
                text = line.decode("utf-8", "replace").strip()
                if not text.startswith("data:"):
                    continue
                payload = text[5:].strip()
                try:
                    event = json.loads(payload)
                except json.JSONDecodeError:
                    continue
                result["events"].append(event)
                kind = event.get("type")
                if kind and kind not in result["types"]:
                    result["types"].append(kind)
        except Exception as error:  # noqa: BLE001 - report transport failures
            result["error"] = f"{type(error).__name__}: {error}"
        finally:
            conn.close()

    thread = threading.Thread(target=reader, daemon=True)
    thread.start()
    time.sleep(1.0)  # let the stream connect before triggering
    trigger = post_session(base)
    result["trigger_status"] = trigger
    time.sleep(seconds)
    stop.set()
    thread.join(timeout=5)
    return result


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust", required=True)
    parser.add_argument("--oracle", required=True)
    parser.add_argument("--seconds", type=float, default=4.0)
    parser.add_argument("--out", default="")
    args = parser.parse_args()

    rust = collect_sse(args.rust, args.seconds)
    oracle = collect_sse(args.oracle, args.seconds)

    rust_types, oracle_types = rust["types"], oracle["types"]
    common = [kind for kind in oracle_types if kind in rust_types]
    missing = [kind for kind in oracle_types if kind not in rust_types]
    extra = [kind for kind in rust_types if kind not in oracle_types]
    order_ok = [kind for kind in rust_types if kind in oracle_types] == common

    def union_shape(events: list[dict], kind: str) -> dict:
        keys: dict[str, set[str]] = {}
        for event in events:
            if event.get("type") != kind:
                continue
            for key, value in shape(event).items():
                keys.setdefault(key, set()).add(json.dumps(value, sort_keys=True))
        return {key: sorted(values) for key, values in sorted(keys.items())}

    first_shapes = {}
    for kind in common:
        rust_shape = union_shape(rust["events"], kind)
        oracle_shape = union_shape(oracle["events"], kind)
        first_shapes[kind] = {
            "match": rust_shape == oracle_shape,
            "rust": rust_shape,
            "oracle": oracle_shape,
        }

    ok = (
        rust["status"] == 200
        and oracle["status"] == 200
        and not missing
        and not extra
        and order_ok
        and all(item["match"] for item in first_shapes.values())
    )
    report = {
        "status": "PASS" if ok else "FAIL",
        "sse_status": {"rust": rust["status"], "oracle": oracle["status"]},
        "trigger_status": {
            "rust": rust.get("trigger_status"),
            "oracle": oracle.get("trigger_status"),
        },
        "types": {"rust": rust_types, "oracle": oracle_types},
        "missing": missing,
        "extra": extra,
        "order_ok": order_ok,
        "shapes": first_shapes,
        "errors": {"rust": rust["error"], "oracle": oracle["error"]},
    }
    text = json.dumps(report, indent=2, sort_keys=True)
    print(text)
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(text + "\n")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
