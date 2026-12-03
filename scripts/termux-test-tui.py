#!/usr/bin/env python3
"""Run the isolated native TUI in a PTY and fail on obvious startup errors."""
import os
import pty
import select
import signal
import sys
import time

DEST = os.environ.get("OPENCODE_RUST_DEST", os.path.expanduser("~/opencode-rust-final"))
BIN = os.path.join(DEST, "bin", "opencode-rust-wrapper")
LOG = os.path.join(DEST, "logs", "tui-smoke.log")
os.makedirs(os.path.dirname(LOG), exist_ok=True)

env = os.environ.copy()
env.setdefault("TERM", "xterm-256color")
env["COLUMNS"] = "100"
env["LINES"] = "30"

pid, fd = pty.fork()
if pid == 0:
    os.execvpe(BIN, [BIN], env)

buf = bytearray()
deadline = time.time() + 15
try:
    while time.time() < deadline:
        r, _, _ = select.select([fd], [], [], 0.5)
        if not r:
            continue
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            break
        if not chunk:
            break
        buf += chunk
finally:
    try:
        os.kill(pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        os.waitpid(pid, 0)
    except ChildProcessError:
        pass

data = bytes(buf)
with open(LOG, "wb") as fh:
    fh.write(data)

text = data.decode("utf-8", "replace")
print(f"captured {len(data)} bytes -> {LOG}")
bad = [s for s in ("panicked at", "thread 'main' panicked", "opentui: error", "No such file or directory") if s in text]
if bad:
    print("FAIL:", ", ".join(bad))
    print(text[-4000:])
    sys.exit(1)
if len(data) < 200:
    print("FAIL: TUI produced too little output")
    print(text)
    sys.exit(1)
print("TUI startup OK")
