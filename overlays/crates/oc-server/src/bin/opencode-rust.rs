//! Server-only entry point for the functional parity harness.
//!
//! The shipped binary is the 2.4.3 `cli-rs` frontend; this bin boots the same
//! `oc-server` without the legacy TUI so the contract sweep can run under
//! qemu. It accepts the subset of `opencode serve` flags the harness uses.

use std::net::IpAddr;

use oc_server::boot::{boot_and_serve, BootOptions};
use oc_server::lifecycle::ServeOptions;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let mut port = None;
    let mut hostname = IpAddr::from([127, 0, 0, 1]);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "serve" => {}
            "--port" => port = args.next().and_then(|value| value.parse().ok()),
            "--hostname" => {
                if let Some(value) = args.next() {
                    hostname = value.parse().unwrap_or(hostname);
                }
            }
            "--version" => {
                println!("opencode-rust v{}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            _ => {}
        }
    }

    let mut options = BootOptions::new();
    options.serve = ServeOptions { hostname, port };
    options.password = std::env::var("OPENCODE_SERVER_PASSWORD")
        .ok()
        .or_else(|| std::env::var("OPENCODE_PASSWORD").ok());

    let handle = boot_and_serve(&options).await?;
    eprintln!("opencode server listening on {}", handle.addr);
    tokio::signal::ctrl_c().await?;
    handle.begin_shutdown();
    handle.shutdown_and_join().await
}
