#!/usr/bin/env python3
"""vcs.base returns null instead of 503 when no review base can be chosen.

In an empty/local repository the 2.4.3 server answers 200 with `data: null`
(vcs.ts:198-201); the donor answers 503 ServiceUnavailableError.

Usage: patch-vcs-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

REPLACEMENTS = [
    (
        '''    let Some(current) = git_current_branch(scope) else {
        return Err(unavailable("Choose a review base"));
    };''',
        '''    let Some(current) = git_current_branch(scope) else {
        return Ok(super::common::json_location_data(
            &location.as_path().to_string_lossy(),
            Value::Null,
        ));
    };''',
    ),
    (
        '''    let Some((name, default_ref)) = git_default_branch(scope) else {
        return Err(unavailable("Choose a review base"));
    };''',
        '''    let Some((name, default_ref)) = git_default_branch(scope) else {
        return Ok(super::common::json_location_data(
            &location.as_path().to_string_lossy(),
            Value::Null,
        ));
    };''',
    ),
    (
        '''    if name != current {
        return Err(unavailable("Choose a review base"));
    }''',
        '''    if name != current {
        return Ok(super::common::json_location_data(
            &location.as_path().to_string_lossy(),
            Value::Null,
        ));
    }''',
    ),
    (
        '''        None => Err(unavailable("The default review base is unavailable")),''',
        '''        None => Ok(super::common::json_location_data(
            &location.as_path().to_string_lossy(),
            Value::Null,
        )),''',
    ),
]


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-vcs-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-server/src/handlers/project.rs"
    text = target.read_text()
    applied = 0
    for old, new in REPLACEMENTS:
        if new in text:
            continue
        if old not in text:
            raise SystemExit(f"{target}: vcs.base anchor not found")
        text = text.replace(old, new, 1)
        applied += 1
    if applied:
        target.write_text(text)
        print(f"vcs: {applied} null-on-missing-base fixes")
    else:
        print("vcs: already 2.4.3")


if __name__ == "__main__":
    main()
