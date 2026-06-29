# AeroShare ✈️

> **Zero-config LAN file transfer.** Discover peers and transfer files at full network speed — no internet, no cloud, no USB drives.

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/version-1.0.0-green)](docs/Development-Roadmap.md)

---

## Quick Start

```bash
# 1. Build (two machines on the same LAN)
git clone https://github.com/yash1648/aeroshare.git
cd aeroshare
cargo build --release

# 2. Machine A — start the web UI (browser-based, any device)
./target/release/aeroshare web
# Open http://<machine-a-ip>:5000 from any phone, tablet, or PC on the LAN

# — OR — use the CLI directly
# Machine A: start the daemon
./target/release/aeroshare daemon

# Machine B: discover and send
./target/release/aeroshare discover                      # find peers
./target/release/aeroshare send ~/photo.jpg --to "pc-a"  # send file
# File lands at ~/Downloads/AeroShare/photo.jpg on Machine A
```

> **Tip**: Test locally first — `aeroshare send ./file --to "$(hostname)"` discovers itself via mDNS.

---

## Web UI — Access From Any Device

```bash
# Start the web server + daemon on one machine
aeroshare web

# Open from any device on the LAN:
# http://<that-machine-ip>:5000
```

The web UI lets phones, tablets, or any browser-based device on the LAN send and receive files without installing AeroShare. Features:

- 📡 **Auto-discovers** all AeroShare peers on the LAN (updates every 6 s)
- ✈️ **Drag-and-drop** file upload with peer selector or manual IP entry
- 📥 **Download** received files directly from the browser
- 📋 **Transfer history** and live status

| Flag | Description | Default |
|---|---|---|
| `--port` | HTTP server port | `5000` |
| `--output` | Download directory | `~/Downloads/AeroShare/` |
| `--auto-accept` | Accept all incoming transfers | `false` |

---

## Full Usage Guide

### 🔍 Discover Peers

```bash
# Quick scan (3 seconds)
aeroshare discover

# Live watch mode (updates as peers appear/disappear)
aeroshare discover --watch

# JSON output for scripting
aeroshare discover --json | jq '.[].hostname'
```

### 📤 Send Files

```bash
# Single file
aeroshare send ./document.pdf --to "office-pc"

# Multiple files (auto-bundled into tar)
aeroshare send a.txt b.txt c.txt --to "server"

# Directory (auto-archived to tar, extracted on receive)
aeroshare send ./my-project/ --to "laptop"

# With gzip compression
aeroshare send ./my-project/ --compress --to "laptop"

# With bandwidth limit (500 KB/s)
aeroshare send ./big-file.iso --to "server" --speed-limit 500

# Skip discovery — direct IP
aeroshare send ./file.txt --ip 192.168.1.42 --port 54231
```

### 📥 Receive Files

```bash
# Default (downloads to ~/Downloads/AeroShare/)
aeroshare receive

# Custom output directory
aeroshare receive --output ~/Incoming/

# Only accept from a specific peer (by fingerprint)
aeroshare receive --from "a1b2c3d4e5f6..."

# Max file size (reject files over 100 MB)
aeroshare receive --max-size 104857600

# Auto-accept without prompting
aeroshare receive --auto-accept
```

### 🖥️ Terminal UI

```bash
# Launch the TUI (daemon runs in background)
aeroshare tui

# With filters
aeroshare tui --auto-accept --max-size 1G

# Panels: [1] Peers  [2] Transfers  [3] Help  [Tab] Next  [q] Quit
```

### ⚙️ Daemon Management

```bash
# Foreground (Ctrl+C to stop)
aeroshare daemon

# Background daemon
aeroshare daemon --background --pid-file /tmp/aeroshare.pid

# Custom port range and max concurrent transfers
aeroshare daemon --port-range 50000-51000 --max-transfers 8

# Check status
aeroshare status

# Cancel transfers
aeroshare cancel --all                          # cancel everything
aeroshare cancel --id "550e8400-e29b-..."       # cancel by ID
aeroshare cancel --peer "office-pc"             # cancel by peer
```

### 📋 History

```bash
# Last 10 transfers
aeroshare history

# Last 50
aeroshare history --limit 50

# Filter by direction
aeroshare history --direction send
aeroshare history --direction receive

# JSON output
aeroshare history --limit 5 --json | jq '.[].file_name'
```

### ⚙️ Configuration

```bash
# View current config
aeroshare config show

# Set values
aeroshare config set download-dir ~/Downloads
aeroshare config set port-range 50000-51000
aeroshare config set max-transfers 8

# Reset to defaults
aeroshare config reset
```

### 🐚 Shell Completions

```bash
# Bash
aeroshare completions bash > ~/.aeroshare-completion.bash
echo "source ~/.aeroshare-completion.bash" >> ~/.bashrc

# Zsh
aeroshare completions zsh > ~/.aeroshare-completion.zsh
echo "source ~/.aeroshare-completion.zsh" >> ~/.zshrc

# Fish
aeroshare completions fish > ~/.config/fish/completions/aeroshare.fish
```

### 📖 Man Page

```bash
aeroshare man                    # print to stdout
aeroshare man --output aeroshare.1    # save to file
man -l aeroshare.1               # view with man
```

---

## Feature Flags

```bash
# Minimal (core CLI only)
cargo build --release

# Everything
cargo build --release --features full

# Selectively
cargo build --release --features "tui notify"
cargo build --release --features "tui systemd"
```

| Feature | Enables | Dependencies |
|---|---|---|
| `tui` | Terminal UI (`aeroshare tui`) | ratatui, crossterm |
| `notify` | Desktop notifications on transfer | notify-rust |
| `systemd` | systemd `Type=notify` integration | sd-notify |
| `full` | All of the above | — |

---

## How It Works

```
┌─────────────────────┐         ┌─────────────────────┐   ┌──────────────┐
│   Machine A         │         │   Machine B         │   │  Any Device  │
│                     │         │                     │   │  (browser)   │
│  ┌───────────────┐  │  mDNS   │  ┌───────────────┐  │   └──────┬───────┘
│  │  AeroShare    │◄─┼─────────┼─►│  AeroShare    │  │          │ HTTP
│  │  Daemon       │  │  TCP    │  │  Daemon       │  │          │ :5000
│  └───────┬───────┘  │         │  └───────┬───────┘  │   ┌──────┴───────┐
│          │           │         │          │           │   │  Web UI      │
│  ┌───────┴───────┐  │         │  ┌───────┴───────┐  │   │  (axum)      │
│  │  CLI / TUI    │  │         │  │  CLI / TUI    │  │   └──────────────┘
│  └───────────────┘  │         │  └───────────────┘  │
└─────────────────────┘         └─────────────────────┘
```

1. **Discover** — Every instance advertises via mDNS on `_aeroshare._tcp.local.`
2. **Connect** — Sender opens a TCP connection to the receiver's advertised port
3. **Handshake** — Noise Protocol XX establishes an encrypted channel
4. **Transfer** — File is split into 64 KB encrypted chunks with per-chunk ACKs
5. **Verify** — SHA-256 checksum is sent and validated by the receiver
6. **Web** — Optional HTTP server on port 5000 lets any browser-based device participate

---

## Why AeroShare?

| vs tool | AeroShare wins on |
|---|---|
| **AirDrop** | Cross-platform (Linux, macOS, Windows) + browser access |
| **Magic Wormhole** | No internet needed, true LAN speed |
| **LocalSend** | CLI-native, scriptable, lighter |
| **`nc` / `scp`** | Zero-config discovery, encryption built-in |
| **Snapdrop** | No size limit, persistent daemon, CLI + web |
| **rsync** | Auto-discovery, one-shot send |

---

## Documentation

| Doc | What's In It |
|---|---|
| [CLI Reference](docs/CLI-Reference.md) | All commands, flags, and examples |
| [Architecture](docs/Architecture.md) | System design, layers, module structure |
| [Protocol](docs/Protocol.md) | Wire format, frame types, encryption |
| [Discovery](docs/Discovery.md) | mDNS/DNS-SD peer discovery |
| [Building](docs/Building.md) | Build, test, cross-compile |
| [Roadmap](docs/Development-Roadmap.md) | Phases, milestones, status |

---

## Build Requirements

- **Rust** ≥ 1.75 (stable, pinned via `rust-toolchain.toml`)
- **No OpenSSL needed** — pure Rust crypto

```bash
git clone https://github.com/yash1648/aeroshare.git
cd aeroshare
cargo build --release
```

---

## Project Status

| Phase | Status | What |
|---|---|---|
| **Phase 1** — Core Protocol | ✅ Complete | mDNS, Noise, chunked transfer, SHA-256 |
| **Phase 2** — Reliability & UX | ✅ Complete | Resume, progress, config, history, folders |
| **Phase 3** — Polish | ✅ Complete | TUI, notifications, systemd, web UI, packaging |
| **v1.0.0** | 🚀 **Released** | All core features, ready for daily use |

---

## License

MIT — see [LICENSE](LICENSE).
