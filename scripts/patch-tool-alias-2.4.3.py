#!/usr/bin/env python3
"""2.4.3 tool-name aliases for the builtin input-repair plugin.

The official plugin maps `bash`/`Bash` to the `shell` tool before repairing
the input (`tool-input-repair.ts:25-28`). The donor port has the repair core
but not the alias. Mutating `event.tool` in `execute.before` is enough: the
donant's tool registry dispatches by that field.

Usage: patch-tool-alias-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = '''        if event.tool == "execute" {
            return Ok(());
        }
        let Some(tool) = tools.get(&event.tool) else {'''

NEW = '''        if event.tool == "execute" {
            return Ok(());
        }
        // 2.4.3 aliases: `bash`/`Bash` calls run as `shell` when no tool
        // with the original name exists (tool-input-repair.ts:25-28).
        if (event.tool == "bash" || event.tool == "Bash") && tools.get("shell").is_some() {
            event.tool = "shell".to_owned();
        }
        let Some(tool) = tools.get(&event.tool) else {'''


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-tool-alias-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-core/src/tool/tool_input_repair.rs"
    text = target.read_text()
    if 'tool-repair>' in text:
        print("tool alias + note: already applied")
        return
    if OLD not in text:
        raise SystemExit(f"{target}: install_hook anchor not found")
    target.write_text(text.replace(OLD, NEW, 1))
    print("tool alias: bash/Bash -> shell")


if __name__ == "__main__":
    main()
