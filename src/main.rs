//! AeroShare — Zero-config LAN file transfer.
//!
//! Discover peers via mDNS and transfer files over encrypted TCP streams.
//! No internet, no cloud, no USB drives.

#![deny(rust_2018_idioms)]
#![deny(unused_must_use)]
#![forbid(unsafe_code)]
// Scaffold: modules are stubs until wired up in later phases.
#![allow(dead_code)]

mod cli;
mod config;
mod crypto;
mod daemon;
mod discovery;
mod transfer;
mod web;

#[cfg(feature = "tui")]
mod tui;

mod notify;

use clap::Parser;
use cli::Cli;
use tracing_subscriber::EnvFilter;

fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(true)
        .init();

    let cli = Cli::parse();

    // Initialize tokio runtime and run the selected command
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(cli::dispatch(cli))
}
