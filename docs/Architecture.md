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
│  │  CLI / TUI    │  │         │  │  CLI / TUI    │  │
│  └───────────────┘  │         │  └───────────────┘  │
└─────────────────────┘         └─────────────────────┘
```

---

## Layers

### 1. Discovery Layer (`discovery/`)
- Broadcasts presence via mDNS/DNS-SD on `_aeroshare._tcp.local.`
- Listens for other AeroShare instances on the same subnet
- Maintains a live peer list with hostname, IP, port, OS, version
- Handles peer departure (TTL expiry / goodbye packets)

### 2. Transport Layer (`transfer/`)
- Manages TCP listener on a dynamic port
- Multiplexes concurrent transfers via `tokio` tasks
- Implements the custom [[Protocol]]:
  - Handshake → Metadata → Chunks → Checksum → Complete
  - Chunked transfer with ACK for resume capability
  - Progress reporting via channels back to the UI

### 3. Security Layer (`crypto/`)
- Noise Protocol (`XX` handshake pattern) for E2E encryption
- Ephemeral key exchange on each session
- Optional peer identity verification (static keypair persisted across runs)
- All payload encrypted with ChaCha20-Poly1305

### 4. Application Layer (`cli/` + `tui/`)
- CLI via `clap` argument parsing
- TUI via `ratatui` (optional, feature-gated)
- Background daemon mode (`aeroshare daemon`)
- One-shot commands (`send`, `receive`, `discover`)

---

## Data Flow

### Transfer Sequence

```
Sender                          Receiver
  │                               │
  │──── mDNS query ──────────────►│  (discovery)
  │◄─── mDNS response ───────────│
  │                               │
  │──── TCP connect ────────────►│  (transport)
  │◄─── Noise handshake ─────────│  (crypto)
  │──── Metadata JSON ──────────►│  (filename, size, checksum)
  │◄─── ACK + ready ────────────│
  │──── Chunk[0..64KB] ─────────►│
  │◄─── Chunk ACK ──────────────│
  │──── ... ────────────────────►│
  │──── Chunk[N] ───────────────►│
  │──── Final checksum ────────►│
  │◄─── Verification ───────────│
  │──── Close ─────────────────►│
```

---

## Module Structure

```
src/
├── main.rs              # Entrypoint, CLI routing
├── discovery/
│   ├── mod.rs
│   ├── mdns.rs          # mDNS responder + query
│   └── peer.rs          # Peer struct, serialization
├── transfer/
│   ├── mod.rs
│   ├── tcp.rs           # Listener + connection pool
│   ├── protocol.rs      # Frame encoding/decoding
│   ├── chunk.rs         # Chunking logic
│   └── resume.rs        # Partial transfer state
├── crypto/
│   ├── mod.rs
│   ├── noise.rs         # Noise handshake + encrypt
│   └── keyring.rs       # Persistent key storage
├── cli/
│   ├── mod.rs
│   └── commands.rs      # clap command definitions
└── tui/
    ├── mod.rs
    └── app.rs           # ratatui application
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
```
DaemonState {
    peers: HashMap<PeerId, Peer>,       // Discovered peers
    active_transfers: HashMap<TransferId, Transfer>,  // In-progress
    config: Config,                      // Persistent settings
    keypair: Keypair,                    // Static Noise key
}
```

### Transfer State (for resume)
```rust
struct TransferState {
    file_path: PathBuf,
    total_bytes: u64,
    bytes_sent: u64,
    chunks_acked: BTreeSet<u64>,
    last_activity: Instant,
}
```

Stored in `~/.local/share/aeroshare/transfers/` as bincode files.

---

## Security Model

1. **All traffic encrypted** — Noise Protocol XX handshake, ChaCha20-Poly1305
2. **Ephemeral keys** — New session key per transfer (forward secrecy)
3. **Identity** — Optional static keypair for trusted peers (stored in `~/.config/aeroshare/identity.key`)
4. **No listening on public interfaces** — Binds to LAN subnet only
5. **Rate limiting** — Per-connection bandwidth cap to prevent abuse

---

## Related

- [[Protocol]] — Wire format specification
- [[Discovery]] — mDNS/DNS-SD details
- [[Decisions]] — ADRs for architectural choices
