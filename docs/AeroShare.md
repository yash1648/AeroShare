# AeroShare

> **Zero-config LAN file transfer.** Discover peers and transfer files at full network speed — no internet, no cloud, no USB drives.

---

## Overview

**Problem**: Moving files between machines in the same room still involves USB drives, cloud uploads, or fiddling with IP addresses. AeroShare fixes that.

**Solution**: A cross-platform Rust daemon that discovers peers via mDNS on the local network, transfers files over encrypted TCP streams, and exposes a clean CLI/TUI interface.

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
| [[Building]] | Build from source, dependencies, cross-compile |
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
| TUI (optional) | `ratatui` | Interactive terminal UI |
| Dashboard (v2) | Spring Boot + WebSocket | Web-based peer management |

---

## Quick Start

```bash
# Install
cargo install aeroshare

# Start daemon (background discovery + listener)
aeroshare daemon

# List peers on LAN
aeroshare discover

# Send file to a peer
aeroshare send ~/photos/vacation.jpg --to office-pc

# Receive folder
aeroshare receive --output ~/Downloads/
```

---

## Key Design Principles

1. **Zero configuration** — No IPs, no ports, no setup. Install and use.
2. **Privacy first** — All transfers are peer-to-peer. Nothing touches the internet.
3. **Resilient** — Resume interrupted transfers. Checksum every chunk.
4. **Cross-platform** — Linux, macOS, Windows. One binary.
5. **Extensible** — Protocol designed for future multicast, clipboard share, folder sync.

---

## Related

- [[Daily-Diary-AI]] — Previous Spring Boot + AI project
- [[RustAssistant]] — Previous Rust async pipeline project
- [[Open-Source-Guide]] — Contribution patterns
