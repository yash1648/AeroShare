//! Connection handler for incoming and outgoing transfers.
//!
//! This module implements the complete transfer flow:
//! - **Responder** (receiver): accepts TCP, does Noise handshake, receives file
//! - **Initiator** (sender): connects to peer, does Noise handshake, sends file

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

use crate::crypto::noise::{initiator_handshake_timeout, responder_handshake_timeout};
use crate::crypto::NoiseSession;
use crate::daemon::DaemonState;
use crate::transfer::chunk::total_chunks;
use crate::transfer::protocol::{
    read_frame_timeout, write_frame, ChunkAckPayload, FileMetadata, Frame, FrameType, CHUNK_SIZE,
    FRAME_TIMEOUT,
};
use crate::transfer::TransferId;
use crate::transfer::TransferProgress;

/// Handle an **incoming** connection from a remote peer.
///
/// Runs the Noise responder handshake, then waits for the sender
/// to send metadata and chunks.
pub async fn handle_incoming(
    mut stream: TcpStream,
    peer_addr: std::net::SocketAddr,
    state: Arc<RwLock<DaemonState>>,
) {
    info!("Incoming connection from {peer_addr}");

    // Perform Noise responder handshake (with timeout)
    let private_key = {
        let s = state.read().await;
        Some(s.keypair.private.clone())
    };

    let mut session = match responder_handshake_timeout(&mut stream, private_key.as_deref()).await {
        Ok(s) => s,
        Err(e) => {
            error!("Noise handshake failed with {peer_addr}: {e}");
            return;
        }
    };

    info!("Noise handshake complete with {peer_addr}");

    // Wait for Metadata frame
    match read_frame_timeout(&mut stream, FRAME_TIMEOUT).await {
        Ok(frame) if frame.frame_type == FrameType::Metadata => {
            // Decrypt the payload
            let plaintext = match session.decrypt(&frame.payload) {
                Ok(p) => p,
                Err(e) => {
                    error!("Failed to decrypt metadata from {peer_addr}: {e}");
                    return;
                }
            };

            let metadata: FileMetadata = match bincode::deserialize(&plaintext) {
                Ok(m) => m,
                Err(e) => {
                    error!("Failed to deserialize metadata: {e}");
                    return;
                }
            };

            info!(
                "Receiving: {} ({} bytes, {} chunks)",
                metadata.file_name, metadata.file_size, metadata.total_chunks
            );

            // Determine output path using the daemon's configured directory
            let output_dir = {
                let s = state.read().await;
                s.output_dir.clone()
            };
            let output_path = output_dir.join(&metadata.file_name);

            // Register this temp file for cleanup (in case of incomplete transfer)
            {
                let mut s = state.write().await;
                s.temp_files.push(output_path.clone());
            }

            // Send Ready frame
            let ready_frame = Frame::new(FrameType::Ready, vec![]);
            let encrypted = session.encrypt(&ready_frame.encode()).unwrap_or_default();
            if let Err(e) =
                write_frame(&mut stream, &Frame::new(FrameType::Ready, encrypted)).await
            {
                error!("Failed to send Ready: {e}");
                return;
            }

            // Receive chunks
            receive_chunks(&mut stream, &mut session, &metadata, &output_path).await;

            // Verify checksum
            verify_checksum(&mut stream, &mut session, &metadata, &output_path).await;

            // On completion, remove from temp file tracking and resume state
            {
                let mut s = state.write().await;
                s.temp_files.retain(|p| p != &output_path);
                if output_path.exists() {
                    // Extract archive if this was a folder transfer
                    if metadata.is_archive {
                        if let Err(e) = extract_archive(&output_path).await {
                            error!("Failed to extract archive {output_path:?}: {e}");
                        }
                    } else {
                        info!("File saved to {output_path:?}");
                    }

                    // Clean up persisted resume state
                    let _ = crate::transfer::resume::delete_state(&metadata.transfer_id).await;

                    // Log to history
                    use crate::transfer::history::{append_history, HistoryEntry};
                    append_history(&HistoryEntry {
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs(),
                        direction: crate::transfer::Direction::Receive,
                        file_name: metadata.file_name.clone(),
                        file_size: metadata.file_size,
                        peer_name: metadata.sender_name.clone(),
                        peer_addr: peer_addr.to_string(),
                        transfer_id: metadata.transfer_id.clone(),
                        status: "completed".to_string(),
                    }).await;
                }
            }
        }
        Ok(frame) => {
            warn!(
                "Expected Metadata frame, got {:?} from {peer_addr}",
                frame.frame_type
            );
        }
        Err(e) => {
            error!("Failed to read frame from {peer_addr}: {e}");
        }
    }
}

/// Send a file to a remote peer, with optional progress reporting.
///
/// If `progress_tx` is provided, progress updates are sent after each chunk ACK.
/// Set `is_archive` to `true` when sending a tar archive of a directory.
pub async fn send_file(
    mut stream: TcpStream,
    peer_addr: std::net::SocketAddr,
    file_path: &Path,
    private_key: Option<&[u8]>,
    progress_tx: Option<mpsc::UnboundedSender<TransferProgress>>,
    is_archive: bool,
) -> Result<()> {
    info!("Sending to {peer_addr}");

    // Perform Noise initiator handshake (with timeout)
    let mut session = initiator_handshake_timeout(&mut stream, private_key).await?;
    info!("Noise handshake complete with {peer_addr}");

    // Read file metadata
    let file_data = tokio::fs::read(file_path)
        .await
        .context("Failed to read file")?;
    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();
    let file_size = file_data.len() as u64;
    let chunks = total_chunks(file_size);
    let file_modified = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // Calculate SHA-256
    use sha2::{Digest, Sha256};
    let hash = {
        let mut hasher = Sha256::new();
        hasher.update(&file_data);
        hex::encode(hasher.finalize())
    };

    let transfer_id = TransferId::new_v4();
    let tid = transfer_id.to_string();

    // Initialise transfer state for resume
    use crate::transfer::resume::{save_state, delete_state, TransferState};
    let mut tx_state = TransferState::new(
        file_path.to_path_buf(),
        file_name.clone(),
        file_size,
    );

    let metadata = FileMetadata {
        protocol_version: 1,
        file_name,
        file_size,
        file_modified,
        total_chunks: chunks,
        chunk_size: CHUNK_SIZE,
        sha256: hash,
        sender_name: hostname(),
        sender_os: std::env::consts::OS.to_string(),
        transfer_id: tid.clone(),
        is_archive,
    };

    // Send Metadata frame
    let metadata_bytes = bincode::serialize(&metadata)?;
    let encrypted_meta = session.encrypt(&metadata_bytes)?;
    let meta_frame = Frame::new(FrameType::Metadata, encrypted_meta);
    write_frame(&mut stream, &meta_frame).await?;
    debug!("Sent Metadata frame");

    // Wait for Ready (with timeout)
    let ready_frame = read_frame_timeout(&mut stream, FRAME_TIMEOUT).await?;
    if ready_frame.frame_type == FrameType::Ready {
        let _ = session.decrypt(&ready_frame.payload)?;
        debug!("Received Ready");
    } else {
        anyhow::bail!("Expected Ready, got {:?}", ready_frame.frame_type);
    }

    // Send chunks
    let chunk_size = CHUNK_SIZE as usize;
    let mut bytes_sent: u64 = 0;
    for (index, chunk_data) in file_data.chunks(chunk_size).enumerate() {
        let chunk_payload = bincode::serialize(&ChunkAckPayload {
            index: index as u64,
            data: chunk_data.to_vec(),
        })?;

        let encrypted = session.encrypt(&chunk_payload)?;
        let chunk_frame = Frame::new(FrameType::Chunk, encrypted);
        write_frame(&mut stream, &chunk_frame).await?;

        // Wait for ACK (with timeout)
        let ack_frame = read_frame_timeout(&mut stream, FRAME_TIMEOUT).await?;
        if ack_frame.frame_type == FrameType::ChunkAck {
            let ack_plain = session.decrypt(&ack_frame.payload)?;
            let ack: ChunkAckPayload = bincode::deserialize(&ack_plain)?;
            debug!("Chunk {} ACKed", ack.index);

            // Track progress
            bytes_sent += chunk_data.len() as u64;
            if let Some(ref tx) = progress_tx {
                let _ = tx.send(TransferProgress {
                    bytes_transferred: bytes_sent,
                    total_bytes: file_size,
                });
            }

            // Persist state for resume
            tx_state.ack_chunk(index as u64, chunk_data.len() as u64);
            if let Err(e) = save_state(&tid, &tx_state).await {
                warn!("Failed to save transfer state: {e}");
            }
        } else {
            anyhow::bail!("Expected ChunkAck, got {:?}", ack_frame.frame_type);
        }
    }

    // Send FinalChecksum
    let checksum_payload = bincode::serialize(&metadata.sha256)?;
    let encrypted_cs = session.encrypt(&checksum_payload)?;
    let cs_frame = Frame::new(FrameType::FinalChecksum, encrypted_cs);
    write_frame(&mut stream, &cs_frame).await?;
    debug!("Sent FinalChecksum");

    // Wait for VerifyOk (with timeout)
    let verify_frame = read_frame_timeout(&mut stream, FRAME_TIMEOUT).await?;
    match verify_frame.frame_type {
        FrameType::VerifyOk => {
            info!("Transfer complete — verified by peer");
            // Clean up persisted state
            let _ = delete_state(&tid).await;

            // Log to history
            use crate::transfer::history::{append_history, HistoryEntry};
            append_history(&HistoryEntry {
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                direction: crate::transfer::Direction::Send,
                file_name: metadata.file_name.clone(),
                file_size: metadata.file_size,
                peer_name: peer_addr.to_string(),
                peer_addr: peer_addr.to_string(),
                transfer_id: tid.clone(),
                status: "completed".to_string(),
            }).await;
        }
        FrameType::VerifyFail => {
            let reason_plain = session.decrypt(&verify_frame.payload)?;
            let reason = String::from_utf8_lossy(&reason_plain);
            anyhow::bail!("Peer verification failed: {reason}");
        }
        other => {
            warn!("Unexpected frame during verification: {other:?}");
        }
    }

    Ok(())
}

// ─── Helper functions ──────────────────────────────────────────────────

/// Receive chunks from the sender, persist state for resume, and write to disk.
async fn receive_chunks(
    stream: &mut TcpStream,
    session: &mut NoiseSession,
    metadata: &FileMetadata,
    output_path: &Path,
) {
    use tokio::io::AsyncWriteExt;
    use crate::transfer::resume::{save_state, TransferState};

    let tid = &metadata.transfer_id;
    let mut tx_state = TransferState::new(
        output_path.to_path_buf(),
        metadata.file_name.clone(),
        metadata.file_size,
    );

    let mut output_file = match tokio::fs::File::create(output_path).await {
        Ok(f) => f,
        Err(e) => {
            error!("Failed to create output file: {e}");
            return;
        }
    };

    let total = metadata.total_chunks;
    for _ in 0..total {
        match read_frame_timeout(stream, FRAME_TIMEOUT).await {
            Ok(frame) if frame.frame_type == FrameType::Chunk => {
                let plaintext = match session.decrypt(&frame.payload) {
                    Ok(p) => p,
                    Err(e) => {
                        error!("Failed to decrypt chunk: {e}");
                        return;
                    }
                };

                let chunk_payload: ChunkAckPayload = match bincode::deserialize(&plaintext) {
                    Ok(c) => c,
                    Err(e) => {
                        error!("Failed to deserialize chunk: {e}");
                        return;
                    }
                };

                // Write chunk data to file
                if let Err(e) = output_file.write_all(&chunk_payload.data).await {
                    error!("Failed to write chunk to disk: {e}");
                    return;
                }

                // Send ACK
                let ack_payload = bincode::serialize(&ChunkAckPayload {
                    index: chunk_payload.index,
                    data: vec![],
                })
                .unwrap();
                let encrypted_ack = match session.encrypt(&ack_payload) {
                    Ok(e) => e,
                    Err(err) => {
                        error!("Failed to encrypt ACK: {err}");
                        return;
                    }
                };
                if let Err(e) =
                    write_frame(stream, &Frame::new(FrameType::ChunkAck, encrypted_ack)).await
                {
                    error!("Failed to send ACK: {e}");
                    return;
                }

                // Persist receiver state for resume
                tx_state.ack_chunk(chunk_payload.index, chunk_payload.data.len() as u64);
                if let Err(e) = save_state(tid, &tx_state).await {
                    warn!("Failed to save receive state: {e}");
                }

                debug!("Chunk {} received and ACKed", chunk_payload.index);
            }
            Ok(frame) => {
                warn!("Expected Chunk, got {:?}", frame.frame_type);
                return;
            }
            Err(e) => {
                error!("Error reading chunk: {e}");
                return;
            }
        }
    }
}

/// Verify the SHA-256 checksum and respond.
async fn verify_checksum(
    stream: &mut TcpStream,
    session: &mut NoiseSession,
    metadata: &FileMetadata,
    output_path: &Path,
) {
    use sha2::{Digest, Sha256};

    let file_data = match tokio::fs::read(output_path).await {
        Ok(d) => d,
        Err(e) => {
            error!("Failed to read received file for verification: {e}");
            return;
        }
    };

    let mut hasher = Sha256::new();
    hasher.update(&file_data);
    let actual_hash = hex::encode(hasher.finalize());

    if actual_hash == metadata.sha256 {
        info!("Checksum verified — file saved to {output_path:?}");

        if let Ok(encrypted) = session.encrypt(&[]) {
            let _ = write_frame(stream, &Frame::new(FrameType::VerifyOk, encrypted)).await;
        }
    } else {
        error!(
            "Checksum mismatch! Expected {}, got {}",
            metadata.sha256, actual_hash
        );

        let reason = format!("SHA-256 mismatch: expected {}", metadata.sha256);
        if let Ok(encrypted) = session.encrypt(reason.as_bytes()) {
            let _ = write_frame(stream, &Frame::new(FrameType::VerifyFail, encrypted)).await;
        }

        // Delete corrupted file
        let _ = tokio::fs::remove_file(output_path).await;
    }
}

/// Get the machine hostname for sender identification.
fn hostname() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("HOST"))
        .unwrap_or_else(|_| "unknown".to_string())
}

/// Extract a tar archive, then remove it.
async fn extract_archive(archive_path: &Path) -> anyhow::Result<()> {
    let data = tokio::fs::read(archive_path).await?;
    let parent = archive_path
        .parent()
        .unwrap_or_else(|| Path::new("."));

    let mut archive = tar::Archive::new(std::io::Cursor::new(&data[..]));
    archive.unpack(parent)?;

    // Remove the archive file after extraction
    tokio::fs::remove_file(archive_path).await?;

    info!(
        "Extracted archive to {parent:?} — removed {archive_path:?}",
    );
    Ok(())
}
