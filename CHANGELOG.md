# Changelog

All notable changes to AeroShare are documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Version numbers follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.0.0] — 2026-06-29

### Added

#### Web UI (`aeroshare web`)
- New `web` subcommand starts an `axum` HTTP server on port 5000 alongside the daemon
- Dark-themed single-page browser UI — any phone, tablet, or PC on the LAN can send and receive files without installing AeroShare
- Drag-and-drop file upload with peer selector dropdown and manual IP entry
- Live peer list — auto-refreshes every 6 s from mDNS discovery
- Received files list with in-browser download links
- Transfer history panel
- REST API: `GET /api/info`, `GET /api/peers`, `GET /api/history`, `GET /api/files`, `GET /api/files/:name`, `POST /api/send`
- HTML embedded at compile time via `include_str!` — zero runtime asset management
- CORS configured via `tower-http` for browser compatibility

#### Phase 3 — Polish & Packaging (complete)
- Terminal UI with `ratatui` — three panels: Peers, Transfers, Help
- Desktop notifications via `notify-rust` (feature-gated: `--features notify`)
- systemd `Type=notify` integration (feature-gated: `--features systemd`)
- Shell completions: bash, zsh, fish, PowerShell, Elvish (`aeroshare completions <shell>`)
- Man page generation (`aeroshare man`)
- Homebrew formula (`contrib/aeroshare.rb`)
- AUR PKGBUILD (`contrib/PKGBUILD`)

#### Cross-platform
- Hostname detection now works on Windows (`COMPUTERNAME`), macOS, and Linux (`/etc/hostname` fallback) — previously broken on non-Linux systems

### Dependencies added
- `axum = "0.7"` (with `multipart` feature)
- `tower-http = "0.5"` (with `cors` feature)

---

## [0.2.0-beta] — Phase 2 complete

### Added
- TOML config file at `~/.config/aeroshare/config.toml` — `config show/set/reset`
- Configurable output directory with `~` expansion
- Graceful shutdown with temp file cleanup on Ctrl+C
- Frame read timeout (60 s) and handshake timeout (30 s)
- Progress bar for `send` command via `indicatif`
- `discover --watch` — live peer monitoring
- Transfer resume — state saved per chunk ACK
- `status` command — daemon IPC via file-based state
- `cancel` command — cancel active or incomplete transfers by ID, peer, or all
- Transfer history log at `~/.local/share/aeroshare/history.jsonl`
- `history` command — view/filter transfer log, JSON output
- Folder transfer — directories auto-archived as tar before sending, extracted on receive
- `--compress` flag — gzip directory archives on send
- `--speed-limit` — per-chunk token bucket bandwidth throttling in KB/s
- `--background` / `--pid-file` — detached daemon with PID tracking
- `--auto-accept` / `--from` / `--max-size` — receive-side filters

---

## [0.1.0-alpha] — Phase 1 complete

### Added
- Project scaffold: tokio, clap, mdns-sd, snowstorm, bincode
- mDNS/DNS-SD peer discovery on `_aeroshare._tcp.local.`
- TCP listener with dynamic port binding (49152–65535)
- Noise Protocol XX handshake (E2E encryption, forward secrecy)
- Custom binary frame protocol — 10 frame types, magic bytes `0xAE53`
- Chunked file transfer — 64 KB chunks with synchronous per-chunk ACK
- SHA-256 checksum verification — deletes corrupted files on mismatch
- CLI commands: `daemon`, `discover`, `send`, `receive`, `version`
- Persistent identity keypair at `~/.config/aeroshare/identity.key`
- `PeerTable` with 30 s TTL expiry, 15 s cleanup interval
