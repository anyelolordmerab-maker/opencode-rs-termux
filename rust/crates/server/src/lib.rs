//! Rust server for OpenCode, embedded in the single native Termux binary.
//!
//! Contract-first: `endpoints::ENDPOINTS` mirrors the Rust client API. Each
//! handler is ported from `reference/server` and `reference/core`, one unit at
//! a time, with replay against the original native binary.

pub mod endpoints;

pub use endpoints::{ENDPOINTS, Endpoint, count, find};

pub const CONTRACT_VERSION: &str = "v2.4.3";
