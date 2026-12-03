#!/usr/bin/env python3
"""Apply the OpenTUI bionic/aarch64-linux-android patches.

Usage:
    scripts/patch-opentui-android.py reference/opentui-rust/crates/opentui

The script is intentionally marker-based and idempotent.  It fails loudly when
a future OpenTUI version changes one of the patched snippets, so the port does
not silently produce a binary that only works on glibc.
"""
from __future__ import annotations

import pathlib
import sys

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "reference/opentui-rust/crates/opentui")


def patch(path: pathlib.Path, old: str, new: str, label: str, already: str | None = None) -> None:
    text = path.read_text()
    if (already and already in text) or new in text:
        print(f"already patched: {label}")
        return
    if old not in text:
        raise SystemExit(f"pattern not found ({label}) in {path}")
    path.write_text(text.replace(old, new, 1))
    print(f"patched: {label}")


term = ROOT / "src/term/unix.rs"
pty = ROOT / "src/pty/unix.rs"
for path in (term, pty):
    if not path.is_file():
        raise SystemExit(f"missing {path}")

patch(
    term,
    '#[cfg(target_os = "linux")]\nuse libc::__errno_location as errno_location;\n',
    '#[cfg(target_os = "linux")]\nuse libc::__errno_location as errno_location;\n'
    '#[cfg(target_os = "android")]\nuse libc::__errno as errno_location;\n',
    "term errno",
)

patch(
    term,
    '    #[cfg(target_os = "linux")]\n    check(unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) })?;\n'
    '    #[cfg(not(target_os = "linux"))]\n    check(unsafe { libc::pipe(fds.as_mut_ptr()) })?;\n',
    '    #[cfg(any(target_os = "linux", target_os = "android"))]\n    check(unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) })?;\n'
    '    #[cfg(not(any(target_os = "linux", target_os = "android")))]\n    check(unsafe { libc::pipe(fds.as_mut_ptr()) })?;\n',
    "term pipe2",
)

patch(
    term,
    '    #[cfg(not(target_os = "linux"))]\n    for fd in [&read, &write] {\n',
    '    #[cfg(not(any(target_os = "linux", target_os = "android")))]\n    for fd in [&read, &write] {\n',
    "term pipe cloexec",
)

patch(
    term,
    '    #[cfg(target_os = "linux")]\n    let _ = unsafe { libc::raise(libc::SIGTSTP) };\n',
    '    #[cfg(any(target_os = "linux", target_os = "android"))]\n    let _ = unsafe { libc::raise(libc::SIGTSTP) };\n',
    "term SIGTSTP",
)

patch(
    pty,
    '    #[cfg(target_os = "linux")]\n    match unsafe { libc::ptsname_r(master, name.as_mut_ptr(), name.len()) } {\n',
    '    #[cfg(any(target_os = "linux", target_os = "android"))]\n    match unsafe { libc::ptsname_r(master, name.as_mut_ptr(), name.len()) } {\n',
    "pty ptsname_r",
)

patch(
    pty,
    '            // Descriptors other threads opened without close-on-exec stay out of the program. Older Linux\n'
    '            // kernels lack close_range; nothing else depends on it.\n'
    '            #[cfg(target_os = "linux")]\n'
    '            libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, libc::CLOSE_RANGE_CLOEXEC);\n'
    '            // macOS has no close_range: mark each descriptor the process may have.\n'
    '            #[cfg(not(target_os = "linux"))]\n'
    '            for fd in 3..libc::getdtablesize() {\n'
    '                libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);\n'
    '            }\n',
    '            // Descriptors other threads opened without close-on-exec stay out of the program. Older Linux\n'
    '            // kernels lack close_range; nothing else depends on it. Android bionic has no getdtablesize().\n'
    '            #[cfg(any(target_os = "linux", target_os = "android"))]\n'
    '            {\n'
    '                const CLOSE_RANGE_CLOEXEC: u32 = 4;\n'
    '                let closed = libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, CLOSE_RANGE_CLOEXEC);\n'
    '                if closed != 0 {\n'
    '                    let max = libc::sysconf(libc::_SC_OPEN_MAX);\n'
    '                    let max = if max > 0 { max as libc::c_int } else { 1024 };\n'
    '                    for fd in 3..max {\n'
    '                        libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);\n'
    '                    }\n'
    '                }\n'
    '            }\n'
    '            // macOS has no close_range: mark each descriptor the process may have.\n'
    '            #[cfg(not(any(target_os = "linux", target_os = "android")))]\n'
    '            for fd in 3..libc::getdtablesize() {\n'
    '                libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);\n'
    '            }\n',
    "pty close_range",
    already="const CLOSE_RANGE_CLOEXEC: u32 = 4;",
)

print("opentui android patches OK")
