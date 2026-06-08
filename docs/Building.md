# Building AeroShare

> Build instructions, dependencies, and cross-compilation guides.

---

## Prerequisites

### Required

| Dependency | Version | Purpose |
|---|---|---|
| Rust toolchain | ≥ 1.75.0 | Compiler + cargo |
| OpenSSL dev headers | ≥ 1.1 | Crypto primitives (Noise) |
| pkg-config | Latest | Build script helper |

### Optional

| Dependency | For |
|---|---|
| `ratatui` | TUI mode (`--features tui`) |
| `libnotify` | Desktop notifications |
| `systemd-dev` | Systemd service file |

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

---

## Feature Flags

| Feature | `--features` | Default | Description |
|---|---|---|---|
| TUI | `tui` | Off | Interactive terminal UI with ratatui |
| Notifications | `notify` | Off | Desktop notifications on transfer complete |
| Systemd | `systemd` | Off | `sd_notify` integration for service |
| All extras | `full` | Off | Enables all optional features |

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
# Start daemon in one terminal
cargo run -- daemon

# In another terminal, discover
cargo run -- discover

# Send a test file
cargo run -- send ./test-data/sample.bin --to "$HOSTNAME"
```

### Create test fixtures

```bash
# Create test files of various sizes
dd if=/dev/urandom of=./test-data/1k.bin bs=1024 count=1
dd if=/dev/urandom of=./test-data/1m.bin bs=1024 count=1024
dd if=/dev/urandom of=./test-data/10m.bin bs=1024 count=10240

# Text test file
echo "Hello from AeroShare!" > ./test-data/hello.txt
```

### Integration tests (two machines)

```bash
# On Machine A (192.168.1.42):
cargo run -- daemon

# On Machine B (192.168.1.15):
cargo run -- discover                    # Should see Machine A
cargo run -- send ./test-file.txt --to "machine-a"
```

### Integration tests (localhost)

```bash
# Terminal 1 — receiver
cargo run -- daemon --port-range 50000-50010

# Terminal 2 — sender (uses same binary, discovers itself)
cargo run -- send ./test-data/hello.txt --to "$(hostname)"

# Note: discovery will find the local instance too
```

---

## Testing

```bash
# Run unit tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Run specific test
cargo test test_chunk_assembly

# Run integration tests (requires two terminals)
cargo test --test integration
```

---

## Cross-Compilation

### Using cross (recommended)

```bash
# Install cross
cargo install cross

# Build for all targets
cross build --release --target x86_64-unknown-linux-gnu
cross build --release --target x86_64-apple-darwin    (macOS)
cross build --release --target x86_64-pc-windows-gnu   (Windows)
```

### Manual cross-compile

```bash
# Linux → Windows (MSVC)
rustup target add x86_64-pc-windows-msvc

# Linux → macOS (requires osxcross)
rustup target add x86_64-apple-darwin

# Build
cargo build --release --target x86_64-pc-windows-msvc
```

---

## Release Build

```bash
# Optimized release
RUSTFLAGS="-C target-cpu=native" cargo build --release

# Strip symbols for smaller binary
strip target/release/aeroshare

# Check binary size
ls -lh target/release/aeroshare

# Expected size: ~5-8 MB (stripped)
```

---

## CI/CD

### GitHub Actions workflow (`.github/workflows/ci.yml`)

```yaml
name: CI
on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions-rust-lang/setup-rust-toolchain@v1
      - run: cargo test --all-features

  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions-rust-lang/setup-rust-toolchain@v1
      - run: cargo clippy --all-features -- -D warnings
      - run: cargo fmt --check

  build-matrix:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions-rust-lang/setup-rust-toolchain@v1
      - run: cargo build --release
```

---

## Project Structure (for contributors)

```
aeroshare/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs
│   ├── discovery/     # mDNS peer discovery
│   ├── transfer/      # TCP transfer + protocol
│   ├── crypto/        # Noise encryption
│   ├── cli/           # CLI commands
│   └── tui/           # Terminal UI (feature-gated)
├── test-data/         # Test fixtures
├── tests/             # Integration tests
├── docs/              # Additional docs (man page, etc.)
├── scripts/           # Build scripts, packaging
├── .github/
│   └── workflows/     # CI/CD
└── README.md
```

---

## Related

- [[Development-Roadmap]] — Build phases
- [[CLI-Reference]] — How to use the built binary
- [[Decisions]] — Technical decisions
