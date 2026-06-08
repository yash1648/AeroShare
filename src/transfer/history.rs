//! Transfer history log — append-only JSONL of completed transfers.
//!
//! Each completed (or failed/cancelled) transfer appends a line to
//! `~/.local/share/aeroshare/history.jsonl`.  The `history` CLI command
//! reads back the log for display.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::transfer::Direction;

/// One entry in the transfer history log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: u64,
    pub direction: Direction,
    pub file_name: String,
    pub file_size: u64,
    pub peer_name: String,
    pub peer_addr: String,
    pub transfer_id: String,
    pub status: String,
}

/// Path to the JSONL history file.
fn history_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/aeroshare/history.jsonl")
}

/// Append an entry to the history log.
pub async fn append_history(entry: &HistoryEntry) {
    let path = history_path();

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }

    let line = match serde_json::to_string(entry) {
        Ok(l) => l,
        Err(e) => {
            debug!("Failed to serialize history entry: {e}");
            return;
        }
    };

    use tokio::io::AsyncWriteExt;
    let mut file = match tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .await
    {
        Ok(f) => f,
        Err(e) => {
            debug!("Failed to open history file: {e}");
            return;
        }
    };

    if let Err(e) = file.write_all(format!("{line}\n").as_bytes()).await {
        debug!("Failed to write history entry: {e}");
    }
}

/// Read all history entries (most recent first).
pub async fn read_history(limit: usize, direction: Option<Direction>) -> Vec<HistoryEntry> {
    let path = history_path();
    if !path.exists() {
        return Vec::new();
    }

    let data = match tokio::fs::read_to_string(&path).await {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };

    let mut entries: Vec<HistoryEntry> = data
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .filter(|e: &HistoryEntry| {
            direction.is_none_or(|d| e.direction == d)
        })
        .collect();

    // Most recent first
    entries.reverse();

    entries.truncate(limit);
    entries
}
