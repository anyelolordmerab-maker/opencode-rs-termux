#!/usr/bin/env python3
"""Stable project id for a git repository without commits (2.4.3).

The donor's resolver falls back to the literal "global" when a repository
has no remote, no cached id and no root commit (an empty `git init`). 2.4.3
still reports a project for it. Use the same directory hash as the
non-repository fallback, so the id is stable and hex.

Usage: patch-project-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = """        let id = remote_id(&repo)
            .or(previous.clone())
            .or_else(|| root_commit_id(&repo))
            .unwrap_or_else(|| "global".to_string());"""

NEW = """        let id = remote_id(&repo)
            .or(previous.clone())
            .or_else(|| root_commit_id(&repo))
            // Empty repository: 2.4.3 still reports a stable project id.
            .unwrap_or_else(|| hash_fast(&format!("directory:{}", workdir.display())));"""


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-project-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-core/src/project.rs"
    text = target.read_text()
    if NEW in text:
        print("project: already 2.4.3")
        return
    if OLD not in text:
        raise SystemExit(f"{target}: resolve_git id anchor not found")
    target.write_text(text.replace(OLD, NEW, 1))
    print("project: stable id for an empty repository")


if __name__ == "__main__":
    main()
