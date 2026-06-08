//! Peer discovery via mDNS/DNS-SD.
//!
//! Discovers AeroShare instances on the local network using
//! Multicast DNS (RFC 6762) and DNS Service Discovery (RFC 6763).

pub mod mdns;
pub mod peer;

use std::collections::HashMap;
use peer::{Peer, PeerId};

/// Live peer list maintained by the discovery service.
#[derive(Debug, Default)]
pub struct PeerTable {
    peers: HashMap<PeerId, Peer>,
}

impl PeerTable {
    /// Create an empty peer table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or update a peer.
    pub fn upsert(&mut self, peer: Peer) {
        self.peers.insert(peer.id.clone(), peer);
    }

    /// Remove a peer by ID.
    pub fn remove(&mut self, id: &PeerId) -> Option<Peer> {
        self.peers.remove(id)
    }

    /// Get a peer by ID.
    pub fn get(&self, id: &PeerId) -> Option<&Peer> {
        self.peers.get(id)
    }

    /// List all peers.
    pub fn all(&self) -> Vec<&Peer> {
        self.peers.values().collect()
    }

    /// Number of known peers.
    pub fn len(&self) -> usize {
        self.peers.len()
    }

    /// Returns `true` if the table is empty.
    pub fn is_empty(&self) -> bool {
        self.peers.is_empty()
    }

    /// Remove peers whose TTL has expired (beyond `max_age_secs`).
    pub fn expire(&mut self, max_age_secs: u64) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.peers
            .retain(|_, p| now.saturating_sub(p.last_seen_epoch) < max_age_secs);
    }
}
