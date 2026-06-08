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
# Output: AeroShare 0.1.0 (rustc 1.96.0, linux x86_64)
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

### Quick file transfer (localhost)

```bash
# Terminal 1: receiver
aeroshare daemon
# Output: Daemon running — waiting for connections (Ctrl+C to stop)

# Terminal 2: sender
aeroshare send ./test-file.bin --to "$(hostname)"
# Output: [2026-06-08T12:00:00Z INFO  aeroshare::cli] Connecting to 127.0.0.1:54231...
#         [2026-06-08T12:00:01Z INFO  aeroshare::transfer::handler] Transfer complete!
```

### Folder transfer across LAN

```bash
# Machine A (receiver)
aeroshare receive --output ~/Downloads

# Machine B (sender)
aeroshare send ./project-folder/ --to "Machine-A"
# Sender archives to project-folder.tar, receiver auto-extracts
```

### scripting with JSON output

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
