# Building AeroShare

> Build instructions, dependencies, and development workflow.

---

## Prerequisites

### Required

| Dependency | Version | Purpose |
|---|---|---|
| Rust toolchain | ≥ 1.75.0 | Compiler + cargo (pinned via `rust-toolchain.toml`) |
| pkg-config | Latest | Build script helper (Linux only) |

AeroShare uses **pure Rust cryptography** (via `snowstorm` → `snow` → RustCrypto). No OpenSSL or system crypto libraries needed.

### Optional

| Dependency | For |
|---|---|
| `ratatui` | TUI mode (`--features tui`) |
| `libdbus` (Linux) | Desktop notifications (`--features notify`) — uses notify-rust via D-Bus |
| `systemd-dev` | Systemd service integration (`--features systemd`) |

> The web UI (`axum`, `tower-http`) is always compiled — no feature flag needed.

---

## Quick Build

```bash
# Clone and build
git clone https://github.com/yash1648/aeroshare.git
cd aeroshare
cargo build --release

# Binary will be at:
# ./target/release/aeroshare
```

The `rust-toolchain.toml` file pins the stable channel automatically — no need to `rustup override`.

---

## Feature Flags

| Feature | `--features` | Default | Description |
|---|---|---|---|
| TUI | `tui` | Off | Interactive terminal UI with ratatui |
| Notifications | `notify` | Off | Desktop notifications on transfer complete |
| Systemd | `systemd` | Off | `sd_notify` integration for service |
| All extras | `full` | Off | Enables all optional features |
| Web UI | *(always on)* | On | HTTP server + browser UI (axum, tower-http) |

```bash
# Build with TUI support
cargo build --release --features tui

# Build everything
cargo build --release --features full
```

---

## Development Workflow

### Running during development

```bash
# Start web UI + daemon (browser accessible)
cargo run -- web

# Or: start daemon only in one terminal
cargo run -- daemon

# In another terminal, discover
cargo run -- discover

# Send a test file (to self on localhost)
cargo run -- send ./test-data/sample.bin --to "$(hostname)"
```

### Testing the web UI during development

```bash
# Start the web server
cargo run -- web --auto-accept

# The UI is at http://localhost:5000
# API endpoints:
curl http://localhost:5000/api/info
curl http://localhost:5000/api/peers
curl http://localhost:5000/api/files

# NOTE: The HTML is embedded at compile time (include_str!).
# Any change to static/index.html requires a rebuild to take effect.
```

### Create test fixtures

```bash
# Create a directory for test files
mkdir -p test-data

# Create test files of various sizes
dd if=/dev/urandom of=test-data/1k.bin bs=1024 count=1
dd if=/dev/urandom of=test-data/1m.bin bs=1024 count=1024
dd if=/dev/urandom of=test-data/10m.bin bs=1024 count=10240

# Text test file
echo "Hello from AeroShare!" > test-data/hello.txt
```

### Integration tests (two machines)

```bash
# On Machine A (192.168.1.42):
cargo run -- web --auto-accept
# Browser on any device: http://192.168.1.42:5000

# On Machine B (192.168.1.15):
cargo run -- discover                    # Should see Machine A
cargo run -- send ./test-file.txt --to "machine-a"
```

### Integration tests (localhost CLI)

```bash
# Terminal 1 — daemon (receiver)
cargo run -- daemon

# Terminal 2 — sender (discovers itself via mDNS)
cargo run -- send ./test-data/hello.txt --to "$(hostname)"
```

---

## Testing

```bash
# Run unit tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Run specific test
cargo test test_frame_encode_decode

# Run with all features (excludes TUI which needs display)
cargo test --features notify,systemd
```

---

## Release Build

```bash
# Optimized release (LTO + 1-CU)
RUSTFLAGS="-C target-cpu=native" cargo build --release

# Strip symbols for smaller binary
strip target/release/aeroshare

# Check binary size
ls -lh target/release/aeroshare

# Expected size: ~8-12 MB stripped (web UI adds axum + tower-http)
```

---

## Project Structure (for contributors)

```
aeroshare/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml       # Pinned stable channel
├── contrib/
│   ├── aeroshare.service     # systemd unit file
│   ├── aeroshare.rb          # Homebrew formula
│   └── PKGBUILD              # AUR package
├── static/
│   └── index.html            # Web UI (embedded in binary at compile time)
├── src/
│   ├── main.rs               # Entrypoint
│   ├── config.rs             # TOML config
│   ├── notify.rs             # Desktop notifications (feature-gated)
│   ├── daemon/               # Daemon orchestrator
│   ├── discovery/            # mDNS peer discovery
│   ├── transfer/             # TCP transfer + protocol
│   ├── crypto/               # Noise encryption + key management
│   ├── cli/                  # CLI commands + dispatch
│   ├── tui/                  # Terminal UI (feature-gated)
│   └── web/                  # axum web server + REST API
├── test-data/                # Test fixtures (create yourself, gitignored)
├── docs/                     # Documentation
└── README.md                 # ← Start here
```

---

## Related

- [[Development-Roadmap]] — Build phases
- [[CLI-Reference]] — How to use the built binary
- [[Decisions]] — Technical decisions
