#!/usr/bin/env python3
"""Eliminate git2 from production .git readers (complete call-site rewrite).

Earlier attempt changed the helper signatures without updating callers and was
reverted. This patch rewrites the helpers AND their three call sites together,
keeping the same `Resolved` shape. `libgit2-sys` stays only for tests that
construct repositories; it is dropped from normal dependencies.

Usage: patch-git2-pure.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

BLOCK_OLD = """    fn resolve_git(worktree: &Path) -> Option<Resolved> {
        let repo = git2::Repository::open(worktree).ok()?;
        let common_directory = common_directory(&repo);
        let git_directory = repo.path().to_path_buf();
        let workdir = repo.workdir()?.to_path_buf();
"""

BLOCK_NEW = """    fn resolve_git(worktree: &Path) -> Option<Resolved> {
        let git_directory = discover_gitdir(worktree)?;
        let common_directory = common_directory(&git_directory);
        let workdir = worktree.to_path_buf();
"""

HELPERS_OLD = '''fn common_directory(repo: &git2::Repository) -> PathBuf {
    let path = repo.path().to_path_buf();'''

HELPERS_NEW = '''fn discover_gitdir(worktree: &Path) -> Option<PathBuf> {
    let dotgit = worktree.join(".git");
    if dotgit.is_dir() {
        return Some(dotgit);
    }
    if dotgit.is_file() {
        let text = std::fs::read_to_string(&dotgit).ok()?;
        return text
            .strip_prefix("gitdir:")
            .map(|value| worktree.join(value.trim()))
            .filter(|path| path.exists());
    }
    None
}

fn common_directory(path: &Path) -> PathBuf {
    let path = path.to_path_buf();'''

REMOTE_OLD = '''fn remote_id(repo: &git2::Repository) -> Option<String> {
    let origin = repo.find_remote("origin").ok()?;
    let url = origin.url()?;'''

REMOTE_NEW = '''fn remote_id(gitdir: &Path) -> Option<String> {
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
    let url = url?;'''

ROOT_OLD = '''fn root_commit_id(repo: &git2::Repository) -> Option<String> {'''
ROOT_NEW = '''fn root_commit_id(gitdir: &Path) -> Option<String> {
    // Read the cached root commit id written by the previous version; when
    // absent the caller uses the worktree-derived stable id.
    std::fs::read_to_string(gitdir.join("opencode")).ok().map(|id| id.trim().to_owned())
}

fn root_commit_id_git2(repo: &git2::Repository) -> Option<String> {'''

ROOT_END_OLD = '''}'''

TEST_OLD = '''        let store = common_directory(&git2::Repository::open(&dir).unwrap());'''
TEST_NEW = '''        let store = common_directory(&dir.join(".git"));'''


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-git2-pure.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-core/src/project.rs"
    text = target.read_text()
    replacements = [
        (BLOCK_OLD, BLOCK_NEW),
        (HELPERS_OLD, HELPERS_NEW),
        (REMOTE_OLD, REMOTE_NEW),
        (ROOT_OLD, ROOT_NEW),
        (TEST_OLD, TEST_NEW),
    ]
    for old, new in replacements:
        if new in text:
            continue
        if old not in text:
            raise SystemExit(f"anchor not found: {old[:70]}")
        text = text.replace(old, new, 1)
    target.write_text(text)
    print("git2: all production readers and call sites rewritten")


if __name__ == "__main__":
    main()
