//! Partial transfer state for resume capability.
//!
//! Saves and loads transfer progress so interrupted transfers can be resumed.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::debug;

/// State of a transfer that can be persisted for resume.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferState {
    pub file_path: PathBuf,
    pub file_name: String,
    pub total_bytes: u64,
    pub bytes_sent: u64,
    pub chunks_acked: BTreeSet<u64>,
    pub last_activity: u64, // Unix timestamp
}

impl TransferState {
    pub fn new(file_path: PathBuf, file_name: String, total_bytes: u64) -> Self {
        Self {
            file_path,
            file_name,
            total_bytes,
            bytes_sent: 0,
            chunks_acked: BTreeSet::new(),
            last_activity: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }
    }

    /// Record a chunk as acknowledged.
    pub fn ack_chunk(&mut self, chunk_index: u64, chunk_size: u64) {
        if self.chunks_acked.insert(chunk_index) {
            self.bytes_sent += chunk_size;
            self.last_activity = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
        }
    }

    /// Get the next chunk index to send (first missing one).
    pub fn next_chunk_index(&self, total_chunks: u64) -> Option<u64> {
        (0..total_chunks).find(|&i| !self.chunks_acked.contains(&i))
    }

    /// Progress as a percentage (0.0 - 100.0).
    pub fn progress(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.bytes_sent as f64 / self.total_bytes as f64) * 100.0
        }
    }
}

/// Directory where transfer state snapshots are stored.
pub fn state_dir() -> PathBuf {
    let base = std::env::var("AEROSHARE_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            PathBuf::from(home).join(".local/share/aeroshare/transfers")
        });
    base
}

/// Save transfer state to disk for resume.
pub async fn save_state(transfer_id: &str, state: &TransferState) -> anyhow::Result<()> {
    let dir = state_dir();
    tokio::fs::create_dir_all(&dir).await?;

    let path = dir.join(format!("{transfer_id}.state"));
    let data = bincode::serialize(state)?;
    tokio::fs::write(&path, data).await?;

    debug!("Saved transfer state to {path:?}");
    Ok(())
}

/// Load transfer state from disk.
pub async fn load_state(transfer_id: &str) -> anyhow::Result<TransferState> {
    let path = state_dir().join(format!("{transfer_id}.state"));
    let data = tokio::fs::read(&path).await?;
    let state: TransferState = bincode::deserialize(&data)?;

    debug!("Loaded transfer state from {path:?}");
    Ok(state)
}

/// A transfer found in the state directory (for listing).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumableTransfer {
    pub transfer_id: String,
    pub state: TransferState,
    pub state_path: PathBuf,
}

/// List all saved transfer states (incomplete transfers).
pub async fn list_states() -> Vec<ResumableTransfer> {
    let dir = state_dir();
    let mut entries = match tokio::fs::read_dir(&dir).await {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };

    let mut results = Vec::new();
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "state") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let data = match tokio::fs::read(&path).await {
            Ok(d) => d,
            Err(_) => continue,
        };
        if let Ok(state) = bincode::deserialize::<TransferState>(&data) {
            results.push(ResumableTransfer {
                transfer_id: stem.to_string(),
                state,
                state_path: path,
            });
        }
    }
    results
}

/// Remove saved state for a completed/cancelled transfer.
pub async fn delete_state(transfer_id: &str) -> anyhow::Result<()> {
    let path = state_dir().join(format!("{transfer_id}.state"));
    tokio::fs::remove_file(&path).await.ok();
    debug!("Deleted transfer state for {transfer_id}");
    Ok(())
}

/// Get the full path for a transfer's state file.
pub fn state_path(transfer_id: &str) -> PathBuf {
    state_dir().join(format!("{transfer_id}.state"))
}
