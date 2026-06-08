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

## Phase 3: Polish & Cross-Platform (Future)

**Goal**: Production-quality release on all platforms.

| Task | Status | Est. Time | Notes |
|---|---|---|---|
| TUI with ratatui | 🟢 | 6 hr | Three panels: peers, transfers, help |
| Windows support testing | ⬜ | 3 hr | mDNS differences, path handling |
| macOS support testing | ⬜ | 2 hr | Permission prompts |
| Desktop notifications | 🟢 | 2 hr | notify-rust, cross-platform |
| Systemd service integration | 🟢 | 2 hr | sd_notify + service file + man page |
| Homebrew formula + AUR PKGBUILD | 🟢 | 2 hr | contrib/aeroshare.rb + contrib/PKGBUILD |
| Shell completions + man page | 🟢 | 2 hr | clap_complete + clap_mangen auto-gen |
| **Phase 3 milestone** | 🟡 | **~5 hr** | **v1.0 release candidate** 🚀 |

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

> **Phase**: 🟢 Phases 1, 2, & most of Phase 3 complete — 🟡 Remaining: Windows/macOS testing
> **Next task**: Cross-platform testing (Windows, macOS) for v1.0 release

---

## Release Targets

| Version | Target | Features |
|---|---|---|
| `v0.1.0-alpha` | Phase 1 | MVP — discover + encrypted transfer + verify |
| `v0.2.0-beta` | Phase 2 | Resume, progress bar, config, status/cancel, folder transfer, compress, speed-limit, background, auto-accept |
| `v1.0.0` | Phase 3 | TUI, notifications, systemd, cross-platform packages |
| `v2.0.0` | Future | Multicast, sync, dashboard |

---

## Related

- [[Building]] — How to build and test
- [[AeroShare]] — Project home
