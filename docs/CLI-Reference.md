# CLI Reference

> Complete command reference for `aeroshare`. Legend: ✅ implemented, 🚧 stub (Phase 2).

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
| `--background` | Fork to background | `false` | 🚧 |
| `--pid-file` | Write PID to file | — | 🚧 |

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
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--json` | Output as JSON | `false` | ✅ |
| `--os` | Filter by operating system | — | ✅ |
| `--timeout` | Discovery timeout in seconds | `3` | ✅ |
| `--watch` | Continuously watch for peers | `false` | 🚧 |

---

### ✅ `aeroshare send`

Send a file to a peer.

```bash
# Send to peer by name (resolves via mDNS)
aeroshare send ~/photo.jpg --to "yash-laptop"

# Send to peer by IP (bypass discovery)
aeroshare send ./project.zip --ip 192.168.1.42 --port 54231
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--to` | Peer display name or hostname | — | ✅ |
| `--ip` | Peer IP address (skip discovery) | — | ✅ |
| `--port` | Peer port (with `--ip`) | — | ✅ |
| `--compress` | Compress directories before send | `false` | 🚧 |
| `--progress` | Show progress bar | `true` | 🚧 |
| `--speed-limit` | Bandwidth limit (KB/s) | `0` | 🚧 |

> **Phase 1**: Sends a single file per invocation. Multiple files, compression, and progress bar coming in Phase 2.

---

### ✅ `aeroshare receive`

Wait for incoming transfers (runs daemon in receive mode).

```bash
# Default (downloads to temp dir)
aeroshare receive

# Specify download directory
aeroshare receive --output ~/Downloads/
```

| Flag | Description | Default | Status |
|---|---|---|---|
| `--output` | Download directory | `~/Downloads/AeroShare/` | 🚧 |
| `--from` | Only accept from specific peer | — | 🚧 |
| `--auto-accept` | Accept without prompting | `false` | 🚧 |
| `--max-size` | Max file size | `0` | 🚧 |

> **Phase 1**: Receive runs the daemon and accepts files to a temp directory. Output directory and filtering flags are parsed but not yet wired.

---

### 🚧 `aeroshare status`

View daemon and transfer status. *Not yet implemented.*

```bash
aeroshare status
# Output: 🚧 status command — not yet implemented
```

| Flag | Description | Status |
|---|---|---|
| `--transfers` | Show active transfers | 🚧 |
| `--peers` | Show peer list | 🚧 |
| `--json` | JSON output | 🚧 |
| `--watch` | Continuous monitoring | 🚧 |

---

### 🚧 `aeroshare cancel`

Cancel an active transfer. *Not yet implemented.*

```bash
aeroshare cancel
# Output: 🚧 cancel command — not yet implemented
```

| Flag | Description | Status |
|---|---|---|
| `--id` | Cancel by transfer ID | 🚧 |
| `--peer` | Cancel all transfers to a peer | 🚧 |
| `--all` | Cancel all transfers | 🚧 |

---

### 🚧 `aeroshare config`

Manage configuration. *Not yet implemented.*

```bash
aeroshare config
# Output: 🚧 config command — not yet implemented
```

| Subcommand | Description | Status |
|---|---|---|
| `show` | View current config | 🚧 |
| `set` | Set a config value | 🚧 |
| `reset` | Reset to defaults | 🚧 |

---

### ✅ `aeroshare version`

Show version information.

```bash
aeroshare version
# Output: AeroShare 0.1.0 (rustc 1.96.0, linux x86_64)
```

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

### Real LAN transfer

```bash
# Machine A (receiver — daemon already running)
aeroshare daemon

# Machine B (sender)
aeroshare send report.pdf --to "office-pc"
```

### Scripting with JSON output

```bash
# Get peer list as JSON
PEERS=$(aeroshare discover --json)
echo $PEERS | jq '.[].hostname'

# Send file using first peer
FIRST=$(echo $PEERS | jq -r '.[0].display_name')
aeroshare send backup.sql --to "$FIRST"
```

---

## Exit Codes

| Code | Meaning |
|---|---|
| `0` | Success |
| `1` | General error / peer not found / transfer failed |

> Expanded exit codes (disk full, checksum mismatch, etc.) planned for Phase 2.

---

## Related

- [[Building]] — How to build the CLI
- [[Development-Roadmap]] — Upcoming CLI features
- [[Architecture]] — How CLI talks to daemon
