# AeroShare ✈️

> **Zero-config LAN file transfer.** Discover peers and transfer files at full network speed — no internet, no cloud, no USB drives.

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange)](https://www.rust-lang.org/)
[![Status: Alpha](https://img.shields.io/badge/status-alpha-yellow)](docs/Development-Roadmap.md)

---

## The Problem

Moving files between machines in the same room is still painful:
- **USB drives** — sneakernet for the 21st century
- **Cloud uploads** — slow, needs internet, privacy risk
- **`nc` / `scp`** — need IP addresses, no auto-discovery
- **AirDrop** — Apple only, no Linux

**AeroShare fixes this.** Install once, discover peers automatically, transfer files at full LAN speed with encryption.

---

## Features

### Phase 1 — Core Protocol ✅
- 🔍 **Zero-config discovery** — mDNS/DNS-SD auto-finds peers on the LAN
- 🔒 **End-to-end encryption** — Noise Protocol XX handshake with ChaCha20-Poly1305
- 📦 **Chunked transfer** — 64 KB chunks with per-chunk ACK
- ✅ **Checksum verification** — SHA-256 ensures file integrity
- 🖥️ **CLI-first** — 5 working commands (`daemon`, `discover`, `send`, `receive`, `version`)

### Phase 2 — Reliability (In Progress)
- ⏸️ Transfer resume (interrupted transfers pick up where they left off)
- 📊 Progress bar
- ⚙️ Config file (`~/.config/aeroshare/config.toml`)
- 📋 Transfer history
- 🚦 `status` and `cancel` commands

---

## Quick Start

```bash
# Build
cargo build --release

# Start daemon (Terminal 1)
./target/release/aeroshare daemon

# Discover peers (Terminal 2)
./target/release/aeroshare discover

# Send a file
./target/release/aeroshare send ~/photo.jpg --to "office-pc"

# See version
./target/release/aeroshare version
```

> **Tip**: Test on localhost first — `aeroshare send ./file --to "$(hostname)"` will discover itself via mDNS.

---

## How It Works

```
┌─────────────────────┐         ┌─────────────────────┐
│   Machine A         │         │   Machine B         │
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

1. **Discover** — Every instance advertises via mDNS on `_aeroshare._tcp.local.`
2. **Connect** — Sender opens a TCP connection to the receiver's advertised port
3. **Handshake** — Noise Protocol XX establishes an encrypted channel
4. **Transfer** — File is split into 64 KB encrypted chunks with per-chunk ACKs
5. **Verify** — SHA-256 checksum is sent and validated by the receiver

---

## Why AeroShare?

| vs tool | AeroShare wins on |
|---|---|
| **AirDrop** | Cross-platform (Linux, macOS, Windows) |
| **Magic Wormhole** | No internet needed, true LAN speed |
| **LocalSend** | CLI-native, scriptable, lighter |
| **`nc` / `scp`** | Zero-config discovery, encryption built-in |
| **Snapdrop** | No browser, no size limit, persistent daemon |
| **rsync** | Auto-discovery, one-shot send |

See [[docs/Research/Alternatives.md]] for the full comparison.

---

## Documentation

| Doc | What's In It |
|---|---|
| [Architecture](docs/Architecture.md) | System design, layers, module structure |
| [Protocol](docs/Protocol.md) | Wire format, frame types, encryption |
| [Discovery](docs/Discovery.md) | mDNS/DNS-SD peer discovery |
| [CLI Reference](docs/CLI-Reference.md) | Commands, flags, examples |
| [Building](docs/Building.md) | Build, test, cross-compile |
| [Roadmap](docs/Development-Roadmap.md) | Phases, milestones, status |
| [Decisions](docs/Research/Decisions.md) | Architecture Decision Records |

---

## Build Requirements

- **Rust** ≥ 1.75 (stable, pinned via `rust-toolchain.toml`)
- **No OpenSSL needed** — pure Rust crypto

```bash
git clone https://github.com/yash1648/aeroshare.git
cd aeroshare
cargo build --release
```

See [Building.md](docs/Building.md) for details on feature flags and cross-compilation.

---

## Project Status

| Phase | Status | What |
|---|---|---|
| **Phase 1** — Core Protocol | ✅ Complete | Discover, connect, encrypt, transfer, verify |
| **Phase 2** — Reliability | 🟡 In Progress | Resume, progress, config, history |
| **Phase 3** — Polish | ⬜ Future | TUI, packages, cross-platform testing |
| **Phase 4** — Advanced | ⬜ Future | Multicast, sync, NAT traversal |

---

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) to get started.

- **Issues**: Bug reports and feature requests
- **PRs**: Code contributions following existing patterns
- **Feedback**: Architecture, usability, performance

---

## License

MIT — see [LICENSE](LICENSE).
