#!/usr/bin/env python3
"""Store prompt attachments as media blobs (2.4.3 media endpoint).

2.4.3 persists every prompt attachment as a content-addressed blob and
serves it from `GET /api/experimental/media/{hash}`. The donor already
materializes the attachments in `handlers/session.rs`; this patch stores
them right after materialization at both prompt sites.

Usage: patch-media-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = """    let files = super::attachment::materialize_files(input_files.as_deref())
        .map_err(|error| ApiError::invalid_request(error.to_string()))?;
"""

NEW = OLD + """    super::experimental::store_media_files(&state, files.as_deref()).await;
"""


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-media-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-server/src/handlers/session.rs"
    text = target.read_text()
    if NEW in text:
        print("media store: already wired")
        return
    sites = text.count(OLD)
    if sites != 2:
        raise SystemExit(f"{target}: expected 2 materialize sites, found {sites}")
    target.write_text(text.replace(OLD, NEW))
    print("media store: wired at 2 prompt sites")


if __name__ == "__main__":
    main()
