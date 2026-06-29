# AeroShare

> **Zero-config LAN file transfer.** Discover peers and transfer files at full network speed — no internet, no cloud, no USB drives.

---

## Overview

**Problem**: Moving files between machines in the same room still involves USB drives, cloud uploads, or fiddling with IP addresses. Phones and tablets can't use CLI tools at all.

**Solution**: A cross-platform Rust daemon that discovers peers via mDNS on the local network, transfers files over encrypted TCP streams, and exposes three interfaces: a clean CLI, an interactive TUI, and a browser-based web UI that any device on the LAN can use.

---

## Current Status

> **v1.0.0 — Released** 🚀

### Phase 1 — Core Protocol ✅
- ✅ mDNS peer discovery — register and find peers on the LAN
- ✅ TCP listener with dynamic port binding and concurrent connections
- ✅ Noise Protocol XX handshake with persistent identity keys
- ✅ Binary frame protocol (10 frame types) over encrypted channel
- ✅ Chunked file transfer with per-chunk ACK (64 KB chunks)
- ✅ SHA-256 checksum verification with corrupted-file deletion
- ✅ CLI: `daemon`, `discover`, `send`, `receive`, `version`

### Phase 2 — Reliability & UX ✅
- ✅ TOML config file (`~/.config/aeroshare/config.toml`) with `config show/set/reset`
- ✅ Configurable output directory with `~` expansion
- ✅ Graceful shutdown with temp file cleanup
- ✅ Timeouts on frame reads (60s) and handshakes (30s)
- ✅ Progress bar (`--progress`) with indicatif
- ✅ `discover --watch` for live peer monitoring
- ✅ Transfer resume — state saved per-chunk
- ✅ `status` / `cancel` commands — daemon IPC via file-based state
- ✅ Transfer history log (`~/.local/share/aeroshare/history.jsonl`)
- ✅ Folder transfer — auto-archives directories as tar before sending
- ✅ `history` command — view completed transfers with filtering

### Tier 2 (v1 Preparation) ✅
- ✅ `--compress` — gzip directory archives before send
- ✅ `--speed-limit` — bandwidth throttling in KB/s
- ✅ `--background` / `--pid-file` — detached daemon with PID tracking
- ✅ `--auto-accept` / `--from` / `--max-size` — receive-side filters

### Phase 3 — Polish & Packaging ✅
- ✅ TUI with ratatui (peers, transfers, help panels)
- ✅ Desktop notifications via notify-rust
- ✅ systemd service integration (`Type=notify`)
- ✅ Shell completions (bash, zsh, fish, powershell, elvish)
- ✅ Man page generation
- ✅ Homebrew formula + AUR PKGBUILD
- ✅ **Web UI** — `aeroshare web` starts an HTTP server on port 5000 with a dark-themed browser UI; any phone, tablet, or PC on the LAN can send and receive files without installing AeroShare
- ✅ Cross-platform hostname detection (Windows `COMPUTERNAME`, macOS/Linux `/etc/hostname`)

---

## Why This Exists

| Without AeroShare | With AeroShare |
|---|---|
| Upload to Drive → download → delete | Direct LAN speed |
| WhatsApp compresses quality | Full quality transfer |
| USB sneakernet for 10 machines | Send to all at once |
| No AirDrop equivalent on Linux | Works on everything |
| Phone can't use CLI tools | Open browser → done |

**Target users**: Students in hostels, office coworkers, IT admins, privacy-conscious users, anyone moving files between personal devices — including phones and tablets.

---

## Quick Links

| Note | What's In It |
|---|---|
| [[CLI-Reference]] | Commands, flags, examples (including `web`) |
| [[Architecture]] | System design, layers, data flow |
| [[Protocol]] | Wire format, chunking, checksums, resume |
| [[Discovery]] | mDNS/DNS-SD peer discovery spec |
| [[Development-Roadmap]] | Phases, milestones, current status |
| [[Building]] | Build from source, dependencies |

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
| Web server | `axum` + `tower-http` | Browser-based UI for any device |
| Notifications (optional) | `notify-rust` | Cross-platform desktop alerts |
| Systemd (optional) | `sd-notify` | Linux service integration |

---

## Key Design Principles

1. **Zero configuration** — No IPs, no ports, no setup. Install and use.
2. **Privacy first** — All transfers are peer-to-peer. Nothing touches the internet.
3. **Resilient** — Checksum every transfer. Chunked with ACK. Resume on interruption.
4. **Cross-platform** — Linux, macOS, Windows. One binary.
5. **Any device** — CLI for power users, TUI for terminal lovers, web UI for phones and tablets.
6. **Extensible** — Protocol designed for future multicast, clipboard share, folder sync.

---

## Related

- [[Development-Roadmap]] — Future plans
