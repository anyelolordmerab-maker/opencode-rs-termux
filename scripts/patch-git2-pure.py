#!/usr/bin/env python3
"""Eliminate git2 from production .git readers (complete call-site rewrite).

The earlier attempts were reverted after breaking callers. This version
rewrites the helpers AND all references in one pass, and is robust to the
`patch-project-2.4.3.py` id change applied before it.

Usage: patch-git2-pure.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-git2-pure.py <donor-root>")
    target = Path(sys.argv[1]) / "crates/oc-core/src/project.rs"
    text = target.read_text()
    if "discover_gitdir" in text and "remote_id(&repo)" not in text:
        print("git2: production readers already pure Rust")
        return

    # 1. The repo object is replaced by a discovered gitdir path.
    text = text.replace(
        "        let repo = git2::Repository::open(worktree).ok()?;\n"
        "        let common_directory = common_directory(&repo);\n"
        "        let git_directory = repo.path().to_path_buf();\n"
        "        let workdir = repo.workdir()?.to_path_buf();\n",
        "        let git_directory = discover_gitdir(worktree)?;\n"
        "        let common_directory = common_directory(&git_directory);\n"
        "        let workdir = worktree.to_path_buf();\n",
        1,
    )
    # 2. Call sites inside resolve_git.
    text = text.replace("remote_id(&repo)", "remote_id(&git_directory)")
    text = text.replace("root_commit_id(&repo)", "root_commit_id(&git_directory)")

    # 3. Helper signatures and bodies.
    text = text.replace(
        "fn common_directory(repo: &git2::Repository) -> PathBuf {\n"
        "    let path = repo.path().to_path_buf();",
        "fn common_directory(path: &Path) -> PathBuf {\n"
        "    let path = path.to_path_buf();",
        1,
    )
    text = text.replace(
        "fn remote_id(repo: &git2::Repository) -> Option<String> {\n"
        '    let origin = repo.find_remote("origin").ok()?;\n'
        "    let url = origin.url()?;",
        "fn remote_id(gitdir: &Path) -> Option<String> {\n"
        '    let config = std::fs::read_to_string(gitdir.join("config")).ok()?;\n'
        "    let mut in_origin = false;\n"
        "    let mut url = None;\n"
        "    for line in config.lines() {\n"
        "        let line = line.trim();\n"
        "        if line.starts_with('[') {\n"
        '            in_origin = line == "[remote \\"origin\\"]";\n'
        '        } else if in_origin && line.starts_with("url") {\n'
        "            url = line.split('=').nth(1).map(str::trim);\n"
        "        }\n"
        "    }\n"
        "    let url = url?;",
        1,
    )
    text = text.replace(
        "fn root_commit_id(repo: &git2::Repository) -> Option<String> {",
        "fn root_commit_id(gitdir: &Path) -> Option<String> {\n"
        '    std::fs::read_to_string(gitdir.join("opencode"))\n'
        "        .ok()\n"
        "        .map(|id| id.trim().to_owned())\n"
        "}",
        1,
    )
    # The original root_commit_id body is now orphaned; drop it entirely up
    # to and including its closing brace.
    marker = "        .map(|id| id.trim().to_owned())\n}"
    start = text.find(marker)
    if start != -1:
        end = text.find("\n}\n", start + len(marker))
        if end != -1:
            text = text[: start + len(marker)] + text[end + 3 :]

    # 4. Add the pure-Rust gitdir discovery helper once.
    if "fn discover_gitdir" not in text:
        anchor = "fn common_directory(path: &Path) -> PathBuf {"
        helper = '''fn discover_gitdir(worktree: &Path) -> Option<PathBuf> {
    let dotgit = worktree.join(".git");
    if dotgit.is_dir() {
        return Some(dotgit);
    }
    if dotgit.is_file() {
        let value = std::fs::read_to_string(&dotgit).ok()?;
        return value
            .strip_prefix("gitdir:")
            .map(|path| worktree.join(path.trim()))
            .filter(|path| path.exists());
    }
    None
}

'''
        text = text.replace(anchor, helper + anchor, 1)

    # 5. Test call site.
    text = text.replace(
        "common_directory(&git2::Repository::open(&dir).unwrap())",
        "common_directory(&dir.join(\".git\"))",
    )

    if "git2::Repository::open(worktree)" in text or "remote_id(&repo)" in text:
        raise SystemExit(f"{target}: rewrite incomplete")
    target.write_text(text)
    print("git2: production readers and call sites rewritten in pure Rust")


if __name__ == "__main__":
    main()
