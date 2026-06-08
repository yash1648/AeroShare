# Architecture

> System design for AeroShare — a distributed LAN file transfer daemon.

---

## High-Level Design

```
┌─────────────────────┐         ┌─────────────────────┐
│   Machine A         │         │   Machine B         │
│  (Linux)            │         │  (macOS)            │
│                     │         │                     │
│  ┌───────────────┐  │  mDNS   │  ┌───────────────┐  │
│  │  AeroShare    │◄─┼─────────┼─►│  AeroShare    │  │
│  │  Daemon       │  │  TCP    │  │  Daemon       │  │
│  └───────┬───────┘  │         │  └───────┬───────┘  │
│          │           │         │          │           │
│  ┌───────┴───────┐  │         │  ┌───────┴───────┐  │
│  │  CLI          │  │         │  │  CLI          │  │
│  └───────────────┘  │         │  └───────────────┘  │
└─────────────────────┘         └─────────────────────┘
```

---

## Layers

### 0. Daemon Layer (`daemon/`) — Orchestrator
- Starts TCP listener and mDNS service
- Owns shared state (`DaemonState`): peer table, transfer table, identity keypair
- Runs the accept loop via `tokio::select!` (accept vs Ctrl+C)
- Spawns background tasks: mDNS event handler, periodic peer expiry

### 1. Discovery Layer (`discovery/`)
- Broadcasts presence via mDNS/DNS-SD on `_aeroshare._tcp.local.`
- TXT records: `os`, `version`, `hostname`, `capabilities`, `device_id`
- Listens for other AeroShare instances on the same subnet
- Maintains a `PeerTable` with TTL expiry (30s), periodic cleanup

### 2. Transport Layer (`transfer/`)
- Manages TCP listener on a dynamic port range (49152–65535)
- Multiplexes concurrent transfers via `tokio` tasks (semaphore-limited)
- Implements the custom [[Protocol]]:
  - Handshake → Metadata → Chunks → Checksum → Complete
  - Chunked transfer with per-chunk ACK for resume capability
- Async I/O helpers: `read_frame()`, `write_frame()` over `TcpStream`

### 3. Security Layer (`crypto/`)
- Noise Protocol (`XX` handshake pattern) for E2E encryption
- Ephemeral key exchange per session (forward secrecy)
- Static identity keypair persisted across runs (`~/.config/aeroshare/identity.key`)
- All payload encrypted with ChaCha20-Poly1305

### 4. Application Layer (`cli/`)
- CLI via `clap` argument parsing and dispatch
- Commands: `daemon`, `discover`, `send`, `receive`, `version`
- Stubs (Phase 2): `status`, `cancel`, `config`

---

## Data Flow

### Transfer Sequence

```
Sender                          Receiver
  │                               │
  │──── TCP connect ────────────►│  (tcp::connect / listener::accept)
  │◄─── Noise XX handshake ──────│  (crypto/initiator ↔ responder)
  │──── Metadata (bincode) ─────►│  (filename, size, sha256, chunks)
  │◄─── Ready ──────────────────│
  │──── Chunk[0] ───────────────►│
  │◄─── ChunkAck[0] ────────────│
  │──── ... ────────────────────►│
  │──── Chunk[N] ───────────────►│
  │──── FinalChecksum (SHA-256) ►│
  │◄─── VerifyOk / VerifyFail ──│
  │──── Close ─────────────────►│
```

All frames are encrypted with ChaCha20-Poly1305 after the Noise handshake.

---

## Module Structure

```
src/
├── main.rs              # Entrypoint, module declarations
├── daemon/
│   └── mod.rs           # Daemon (orchestrator), DaemonState
├── discovery/
│   ├── mod.rs           # PeerTable (upsert, expire, lookup)
│   ├── mdns.rs          # mDNS service registration + discovery
│   └── peer.rs          # Peer, PeerId, Capability structs
├── transfer/
│   ├── mod.rs           # Transfer, TransferTable, TransferStatus
│   ├── tcp.rs           # Listener (bind, accept) + connect
│   ├── protocol.rs      # Frame, FrameType, read/write helpers
│   ├── chunk.rs         # Chunking logic (CHUNK_SIZE = 64KB)
│   ├── handler.rs       # handle_incoming(), send_file()
│   └── resume.rs        # TransferState save/load (stub for Phase 2)
├── crypto/
│   ├── mod.rs           # NoiseSession (encrypt/decrypt)
│   ├── noise.rs         # initiator/responder XX handshake
│   └── keyring.rs       # Persistent key load/generate
├── cli/
│   ├── mod.rs           # Command dispatch + helpers
│   └── commands.rs      # clap command definitions
└── tui/
    └── mod.rs           # Empty stub, feature-gated (Phase 3)
```

---

## Tech Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Transport | TCP (not QUIC/UDT) | Simplicity, OS support, NAT traversal |
| Discovery | mDNS (not central registry) | Zero-config, works offline |
| Encryption | Noise Protocol (not TLS) | Simpler, no CA, no certs |
| Async | tokio (not async-std) | Ecosystem, maturity, benchmarking |
| Serialization | bincode (not JSON/protobuf) | Compact binary for wire, fast |

---

## State Management

### Daemon State
```rust
struct DaemonState {
    peers: PeerTable,                  // Discovered peers (RwLock)
    transfers: TransferTable,          // Active transfers (RwLock)
    keypair: Keypair,                  // Static Noise identity key
    device_id: String,                 // Fingerprint of public key
    hostname: String,                  // Local machine hostname
}
```

### Transfer State (for resume — Phase 2)
```rust
struct TransferState {
    file_path: PathBuf,
    file_name: String,
    total_bytes: u64,
    bytes_sent: u64,
    chunks_acked: BTreeSet<u64>,
    last_activity: u64,               // Unix timestamp
}
```

---

## Security Model

1. **All traffic encrypted** — Noise Protocol XX handshake, ChaCha20-Poly1305
2. **Ephemeral keys** — New session key per transfer (forward secrecy)
3. **Identity** — Static keypair for peer identification (stored in `~/.config/aeroshare/identity.key`)
4. **Binds to LAN subnet** — Dynamic high ports (49152–65535)
5. **Corrupted file cleanup** — Automatically deletes files on checksum mismatch

---

## Related

- [[Protocol]] — Wire format specification
- [[Discovery]] — mDNS/DNS-SD details
- [[Decisions]] — ADRs for architectural choices
