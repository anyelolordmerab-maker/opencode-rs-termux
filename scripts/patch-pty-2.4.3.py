#!/usr/bin/env python3
"""Omit `exitCode` from the PTY JSON when the process has not exited.

2.4.3's `Pty.Info` schema marks `exitCode` optional with
`skip_serializing_if`; the donor's `info_json` builds the object by hand and
serializes `None` as `null`.

Usage: patch-pty-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = '''fn info_json(info: &oc_core::pty::Info) -> Value {
    json!({'''
NEW = '''fn info_json(info: &oc_core::pty::Info) -> Value {
    let mut value = json!({'''

TAIL_OLD = '''        "exitCode": info.exit_code,
    })
}'''
TAIL_NEW = '''    });
    // 2.4.3 omits the key until the process exited.
    if let Some(code) = info.exit_code {
        value["exitCode"] = json!(code);
    }
    value
}'''


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-pty-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-server/src/handlers/pty.rs"
    text = target.read_text()
    if TAIL_NEW in text:
        print("pty: already 2.4.3")
        return
    if OLD not in text or TAIL_OLD not in text:
        raise SystemExit(f"{target}: info_json anchor not found")
    text = text.replace(OLD, NEW, 1).replace(TAIL_OLD, TAIL_NEW, 1)
    target.write_text(text)
    print("pty: exitCode omitted while running")


if __name__ == "__main__":
    main()
