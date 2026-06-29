# CLI Reference

> Complete command reference for `aeroshare`. Legend: ✅ implemented, 🚧 not yet wired, 🟡 partial.

---

## Global Flags

| Flag | Description | Default |
|---|---|---|
| `--config-dir` | Path to config directory | `~/.config/aeroshare/` |
| `--data-dir` | Path to data directory | `~/.local/share/aeroshare/` |
| `--log-level` | Log level (trace/debug/info/warn/error) | `info` |
| `--no-color` | Disable colored output | `false` |
| `-v`, `--verbose` | Increase verbosity | 0 |

---

## Commands

### ✅ `aeroshare web`

Start the web UI server and daemon together. Opens a browser-accessible interface on port 5000 — any phone, tablet, or PC on the LAN can send and receive files through their browser without installing AeroShare.

```bash
# Default (port 5000, auto-accept off)
aeroshare web

# Custom port
aeroshare web --port 8080

# Auto-accept all incoming transfers
aeroshare web --auto-accept

# Custom download directory
aeroshare web --output ~/Incoming/
```

```
Browser: http://<your-lan-ip>:5000
```

The web UI provides:
- **Peers panel** — live list of AeroShare peers found on the LAN (auto-refreshes every 6 s)
- **Send panel** — drag-and-drop or click-to-browse file upload; select peer from dropdown or enter IP manually
- **Received files** — list of all files received, with download links
- **Transfer history** — full log of all past sends and receives

#### Web API (JSON REST)

The web server also exposes a REST API for scripting:

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/api/info` | Machine hostname, LAN IP, version, output dir |
| `GET` | `/api/peers` | Live list of peers from mDNS discovery |
| `GET` | `/api/history` | Last 50 transfer history entries |
| `GET` | `/api/files` | List of files in the download directory |
| `GET` | `/api/files/:name` | Download a received file |
| `POST` | `/api/send` | Send a file (multipart form: `file`, `peer_ip`, `peer_port`) |

```bash
# Example: get peer list
curl http://localhost:5000/api/peers

# Example: get machine info
curl http://localhost:5000/api/info
# {"hostname":"my-laptop","ip":"192.168.1.42","version":"1.0.0","output_dir":"/home/user/Downloads/AeroShare"}
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--port` | HTTP server port | `5000` | ✅ |
| `--output` | Download directory | `~/Downloads/AeroShare/` | ✅ |
| `--auto-accept` | Accept without prompting | `false` | ✅ |
| `--from` | Only accept from specific peer fingerprint | — | ✅ |
| `--max-size` | Max file size in bytes (0 = unlimited) | `0` | ✅ |
| `--port-range` | TCP port range for transfers | `49152-65535` | ✅ |
| `--max-transfers` | Max concurrent transfers | `4` | ✅ |

---

### ✅ `aeroshare daemon`

Start the background daemon (listener + discovery). Runs in the foreground until Ctrl+C.

```bash
# Default (foreground)
aeroshare daemon

# With custom port range
aeroshare daemon --port-range 50000-51000

# With custom max concurrent transfers
aeroshare daemon --max-transfers 8
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--port-range` | TCP port range for transfers | `49152-65535` | ✅ |
| `--max-transfers` | Max concurrent transfers | `4` | ✅ |
| `--background` | Fork to background | `false` | ✅ |
| `--pid-file` | Write PID to file | — | ✅ |
| `--from` | Only accept from specific peer fingerprint | — | ✅ |
| `--auto-accept` | Accept without prompting | `false` | ✅ |
| `--max-size` | Max file size in bytes (0 = unlimited) | `0` | ✅ |

---

### ✅ `aeroshare discover`

Discover peers on the local network.

```bash
# Quick scan (3 seconds)
aeroshare discover

# JSON output (for scripting)
aeroshare discover --json

# Filter by OS
aeroshare discover --os linux

# Custom timeout
aeroshare discover --timeout 5

# Watch for peers as they appear
aeroshare discover --watch
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--json` | Output as JSON | `false` | ✅ |
| `--os` | Filter by operating system | — | ✅ |
| `--timeout` | Discovery timeout in seconds | `3` | ✅ |
| `--watch` | Continuously watch for peers | `false` | ✅ |

---

### ✅ `aeroshare send`

Send a file, directory, or multiple files to a peer.

```bash
# Send single file by peer name
aeroshare send ~/photo.jpg --to "yash-laptop"

# Send by IP (bypass discovery)
aeroshare send ./project.zip --ip 192.168.1.42 --port 54231

# Send a directory (auto-archived to tar)
aeroshare send ./my-project/ --to "office-pc"

# Send multiple files
aeroshare send a.txt b.txt c.txt --to "server"
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--to` | Peer display name or hostname | — | ✅ |
| `--ip` | Peer IP address (skip discovery) | — | ✅ |
| `--port` | Peer port (with `--ip`) | — | ✅ |
| `--progress` | Show progress bar | `true` | ✅ |
| `--compress` | Gzip-compress directory archives | `false` | ✅ |
| `--speed-limit` | Bandwidth limit in KB/s (0 = unlimited) | `0` | ✅ |

> Directories and multiple files are automatically bundled into a `tar` archive before transfer. The receiver extracts them on arrival.

---

### ✅ `aeroshare receive`

Wait for incoming transfers (runs daemon in receive mode).

```bash
# Default (downloads to configured directory)
aeroshare receive

# Specify download directory
aeroshare receive --output ~/Downloads/
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--output` | Download directory | `~/Downloads/AeroShare/` | ✅ |
| `--from` | Only accept from specific peer fingerprint | — | ✅ |
| `--auto-accept` | Accept without prompting | `false` | ✅ |
| `--max-size` | Max file size in bytes (0 = unlimited) | `0` | ✅ |

> The daemon's output directory can be set via config (`aeroshare config set download-dir ~/Downloads`) or the `--output` flag. `~` is expanded automatically.

---

### ✅ `aeroshare status`

View daemon status, incomplete transfers, and peer info.

```bash
# Basic status
aeroshare status

# Show incomplete transfers
aeroshare status --transfers

# Show peers via quick mDNS scan
aeroshare status --peers

# JSON output (for scripting)
aeroshare status --json
```

```
── Daemon ──────────────────────────────────
  Status:   running
  PID:      12345
  Port:     54231
  Hostname: my-laptop
  Device:   a1b2c3d4..e5f6g7h8
  Uptime:   360s

── Incomplete Transfers ────────────────────
  (none)

── Peers (quick scan) ──────────────────────
  office-pc at 192.168.1.100:54231 (linux 0.1.0)
```

| Flag | Description | Status |
|---|---|---|
| `--transfers` | Show incomplete transfers | ✅ |
| `--peers` | Quick peer scan (3s) | ✅ |
| `--json` | JSON output | ✅ |
| `--watch` | Continuous monitoring | ❌ |

---

### ✅ `aeroshare cancel`

Cancel an active or incomplete transfer.

```bash
# Cancel by transfer ID
aeroshare cancel --id "550e8400-e29b-41d4-a716-446655440000"

# Cancel all transfers involving a peer
aeroshare cancel --peer "office-pc"

# Cancel everything
aeroshare cancel --all
```

| Flag | Description | Status |
|---|---|---|
| `--id` | Cancel by transfer ID | ✅ |
| `--peer` | Cancel all transfers to a peer | ✅ |
| `--all` | Cancel all transfers | ✅ |

> Cancel writes a request file that the daemon picks up within 5 seconds. Resume state files are also cleaned up.

---

### ✅ `aeroshare history`

View transfer history.

```bash
# Show last 10 transfers
aeroshare history

# Show last 50
aeroshare history --limit 50

# Filter by direction
aeroshare history --direction send
aeroshare history --direction receive

# JSON output (for scripting)
aeroshare history --json
```

```
── Transfer History (last 3) ─────────────
  ↑  1712345678  photo.jpg                 1.23 MB  office-pc
  ↓  1712345778  report.pdf                456.00 KB server
  ↑  1712345878  my-project.tar             5.67 MB  office-pc
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--limit` | Max entries to show | `10` | ✅ |
| `--direction` | Filter by `send` or `receive` | — | ✅ |
| `--json` | JSON output | `false` | ✅ |

> History is stored as append-only JSONL at `~/.local/share/aeroshare/history.jsonl`. Compatible with `jq` and other line-oriented tools.

---

### ✅ `aeroshare config`

Manage configuration.

```bash
# View current config
aeroshare config show

# Set a value
aeroshare config set download-dir ~/Downloads
aeroshare config set port-range 50000-51000
aeroshare config set max-transfers 8

# Reset to defaults
aeroshare config reset
```

| Subcommand | Description | Status |
|---|---|---|
| `show` | View current config (TOML) | ✅ |
| `set <key> <value>` | Set a config value | ✅ |
| `reset` | Reset to defaults | ✅ |

| Key | Type | Default | Description |
|---|---|---|---|
| `port-range` | string | `49152-65535` | TCP port range for listener |
| `max-transfers` | integer | `4` | Max concurrent transfers |
| `download-dir` | string | `~/Downloads/AeroShare/` | Default download directory |

> Config is stored at `~/.config/aeroshare/config.toml`. The `~` in download-dir is expanded automatically.

---

### ✅ `aeroshare version`

Show version information.

```bash
aeroshare version
# Output: AeroShare 1.0.0 (rustc unknown, linux)
```

---

### ✅ `aeroshare tui`

Launch the terminal UI with the daemon running in the background.

```bash
# Default
aeroshare tui

# With custom port range and max transfers
aeroshare tui --port-range 50000-51000 --max-transfers 8

# With receive filters
aeroshare tui --auto-accept --from <fingerprint> --max-size 1073741824
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--port-range` | TCP port range for listener | `49152-65535` | ✅ |
| `--max-transfers` | Max concurrent transfers | `4` | ✅ |
| `--output` | Download directory | — | ✅ |
| `--from` | Only accept from specific peer fingerprint | — | ✅ |
| `--auto-accept` | Accept without prompting | `false` | ✅ |
| `--max-size` | Max file size in bytes (0 = unlimited) | `0` | ✅ |

> Requires building with `--features tui` or `--features full`. The TUI has three panels: **Peers** (discovered peers list), **Transfers** (active transfers with progress), and **Help** (keybindings reference). Use `aeroshare send` from another terminal while the TUI is running.

---

### ✅ `aeroshare completions <shell>`

Generate shell completion scripts for your shell.

```bash
# Bash
aeroshare completions bash > ~/.aeroshare-completion.bash
echo "source ~/.aeroshare-completion.bash" >> ~/.bashrc

# Zsh
aeroshare completions zsh > ~/.aeroshare-completion.zsh
echo "source ~/.aeroshare-completion.zsh" >> ~/.zshrc

# Fish
aeroshare completions fish > ~/.config/fish/completions/aeroshare.fish
```

| Argument | Description | Status |
|---|---|---|
| `bash` | Bash completions | ✅ |
| `zsh` | Zsh completions | ✅ |
| `fish` | Fish completions | ✅ |
| `powershell` | PowerShell completions | ✅ |
| `elvish` | Elvish completions | ✅ |

---

### ✅ `aeroshare man`

Generate the man page. Writes to stdout by default, or to a file with `--output`.

```bash
# Print to stdout
aeroshare man | man -l -

# Write to file
aeroshare man --output /usr/local/share/man/man1/aeroshare.1
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--output` | Output file path | stdout | ✅ |

---

## Examples

### Browser-based transfer (any device on the LAN)

```bash
# Machine A: start web server
aeroshare web --auto-accept

# Any other device: open http://<Machine-A-IP>:5000 in a browser
# — drag and drop a file, select the peer, click Send
```

### Quick file transfer (two CLI machines)

```bash
# Terminal 1: receiver
aeroshare daemon
# Output: Daemon running — waiting for connections (Ctrl+C to stop)

# Terminal 2: sender
aeroshare send ./test-file.bin --to "$(hostname)"
```

### Folder transfer across LAN

```bash
# Machine A (receiver)
aeroshare receive --output ~/Downloads

# Machine B (sender)
aeroshare send ./project-folder/ --to "Machine-A"
# Sender archives to project-folder.tar, receiver auto-extracts
```

### Scripting with JSON output

```bash
# Get peer list as JSON
PEERS=$(aeroshare discover --json)
echo $PEERS | jq '.[].hostname'

# Send file using first peer
FIRST=$(echo $PEERS | jq -r '.[0].display_name')
aeroshare send backup.sql --to "$FIRST"

# Get transfer history as JSON
aeroshare history --limit 5 --json | jq '.[].file_name'
```

### Query the web API from shell

```bash
# Who is on the network?
curl -s http://localhost:5000/api/peers | jq '.[].hostname'

# Machine info
curl -s http://localhost:5000/api/info

# List received files
curl -s http://localhost:5000/api/files

# Send a file via API
curl -X POST http://localhost:5000/api/send \
  -F "file=@report.pdf" \
  -F "peer_ip=192.168.1.42" \
  -F "peer_port=54231"
```

---

## Feature Flags

AeroShare uses Cargo feature flags for optional functionality:

| Feature | Dependencies | Description |
|---|---|---|
| `tui` | ratatui, crossterm | Terminal UI (`aeroshare tui`) |
| `notify` | notify-rust | Desktop notifications on transfer complete |
| `systemd` | sd-notify | systemd service integration (`Type=notify`) |
| `full` | All of the above | Everything enabled |

```bash
# Build with everything
cargo build --features full

# Build with specific features
cargo build --features "tui notify"
cargo build --features "tui systemd"
```

> The web UI (`aeroshare web`) is always included — it uses `axum` which is compiled into the default binary without a feature flag.

---

## Exit Codes

| Code | Meaning |
|---|---|
| `0` | Success |
| `1` | General error / peer not found / transfer failed |

---

## Related

- [[Building]] — How to build the CLI
- [[Development-Roadmap]] — Upcoming CLI features
- [[Architecture]] — How CLI talks to daemon
