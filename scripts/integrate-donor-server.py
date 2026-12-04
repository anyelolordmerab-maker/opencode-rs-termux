#!/usr/bin/env python3
"""Wire the Rust donor server into the official 2.4.3 CLI/TUI binary.

The 2.4.3 frontend (`packages/cli-rs`) still shells out to a TypeScript server
for `opencode serve`. The donor already reimplements that server in Rust, so we
make `serve` boot it in-process instead. Nothing is copied by hand: this script
is idempotent and runs in CI after the donor tree has its overlays applied.

Usage:
    scripts/integrate-donor-server.py <cli-rs-root> <donor-root>
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

SERVER_VERSION = "2.4.3"

INTERNAL_SERVER = r'''//! In-process replacement for the TypeScript server binary.
//!
//! The 2.4.3 client spawns `opencode serve --service` (or `--stdio`) and expects
//! a registration file or one JSON readiness line. Both modes boot the donor's
//! Rust server through `oc_server::boot::boot_and_serve`; no other process runs.

use std::io::Write;
use std::process::ExitCode;

const VERSION: &str = "2.4.3";

pub fn run() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(2).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("opencode serve [--port N] [--hostname H] [--stdio] [--service]");
        return ExitCode::SUCCESS;
    }
    let service = args.iter().any(|arg| arg == "--service");
    let stdio = args.iter().any(|arg| arg == "--stdio");
    let port = value(&args, "--port")
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(0);
    let hostname = value(&args, "--hostname").unwrap_or_else(|| "127.0.0.1".to_owned());

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("opencode: {error}");
            return ExitCode::FAILURE;
        }
    };
    ExitCode::from(runtime.block_on(serve(port, &hostname, service, stdio)))
}

fn value(args: &[String], flag: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == flag {
            return iter.next().cloned();
        }
        if let Some(rest) = arg.strip_prefix(&format!("{flag}=")) {
            return Some(rest.to_owned());
        }
    }
    None
}

async fn serve(port: u16, hostname: &str, service: bool, stdio: bool) -> u8 {
    let password = std::env::var("OPENCODE_PASSWORD")
        .ok()
        .filter(|value| !value.is_empty());
    let mut options = oc_server::boot::BootOptions::new();
    options.version = VERSION.to_owned();
    options.password = password.clone();
    options.serve.port = Some(port);
    options.serve.hostname = hostname
        .parse()
        .unwrap_or_else(|_| std::net::IpAddr::from([127, 0, 0, 1]));

    let handle = match oc_server::boot::boot_and_serve(&options).await {
        Ok(handle) => handle,
        Err(error) => {
            eprintln!("opencode: {error}");
            return 1;
        }
    };
    let url = handle.url();

    if stdio {
        // The standalone client parses exactly one JSON line.
        let ready = serde_json::json!({ "url": url, "password": password });
        println!("{ready}");
        let _ = std::io::stdout().flush();
    } else {
        println!("opencode server listening on {url}");
        let _ = std::io::stdout().flush();
    }
    if service {
        if let Err(error) = register(&url, password.as_deref()) {
            eprintln!("opencode: service registration failed: {error}");
        }
    }

    wait_for_shutdown(stdio).await;
    let _ = handle.shutdown_and_join().await;
    0
}

/// The 2.4.3 client discovers a service through this file; it must carry the
/// real pid so a probe can tell a live server from a stale entry.
fn register(url: &str, password: Option<&str>) -> std::io::Result<()> {
    let paths = opencode_local::paths::Paths::from_env()?;
    let channels = opencode_local::channel::Channels::from_env();
    let files = opencode_local::registration::Files::new(&paths, &channels.channel);
    std::fs::create_dir_all(&paths.state)?;
    let body = serde_json::json!({
        "version": VERSION,
        "url": url,
        "pid": std::process::id(),
        "password": password,
    });
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let encoded = serde_json::to_string(&body).map_err(std::io::Error::other)?;
    options.open(&files.file)?.write_all(encoded.as_bytes())
}

async fn wait_for_shutdown(stdio: bool) {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut terminate = match signal(SignalKind::terminate()) {
            Ok(signal) => signal,
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
                return;
            }
        };
        if stdio {
            // The client holds our stdin: EOF ends the private server.
            let mut stdin = tokio::io::stdin();
            let mut byte = [0_u8; 1];
            tokio::select! {
                _ = tokio::io::AsyncReadExt::read(&mut stdin, &mut byte) => {}
                _ = terminate.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
        } else {
            tokio::select! {
                _ = terminate.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = stdio;
        let _ = tokio::signal::ctrl_c().await;
    }
}
'''


def die(message: str) -> None:
    print(f"integrate-donor-server: {message}", file=sys.stderr)
    raise SystemExit(1)


def patch_cargo(cli: Path, donor: Path) -> None:
    manifest = cli / "crates/cli/Cargo.toml"
    text = manifest.read_text()
    server_rel = os.path.relpath(donor / "crates/oc-server", manifest.parent)
    line = f'oc-server = {{ path = "{server_rel}" }}\n'
    if line not in text:
        marker = "[dependencies]\n"
        if marker not in text:
            die(f"{manifest}: missing [dependencies]")
        text = text.replace(marker, marker + line, 1)
    # The donor relies on its own [patch.crates-io]; a path dependency does not
    # inherit it, so merge the entries into the cli workspace.
    root = cli / "Cargo.toml"
    root_text = root.read_text()
    marker = "[patch.crates-io]\n"
    if marker not in root_text:
        die(f"{root}: missing [patch.crates-io]")
    additions = {
        "agent-client-protocol": "third_party/agent-client-protocol",
        "agent-client-protocol-schema": "third_party/agent-client-protocol-schema",
        "tree-sitter-toml": "third_party/tree-sitter-toml",
        "termios": "termios-android",
    }
    insert = ""
    for name, path in additions.items():
        if f"\n{name} = " in root_text.split(marker, 1)[1].split("\n[", 1)[0]:
            continue
        rel = os.path.relpath(donor / path, root.parent)
        insert += f'{name} = {{ path = "{rel}" }}\n'
    if insert:
        root_text = root_text.replace(marker, marker + insert, 1)
        root.write_text(root_text)
    manifest.write_text(text)


def patch_main(cli: Path) -> None:
    main = cli / "crates/cli/src/main.rs"
    text = main.read_text()
    if "mod internal_server;" not in text:
        marker = "mod "
        index = text.find(marker)
        if index < 0:
            die(f"{main}: no module declarations")
        text = text[:index] + "mod internal_server;\n" + text[index:]
    needle = "fn main() -> ExitCode {"
    if needle not in text:
        die(f"{main}: main() not found")
    hook = (
        "fn main() -> ExitCode {\n"
        '    if std::env::args().nth(1).as_deref() == Some("serve") {\n'
        "        return internal_server::run();\n"
        "    }\n"
    )
    text = text.replace(needle + "\n", hook, 1)
    main.write_text(text)
    (cli / "crates/cli/src/internal_server.rs").write_text(INTERNAL_SERVER)


def patch_serve(cli: Path) -> None:
    serve = cli / "crates/cli/src/commands/serve.rs"
    text = serve.read_text()
    if "internal_server::run" in text:
        return
    replacement = """pub fn run(_context: &Context, _args: &ServeArgs) -> error::Result<()> {
    // The Rust server runs in this process; there is no TypeScript binary.
    crate::telemetry::flush();
    let code = crate::internal_server::run();
    std::process::exit(match code {
        std::process::ExitCode::SUCCESS => 0,
        _ => 1,
    });
}
"""
    start = text.index("pub fn run(")
    text = text[:start] + replacement
    serve.write_text(text)


def main() -> None:
    if len(sys.argv) != 3:
        die("usage: integrate-donor-server.py <cli-rs-root> <donor-root>")
    cli = Path(sys.argv[1]).resolve()
    donor = Path(sys.argv[2]).resolve()
    for required in [cli / "crates/cli/Cargo.toml", cli / "crates/cli/src/main.rs", donor / "crates/oc-server/Cargo.toml"]:
        if not required.is_file():
            die(f"missing {required}")
    patch_cargo(cli, donor)
    patch_main(cli)
    patch_serve(cli)
    print(f"integrated oc-server {SERVER_VERSION} into {cli}")


if __name__ == "__main__":
    main()
