//! The AeroShare daemon — runs background discovery + TCP listener.
//!
//! The daemon ties together all subsystems:
//! - mDNS service registration and peer discovery
//! - TCP listener for incoming transfers
//! - Noise Protocol key management
//! - Peer and transfer state tracking

use std::sync::Arc;

use anyhow::{Context, Result};
use snowstorm::Keypair;
use tokio::signal;
use tracing::info;

use crate::crypto::keyring::{self, key_fingerprint};
use crate::discovery::mdns::MdnsService;
use crate::discovery::PeerTable;
use crate::transfer::tcp::Listener;
use crate::transfer::TransferTable;

/// The maximum age (in seconds) before an unreachable peer is evicted.
const PEER_EXPIRY_SECS: u64 = 30;

/// Shared mutable state accessible from all daemon subsystems.
pub struct DaemonState {
    pub peers: PeerTable,
    pub transfers: TransferTable,
    pub keypair: Keypair,
    pub device_id: String,
    pub hostname: String,
}

/// The daemon runtime — owns all subsystems and runs the event loop.
pub struct Daemon {
    pub state: Arc<tokio::sync::RwLock<DaemonState>>,
    mdns: MdnsService,
    listener: Listener,
}

impl Daemon {
    /// Create and start a new daemon instance.
    pub async fn start(port_range: &str, max_transfers: u32) -> Result<Self> {
        info!("Starting AeroShare daemon...");

        // ── Load/generate Noise identity ──────────────────────────────
        let keypair = keyring::load_or_generate_keypair()
            .context("Failed to load/generate Noise keypair")?;
        let device_id = key_fingerprint(&keypair);
        let hostname = hostname();

        let state = Arc::new(tokio::sync::RwLock::new(DaemonState {
            peers: PeerTable::new(),
            transfers: TransferTable::new(),
            keypair,
            device_id: device_id.clone(),
            hostname: hostname.clone(),
        }));

        // ── Start TCP listener ────────────────────────────────────────
        let listener = Listener::bind(port_range, max_transfers)
            .await
            .context("Failed to bind TCP listener")?;
        let port = listener.port();

        // ── Start mDNS service ────────────────────────────────────────
        let os = std::env::consts::OS;
        let version = env!("CARGO_PKG_VERSION");
        let mdns = MdnsService::start(&hostname, port, version, os, &device_id)
            .context("Failed to start mDNS service")?;

        info!(
            "Daemon started on port {port} — advertising as {hostname} (device: {device_id:.8})"
        );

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

        // ── Accept loop (runs in the main task via select!) ─────────────
        // We can't spawn this because Listener accept needs &self.
        // Instead, we use select! to multiplex accept with shutdown.

        info!("Daemon running — waiting for connections (Ctrl+C to stop)");

        loop {
            tokio::select! {
                // Accept an incoming connection
                result = self.listener.accept() => {
                    match result {
                        Ok((stream, addr)) => {
                            let state = state.clone();
                            tokio::spawn(async move {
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

        // Cancel background tasks
        mdns_handle.abort();
        expiry_handle.abort();

        info!("Daemon stopped");
        Ok(())
    }
}

/// Get the machine hostname, falling back to "unknown".
fn hostname() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("HOST"))
        .unwrap_or_else(|_| "unknown".to_string())
}
