//! The AeroShare daemon — runs background discovery + TCP listener.
//!
//! The daemon ties together all subsystems:
//! - mDNS service registration and peer discovery
//! - TCP listener for incoming transfers
//! - Noise Protocol key management
//! - Peer and transfer state tracking
//! - File-based IPC for status/cancel commands

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use snowstorm::Keypair;
use tokio::signal;
use tracing::{debug, info, warn};

use crate::config::Config;
use crate::crypto::keyring::{self, key_fingerprint};
use crate::discovery::mdns::MdnsService;
use crate::discovery::PeerTable;
use crate::transfer::tcp::Listener;
use crate::transfer::TransferTable;

/// The maximum age (in seconds) before an unreachable peer is evicted.
const PEER_EXPIRY_SECS: u64 = 30;

/// Interval for polling cancel requests (seconds).
const CANCEL_POLL_INTERVAL_SECS: u64 = 5;

// ─── Daemon state file (daemon.json) ────────────────────────────────────

/// Serialisable daemon runtime info for CLI status queries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonInfo {
    pub pid: u32,
    pub port: u16,
    pub hostname: String,
    pub device_id: String,
    pub status: String,
    pub started_at: u64,
}

fn data_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/aeroshare")
}

fn daemon_state_path() -> PathBuf {
    data_dir().join("daemon.json")
}

fn cancel_request_path() -> PathBuf {
    data_dir().join("cancel.json")
}

/// Write daemon state to `daemon.json`.
async fn write_daemon_state(port: u16, hostname: &str, device_id: &str) -> Result<()> {
    let dir = data_dir();
    tokio::fs::create_dir_all(&dir).await?;

    let info = DaemonInfo {
        pid: std::process::id(),
        port,
        hostname: hostname.to_string(),
        device_id: device_id.to_string(),
        status: "running".to_string(),
        started_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    };

    let path = daemon_state_path();
    let data = serde_json::to_string_pretty(&info)?;
    tokio::fs::write(&path, data).await?;
    debug!("Wrote daemon state to {path:?}");
    Ok(())
}

/// Remove the daemon state file.
async fn remove_daemon_state() {
    let path = daemon_state_path();
    if path.exists() {
        tokio::fs::remove_file(&path).await.ok();
        debug!("Removed daemon state file");
    }
}

/// Read the daemon state file (called from CLI, not daemon).
pub async fn read_daemon_state() -> Result<Option<DaemonInfo>> {
    let path = daemon_state_path();
    if !path.exists() {
        return Ok(None);
    }
    let data = tokio::fs::read_to_string(&path).await?;
    let info = serde_json::from_str(&data)?;
    Ok(Some(info))
}

// ─── Cancel request IPC ─────────────────────────────────────────────────

/// Cancel request written by the CLI, consumed by the daemon.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CancelRequest {
    transfer_id: String,
}

/// Process a cancel request if present.
async fn process_cancel_request(state: &Arc<tokio::sync::RwLock<DaemonState>>) {
    let path = cancel_request_path();
    if !path.exists() {
        return;
    }

    let data = match tokio::fs::read_to_string(&path).await {
        Ok(d) => d,
        Err(_) => return,
    };

    let req: CancelRequest = match serde_json::from_str(&data) {
        Ok(r) => r,
        Err(_) => {
            warn!("Invalid cancel request format, removing");
            let _ = tokio::fs::remove_file(&path).await;
            return;
        }
    };

    // Remove the request file (acknowledgment)
    let _ = tokio::fs::remove_file(&path).await;

    // Parse transfer ID
    let tid = match uuid::Uuid::parse_str(&req.transfer_id) {
        Ok(id) => id,
        Err(_) => {
            warn!("Invalid transfer_id in cancel request: {}", req.transfer_id);
            return;
        }
    };

    // Mark the transfer as cancelled
    let mut s = state.write().await;
    if let Some(t) = s.transfers.get_mut(&tid) {
        t.status = crate::transfer::TransferStatus::Cancelled;
        info!("Cancelled transfer {}", req.transfer_id);
    } else {
        warn!(
            "Cancel request for unknown transfer: {}",
            req.transfer_id
        );
    }
}

/// Write a cancel request (called from CLI).
pub async fn request_cancel(transfer_id: &str) -> Result<()> {
    let dir = data_dir();
    tokio::fs::create_dir_all(&dir).await?;

    let req = CancelRequest {
        transfer_id: transfer_id.to_string(),
    };

    let path = cancel_request_path();
    let data = serde_json::to_string(&req)?;
    tokio::fs::write(&path, data).await?;
    info!("Cancel request written for transfer {transfer_id}");
    Ok(())
}

// ─── Daemon ─────────────────────────────────────────────────────────────

/// Shared mutable state accessible from all daemon subsystems.
pub struct DaemonState {
    pub peers: PeerTable,
    pub transfers: TransferTable,
    pub keypair: Keypair,
    pub device_id: String,
    pub hostname: String,
    pub output_dir: PathBuf,
    /// Temp files for in-progress transfers (cleaned up on shutdown).
    pub temp_files: Vec<PathBuf>,

    // ── Receive filters ────────────────────────────────────────────────
    /// Auto-accept incoming transfers without prompting.
    pub receive_auto_accept: bool,
    /// Only accept from this peer fingerprint (hex-encoded Noise public key).
    pub receive_from: Option<String>,
    /// Reject transfers larger than this many bytes (0 = unlimited).
    pub receive_max_size: u64,
}

/// The daemon runtime — owns all subsystems and runs the event loop.
pub struct Daemon {
    pub state: Arc<tokio::sync::RwLock<DaemonState>>,
    mdns: MdnsService,
    listener: Listener,
}

// ─── systemd integration ─────────────────────────────────────────────────

/// Notify systemd that the service is ready (if built with `systemd` feature).
#[cfg(feature = "systemd")]
fn sd_notify_ready() {
    match sd_notify::notify(&[sd_notify::NotifyState::Ready]) {
        Ok(()) => info!("systemd notified: READY=1"),
        Err(e) => debug!("systemd notify (likely not running under systemd): {e}"),
    }
}

/// Notify systemd that the service is stopping.
#[cfg(feature = "systemd")]
fn sd_notify_stopping() {
    let _ = sd_notify::notify(&[sd_notify::NotifyState::Stopping]);
}

#[cfg(not(feature = "systemd"))]
fn sd_notify_ready() {}
#[cfg(not(feature = "systemd"))]
fn sd_notify_stopping() {}

impl Daemon {
    /// Create and start a new daemon instance.
    ///
    /// * `receive_auto_accept` — accept transfers without prompting
    /// * `receive_from` — only accept from this peer fingerprint
    /// * `receive_max_size` — reject transfers above this many bytes (0 = unlimited)
    pub async fn start(
        port_range: &str,
        max_transfers: u32,
        output_dir: Option<String>,
        receive_auto_accept: bool,
        receive_from: Option<String>,
        receive_max_size: u64,
    ) -> Result<Self> {
        info!("Starting AeroShare daemon...");

        // ── Load config for defaults ────────────────────────────────────
        let config = Config::load();

        // ── Load/generate Noise identity ──────────────────────────────
        let keypair = keyring::load_or_generate_keypair()
            .context("Failed to load/generate Noise keypair")?;
        let device_id = key_fingerprint(&keypair);
        let hostname = hostname();

        // Resolve output directory: CLI flag > config > default
        let output_dir = output_dir
            .or_else(|| Some(config.download_dir.clone()))
            .map(|p| Config::expand_path(&p))
            .unwrap_or_else(std::env::temp_dir);

        let state = Arc::new(tokio::sync::RwLock::new(DaemonState {
            peers: PeerTable::new(),
            transfers: TransferTable::new(),
            keypair,
            device_id: device_id.clone(),
            hostname: hostname.clone(),
            output_dir: output_dir.clone(),
            temp_files: Vec::new(),
            receive_auto_accept,
            receive_from,
            receive_max_size,
        }));

        // ── Start TCP listener ────────────────────────────────────────
        let listener = Listener::bind(port_range, max_transfers)
            .await
            .context("Failed to bind TCP listener")?;
        let port = listener.port();

        // ── Write daemon state file (for CLI status command) ──────────
        if let Err(e) = write_daemon_state(port, &hostname, &device_id).await {
            warn!("Failed to write daemon state: {e}");
        }

        // ── Start mDNS service ────────────────────────────────────────
        let os = std::env::consts::OS;
        let version = env!("CARGO_PKG_VERSION");
        let mdns = MdnsService::start(&hostname, port, version, os, &device_id)
            .context("Failed to start mDNS service")?;

        info!(
            "Daemon started on port {port} — advertising as {hostname} (device: {device_id:.8})"
        );
        info!("Output directory: {output_dir:?}");

        // Notify systemd (no-op if not running under systemd or feature disabled)
        sd_notify_ready();

        Ok(Self {
            state,
            mdns,
            listener,
        })
    }

    /// Run the main event loop until a shutdown signal is received.
    pub async fn run(&self) -> Result<()> {
        // Subscribe to live mDNS events
        let mdns_receiver = self.mdns.subscribe();
        let state = self.state.clone();

        // Spawn mDNS event handler — updates peer table from mDNS events
        let mdns_handle = {
            let state = state.clone();
            tokio::spawn(async move {
                loop {
                    match mdns_receiver.recv_async().await {
                        Ok(event) => {
                            if let Some(peer) = crate::discovery::mdns::event_to_peer(&event) {
                                let mut state = state.write().await;
                                state.peers.upsert(peer);
                            }
                        }
                        Err(_) => break,
                    }
                }
            })
        };

        // Periodic peer expiry
        let expiry_state = state.clone();
        let expiry_handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(15));
            loop {
                interval.tick().await;
                let mut state = expiry_state.write().await;
                state.peers.expire(PEER_EXPIRY_SECS);
            }
        });

        // ── Cancel poll interval ────────────────────────────────────────
        let cancel_state = state.clone();
        let cancel_handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(
                tokio::time::Duration::from_secs(CANCEL_POLL_INTERVAL_SECS),
            );
            loop {
                interval.tick().await;
                process_cancel_request(&cancel_state).await;
            }
        });

        // ── Accept loop (runs in the main task via select!) ─────────────
        info!("Daemon running — waiting for connections (Ctrl+C to stop)");

        loop {
            tokio::select! {
                // Accept an incoming connection
                result = self.listener.accept() => {
                    match result {
                        Ok((stream, addr, permit)) => {
                            let state = state.clone();
                            tokio::spawn(async move {
                                // Hold the semaphore permit for the handler's lifetime
                                let _permit = permit;
                                crate::transfer::handler::handle_incoming(stream, addr, state).await;
                            });
                        }
                        Err(e) => {
                            tracing::warn!("Accept error: {e}");
                        }
                    }
                }

                // Wait for Ctrl+C
                _ = signal::ctrl_c() => {
                    info!("Shutdown signal received, stopping daemon...");
                    break;
                }
            }
        }

        sd_notify_stopping();

        // Cancel background tasks
        mdns_handle.abort();
        expiry_handle.abort();
        cancel_handle.abort();

        // ── Cleanup: remove temp files from incomplete transfers ──────
        let temp_files = {
            let state = self.state.read().await;
            state.temp_files.clone()
        };
        for path in &temp_files {
            if path.exists() {
                if let Err(e) = tokio::fs::remove_file(path).await {
                    warn!("Failed to remove temp file {path:?}: {e}");
                } else {
                    info!("Cleaned up temp file: {path:?}");
                }
            }
        }

        // ── Remove daemon state file ──────────────────────────────────
        remove_daemon_state().await;

        info!("Daemon stopped");
        Ok(())
    }
}

/// Get the machine hostname — cross-platform.
fn hostname() -> String {
    #[cfg(target_os = "windows")]
    {
        std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("HOST"))
            .or_else(|_| std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()))
            .unwrap_or_else(|_| "unknown".to_string())
    }
}
