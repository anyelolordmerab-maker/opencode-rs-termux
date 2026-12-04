#!/usr/bin/env python3
"""Re-pin the donor's OpenAPI generator to the frozen 2.4.3 operation count.

The generator deliberately refuses to run when the spec count changes. We
replace the 2.0.24 pin (142) with the 2.4.3 count from the contract, so the
regeneration is explicit instead of silent drift.

Usage: pin-openapi-2.4.3.py <donor-root> <expected-count>
"""

import json
import re
import sys
from pathlib import Path


def main() -> None:
    donor = Path(sys.argv[1])
    count = int(sys.argv[2])
    target = donor / "tools/openapi-gen/src/lib.rs"
    text = target.read_text()
    updated = re.sub(r"operations\.len\(\) == \d+", f"operations.len() == {count}", text, count=1)
    updated = re.sub(r"expected \d+ operations", f"expected {count} operations", updated, count=1)
    if updated == text:
        raise SystemExit(f"no OpenAPI operation pin found in {target}")
    target.write_text(updated)
    print(f"openapi pin: {count} operations")


if __name__ == "__main__":
    main()
