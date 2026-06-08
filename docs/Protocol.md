# Transfer Protocol

> Wire format specification for AeroShare peer-to-peer file transfers.

---

## Overview

AeroShare uses a **simple binary protocol** over TCP. After a Noise Protocol handshake establishes an encrypted channel, all frames are encrypted with ChaCha20-Poly1305.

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
│◄─────────── Encrypted with ChaCha20-Poly1305 ────────────►│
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

| Type | Code | Direction | Payload |
|---|---|---|---|
| `Metadata` | `0x01` | Sender → Receiver | File metadata JSON |
| `Ready` | `0x02` | Receiver → Sender | Empty (ready for chunks) |
| `Chunk` | `0x03` | Sender → Receiver | Binary chunk data |
| `ChunkAck` | `0x04` | Receiver → Sender | Chunk index (LE u64) |
| `FinalChecksum` | `0x05` | Sender → Receiver | 32 bytes (SHA-256) |
| `VerifyOk` | `0x06` | Receiver → Sender | Empty (transfer complete) |
| `VerifyFail` | `0x07` | Receiver → Sender | Error message string |
| `Cancel` | `0x08` | Either | Reason string |
| `ResumeRequest` | `0x09` | Receiver → Sender | Resume state JSON |
| `ResumeResponse` | `0x0A` | Sender → Receiver | Resume grant JSON |

---

## Protocol Flow

### Complete Transfer

```
Sender                                    Receiver
  │                                          │
  │──── Noise XX Handshake ─────────────────►│
  │◄───────────────────────────────────────  │
  │                                          │
  │──── Frame: Metadata(FileInfo JSON) ─────►│
  │                                          │  Validate path,
  │                                          │  check disk space
  │◄──── Frame: Ready ──────────────────────│
  │                                          │
  │  ────── Repeat for each chunk ──────     │
  │──── Frame: Chunk(index, data) ──────────►│
  │◄──── Frame: ChunkAck(index) ──────────── │  Write chunk to disk
  │                                          │
  │──── Frame: FinalChecksum(sha256) ───────►│
  │                                          │  Verify file hash
  │◄──── Frame: VerifyOk ───────────────────│
  │                                          │
  │──── Close ──────────────────────────────►│
```

### Resumed Transfer

```
Sender                                    Receiver
  │                                          │
  │──── Noise XX Handshake ─────────────────►│
  │◄───────────────────────────────────────  │
  │                                          │
  │◄──── Frame: ResumeRequest ──────────────│
  │       { file_id, chunks_received: [...] }│
  │                                          │
  │──── Frame: ResumeResponse ──────────────►│
  │       { resume_from_index: 42 }          │
  │                                          │
  │──── Frame: Chunk(42, data) ─────────────►│  (resumes from chunk 42)
  │  ...                                     │
```

---

## Metadata JSON Schema

```json
{
    "protocol_version": 1,
    "file_name": "vacation.jpg",
    "file_size": 4194304,
    "file_modified": 1717000000,
    "total_chunks": 64,
    "chunk_size": 65536,
    "sha256": "e3b0c44298fc1c149afbf4c8996fb924...",
    "sender_name": "yash-laptop",
    "sender_os": "linux",
    "transfer_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890"
}
```

---

## Chunking Strategy

- **Chunk size**: 64 KiB (65536 bytes) — balance of overhead vs throughput
- **Chunk index**: 0-based, encoded as little-endian u64
- **Max concurrent chunks**: 4 (configurable, tuned for gigabit LAN)
- **ACK timeout**: 5 seconds before retransmit
- **Max retries**: 3 before declaring chunk lost and canceling

---

## Error Handling

| Scenario | Behavior |
|---|---|
| Chunk ACK timeout | Retransmit chunk (up to 3 times) |
| Transfer interrupted | Save partial state, resume later |
| Disk full on receiver | Send `Cancel` with "disk full" |
| Checksum mismatch | Send `VerifyFail`, receiver deletes partial file |
| Peer disconnects | Timeout after 30s, save resume state |

---

## NAT / Subnet Considerations

- **Same subnet**: Direct TCP connection
- **Different subnet**: Not supported in v1 (may add NAT traversal later)
- **IPv6**: Supported if both peers have IPv6 link-local addresses
- **Firewall**: Uses dynamic high ports (49152–65535), UPnP not required

---

## Versioning

Protocol version `0x01` is the initial release. Breaking changes increment the version byte. The magic bytes ensure non-AeroShare traffic is rejected immediately.

---

## Related

- [[Architecture]] — System design context
- [[Discovery]] — How peers find each other
- [[Decisions]] — ADR-001: Why custom protocol over existing ones
