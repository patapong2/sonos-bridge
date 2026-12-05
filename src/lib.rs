//! sonos-bridge audio core, as a library.
//!
//! The daemon is std-only (no crates), so it can be linked into any front-end
//! - the GPUI desktop app embeds it so a single binary carries the daemon and
//! the window. The `sonos-bridge` CLI binary (`src/main.rs`) is a thin
//! dispatcher on top of the same modules.

#![allow(dead_code)] // small std-only helpers kept for completeness

pub mod api;
pub mod capture;
pub mod cmds;
pub mod config;
pub mod ctl;
pub mod daemon;
pub mod encoder;
pub mod json;
pub mod local;
pub mod log;
pub mod net;
pub mod pulse;
pub mod queues;
pub mod router;
pub mod selftest;
pub mod sonos;
pub mod state;
pub mod stream;
pub mod sys;
pub mod util;
pub mod web;
pub mod xml;

/// single source of truth: the crate version in Cargo.toml. A hand-written
/// literal here is how a release ends up reporting the wrong number.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");