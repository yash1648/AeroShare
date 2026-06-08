# Development Roadmap

> Phased plan for building AeroShare to a polished, shippable v1.0.

---

## Legend

- 🟢 Complete
- 🟡 In progress
- ⬜ Not started
- 🔵 Future (v2)

---

## Phase 1: Core Protocol (Days 1–3) — MVP

**Goal**: Two machines can discover each other and transfer one file.

| Task | Status | Est. Time | Notes |
|---|---|---|---|
| Project scaffold (`cargo init`, deps, CI) | ⬜ | 1 hr | tokio, clap, mdns-sd, snowstorm |
| mDNS discovery module | ⬜ | 4 hr | Register + query `_aeroshare._tcp` |
| TCP listener with `tokio` | ⬜ | 2 hr | Dynamic port binding |
| Noise handshake (XX pattern) | ⬜ | 3 hr | E2E encrypted channel |
| Metadata frame + serialization | ⬜ | 2 hr | bincode-encoded file info |
| Chunked transfer (send) | ⬜ | 4 hr | 64KB chunks, ACK per chunk |
| Chunked transfer (receive + write) | ⬜ | 3 hr | Write chunks to temp file |
| Final checksum verification | ⬜ | 1 hr | SHA-256 comparison |
| CLI: `daemon`, `send`, `discover` | ⬜ | 3 hr | clap command routing |
| **Phase 1 milestone** | ⬜ | **~23 hr** | **Two machines, one file** 🎉 |

---

## Phase 2: Reliability & UX (Days 4–7)

**Goal**: Transfers are reliable, resumable, and the CLI is polished.

| Task | Status | Est. Time | Notes |
|---|---|---|---|
| Partial transfer resume | ⬜ | 6 hr | Save/load state from disk |
| Folder transfer (recursive) | ⬜ | 3 hr | tar-on-the-fly or per-file |
| Progress bar (CLI) | ⬜ | 2 hr | Indicatif or custom |
| Peer `discover --watch` mode | ⬜ | 2 hr | Live peer updates |
| Transfer history log | ⬜ | 2 hr | SQLite or JSON log |
| Error handling + retry logic | ⬜ | 3 hr | Timeouts, retransmits |
| Graceful shutdown + cleanup | ⬜ | 1 hr | Signal handling |
| Config file (`~/.config/aeroshare/`) | ⬜ | 2 hr | TOML config |
| **Phase 2 milestone** | ⬜ | **~21 hr** | **Reliable transfers** 🛡️ |

---

## Phase 3: Polish & Cross-Platform (Days 8–12)

**Goal**: Production-quality release on all platforms.

| Task | Status | Est. Time | Notes |
|---|---|---|---|
| TUI with `ratatui` | ⬜ | 6 hr | Peer list + transfer progress |
| Windows support testing | ⬜ | 3 hr | mDNS differences, path handling |
| macOS support testing | ⬜ | 2 hr | Permission prompts |
| System tray / notification icons | ⬜ | 4 hr | Optional, platform-specific |
| Auto-start on login | ⬜ | 2 hr | systemd/Linux, LaunchAgent/macOS |
| Homebrew formula + APT/AUR packages | ⬜ | 3 hr | Distribution |
| Windows installer (MSI) | ⬜ | 3 hr | WiX or similar |
| man page + shell completions | ⬜ | 2 hr | clap auto-gen |
| Website / landing page | ⬜ | 3 hr | Basic info + download links |
| **Phase 3 milestone** | ⬜ | **~28 hr** | **v1.0 release candidate** 🚀 |

---

## Phase 4: Advanced Features (v2 — Future)

| Feature | Priority | Complexity | Notes |
|---|---|---|---|
| Multicast (send to all peers) | Medium | Medium | One-to-many file distribution |
| Clipboard sharing | Low | Medium | Copy on A, paste on B |
| Folder sync (rsync-like) | High | High | Bidirectional diff + sync |
| Spring Boot dashboard | Medium | Medium | Web UI: history, analytics |
| NAT traversal (STUN/TURN) | Low | High | Cross-subnet transfers |
| Encrypted relay mode | Low | High | For restrictive networks |
| Mobile companion app | Low | Very High | Share from phone to PC |
| End-to-end tests + CI matrix | High | Medium | Windows/macOS/Linux CI |

---

## Current Status

> **Phase**: 🟡 Phase 1 (Core Protocol) — Just started
> **Target**: MVP by end of Week 1
> **Next task**: `cargo new aeroshare` + dependency setup

---

## What I'm Building Right Now

See [[AeroShare#Quick Start]] for the current focus.

---

## Release Targets

| Version | Target Date | Features |
|---|---|---|
| `v0.1.0-alpha` | Week 1 | Phase 1 — MVP file transfer |
| `v0.2.0-beta` | Week 2 | Phase 2 — Reliable + resume |
| `v1.0.0` | Week 3 | Phase 3 — Cross-platform, TUI, packages |
| `v2.0.0` | Future | Phase 4 — Multicast, sync, dashboard |

---

## Related

- [[Building]] — How to build and test
- [[AeroShare]] — Project home
