#!/usr/bin/env python3
"""Port the 2.4.3 database tables the donor snapshot is missing.

The donor bootstraps the 2.0.24 snapshot. 2.4.3 adds `automation`, `blob`,
`blob_ref`, `job`, `machine`, `session_part` and `space`, plus
`project.time_archived`. The exact DDL is frozen in
`contracts/schema-2.4.3-extra.sql` (extracted from the official
`schema.gen.ts`).

The additions are appended to `BOOTSTRAP_SQL`, so fresh databases get them.
Existing databases still need the 2.4.3 migration files; that path is not
ported yet (documented in HANDOFF-CLAUDE-2.4.3.md).

Usage: port-schema-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

MARKER = "-- 2.4.3 schema additions"


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: port-schema-2.4.3.py <donor-root>")
    root = Path(sys.argv[1])
    extra = (Path(__file__).resolve().parent.parent / "contracts/schema-2.4.3-extra.sql").read_text()
    target = root / "crates/oc-core/src/database/bootstrap.rs"
    text = target.read_text()

    if MARKER not in text:
        start = text.index("pub const BOOTSTRAP_SQL")
        end = text.index('"#;', start)
        text = text[:end] + f"\n{MARKER}\n{extra}\n" + text[end:]

    project = "          `time_active` integer DEFAULT 0 NOT NULL,\n"
    if "`time_archived`" not in text:
        if project not in text:
            raise SystemExit(f"{target}: project.time_active anchor not found")
        text = text.replace(
            project, project + "          `time_archived` integer,\n", 1
        )

    target.write_text(text)
    print("schema: 2.4.3 tables and project.time_archived added")


if __name__ == "__main__":
    main()
