//! Binary frame protocol for AeroShare transfers.
//!
//! Frame format:
//! ┌─────────┬─────────┬──────────┬────────────────────┐
//! │ Magic   │ Version │ FrameType│ Payload Length     │
//! │ (2B)    │ (1B)    │ (1B)     │ (4B LE)            │
//! │ 0xAE53  │ 0x01    │          │                    │
//! ├─────────┴─────────┴──────────┴────────────────────┤
//! │                 Payload (variable)                 │
//! │         (encrypted after Noise handshake)          │
//! └───────────────────────────────────────────────────┘

use std::io;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Timeout for reading a single frame.
pub const FRAME_TIMEOUT: Duration = Duration::from_secs(60);
/// Timeout for the Noise handshake.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

/// Magic bytes: `0xAE 0x53` ("AE" for AeroShare).
const MAGIC_BYTES: [u8; 2] = [0xAE, 0x53];
/// Current protocol version.
const PROTOCOL_VERSION: u8 = 0x01;
/// Maximum payload size: 64 KiB.
pub const MAX_PAYLOAD_SIZE: u32 = 65_536;
/// Default chunk size for file transfers.
pub const CHUNK_SIZE: u64 = 65_536;

/// Frame types as defined in the protocol spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FrameType {
    Metadata = 0x01,
    Ready = 0x02,
    Chunk = 0x03,
    ChunkAck = 0x04,
    FinalChecksum = 0x05,
    VerifyOk = 0x06,
    VerifyFail = 0x07,
    Cancel = 0x08,
    ResumeRequest = 0x09,
    ResumeResponse = 0x0A,
}

impl FrameType {
    pub fn from_u8(byte: u8) -> Option<Self> {
        match byte {
            0x01 => Some(Self::Metadata),
            0x02 => Some(Self::Ready),
            0x03 => Some(Self::Chunk),
            0x04 => Some(Self::ChunkAck),
            0x05 => Some(Self::FinalChecksum),
            0x06 => Some(Self::VerifyOk),
            0x07 => Some(Self::VerifyFail),
            0x08 => Some(Self::Cancel),
            0x09 => Some(Self::ResumeRequest),
            0x0A => Some(Self::ResumeResponse),
            _ => None,
        }
    }
}

/// A raw protocol frame (before/after encryption).
#[derive(Debug)]
pub struct Frame {
    pub frame_type: FrameType,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(frame_type: FrameType, payload: Vec<u8>) -> Self {
        Self { frame_type, payload }
    }

    /// Encode this frame into bytes for the wire.
    pub fn encode(&self) -> Vec<u8> {
        let payload_len = self.payload.len() as u32;
        let mut buf = Vec::with_capacity(8 + payload_len as usize);

        buf.extend_from_slice(&MAGIC_BYTES);
        buf.push(PROTOCOL_VERSION);
        buf.push(self.frame_type as u8);
        buf.extend_from_slice(&payload_len.to_le_bytes());
        buf.extend_from_slice(&self.payload);

        buf
    }

    /// Decode a frame from a byte slice.
    pub fn decode(data: &[u8]) -> io::Result<Self> {
        if data.len() < 8 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Frame too short",
            ));
        }

        if data[0..2] != MAGIC_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid magic bytes",
            ));
        }

        let version = data[2];
        if version != PROTOCOL_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Protocol version mismatch: got {version}, expected {PROTOCOL_VERSION}"),
            ));
        }

        let frame_type = FrameType::from_u8(data[3]).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "Unknown frame type")
        })?;

        let payload_len = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;

        if payload_len > MAX_PAYLOAD_SIZE as usize {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Payload too large",
            ));
        }

        if data.len() < 8 + payload_len {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Frame payload truncated",
            ));
        }

        let payload = data[8..8 + payload_len].to_vec();

        Ok(Self { frame_type, payload })
    }
}

// ─── I/O helpers ────────────────────────────────────────────────────────

/// Read a complete frame from a TCP stream.
pub async fn read_frame(stream: &mut TcpStream) -> io::Result<Frame> {
    // Read header (8 bytes)
    let mut header = [0u8; 8];
    stream.read_exact(&mut header).await?;

    // Validate magic bytes
    if header[0..2] != MAGIC_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid magic bytes",
        ));
    }

    let version = header[2];
    if version != PROTOCOL_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Protocol version mismatch: got {version}"),
        ));
    }

    let frame_type = FrameType::from_u8(header[3]).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Unknown frame type")
    })?;

    let payload_len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;

    if payload_len > MAX_PAYLOAD_SIZE as usize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Payload too large",
        ));
    }

    // Read payload
    let mut payload = vec![0u8; payload_len];
    stream.read_exact(&mut payload).await?;

    Ok(Frame { frame_type, payload })
}

/// Write a frame to a TCP stream.
pub async fn write_frame(stream: &mut TcpStream, frame: &Frame) -> io::Result<()> {
    let encoded = frame.encode();
    stream.write_all(&encoded).await
}

/// Read a frame with a timeout.
pub async fn read_frame_timeout(stream: &mut TcpStream, timeout: Duration) -> io::Result<Frame> {
    tokio::time::timeout(timeout, read_frame(stream))
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Frame read timed out"))?
}

// ─── Payload types ──────────────────────────────────────────────────────

/// File metadata sent in a Metadata frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub protocol_version: u8,
    pub file_name: String,
    pub file_size: u64,
    pub file_modified: u64,
    pub total_chunks: u64,
    pub chunk_size: u64,
    pub sha256: String,
    pub sender_name: String,
    pub sender_os: String,
    pub transfer_id: String,
    /// True when the transfer is a tar archive of a directory/folder.
    #[serde(default)]
    pub is_archive: bool,
    /// True when the archive is gzip-compressed.
    #[serde(default)]
    pub is_compressed: bool,
}

/// Resume state sent in a ResumeRequest frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeRequestPayload {
    pub transfer_id: String,
    pub chunks_received: Vec<u64>,
}

/// Resume grant sent in a ResumeResponse frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeResponsePayload {
    pub resume_from_index: u64,
}

/// Chunk data or ACK payload (reused for both directions).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkAckPayload {
    pub index: u64,
    pub data: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_encode_decode() {
        let original = Frame::new(FrameType::Ready, vec![]);
        let encoded = original.encode();
        let decoded = Frame::decode(&encoded).unwrap();
        assert_eq!(decoded.frame_type, FrameType::Ready);
        assert!(decoded.payload.is_empty());
    }

    #[test]
    fn test_frame_with_payload() {
        let payload = b"Hello, AeroShare!".to_vec();
        let original = Frame::new(FrameType::Metadata, payload.clone());
        let encoded = original.encode();
        let decoded = Frame::decode(&encoded).unwrap();
        assert_eq!(decoded.frame_type, FrameType::Metadata);
        assert_eq!(decoded.payload, payload);
    }

    #[test]
    fn test_invalid_magic() {
        let data = vec![0x00, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00];
        assert!(Frame::decode(&data).is_err());
    }
}
