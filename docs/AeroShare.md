# AeroShare

> **Zero-config LAN file transfer.** Discover peers and transfer files at full network speed — no internet, no cloud, no USB drives.

---

## Overview

**Problem**: Moving files between machines in the same room still involves USB drives, cloud uploads, or fiddling with IP addresses. AeroShare fixes that.

**Solution**: A cross-platform Rust daemon that discovers peers via mDNS on the local network, transfers files over encrypted TCP streams, and exposes a clean CLI interface.

---

## Current Status

> **Phase 1 (Core Protocol) — Complete** ✅
> **Phase 2 (Reliability & UX) — Complete** ✅
> **Phase 3 (Polish & Cross-Platform) — In Progress** 🟡

### Phase 1 — Core Protocol
- ✅ mDNS peer discovery — register and find peers on the LAN
- ✅ TCP listener with dynamic port binding and concurrent connections
- ✅ Noise Protocol XX handshake with persistent identity keys
- ✅ Binary frame protocol (10 frame types) over encrypted channel
- ✅ Chunked file transfer with per-chunk ACK (64 KB chunks)
- ✅ SHA-256 checksum verification with corrupted-file deletion
- ✅ CLI: `daemon`, `discover`, `send`, `receive`, `version`

### Phase 2 — Reliability & UX
- ✅ TOML config file (`~/.config/aeroshare/config.toml`) with `config show/set/reset`
- ✅ Configurable output directory with `~` expansion
- ✅ Graceful shutdown with temp file cleanup
- ✅ Timeouts on frame reads (60s) and handshakes (30s)
- ✅ Progress bar (`--progress`) with indicatif
- ✅ `discover --watch` for live peer monitoring
- ✅ Transfer resume — state saved per-chunk, resumable via resume state files
- ✅ `status` command — daemon info, incomplete transfers, peer scan
- ✅ `cancel` command — cancel by ID, peer, or all
- ✅ Daemon IPC via file-based state (`daemon.json`, `cancel.json`)
- ✅ Transfer history log (`~/.local/share/aeroshare/history.jsonl`)
- ✅ Folder transfer — auto-archives directories as tar before sending
- ✅ `history` command — view completed transfers with filtering

---

## Why This Exists

| Without AeroShare | With AeroShare |
|---|---|
| Upload to Drive → download → delete | Direct LAN speed |
| WhatsApp compresses quality | Full quality transfer |
| USB sneakernet for 10 machines | Broadcast to all at once |
| No AirDrop equivalent on Linux | Works on everything |

**Target users**: Students in hostels, office coworkers, IT admins, privacy-conscious users, anyone moving files between personal devices.

---

## Quick Links

| Note | What's In It |
|---|---|
| [[Architecture]] | System design, layers, data flow |
| [[Protocol]] | Wire format, chunking, checksums, resume |
| [[Discovery]] | mDNS/DNS-SD peer discovery spec |
| [[CLI-Reference]] | Commands, flags, examples |
| [[Development-Roadmap]] | Phases, milestones, current status |
| [[Building]] | Build from source, dependencies |
| [[Alternatives]] | Comparison with existing tools |
| [[Decisions]] | Architecture Decision Records |

---

## Tech Stack

| Layer | Technology | Why |
|---|---|---|
| Language | Rust | Performance, safety, cross-platform |
| Async runtime | `tokio` | Industry-standard async I/O |
| Peer discovery | `mdns-sd` (zeroconf) | Zero-config, no server needed |
| Transfer protocol | Custom over TCP | Full control over reliability |
| Encryption | Noise Protocol (`snowstorm`) | Lightweight, modern E2E |
| CLI | `clap` | Ergonomics, auto-completions |
| TUI (optional) | `ratatui` | Interactive terminal UI (Phase 3) |

---

## Quick Start

```bash
# Build from source
cargo build --release

# Start daemon (foreground, Ctrl+C to stop)
./target/release/aeroshare daemon

# In another terminal, discover peers on the LAN
./target/release/aeroshare discover

# Send a file to a peer
./target/release/aeroshare send ~/photo.jpg --to "office-pc"

# Or receive (runs daemon in receive mode)
./target/release/aeroshare receive
```

---

## Key Design Principles

1. **Zero configuration** — No IPs, no ports, no setup. Install and use.
2. **Privacy first** — All transfers are peer-to-peer. Nothing touches the internet.
3. **Resilient** — Checksum every transfer. Chunked with ACK. Resume on interruption.
4. **Cross-platform** — Linux, macOS, Windows. One binary.
5. **Extensible** — Protocol designed for future multicast, clipboard share, folder sync.

---

## Related

- [[Daily-Diary-AI]] — Previous Spring Boot + AI project
- [[RustAssistant]] — Previous Rust async pipeline project
- [[Open-Source-Guide]] — Contribution patterns
