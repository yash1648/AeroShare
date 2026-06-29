# AeroShare — Replit Project

## Overview

AeroShare is a zero-config LAN file transfer tool written in Rust. It discovers peers via mDNS, transfers files over Noise-Protocol-encrypted TCP, and exposes three interfaces:

- **CLI** — `aeroshare send`, `aeroshare discover`, etc.
- **TUI** — `aeroshare tui` (requires `--features tui`)
- **Web UI** — `aeroshare web` — browser-accessible at port 5000, works from any phone, tablet, or PC on the LAN

## Running the App

The workflow runs:
```
cargo run -- web --auto-accept
```

This compiles and starts the web server + daemon. Open the **Webview** tab to see the browser UI.

The web server starts on **port 5000**.

## Key Files

| File | Purpose |
|---|---|
| `src/main.rs` | Entrypoint, module declarations |
| `src/web/mod.rs` | axum HTTP server, REST API handlers |
| `static/index.html` | Browser UI (embedded at compile time via `include_str!`) |
| `src/cli/commands.rs` | clap command definitions |
| `src/cli/mod.rs` | Command dispatch (`cmd_web`, `cmd_daemon`, etc.) |
| `src/daemon/mod.rs` | Daemon orchestrator, `DaemonState` |
| `src/discovery/` | mDNS peer discovery, `PeerTable` |
| `src/transfer/` | TCP transfer, protocol, chunking |
| `src/crypto/` | Noise Protocol handshake + key management |
| `Cargo.toml` | Dependencies |

## Important Note: HTML Rebuild

`static/index.html` is embedded into the binary at compile time via `include_str!`. Any change to the HTML **requires a recompile** to take effect — restart the workflow after editing it.

## Documentation

All docs are in `docs/`:

| Doc | Content |
|---|---|
| `docs/CLI-Reference.md` | All commands and flags including `web` |
| `docs/Architecture.md` | System design, layers, module structure |
| `docs/Protocol.md` | Wire format spec |
| `docs/Discovery.md` | mDNS/DNS-SD details |
| `docs/Building.md` | Build instructions and dev workflow |
| `docs/Development-Roadmap.md` | Phase status and future plans |
| `docs/Research/Decisions.md` | Architecture Decision Records (ADR-001 through ADR-010) |
| `docs/Research/Alternatives.md` | Comparison with AirDrop, LocalSend, etc. |

## User Preferences

- Keep docs updated when adding new CLI commands or changing architecture
- The web UI HTML (`static/index.html`) uses vanilla HTML/CSS/JS — no framework, no build step
- `#![forbid(unsafe_code)]` is enforced in `src/main.rs` — no unsafe code in this crate
- All log output uses `tracing` — no `println!` in library code
