#!/usr/bin/env python3
"""Align the skill listing with 2.4.3.

* `autoinvoke` is optional: omit it instead of serializing `null`.
* Builtin skills are addressed with the `skill://opencode/...` scheme, not
  a synthetic `/builtin/...` path.

Usage: patch-skill-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

SKILLS = [
    ('oc_schema::common::AbsolutePath::parse("/builtin/opencode.md")',
     'oc_schema::common::AbsolutePath::parse("skill://opencode/SKILL.md")'),
    ('oc_schema::common::AbsolutePath::parse("/builtin/report.md")',
     'oc_schema::common::AbsolutePath::parse("skill://opencode/report.md")'),
]

AGENT_OLD = """        .map(|skill| {
            json!({
                "id": skill.id.as_str(),
                "name": skill.name.0,
                "description": skill.description,
                "autoinvoke": skill.auto_invoke,
                "path": skill.path.as_str(),
                "content": skill.content,
            })
        })"""

AGENT_NEW = """        .map(|skill| {
            let mut value = json!({
                "id": skill.id.as_str(),
                "name": skill.name.0,
                "description": skill.description,
                "path": skill.path.as_str(),
                "content": skill.content,
            });
            // 2.4.3 marks autoinvoke optional: absent, not null.
            if let Some(autoinvoke) = skill.auto_invoke {
                value["autoinvoke"] = json!(autoinvoke);
            }
            value
        })"""


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-skill-2.4.3.py <donor-root>")
    root = Path(sys.argv[1])
    skills = root / "crates/oc-core/src/engine/skills.rs"
    text = skills.read_text()
    for old, new in SKILLS:
        if new in text:
            continue
        if old not in text:
            raise SystemExit(f"{skills}: anchor not found: {old}")
        text = text.replace(old, new, 1)
    skills.write_text(text)

    agent = root / "crates/oc-server/src/handlers/agent.rs"
    text = agent.read_text()
    if AGENT_NEW not in text:
        if AGENT_OLD not in text:
            raise SystemExit(f"{agent}: skill_list anchor not found")
        agent.write_text(text.replace(AGENT_OLD, AGENT_NEW, 1))
    print("skill: 2.4.3 paths and optional autoinvoke")


if __name__ == "__main__":
    main()
