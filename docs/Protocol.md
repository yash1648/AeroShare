# Transfer Protocol

> Wire format specification for AeroShare peer-to-peer file transfers.

---

## Overview

AeroShare uses a **simple binary protocol** over TCP. After a Noise Protocol handshake establishes an encrypted channel, all frames are encrypted with ChaCha20-Poly1305. Payloads are serialized with **bincode** (compact binary, not JSON).

---

## Frame Format

```
┌───────────────────────────────────────────────────┐
│                   Frame Header                     │
├─────────┬─────────┬──────────┬────────────────────┤
│ Magic   │ Version │ FrameType│ Payload Length     │
│ (2B)    │ (1B)    │ (1B)     │ (4B LE)            │
│ 0xAE53  │ 0x01    │          │                    │
├─────────┴─────────┴──────────┴────────────────────┤
│                 Payload (variable)                 │
│         (encrypted after Noise handshake)          │
└───────────────────────────────────────────────────┘
```

### Header Fields

| Field | Size | Description |
|---|---|---|
| Magic | 2 bytes | `0xAE 0x53` (AeroShare magic bytes) |
| Version | 1 byte | Protocol version (`0x01`) |
| FrameType | 1 byte | See frame types below |
| Payload Length | 4 bytes | Little-endian uint32, max 64KB |

---

## Frame Types

| Type | Code | Direction | Payload (bincode) |
|---|---|---|---|
| `Metadata` | `0x01` | Sender → Receiver | `FileMetadata` struct |
| `Ready` | `0x02` | Receiver → Sender | Empty |
| `Chunk` | `0x03` | Sender → Receiver | `ChunkAckPayload` (index + data) |
| `ChunkAck` | `0x04` | Receiver → Sender | `ChunkAckPayload` (index only) |
| `FinalChecksum` | `0x05` | Sender → Receiver | SHA-256 hex string |
| `VerifyOk` | `0x06` | Receiver → Sender | Empty |
| `VerifyFail` | `0x07` | Receiver → Sender | Error message string |
| `Cancel` | `0x08` | Either | Reason string |
| `ResumeRequest` | `0x09` | Receiver → Sender | `ResumeRequestPayload` (unwired) |
| `ResumeResponse` | `0x0A` | Sender → Receiver | `ResumeResponsePayload` (unwired) |

> **Note**: `ResumeRequest` and `ResumeResponse` types are defined in code but the resume logic is not yet wired. They are reserved for Phase 2.

---

## Protocol Flow

### Complete Transfer

```
Sender                                    Receiver
  │                                          │
  │──── Noise XX Handshake ─────────────────►│
  │◄───────────────────────────────────────  │
  │                                          │
  │──── Frame: Metadata(bincode) ───────────►│
  │                                          │  Deserialize FileMetadata
  │◄──── Frame: Ready ──────────────────────│
  │                                          │
  │  ────── Repeat for each chunk ──────     │
  │──── Frame: Chunk(index, data) ──────────►│  Encrypts ChunkAckPayload
  │◄──── Frame: ChunkAck(index) ──────────── │  Writes chunk to file
  │                                          │
  │──── Frame: FinalChecksum(sha256) ───────►│
  │                                          │  Compute SHA-256 of file
  │◄──── Frame: VerifyOk / VerifyFail ──────│
  │                                          │  Delete file if mismatch
  │──── Close ──────────────────────────────►│
```

### All frames after the handshake are encrypted

The Noise session's `encrypt()` / `decrypt()` methods wrap each frame payload with ChaCha20-Poly1305. The 8-byte frame header (magic, version, type, length) is sent in the clear; only the payload body is encrypted.

---

## File Metadata (bincode struct)

```rust
struct FileMetadata {
    protocol_version: u8,    // 1
    file_name: String,       // "vacation.jpg"
    file_size: u64,          // 4194304
    file_modified: u64,      // Unix timestamp
    total_chunks: u64,       // file_size / chunk_size, rounded up
    chunk_size: u64,         // 65536
    sha256: String,          // hex-encoded SHA-256 of entire file
    sender_name: String,     // machine hostname
    sender_os: String,       // "linux", "macos", "windows"
    transfer_id: String,     // UUID v4
}
```

---

## Chunking Strategy

- **Chunk size**: 64 KiB (65536 bytes) — balance of overhead vs throughput
- **Chunk index**: 0-based, encoded in `ChunkAckPayload`
- **ACK**: Synchronous per-chunk — sender waits for `ChunkAck` before sending next
- **Encryption**: Each chunk payload is individually encrypted

---

## Error Handling

| Scenario | Behavior |
|---|---|
| Peer disconnects mid-transfer | Error logged, connection dropped (resume: Phase 2) |
| Disk full on receiver | Write fails, connection dropped |
| Checksum mismatch | Send `VerifyFail`, delete partial file |
| Invalid magic bytes | Frame rejected with error |

---

## Versioning

Protocol version `0x01` is the initial release. Breaking changes increment the version byte. The magic bytes (`0xAE53`) ensure non-AeroShare traffic is rejected immediately.

---

## Related

- [[Architecture]] — System design context
- [[Discovery]] — How peers find each other
- [[Decisions]] — ADR-001: Why custom protocol over existing ones
