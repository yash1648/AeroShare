# Architecture Decision Records

> Key technical decisions made during AeroShare's design.

---

## ADR-001: Custom Binary Protocol vs HTTP/gRPC

**Status**: ✅ Accepted

**Context**: Need a wire format for file metadata and data transfer.

**Options**:
1. **HTTP/1.1** — Simple, tooling-rich, but high overhead per request
2. **gRPC** — Structured, streaming, but heavy dependency + TLS overhead
3. **Custom binary protocol** — Minimal overhead, full control

**Decision**: Custom binary protocol over TCP.

**Rationale**:
- LAN transfers benefit from minimal overhead (no HTTP headers, no TLS handshake)
- Full control over chunking, ACK, and resume semantics
- Noise Protocol handles encryption (lighter than TLS mutual auth)
- Binary framing is ~12 bytes vs HTTP's ~200+ bytes per request

**Trade-offs**:
- ❌ More implementation effort
- ❌ No existing tooling (curl, Postman)
- ✅ ~15-20% throughput gain over HTTP on LAN benchmarks
- ✅ Tight integration with resume and chunking

> Note: The web UI uses HTTP REST, but only as a browser-facing control plane. The actual file data still travels over the custom binary protocol between daemons.

---

## ADR-002: mDNS Discovery vs Central Registry

**Status**: ✅ Accepted

**Context**: How do peers find each other?

**Options**:
1. **mDNS/DNS-SD** — Zero-config, multicast, no server
2. **Central registry** — HTTP server, peers register
3. **Manual IP** — User provides address
4. **Broadcast UDP** — Simple but no standard

**Decision**: mDNS/DNS-SD (zeroconf).

**Rationale**:
- Zero-configuration is the core value proposition
- No single point of failure
- Battle-tested (Bonjour, AirDrop, Chromecast all use it)
- Built-in TTL and goodbye for accurate peer lifecycle
- Works offline (no internet dependency)
- Web UI's `/api/peers` reads from the same `PeerTable` — no second discovery mechanism needed

**Trade-offs**:
- ❌ Same subnet only (no NAT traversal — deferred to v2)
- ❌ Requires UDP multicast (some corporate networks block it)
- ✅ True plug-and-play
- ✅ Standardized (RFC 6762, 6763)

---

## ADR-003: Noise Protocol vs TLS vs Custom Encryption

**Status**: ✅ Accepted

**Context**: How to encrypt data between peers?

**Options**:
1. **TLS 1.3** — Standard, audited, but requires certificate management
2. **Noise Protocol** — Modern, lightweight, no PKI needed
3. **NaCl/SecretBox** — Simple symmetric encryption, no identity
4. **Custom** — Don't roll your own crypto

**Decision**: Noise Protocol (XX handshake pattern) via `snowstorm` crate.

**Rationale**:
- No certificates, no CA, no PKI — ideal for ephemeral LAN peers
- Perfect forward secrecy via ephemeral keys
- ChaCha20-Poly1305 is fast on consumer hardware
- Lightweight (~2KB per handshake vs TLS's ~5-10KB)
- Well-audited reference implementations

**Trade-offs**:
- ❌ Less familiar to most developers than TLS
- ❌ No built-in PKI for identity verification
- ✅ Minimal overhead, no cert management
- ✅ Forward secrecy by default

---

## ADR-004: tokio vs async-std vs sync

**Status**: ✅ Accepted

**Context**: Async runtime for concurrent transfers.

**Options**:
1. **tokio** — Most popular, best ecosystem, work-stealing scheduler
2. **async-std** — Simpler API, smaller ecosystem
3. **Synchronous threads** — Simple but high overhead per connection

**Decision**: tokio.

**Rationale**:
- Largest ecosystem (mdns-sd, axum, tokio-tungstenite, etc.)
- Work-stealing scheduler handles concurrent transfers efficiently
- Battle-tested at scale
- `axum` (web layer) is tokio-native — same runtime for daemon and web server

**Trade-offs**:
- ✅ Mature, well-documented, everywhere
- ❌ Slightly heavier binary than minimal async-std

---

## ADR-005: bincode vs JSON vs Protobuf for Wire Format

**Status**: ✅ Accepted

**Context**: Serialization format for frame payloads.

**Options**:
1. **JSON** — Human-readable, slow to parse, bloated
2. **bincode** — Compact binary, very fast, no schema
3. **Protocol Buffers** — Compact, schema-enforced, heavy toolchain

**Decision**: bincode for wire, JSON for CLI output and web API.

**Rationale**:
- bincode: ~60% smaller than JSON for metadata, 10-20x faster to parse
- JSON: Human-readable for CLI `--json` output, scripting, and web REST API
- No schema definition needed (structs define the format)
- bincode + serde is zero-effort integration

**Trade-offs**:
- ✅ Wire: fast, compact
- ✅ CLI output + web API: readable, scriptable
- ❌ bincode is Rust-specific (potential interop issue for non-Rust clients — web UI uses the REST layer instead)

---

## ADR-006: Feature-Gated TUI vs Always-On UI

**Status**: ✅ Accepted

**Context**: Should the TUI be always compiled?

**Options**:
1. **Feature-gated** (`--features tui`) — Optional dependency
2. **Always-on** — Bundled with every build

**Decision**: Feature-gated.

**Rationale**:
- Many users only need CLI (scripting, SSH, headless servers)
- `ratatui` pulls in many dependencies (termion, etc.)
- Smaller binary for CI/CD and Docker images
- Clean separation of concerns
- The web UI covers the "no-terminal" use case without requiring `ratatui`

**Trade-offs**:
- ❌ Users must know about the feature flag
- ✅ Minimal binary for headless deployments
- ✅ Faster compile times for CLI-only users

---

## ADR-007: JSON Lines for Transfer History

**Status**: ✅ Accepted

**Context**: Store transfer history persistently.

**Options**:
1. **SQLite** — Queryable, transactional, structured
2. **JSON Lines** — Simple, grep-friendly, append-only
3. **CSV** — Trivially portable

**Decision**: JSON Lines (`~/.local/share/aeroshare/history.jsonl`).

**Rationale**:
- Zero extra dependencies
- Append-only write is trivially safe (no locking needed)
- Directly pipeable to `jq` for analysis
- Web API's `/api/history` reads the last 50 lines — simple and fast
- SQLite can be added in v2 if querying needs grow

**Trade-offs**:
- ✅ Simple, scriptable, zero deps
- ❌ No SQL querying (use `jq` instead)
- ❌ Full scan to count or filter (acceptable for history sizes in practice)

---

## ADR-008: Single Binary vs Client-Server Split

**Status**: ✅ Accepted

**Context**: Should the daemon and CLI be separate binaries?

**Options**:
1. **Single binary** — Daemon + CLI + web in one, mode selected by subcommand
2. **Separate binaries** — `aeroshared` + `aeroshare`
3. **Client-server over IPC** — CLI talks to daemon via Unix socket

**Decision**: Single binary with subcommands.

**Rationale**:
- Simpler to distribute (one binary)
- `aeroshare web` runs daemon + HTTP server in the same process via `tokio::select!` — zero IPC overhead
- Shared `Arc<RwLock<DaemonState>>` across daemon, CLI handlers, and web handlers
- Single binary reduces friction for new users

**Trade-offs**:
- ✅ One download, one install
- ✅ Shared in-process state for web ↔ daemon communication
- ❌ Binary is slightly larger (~8-12 MB stripped with web layer)

---

## ADR-009: axum for Web Server vs actix-web vs warp

**Status**: ✅ Accepted

**Context**: Which HTTP framework for the web UI server?

**Options**:
1. **axum** — Tokio-native, tower middleware, ergonomic extractors
2. **actix-web** — Fastest benchmarks, separate actor runtime
3. **warp** — Filter-based, older ergonomics
4. **hyper** (raw) — Minimal, no framework overhead

**Decision**: `axum` + `tower-http`.

**Rationale**:
- Tokio-native: runs on the same runtime as the daemon (no separate thread pool)
- `tower-http` provides CORS middleware in one line
- Multipart upload support via `axum::extract::Multipart` (needed for browser file upload)
- Ergonomic `State` extractor makes sharing `Arc<RwLock<DaemonState>>` clean
- Maintained by the tokio team — same ecosystem

**Trade-offs**:
- ✅ Same async runtime as daemon (no extra overhead)
- ✅ Clean integration with shared `DaemonState`
- ❌ Slightly larger binary than a raw `hyper` approach

---

## ADR-010: Embedded HTML vs Served Static Files

**Status**: ✅ Accepted

**Context**: How should the web UI HTML/CSS/JS be distributed?

**Options**:
1. **`include_str!` embed** — HTML baked into the binary at compile time
2. **Runtime file path** — Serve from a `static/` directory next to the binary
3. **Separate npm build** — Compile-time JS bundling step

**Decision**: Embed via `include_str!("../../static/index.html")`.

**Rationale**:
- Single binary deployment: no separate `static/` directory needed at runtime
- No file-not-found errors in production
- The UI is self-contained (HTML + CSS + vanilla JS, no framework)
- Consistent with AeroShare's zero-setup philosophy

**Trade-offs**:
- ❌ Changes to `static/index.html` require a recompile — not suitable for live editing
- ✅ No runtime asset management, zero deployment friction
- ✅ Binary remains self-contained

---

## Related

- [[Architecture]] — How these decisions shape the system
- [[Alternatives]] — Landscape comparison
- [[Protocol]] — Wire format influenced by ADR-001
