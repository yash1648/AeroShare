# Architecture

> System design for AeroShare — a distributed LAN file transfer daemon with CLI, TUI, and web interfaces.

---

## High-Level Design

```
┌─────────────────────┐         ┌─────────────────────┐   ┌──────────────────┐
│   Machine A         │         │   Machine B         │   │  Any Device      │
│  (Linux / macOS /   │         │  (Linux / macOS /   │   │  (phone, tablet, │
│   Windows)          │         │   Windows)          │   │   browser PC)    │
│                     │         │                     │   └────────┬─────────┘
│  ┌───────────────┐  │  mDNS   │  ┌───────────────┐  │           │ HTTP :5000
│  │  AeroShare    │◄─┼─────────┼─►│  AeroShare    │  │   ┌───────┴───────┐
│  │  Daemon       │  │  TCP    │  │  Daemon       │  │   │  Web UI       │
│  └───────┬───────┘  │         │  └───────┬───────┘  │   │  (axum)       │
│          │           │         │          │           │   └───────────────┘
│  ┌───────┴───────┐  │         │  ┌───────┴───────┐  │
│  │  CLI / TUI    │  │         │  │  CLI / TUI    │  │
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
- State is wrapped in `Arc<RwLock<DaemonState>>` and shared with the web layer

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
- Commands: `daemon`, `discover`, `send`, `receive`, `status`, `cancel`, `history`, `config`, `version`, `tui`, `web`, `completions`, `man`

### 5. Web Layer (`web/`)
- `axum` HTTP server on port 5000 (configurable)
- Serves the single-page browser UI from `static/index.html` (embedded at compile time via `include_str!`)
- Shares `Arc<RwLock<DaemonState>>` with the daemon for live peer and history data
- REST API: `/api/info`, `/api/peers`, `/api/history`, `/api/files`, `/api/files/:name`, `/api/send`
- `api_send` handler accepts multipart file upload, saves to tempdir, dials the peer via TCP and calls `send_file()`
- CORS configured via `tower-http` for browser compatibility

---

## Data Flow

### Transfer Sequence (CLI or Web → CLI)

```
Sender (CLI or web browser)          Receiver (daemon)
  │                                          │
  │──── TCP connect ────────────────────────►│  (tcp::connect / listener::accept)
  │◄─── Noise XX handshake ──────────────────│  (crypto/initiator ↔ responder)
  │──── Metadata (bincode) ─────────────────►│  (filename, size, sha256, chunks)
  │◄─── Ready ──────────────────────────────│
  │──── Chunk[0] ───────────────────────────►│
  │◄─── ChunkAck[0] ────────────────────────│
  │──── ... ────────────────────────────────►│
  │──── Chunk[N] ───────────────────────────►│
  │──── FinalChecksum (SHA-256) ────────────►│
  │◄─── VerifyOk / VerifyFail ──────────────│
  │──── Close ──────────────────────────────►│
```

All frames are encrypted with ChaCha20-Poly1305 after the Noise handshake.

### Web Request Flow

```
Browser                 axum (web/)           daemon/transfer
  │                        │                        │
  │── GET /api/peers ──────►│                        │
  │                        │── read DaemonState ────►│
  │                        │◄─ peers: Vec<Peer> ─────│
  │◄─ JSON array ──────────│                        │
  │                        │                        │
  │── POST /api/send ───────►│                        │
  │   (multipart: file,    │── save to tempfile      │
  │    peer_ip, peer_port) │── tcp::connect ────────►│
  │                        │── Noise handshake ──────►│
  │                        │── send_file() ──────────►│
  │◄─ {"ok": true} ────────│                        │
```

---

## Module Structure

```
src/
├── main.rs              # Entrypoint, module declarations
├── config.rs            # TOML config (load/save/defaults)
├── notify.rs            # Desktop notifications (feature-gated)
├── daemon/
│   └── mod.rs           # Daemon orchestrator, DaemonState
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
│   └── resume.rs        # TransferState save/load
├── crypto/
│   ├── mod.rs           # NoiseSession (encrypt/decrypt)
│   ├── noise.rs         # initiator/responder XX handshake
│   └── keyring.rs       # Persistent key load/generate
├── cli/
│   ├── mod.rs           # Command dispatch + helpers (cmd_web, etc.)
│   └── commands.rs      # clap command definitions (incl. WebArgs)
├── tui/
│   └── mod.rs           # Terminal UI (feature-gated)
└── web/
    └── mod.rs           # axum HTTP server, REST API handlers, WebState

static/
└── index.html           # Browser UI (embedded in binary via include_str!)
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
| Web server | axum (not actix-web) | Tokio-native, ergonomic, minimal |
| Web HTML | Embedded via `include_str!` | Single binary, no asset dir at runtime |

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

### Web State (shared with daemon)
```rust
struct WebState {
    daemon: Arc<RwLock<DaemonState>>,  // Shared with the daemon
    output_dir: PathBuf,               // Where received files land
}
```

### Transfer State (for resume)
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
6. **Web server is LAN-only** — Binds to `0.0.0.0:5000` on a private network; no authentication layer (same trust model as the TCP daemon — same-subnet peers)

---

## Related

- [[Protocol]] — Wire format specification
- [[Discovery]] — mDNS/DNS-SD details
- [[Decisions]] — ADRs for architectural choices
