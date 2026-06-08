//! CLI entrypoint — command parsing and dispatch.

mod commands;

pub use commands::Cli;

use crate::daemon::Daemon;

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

// ─── Command handlers ─────────────────────────────────────────────────

/// `aeroshare daemon` — start the background daemon.
async fn cmd_daemon(args: commands::DaemonArgs) -> anyhow::Result<()> {
    let daemon = Daemon::start(&args.port_range, args.max_transfers).await?;
    daemon.run().await?;
    Ok(())
}

/// `aeroshare discover` — discover peers on the LAN.
async fn cmd_discover(args: commands::DiscoverArgs) -> anyhow::Result<()> {
    use std::time::Duration;
    use tracing::info;

    info!("Discovering peers (timeout: {}s)...", args.timeout);

    // Create a temporary mDNS service (just browsing, not registering)
    let daemon = mdns_sd::ServiceDaemon::new()
        .map_err(|e| anyhow::anyhow!("Failed to create mDNS daemon: {e}"))?;

    let receiver = daemon
        .browse("_aeroshare._tcp.local.")
        .map_err(|e| anyhow::anyhow!("Failed to browse mDNS: {e}"))?;

    let mut peers = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(args.timeout);

    while std::time::Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            break;
        }

        match receiver.recv_timeout(remaining) {
            Ok(event) => {
                if let Some(peer) = crate::discovery::mdns::event_to_peer(&event) {
                    // Apply OS filter if specified
                    if let Some(ref os_filter) = args.os {
                        if peer.os.to_lowercase() != os_filter.to_lowercase() {
                            continue;
                        }
                    }
                    peers.push(peer);
                }
            }
            Err(_) => break,
        }
    }

    daemon.shutdown().ok();

    if args.json {
        println!("{}", serde_json::to_string_pretty(&peers)?);
    } else {
        print_peer_table(&peers);
    }

    Ok(())
}

/// `aeroshare send` — send a file to a peer.
async fn cmd_send(_args: commands::SendArgs) -> anyhow::Result<()> {
    tracing::info!("Sending file...");
    // TODO: Phase 1 — TCP connect + Noise handshake + chunked transfer
    eprintln!("🚧 send command — not yet implemented");
    Ok(())
}

/// `aeroshare receive` — receive files (auto-started by daemon).
async fn cmd_receive(_args: commands::ReceiveArgs) -> anyhow::Result<()> {
    tracing::info!("Receiving file...");
    // TODO: Phase 1 — Accept incoming transfer
    eprintln!("🚧 receive command — not yet implemented");
    Ok(())
}

/// `aeroshare status` — view daemon and transfer status.
async fn cmd_status(_args: commands::StatusArgs) -> anyhow::Result<()> {
    tracing::info!("Fetching status...");
    // TODO: Phase 2 — Query daemon state via IPC
    eprintln!("🚧 status command — not yet implemented");
    Ok(())
}

/// `aeroshare cancel` — cancel an active transfer.
async fn cmd_cancel(_args: commands::CancelArgs) -> anyhow::Result<()> {
    tracing::info!("Cancelling transfer...");
    // TODO: Phase 2 — Cancel active transfer
    eprintln!("🚧 cancel command — not yet implemented");
    Ok(())
}

/// `aeroshare config` — manage configuration.
async fn cmd_config(_args: commands::ConfigArgs) -> anyhow::Result<()> {
    tracing::info!("Managing config...");
    // TODO: Phase 2 — Read/write config file
    eprintln!("🚧 config command — not yet implemented");
    Ok(())
}

/// `aeroshare version` — show version information.
async fn cmd_version() -> anyhow::Result<()> {
    println!(
        "AeroShare {} (rustc {}, {})",
        env!("CARGO_PKG_VERSION"),
        rustc_version(),
        std::env::consts::OS
    );
    Ok(())
}

// ─── Helpers ───────────────────────────────────────────────────────────

/// Print a formatted peer table to stdout.
fn print_peer_table(peers: &[crate::discovery::peer::Peer]) {
    if peers.is_empty() {
        println!("No peers discovered on the local network.");
        return;
    }

    let name_w = peers
        .iter()
        .map(|p| p.display_name.len())
        .max()
        .unwrap_or(10)
        .max(10);

    let ip_w = 15; // max "xxx.xxx.xxx.xxx"

    println!(
        "┌─{:─^name_w$}─┬─{:─^ip_w$}─┬─{:─^8}─┬─{:─^8}─┐",
        "", "", "", ""
    );
    println!(
        "│ {:<name_w$} │ {:<ip_w$} │ {:<8} │ {:<8} │",
        "Name", "IP", "OS", "Status"
    );
    println!(
        "├─{:─^name_w$}─┼─{:─^ip_w$}─┼─{:─^8}─┼─{:─^8}─┤",
        "", "", "", ""
    );

    for peer in peers {
        let status = if peer.is_reachable { "Online" } else { "Away" };
        println!(
            "│ {:<name_w$} │ {:<ip_w$} │ {:<8} │ {:<8} │",
            peer.display_name,
            peer.ip.to_string(),
            peer.os,
            status
        );
    }

    println!(
        "└─{:─^name_w$}─┴─{:─^ip_w$}─┴─{:─^8}─┴─{:─^8}─┘",
        "", "", "", ""
    );
    println!("{} peer(s) found", peers.len());
}

/// Return the Rust compiler version string at compile time.
fn rustc_version() -> &'static str {
    "unknown"
}
