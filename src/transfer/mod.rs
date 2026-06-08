//! File transfer over TCP with chunking, ACK, and resume capability.
//!
//! After a Noise Protocol handshake, all frames are encrypted.

pub mod chunk;
pub mod handler;
pub mod history;
pub mod protocol;
pub mod resume;
pub mod tcp;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

/// Unique identifier for a transfer session.
pub type TransferId = uuid::Uuid;

/// Progress update sent from the transfer handler to the UI.
#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub bytes_transferred: u64,
    pub total_bytes: u64,
}

/// Direction of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Send,
    Receive,
}

/// Current status of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferStatus {
    Pending,
    Handshaking,
    Transferring,
    Verifying,
    Completed,
    Failed,
    Cancelled,
}

/// State for an active or paused transfer.
#[derive(Debug, Clone)]
pub struct Transfer {
    pub id: TransferId,
    pub direction: Direction,
    pub peer_name: String,
    pub file_path: PathBuf,
    pub file_name: String,
    pub total_bytes: u64,
    pub bytes_transferred: u64,
    pub status: TransferStatus,
    pub started_at: Instant,
    pub chunks_acked: u64,
    pub total_chunks: u64,
}

impl Transfer {
    pub fn progress(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.bytes_transferred as f64 / self.total_bytes as f64) * 100.0
        }
    }
}

/// Registry of active transfers.
#[derive(Debug, Default)]
pub struct TransferTable {
    transfers: HashMap<TransferId, Transfer>,
}

impl TransferTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, transfer: Transfer) {
        self.transfers.insert(transfer.id, transfer);
    }

    pub fn get(&self, id: &TransferId) -> Option<&Transfer> {
        self.transfers.get(id)
    }

    pub fn get_mut(&mut self, id: &TransferId) -> Option<&mut Transfer> {
        self.transfers.get_mut(id)
    }

    pub fn remove(&mut self, id: &TransferId) -> Option<Transfer> {
        self.transfers.remove(id)
    }

    pub fn all(&self) -> Vec<&Transfer> {
        self.transfers.values().collect()
    }

    pub fn len(&self) -> usize {
        self.transfers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transfers.is_empty()
    }
}
