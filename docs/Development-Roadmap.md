# Development Roadmap

> Phased plan for building AeroShare to a polished, shippable v1.0.

---

## Legend

- 🟢 Complete
- 🟡 In progress
- ⬜ Not started
- 🔵 Future (v2)

---

## Phase 1: Core Protocol — ✅ Complete

**Goal**: Two machines can discover each other and transfer one file.

| Task | Status | Notes |
|---|---|---|
| Project scaffold (cargo init, deps, module structure) | 🟢 | tokio, clap, mdns-sd, snowstorm, bincode |
| mDNS discovery module | 🟢 | Register + browse `_aeroshare._tcp` |
| TCP listener with tokio | 🟢 | Dynamic port binding, semaphore-limited accepts |
| Noise handshake (XX pattern) | 🟢 | E2E encrypted channel via snowstorm |
| Metadata frame + bincode serialization | 🟢 | FileMetadata struct, 10 frame types |
| Chunked transfer (send) | 🟢 | 64KB chunks, per-chunk ACK |
| Chunked transfer (receive + write) | 🟢 | Write chunks to temp file |
| SHA-256 checksum verification | 🟢 | VerifyOk/VerifyFail, delete on mismatch |
| CLI: daemon, discover, send, receive, version | 🟢 | Real implementations for all five commands |
| **Phase 1 milestone** | 🟢 | **Two machines, one file** 🎉 |

---

## Phase 2: Reliability & UX (In Progress)

**Goal**: Transfers are reliable, resumable, and the CLI is polished.

| Task | Status | Est. Time | Notes |
|---|---|---|---|
| Partial transfer resume | ⬜ | 6 hr | Wire state save/load from disk (structs defined) |
| Progress bar (CLI) | ⬜ | 3 hr | Indicatif or custom for `send` command |
| Peer discover --watch mode | ⬜ | 2 hr | Live peer table updates in terminal |
| Transfer history log | ⬜ | 2 hr | SQLite or JSON log of past transfers |
| Config file (~/.config/aeroshare/) | ⬜ | 3 hr | TOML config, `config show/set/reset` |
| status / cancel commands | ⬜ | 3 hr | IPC to query running daemon state |
| Graceful shutdown cleanup | ⬜ | 1 hr | Signal handling + temp file cleanup |
| Error handling + timeouts | ⬜ | 3 hr | Retry logic, connection timeouts |
| Folder transfer (recursive) | ⬜ | 3 hr | tar-on-the-fly or per-file send |
| Output directory support | ⬜ | 1 hr | Respect `--output` in receive mode |
| **Phase 2 milestone** | ⬜ | **~27 hr** | **Reliable transfers** 🛡️ |

---

## Phase 3: Polish & Cross-Platform (Future)

**Goal**: Production-quality release on all platforms.

| Task | Status | Est. Time | Notes |
|---|---|---|---|
| TUI with ratatui | ⬜ | 6 hr | Peer list + transfer progress |
| Windows support testing | ⬜ | 3 hr | mDNS differences, path handling |
| macOS support testing | ⬜ | 2 hr | Permission prompts |
| Desktop notifications | ⬜ | 2 hr | Feature-gated, libnotify/macOS |
| Systemd service integration | ⬜ | 2 hr | sd_notify + service file |
| man page + shell completions | ⬜ | 2 hr | clap auto-gen |
| Homebrew formula + APT/AUR packages | ⬜ | 3 hr | Distribution |
| **Phase 3 milestone** | ⬜ | **~20 hr** | **v1.0 release candidate** 🚀 |

---

## Phase 4: Advanced Features (v2)

| Feature | Priority | Complexity | Notes |
|---|---|---|---|
| Multicast (send to all peers) | Medium | Medium | One-to-many file distribution |
| Clipboard sharing | Low | Medium | Copy on A, paste on B |
| Folder sync (rsync-like) | High | High | Bidirectional diff + sync |
| NAT traversal (STUN/TURN) | Low | High | Cross-subnet transfers |
| Encrypted relay mode | Low | High | For restrictive networks |
| Mobile companion app | Low | Very High | Share from phone to PC |
| End-to-end tests + CI matrix | High | Medium | Windows/macOS/Linux CI |

---

## Current Status

> **Phase**: 🟢 Phase 1 complete — 🟡 Phase 2 (Reliability & UX) in progress
> **Next task**: Transfer resume — save/load partial transfer state

---

## Release Targets

| Version | Target | Features |
|---|---|---|
| `v0.1.0-alpha` | Phase 1 done | MVP — discover + encrypted transfer + verify |
| `v0.2.0-beta` | Phase 2 done | Resume, progress bar, config, status/cancel |
| `v1.0.0` | Phase 3 done | Cross-platform, TUI, packages |
| `v2.0.0` | Future | Multicast, sync, dashboard |

---

## Related

- [[Building]] — How to build and test
- [[AeroShare]] — Project home
