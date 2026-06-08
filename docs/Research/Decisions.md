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
- Largest ecosystem (mdns-sd, tokio-tungstenite, etc.)
- Work-stealing scheduler handles concurrent transfers efficiently
- Battle-tested at scale
- Familiar to most Rust developers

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

**Decision**: bincode for wire, JSON for CLI output.

**Rationale**:
- bincode: ~60% smaller than JSON for metadata, 10-20x faster to parse
- JSON: Human-readable for CLI `--json` output, scripting
- No schema definition needed (structs define the format)
- bincode + serde is zero-effort integration

**Trade-offs**:
- ✅ Wire: fast, compact
- ✅ CLI output: readable, scriptable
- ❌ bincode is Rust-specific (potential interop issue for non-Rust clients)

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

**Trade-offs**:
- ❌ Users must know about the feature flag
- ✅ Minimal binary for headless deployments
- ✅ Faster compile times for CLI-only users

---

## ADR-007: SQLite for Transfer History vs JSON Logs

**Status**: ⬜ Proposed (Phase 2)

**Context**: Store transfer history persistently.

**Options**:
1. **SQLite** — Queryable, transactional, structured
2. **JSON Lines** — Simple, grep-friendly, append-only
3. **CSV** — Trivially portable

**Decision**: Pending — likely SQLite for functionality, JSON for human readability.

**Rationale**:
- SQLite: Easy to build a Spring Boot dashboard on top later
- JSON: Simple, can be piped to `jq` for analysis

---

## ADR-008: Single Binary vs Client-Server Split

**Status**: ✅ Accepted

**Context**: Should the daemon and CLI be separate binaries?

**Options**:
1. **Single binary** — Daemon + CLI in one, mode selected by subcommand
2. **Separate binaries** — `aeroshared` + `aeroshare`
3. **Client-server over IPC** — CLI talks to daemon via Unix socket

**Decision**: Single binary with subcommands (Phase 1), Unix socket IPC (Phase 2).

**Rationale**:
- Simpler to distribute (one binary)
- Phase 1: Daemon runs in foreground, CLI calls are direct
- Phase 2: Daemon backgrounds, CLI communicates via Unix socket
- Single binary reduces friction for new users

**Trade-offs**:
- ✅ One download, one install
- ❌ IPC adds complexity in Phase 2

---

## Related

- [[Architecture]] — How these decisions shape the system
- [[Alternatives]] — Landscape comparison
- [[Protocol]] — Wire format influenced by ADR-001
