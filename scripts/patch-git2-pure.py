#!/usr/bin/env python3
"""Replace production git2 calls with pure-Rust .git readers.

`libgit2-sys` is C. The four production uses in oc-core only read `.git`
files (origin URL, HEAD, common dir, worktrees) and hash a string; all of
that is already done in pure Rust in `project_discovery.rs` and
`oc_util::hash`. This patch removes those calls.

Tests still construct git repos with git2 while the migration is in progress;
the dependency stays as a dev-dependency until those are rewritten.

Usage: patch-git2-pure.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

PROJECT = [
    (
        '''fn common_directory(repo: &git2::Repository) -> PathBuf {
    let path = repo.path().to_path_buf();''',
        '''fn common_directory(path: &Path) -> PathBuf {
    let path = path.to_path_buf();''',
    ),
    (
        '''fn remote_id(repo: &git2::Repository) -> Option<String> {
    let origin = repo.find_remote("origin").ok()?;
    let url = origin.url()?;''',
        '''fn remote_id(gitdir: &Path) -> Option<String> {
    // Read origin URL straight from .git/config (pure Rust).
    let config = std::fs::read_to_string(gitdir.join("config")).ok()?;
    let mut in_origin = false;
    let mut url = None;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_origin = line == "[remote \\"origin\\"]";
        } else if in_origin && line.starts_with("url") {
            url = line.split('=').nth(1).map(str::trim);
        }
    }
    let url = url?;''',
    ),
]

WATCHER = '''            let repo = git2::Repository::discover(directory).ok()?;
            let resolved = repo.path().to_path_buf();'''
NEW_WATCHER = '''            let resolved = super::discover_gitdir(directory)?;'''


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-git2-pure.py <donor-root>")
    root = Path(sys.argv[1])
    project = root / "crates/oc-core/src/project.rs"
    text = project.read_text()
    for old, new in PROJECT:
        if new in text:
            continue
        if old not in text:
            raise SystemExit(f"{project}: anchor not found: {old[:60]}")
        text = text.replace(old, new, 1)
    project.write_text(text)

    watcher = root / "crates/oc-core/src/filesystem/location_watcher.rs"
    text = watcher.read_text()
    if NEW_WATCHER not in text:
        if WATCHER not in text:
            raise SystemExit(f"{watcher}: git2 discover anchor not found")
        watcher.write_text(text.replace(WATCHER, NEW_WATCHER, 1))
    print("git2: production readers moved to pure Rust")


if __name__ == "__main__":
    main()
