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

## Phase 2: Reliability & UX — ✅ Complete

**Goal**: Transfers are reliable, resumable, and the CLI is polished.

| Task | Status | Notes |
|---|---|---|
| Config file (`~/.config/aeroshare/`) | 🟢 | TOML config with `config show/set/reset` |
| Error handling + timeouts | 🟢 | 60s frame timeout, 30s handshake timeout |
| Graceful shutdown cleanup | 🟢 | Signal handling + temp file cleanup |
| Progress bar (CLI) | 🟢 | Indicatif for `send` command |
| Peer discover --watch mode | 🟢 | Live peer monitoring |
| Output directory support | 🟢 | Respect `--output`, `~` expansion |
| Transfer resume | 🟢 | State saved per-chunk ACK |
| status / cancel commands | 🟢 | File-based daemon IPC |
| Transfer history log | 🟢 | JSONL at `~/.local/share/aeroshare/history.jsonl` |
| Folder transfer (recursive) | 🟢 | Auto-archive dirs as tar before sending |
| **Phase 2 milestone** | 🟢 | **Reliable transfers** 🛡️ |

### Tier 2 (v1 Preparation) — ✅ Complete

| Task | Status | Notes |
|---|---|---|
| `--compress` flag | 🟢 | Gzip on send, auto-detect on receive |
| `--speed-limit` flag | 🟢 | Per-chunk token bucket bandwidth throttle |
| `--background` + `--pid-file` | 🟢 | Detached spawn with PID tracking |
| `--auto-accept` / `--from` / `--max-size` | 🟢 | Noise-session peer fingerprint filtering |

---

## Phase 3: Polish & Cross-Platform — ✅ Complete

**Goal**: Production-quality release on all platforms, accessible to any device.

| Task | Status | Notes |
|---|---|---|
| TUI with ratatui | 🟢 | Three panels: peers, transfers, help |
| Desktop notifications | 🟢 | notify-rust, cross-platform |
| Systemd service integration | 🟢 | sd_notify + service file + man page |
| Homebrew formula + AUR PKGBUILD | 🟢 | contrib/aeroshare.rb + contrib/PKGBUILD |
| Shell completions + man page | 🟢 | clap_complete + clap_mangen auto-gen |
| **Web UI** (`aeroshare web`) | 🟢 | axum HTTP server on port 5000; dark-themed browser SPA; drag-and-drop upload; peer auto-discovery; received files list; REST API |
| Cross-platform hostname detection | 🟢 | `COMPUTERNAME` on Windows, `/etc/hostname` fallback on Unix |
| Windows support testing | ⬜ | mDNS differences, path handling |
| macOS support testing | ⬜ | Permission prompts |
| **Phase 3 milestone** | 🟢 | **v1.0 released** 🚀 |

---

## Phase 4: Advanced Features (v2)

| Feature | Priority | Complexity | Notes |
|---|---|---|---|
| Multicast (send to all peers) | Medium | Medium | One-to-many file distribution |
| Clipboard sharing | Low | Medium | Copy on A, paste on B |
| Folder sync (rsync-like) | High | High | Bidirectional diff + sync |
| NAT traversal (STUN/TURN) | Low | High | Cross-subnet transfers |
| Encrypted relay mode | Low | High | For restrictive networks |
| Mobile companion app | Low | Very High | Native app (web UI already covers most use cases) |
| End-to-end tests + CI matrix | High | Medium | Windows/macOS/Linux CI |
| Web UI authentication | Medium | Low | Optional PIN/token for public networks |
| Web UI real-time progress | Medium | Medium | WebSocket-based live transfer progress |

---

## Current Status

> **Phase**: 🟢 All phases complete — v1.0.0 released
> **Next**: Cross-platform CI testing (Windows, macOS) for v1.1

---

## Release Targets

| Version | Target | Features |
|---|---|---|
| `v0.1.0-alpha` | Phase 1 | MVP — discover + encrypted transfer + verify |
| `v0.2.0-beta` | Phase 2 | Resume, progress bar, config, status/cancel, folder transfer, compress, speed-limit, background, auto-accept |
| `v1.0.0` | Phase 3 | TUI, notifications, systemd, web UI, cross-platform packages |
| `v2.0.0` | Future | Multicast, sync, web auth, real-time progress |

---

## Related

- [[Building]] — How to build and test
- [[AeroShare]] — Project home
