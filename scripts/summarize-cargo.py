#!/usr/bin/env python3
"""Print every cargo diagnostic at once and fail if any is an error."""
import json
import sys

path = sys.argv[1]
errors = 0
warnings = 0
lines = []
for raw in open(path, encoding="utf-8", errors="replace"):
    raw = raw.strip()
    if not raw.startswith("{"):
        continue
    try:
        msg = json.loads(raw)
    except json.JSONDecodeError:
        continue
    if msg.get("reason") != "compiler-message":
        continue
    m = msg.get("message") or {}
    level = m.get("level")
    if level not in ("error", "warning"):
        continue
    spans = m.get("spans") or []
    where = ""
    if spans:
        s = spans[0]
        where = "%s:%s:%s" % (
            s.get("file_name", "?"),
            s.get("line_start", "?"),
            s.get("column_start", "?"),
        )
    code = (m.get("code") or {}).get("code", "")
    text = m.get("message", "")
    line = "[%s] %s %s %s" % (level.upper(), code, where, text)
    lines.append(line)
    if level == "error":
        errors += 1
    else:
        warnings += 1
for line in lines:
    print(line)
print("TOTAL_ERRORS=%d TOTAL_WARNINGS=%d" % (errors, warnings))
summary = path.replace(".json", ".summary")
with open(summary, "w", encoding="utf-8") as fh:
    fh.write("\n".join(lines) + "\n")
sys.exit(1 if errors else 0)
