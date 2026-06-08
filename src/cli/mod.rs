//! CLI entrypoint — command parsing and dispatch.

mod commands;

pub use commands::Cli;

use crate::config::Config;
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
        commands::Command::History(args) => cmd_history(args).await,
        commands::Command::Config(args) => cmd_config(args).await,
        commands::Command::Version => cmd_version().await,
    }
}

// ─── Command handlers ─────────────────────────────────────────────────

/// `aeroshare daemon` — start the background daemon.
async fn cmd_daemon(args: commands::DaemonArgs) -> anyhow::Result<()> {
    let daemon = Daemon::start(&args.port_range, args.max_transfers, None).await?;
    daemon.run().await?;
    Ok(())
}

/// `aeroshare discover` — discover peers on the LAN.
async fn cmd_discover(args: commands::DiscoverArgs) -> anyhow::Result<()> {
    use std::time::Duration;
    use tracing::info;
    use crate::discovery::mdns::event_to_peer;

    if args.watch {
        return cmd_discover_watch(args.json).await;
    }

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
                if let Some(peer) = event_to_peer(&event) {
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

/// `aeroshare discover --watch` — continuously watch for peer changes.
async fn cmd_discover_watch(json: bool) -> anyhow::Result<()> {
    use std::collections::HashSet;
    use tracing::info;

    info!("Watching for peers (Ctrl+C to stop)...");

    let daemon = mdns_sd::ServiceDaemon::new()
        .map_err(|e| anyhow::anyhow!("Failed to create mDNS daemon: {e}"))?;

    let receiver = daemon
        .browse("_aeroshare._tcp.local.")
        .map_err(|e| anyhow::anyhow!("Failed to browse mDNS: {e}"))?;

    let mut known: HashSet<String> = HashSet::new();

    loop {
        match receiver.recv_async().await {
            Ok(event) => {
                if let Some(peer) = crate::discovery::mdns::event_to_peer(&event) {
                    let id = peer.id.0.clone();
                    let is_new = known.insert(id.clone());

                    if is_new {
                        if json {
                            println!("{}", serde_json::to_string(&peer)?);
                        } else {
                            println!(
                                "✦ New peer: {:<20} at {:<15}:{}  ({} {})",
                                peer.display_name,
                                peer.ip,
                                peer.port,
                                peer.os,
                                peer.version,
                            );
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }

    Ok(())
}

/// `aeroshare send` — send a file or directory to a peer.
async fn cmd_send(args: commands::SendArgs) -> anyhow::Result<()> {
    use crate::crypto::keyring;
    use crate::transfer::handler::send_file;

    // ── Determine the actual file to send (archive dirs / multiple files) ─
    let need_archive = args.paths.len() > 1
        || args.paths.iter().any(|p| std::path::Path::new(p).is_dir());

    if need_archive {
        return cmd_send_archive(args).await;
    }

    let file_path = std::path::PathBuf::from(&args.paths[0]);
    if !file_path.exists() {
        anyhow::bail!("File not found: {}", file_path.display());
    }

    // Resolve peer
    let addr = resolve_peer(args.ip.as_deref(), args.port, args.to.as_deref()).await?;
    tracing::info!("Connecting to {addr}...");
    let stream = crate::transfer::tcp::connect(addr).await?;
    let keypair = keyring::load_or_generate_keypair()?;

    // Progress bar setup
    let (progress_tx, progress_handle) = setup_progress_bar(
        args.progress,
        &file_path,
        "Sending",
    ).await?;

    let result = send_file(
        stream, addr, &file_path,
        Some(&keypair.private),
        progress_tx, false,
    ).await;

    finish_progress(progress_handle, &result, args.progress).await;
    result
}

/// Send a directory (or multiple files) by creating a temp tar archive first.
async fn cmd_send_archive(args: commands::SendArgs) -> anyhow::Result<()> {
    use crate::crypto::keyring;
    use crate::transfer::handler::send_file;

    // Create temp directory and tar archive
    let tmp_dir = tempfile::tempdir()?;
    let archive_name = if args.paths.len() == 1 {
        let dir_name = std::path::Path::new(&args.paths[0])
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("archive");
        format!("{dir_name}.tar")
    } else {
        "files.tar".to_string()
    };
    let archive_path = tmp_dir.path().join(&archive_name);

    // Build the tar archive
    {
        let file = tokio::fs::File::create(&archive_path).await?;
        let mut file_std = file.into_std().await;
        let mut builder = tar::Builder::new(&mut file_std);

        for path_str in &args.paths {
            let path = std::path::Path::new(path_str);
            if !path.exists() {
                anyhow::bail!("Path not found: {path_str}");
            }
            let entry_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");
            if path.is_dir() {
                builder.append_dir_all(entry_name, path)?;
            } else {
                builder.append_path_with_name(path, entry_name)?;
            }
        }
        builder.finish()?;
    }

    let is_archive = true;
    let file_size = tokio::fs::metadata(&archive_path).await?.len();
    tracing::info!(
        "Created archive: {} ({})",
        archive_name,
        format_size(file_size),
    );

    // Resolve peer
    let addr = resolve_peer(args.ip.as_deref(), args.port, args.to.as_deref()).await?;
    tracing::info!("Connecting to {addr}...");
    let stream = crate::transfer::tcp::connect(addr).await?;
    let keypair = keyring::load_or_generate_keypair()?;

    // Progress bar
    let (progress_tx, progress_handle) = setup_progress_bar(
        args.progress,
        &archive_path,
        "Sending",
    ).await?;

    let result = send_file(
        stream, addr, &archive_path,
        Some(&keypair.private),
        progress_tx, is_archive,
    ).await;

    finish_progress(progress_handle, &result, args.progress).await;

    // Temp archive cleaned up when tmp_dir is dropped
    drop(tmp_dir);
    result
}

/// Set up an optional progress bar, returning (sender, join_handle).
async fn setup_progress_bar(
    enabled: bool,
    path: &std::path::Path,
    action: &str,
) -> anyhow::Result<(
    Option<tokio::sync::mpsc::UnboundedSender<crate::transfer::TransferProgress>>,
    Option<tokio::task::JoinHandle<()>>,
)> {
    if !enabled {
        return Ok((None, None));
    }

    let file_size = tokio::fs::metadata(path).await?.len();
    let pb = indicatif::ProgressBar::new(file_size);
    pb.set_style(
        indicatif::ProgressStyle::default_bar()
            .template("{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
            .map_err(|e| anyhow::anyhow!("Progress bar template error: {e}"))?
            .progress_chars("##-"),
    );
    pb.set_message(format!("{action}: {}", path.display()));

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<crate::transfer::TransferProgress>();
    let handle = tokio::spawn(async move {
        while let Some(p) = rx.recv().await {
            pb.set_position(p.bytes_transferred);
        }
        pb.finish_with_message("✓ Transfer complete");
    });

    Ok((Some(tx), Some(handle)))
}

/// Wait for the progress bar handle if present.
async fn finish_progress(
    handle: Option<tokio::task::JoinHandle<()>>,
    result: &anyhow::Result<()>,
    _enabled: bool,
) {
    if let Some(h) = handle {
        let _ = h.await;
    }
    if let Err(e) = result {
        tracing::error!("Transfer failed: {e}");
    }
}

/// `aeroshare receive` — receive files (runs daemon in receive mode).
async fn cmd_receive(args: commands::ReceiveArgs) -> anyhow::Result<()> {
    use tracing::info;

    // Use the configured output directory (respects ~/ expansion)
    let output_dir = if args.output_dir == "~/Downloads/AeroShare/" {
        None // Use config default
    } else {
        Some(args.output_dir.clone())
    };

    info!("Waiting for incoming transfers...");
    info!("Run 'aeroshare send <file> --to <this-host>' on the other machine");

    let daemon = Daemon::start("49152-65535", 4, output_dir).await?;
    daemon.run().await?;
    Ok(())
}

/// `aeroshare status` — view daemon and transfer status.
async fn cmd_status(args: commands::StatusArgs) -> anyhow::Result<()> {
    use crate::transfer::resume::list_states;

    // ── Daemon status ────────────────────────────────────────────────
    match crate::daemon::read_daemon_state().await? {
        Some(info) => {
            println!("── Daemon ──────────────────────────────────");
            println!("  Status:   {}", info.status);
            println!("  PID:      {}", info.pid);
            println!("  Port:     {}", info.port);
            println!("  Hostname: {}", info.hostname);
            println!("  Device:   {}..{}", &info.device_id[..8], &info.device_id[info.device_id.len().saturating_sub(8)..]);
            let elapsed = std::time::SystemTime::now()
                .duration_since(
                    std::time::UNIX_EPOCH + std::time::Duration::from_secs(info.started_at),
                )
                .unwrap_or_default();
            println!("  Uptime:   {}s", elapsed.as_secs());
        }
        None => {
            println!("── Daemon ──────────────────────────────────");
            println!("  Daemon not running");
        }
    }

    // ── Incomplete transfers (resume state) ──────────────────────────
    if args.transfers || args.json {
        let states = list_states().await;
        if !states.is_empty() {
            println!();
            println!("── Incomplete Transfers ────────────────────");
            if args.json {
                println!("{}", serde_json::to_string_pretty(&states)?);
            } else {
                for rt in &states {
                    println!(
                        "  {:<36} {:>6.1}%  {} ({}/{})",
                        rt.transfer_id,
                        rt.state.progress(),
                        rt.state.file_name,
                        rt.state.bytes_sent,
                        rt.state.total_bytes,
                    );
                }
            }
        } else {
            println!();
            println!("── Incomplete Transfers ────────────────────");
            println!("  (none)");
        }
    }

    // ── Peers (quick scan) ───────────────────────────────────────────
    if args.peers || args.json {
        println!();
        println!("── Peers (quick scan) ────────────────────────");
        let daemon = match mdns_sd::ServiceDaemon::new() {
            Ok(d) => d,
            Err(e) => {
                eprintln!("  mDNS error: {e}");
                return Ok(());
            }
        };
        let receiver = match daemon.browse("_aeroshare._tcp.local.") {
            Ok(r) => r,
            Err(e) => {
                eprintln!("  mDNS browse error: {e}");
                return Ok(());
            }
        };

        use std::time::Duration;
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        let mut peers = Vec::new();
        while std::time::Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            if let Ok(event) = receiver.recv_timeout(remaining) {
                if let Some(peer) = crate::discovery::mdns::event_to_peer(&event) {
                    peers.push(peer);
                }
            } else {
                break;
            }
        }
        daemon.shutdown().ok();

        if args.json {
            println!("{}", serde_json::to_string_pretty(&peers)?);
        } else {
            if peers.is_empty() {
                println!("  No peers found");
            } else {
                for peer in &peers {
                    println!(
                        "  {:<20} at {:<15}:{}  ({} {})",
                        peer.display_name, peer.ip, peer.port, peer.os, peer.version,
                    );
                }
            }
        }
    }

    Ok(())
}

/// `aeroshare cancel` — cancel an active or incomplete transfer.
async fn cmd_cancel(args: commands::CancelArgs) -> anyhow::Result<()> {
    use crate::transfer::resume::{list_states, delete_state};

    if let Some(ref id) = args.id {
        // Cancel by specific transfer ID
        crate::daemon::request_cancel(id).await?;
        println!("Cancel request sent for transfer {id}");
        // Also clean up resume state
        let _ = delete_state(id).await;
    } else if let Some(ref peer) = args.peer {
        // Cancel all transfers involving a peer
        let states = list_states().await;
        let mut count = 0u32;
        for rt in &states {
            // Peer name matching — cancel based on file name heuristic
            // (In Phase 2 we don't store peer per transfer state yet)
            if rt.state.file_name.contains(peer) {
                crate::daemon::request_cancel(&rt.transfer_id).await?;
                let _ = delete_state(&rt.transfer_id).await;
                count += 1;
            }
        }
        if count > 0 {
            println!("Cancel requests sent for {count} transfer(s) matching peer '{peer}'");
        } else {
            println!("No incomplete transfers matching peer '{peer}'");
        }
    } else if args.all {
        // Cancel all incomplete transfers
        let states = list_states().await;
        let count = states.len();
        for rt in &states {
            crate::daemon::request_cancel(&rt.transfer_id).await?;
            let _ = delete_state(&rt.transfer_id).await;
        }
        if count > 0 {
            println!("Cancel requests sent for all {count} transfer(s)");
        } else {
            println!("No incomplete transfers to cancel");
        }
    } else {
        anyhow::bail!("Specify --id <transfer-id>, --peer <name>, or --all");
    }

    Ok(())
}

/// `aeroshare history` — view transfer history.
async fn cmd_history(args: commands::HistoryArgs) -> anyhow::Result<()> {
    use crate::transfer::history::read_history;
    use crate::transfer::Direction;

    let direction = match args.direction.as_deref() {
        Some("send") | Some("outgoing") => Some(Direction::Send),
        Some("receive") | Some("incoming") => Some(Direction::Receive),
        None => None,
        Some(other) => anyhow::bail!("Invalid direction '{other}' — use 'send' or 'receive'"),
    };

    let entries = read_history(args.limit, direction).await;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&entries)?);
    } else if entries.is_empty() {
        println!("No transfer history found.");
    } else {
        println!("── Transfer History (last {}) ─────────────", entries.len());
        for entry in &entries {
            let dir_icon = match entry.direction {
                Direction::Send => "↑",
                Direction::Receive => "↓",
            };
            let ts = entry.timestamp.to_string();
            println!(
                "  {} {}  {:<25}  {:>8}  {}",
                dir_icon,
                ts,
                entry.file_name,
                format_size(entry.file_size),
                entry.peer_name,
            );
        }
    }
    Ok(())
}

/// `aeroshare config` — manage configuration.
async fn cmd_config(args: commands::ConfigArgs) -> anyhow::Result<()> {
    match args.action {
        Some(commands::ConfigAction::Show) => {
            let config = Config::load();
            println!("{}", toml::to_string_pretty(&config)?);
        }
        Some(commands::ConfigAction::Set { key, value }) => {
            let mut config = Config::load();
            let val = value.clone();
            match key.as_str() {
                "port-range" | "port_range" => config.port_range = value,
                "max-transfers" | "max_transfers" => {
                    config.max_transfers = value.parse().map_err(|_| {
                        anyhow::anyhow!("Invalid max-transfers value: {val}")
                    })?;
                }
                "download-dir" | "download_dir" => config.download_dir = value,
                _ => anyhow::bail!("Unknown config key: {key}"),
            }
            config.save()?;
            println!("Set {key} = {val}");
        }
        Some(commands::ConfigAction::Reset) => {
            let config = Config::reset_and_save();
            println!("Config reset to defaults:");
            println!("{}", toml::to_string_pretty(&config)?);
        }
        None => {
            let config = Config::load();
            println!("{}", toml::to_string_pretty(&config)?);
        }
    }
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

    let ip_w = 15;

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

/// Format bytes into a human-readable size string.
fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{:.0} {}", size, UNITS[unit_idx])
    } else {
        format!("{:.2} {}", size, UNITS[unit_idx])
    }
}
