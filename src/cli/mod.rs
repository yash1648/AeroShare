//! CLI entrypoint — command parsing and dispatch.

mod commands;

pub use commands::Cli;

/// Dispatch a parsed CLI command to its handler.
pub async fn dispatch(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        commands::Command::Daemon(args) => cmd_daemon(args).await,
        commands::Command::Discover(args) => cmd_discover(args).await,
        commands::Command::Send(args) => cmd_send(args).await,
        commands::Command::Receive(args) => cmd_receive(args).await,
        commands::Command::Status(args) => cmd_status(args).await,
        commands::Command::Cancel(args) => cmd_cancel(args).await,
        commands::Command::Config(args) => cmd_config(args).await,
        commands::Command::Version => cmd_version().await,
    }
}

// ─── Command handlers (stubs for Phase 1) ───────────────────────────────

async fn cmd_daemon(_args: commands::DaemonArgs) -> anyhow::Result<()> {
    tracing::info!("Starting AeroShare daemon...");
    // TODO: Phase 1 — Start mDNS discovery + TCP listener
    eprintln!("🚧 daemon command — not yet implemented");
    Ok(())
}

async fn cmd_discover(_args: commands::DiscoverArgs) -> anyhow::Result<()> {
    tracing::info!("Discovering peers...");
    // TODO: Phase 1 — Query mDNS for `_aeroshare._tcp.local.`
    eprintln!("🚧 discover command — not yet implemented");
    Ok(())
}

async fn cmd_send(_args: commands::SendArgs) -> anyhow::Result<()> {
    tracing::info!("Sending file...");
    // TODO: Phase 1 — TCP connect + Noise handshake + chunked transfer
    eprintln!("🚧 send command — not yet implemented");
    Ok(())
}

async fn cmd_receive(_args: commands::ReceiveArgs) -> anyhow::Result<()> {
    tracing::info!("Receiving file...");
    // TODO: Phase 1 — Accept incoming transfer
    eprintln!("🚧 receive command — not yet implemented");
    Ok(())
}

async fn cmd_status(_args: commands::StatusArgs) -> anyhow::Result<()> {
    tracing::info!("Fetching status...");
    // TODO: Phase 2 — Query daemon state via IPC
    eprintln!("🚧 status command — not yet implemented");
    Ok(())
}

async fn cmd_cancel(_args: commands::CancelArgs) -> anyhow::Result<()> {
    tracing::info!("Cancelling transfer...");
    // TODO: Phase 2 — Cancel active transfer
    eprintln!("🚧 cancel command — not yet implemented");
    Ok(())
}

async fn cmd_config(_args: commands::ConfigArgs) -> anyhow::Result<()> {
    tracing::info!("Managing config...");
    // TODO: Phase 2 — Read/write config file
    eprintln!("🚧 config command — not yet implemented");
    Ok(())
}

async fn cmd_version() -> anyhow::Result<()> {
    println!("AeroShare {} (rustc {}, {})", env!("CARGO_PKG_VERSION"), rustc_version(), std::env::consts::OS);
    Ok(())
}

/// Return the Rust compiler version string at compile time.
fn rustc_version() -> &'static str {
    // This will be populated by cargo's build script if needed
    "unknown"
}
