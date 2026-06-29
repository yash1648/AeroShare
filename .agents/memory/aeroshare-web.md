---
name: AeroShare Web UI
description: Details about the web UI added to AeroShare for cross-device access
---

## What was added

New `aeroshare web` subcommand that starts:
1. The AeroShare daemon (mDNS peer discovery + TCP listener for incoming transfers)
2. An `axum` HTTP server on port 5000 with REST API + embedded browser UI

## Key files

- `src/web/mod.rs` — axum web server, all API handlers
- `static/index.html` — full browser UI (embedded at compile time via `include_str!`)
- `src/cli/commands.rs` — `WebArgs` struct
- `src/cli/mod.rs` — `cmd_web` handler (runs daemon + web server with tokio::select!)

## API endpoints

- `GET /` — HTML UI
- `GET /api/info` — machine hostname, LAN IP, version
- `GET /api/peers` — peers from daemon's PeerTable (updated by mDNS)
- `GET /api/history` — last 50 transfer history entries
- `GET /api/files` — list received files in output_dir
- `GET /api/files/:name` — download a received file
- `POST /api/send` — multipart upload → saves to tempfile → calls `send_file()`

## Important constraints

- HTML is embedded via `include_str!("../../static/index.html")` at compile time — any HTML changes require a rebuild to take effect
- The web server uses `WebState { daemon: Arc<RwLock<DaemonState>>, output_dir }` shared state
- `api_send` does NOT need access to daemon state (uses tempfile + connects directly to peer)
- Workflow: `cargo run -- web --auto-accept` on port 5000, webview output type

## Cross-platform fixes applied

- `hostname()` in `daemon/mod.rs` and `transfer/handler.rs`: `COMPUTERNAME` on Windows, `/etc/hostname` fallback on Unix
- `axum` + `tower-http` added to `Cargo.toml`

**Why:** The original tool used `HOSTNAME` env var which is not set on macOS or Windows by default.
