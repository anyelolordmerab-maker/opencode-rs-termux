#!/usr/bin/env python3
"""Differential PTY WebSocket parity: Rust server vs OpenCode 2.4.3.

Both servers must be running with the same password. For each server the
check:

1. creates a PTY (`POST /api/pty`),
2. mints a connect ticket (`POST /api/pty/:id/connect-token`),
3. connects the WebSocket (`GET /api/pty/:id/connect?ticket=...`),
4. sends `echo <marker>` and collects the output,
5. deletes the PTY.

It compares the HTTP statuses, the WebSocket handshake, and whether the
marker reaches the terminal output on both sides. Volatile ids are not
compared.

Requires `websocket-client`.

Usage:
    parity-pty.py --rust http://127.0.0.1:4098 --oracle http://127.0.0.1:4099 \
        --out reports/translation/2.4.3/parity-pty-android.json
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import time
import urllib.error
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


def request(base: str, method: str, path: str, body: dict | None = None) -> tuple[int, dict]:
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(
        base.rstrip("/") + path,
        data=data,
        headers={"Authorization": auth_header(), "Content-Type": "application/json"},
        method=method,
    )
    try:
        with urllib.request.urlopen(req, timeout=15) as response:
            payload = response.read()
            return response.status, json.loads(payload) if payload else {}
    except urllib.error.HTTPError as error:
        return error.code, {}
    except Exception:  # noqa: BLE001 - transport failure is part of the report
        return 0, {}


def run(base: str, marker: str) -> dict:
    result: dict = {"steps": {}, "output": "", "marker": False, "error": None}
    status, created = request(
        base,
        "POST",
        "/api/pty",
        {
            "title": "parity-pty",
            "command": "sh",
            "args": ["-c", "printf 'READY\\n'; sleep 20"],
        },
    )
    result["steps"]["create"] = status
    pty = (created.get("data") or {}).get("id")
    if status != 200 or not pty:
        return result
    status, token = request(base, "POST", f"/api/pty/{pty}/connect-token", {})
    result["steps"]["token"] = status
    ticket = (token.get("data") or {}).get("ticket")
    if status != 200 or not ticket:
        request(base, "DELETE", f"/api/pty/{pty}")
        return result

    host, port = split_base(base)
    url = f"ws://{host}:{port}/api/pty/{pty}/connect?ticket={urllib.parse.quote(ticket)}"
    try:
        import websocket  # type: ignore[import-not-found]

        ws = websocket.create_connection(
            url,
            timeout=10,
            header=[f"Authorization: {auth_header()}"],
            suppress_origin=True,
        )
        result["steps"]["ws"] = 101
        ws.send(f"echo {marker}\n")
        deadline = time.time() + 8
        chunks: list[str] = []
        while time.time() < deadline:
            ws.settimeout(max(0.5, deadline - time.time()))
            try:
                frame = ws.recv()
            except Exception:  # noqa: BLE001 - timeout ends the collection
                break
            if isinstance(frame, bytes):
                chunks.append(frame.decode("utf-8", "replace"))
            else:
                chunks.append(frame)
            if marker in "".join(chunks):
                break
        ws.close()
        result["output"] = "".join(chunks)[-2000:]
        result["marker"] = marker in result["output"]
    except Exception as error:  # noqa: BLE001 - report handshake failures
        result["steps"]["ws"] = 0
        result["error"] = f"{type(error).__name__}: {error}"
    finally:
        request(base, "DELETE", f"/api/pty/{pty}")
    return result


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust", required=True)
    parser.add_argument("--oracle", required=True)
    parser.add_argument("--out", default="")
    args = parser.parse_args()

    marker = f"PARITY_{int(time.time())}"
    rust = run(args.rust, marker)
    oracle = run(args.oracle, marker)

    checks = {
        "create": rust["steps"].get("create") == oracle["steps"].get("create") == 200,
        "token": rust["steps"].get("token") == oracle["steps"].get("token") == 200,
        "ws": rust["steps"].get("ws") == oracle["steps"].get("ws") == 101,
        "marker": rust["marker"] and oracle["marker"],
    }
    report = {
        "status": "PASS" if all(checks.values()) else "FAIL",
        "checks": checks,
        "rust": rust,
        "oracle": oracle,
    }
    text = json.dumps(report, indent=2, sort_keys=True)
    print(text)
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(text + "\n")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
