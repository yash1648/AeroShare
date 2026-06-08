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
async fn cmd_send(args: commands::SendArgs) -> anyhow::Result<()> {
    use crate::crypto::keyring;
    use crate::transfer::handler::send_file;

    let file_path = std::path::PathBuf::from(&args.paths[0]);
    if !file_path.exists() {
        anyhow::bail!("File not found: {}", file_path.display());
    }

    // Resolve peer: by IP or by name (via mDNS)
    let addr = resolve_peer(args.ip.as_deref(), args.port, args.to.as_deref()).await?;

    tracing::info!("Connecting to {addr}...");

    let stream = crate::transfer::tcp::connect(addr).await?;

    // Load keypair for identity
    let keypair = keyring::load_or_generate_keypair()?;

    let result = send_file(stream, addr, &file_path, Some(&keypair.private)).await;
    match &result {
        Ok(_) => tracing::info!("Transfer complete!"),
        Err(e) => tracing::error!("Transfer failed: {e}"),
    }
    result
}

/// `aeroshare receive` — receive files (runs daemon in receive mode).
async fn cmd_receive(args: commands::ReceiveArgs) -> anyhow::Result<()> {
    use tracing::info;

    // For Phase 1, receive runs the daemon which handles incoming transfers
    info!(
        "Waiting for incoming transfers (output: {})...",
        args.output_dir
    );
    info!("Run 'aeroshare send <file> --to <this-host>' on the other machine");

    // Start daemon with default port range. In Phase 2 this will respect
    // the output directory and accept-from filters.
    let daemon = Daemon::start("49152-65535", 4).await?;
    daemon.run().await?;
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

/// Resolve a peer address from an IP or display name via mDNS.
async fn resolve_peer(
    ip: Option<&str>,
    port: Option<u16>,
    name: Option<&str>,
) -> anyhow::Result<std::net::SocketAddr> {
    use std::net::SocketAddr;
    use std::time::Duration;

    if let Some(ip_str) = ip {
        let port = port.unwrap_or(54231);
        return Ok(SocketAddr::new(
            ip_str
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid IP: {ip_str}"))?,
            port,
        ));
    }

    if let Some(name) = name {
        let daemon = mdns_sd::ServiceDaemon::new()
            .map_err(|e| anyhow::anyhow!("mDNS error: {e}"))?;
        let receiver = daemon
            .browse("_aeroshare._tcp.local.")
            .map_err(|e| anyhow::anyhow!("mDNS browse error: {e}"))?;

        let mut found_addr = None;
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if let Ok(event) = receiver.recv_timeout(remaining) {
                if let Some(peer) = crate::discovery::mdns::event_to_peer(&event) {
                    if peer.display_name == name || peer.hostname == name {
                        found_addr = Some(SocketAddr::new(peer.ip.into(), peer.port));
                        break;
                    }
                }
            } else {
                break;
            }
        }
        daemon.shutdown().ok();

        return found_addr.ok_or_else(|| anyhow::anyhow!("Peer '{name}' not found on the network"));
    }

    anyhow::bail!("Specify a peer with --to <name> or --ip <address>");
}

/// Return the Rust compiler version string at compile time.
fn rustc_version() -> &'static str {
    "unknown"
}
