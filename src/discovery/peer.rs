//! Peer data structures and serialization.

use std::collections::HashSet;
use std::net::Ipv4Addr;
use std::time::Instant;
use serde::{Deserialize, Serialize};

/// Unique peer identifier (SHA-256 of static public key).
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct PeerId(pub String);

/// A discovered peer on the local network.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Peer {
    pub id: PeerId,
    pub hostname: String,
    pub display_name: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    pub os: String,
    pub version: semver::Version,
    pub capabilities: HashSet<Capability>,
    /// Unix timestamp of last contact (serialized instead of Instant for serde compat)
    pub last_seen_epoch: u64,
    pub is_reachable: bool,
}

impl Peer {
    /// Create a new peer with `last_seen` set to now.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: PeerId,
        hostname: String,
        display_name: String,
        ip: Ipv4Addr,
        port: u16,
        os: String,
        version: semver::Version,
        capabilities: HashSet<Capability>,
    ) -> Self {
        Self {
            id,
            hostname,
            display_name,
            ip,
            port,
            os,
            version,
            capabilities,
            last_seen_epoch: now_epoch(),
            is_reachable: true,
        }
    }

    /// Mark this peer as seen now.
    pub fn refresh(&mut self) {
        self.last_seen_epoch = now_epoch();
        self.is_reachable = true;
    }

    /// Get `last_seen` as an `Instant` (converted from stored epoch).
    pub fn last_seen(&self) -> Instant {
        let now = Instant::now();
        let elapsed = now_epoch().saturating_sub(self.last_seen_epoch);
        now - std::time::Duration::from_secs(elapsed)
    }
}

/// Get the current Unix epoch timestamp in seconds.
fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Feature flags a peer supports.
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum Capability {
    Encrypted,
    Resume,
    Multicast,
    Clipboard,
}
