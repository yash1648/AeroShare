# CLI Reference

> Complete command reference for `aeroshare`.

---

## Global Flags

| Flag | Description | Default |
|---|---|---|
| `--config-dir` | Path to config directory | `~/.config/aeroshare/` |
| `--data-dir` | Path to data directory | `~/.local/share/aeroshare/` |
| `--log-level` | Log level (trace/debug/info/warn/error) | `info` |
| `--no-color` | Disable colored output | `false` |
| `-v`, `--verbose` | Increase verbosity | — |

---

## Commands

### `aeroshare daemon`

Start the background daemon (listener + discovery).

```bash
# Default (foreground)
aeroshare daemon

# Daemonize (background process)
aeroshare daemon --background

# With custom port range
aeroshare daemon --port-range 50000-51000

# Write PID file
aeroshare daemon --pid-file /tmp/aeroshare.pid
```

| Flag | Description | Default |
|---|---|---|
| `--background` | Fork to background | `false` |
| `--port-range` | TCP port range for transfers | `49152-65535` |
| `--max-transfers` | Max concurrent transfers | `4` |
| `--pid-file` | Write PID to file | — |

---

### `aeroshare discover`

Discover peers on the local network.

```bash
# Quick scan (3 seconds)
aeroshare discover

# Continuous watch mode
aeroshare discover --watch

# Filter by OS
aeroshare discover --os linux

# JSON output (for scripting)
aeroshare discover --json

# Verbose details
aeroshare discover --verbose
```

| Flag | Description | Default |
|---|---|---|
| `--watch` | Continuously watch for peers | `false` |
| `--timeout` | Discovery timeout in seconds | `3` |
| `--os` | Filter by operating system | — |
| `--json` | Output as JSON | `false` |

---

### `aeroshare send`

Send a file or directory to a peer.

```bash
# Send to peer by name
aeroshare send ~/photos/vacation.jpg --to "Yash's Laptop"

# Send to peer by IP (bypass discovery)
aeroshare send ./project.zip --ip 192.168.1.42

# Send a directory (auto-archived)
aeroshare send ./documents/ --to office-pc --compress

# Send with progress bar (non-TUI)
aeroshare send video.mp4 --to media-server --progress

# Multiple files
aeroshare send *.jpg --to "Yash's Laptop"
```

| Flag | Description | Default |
|---|---|---|
| `--to` | Peer display name | — |
| `--ip` | Peer IP address (skip discovery) | — |
| `--port` | Peer port (with `--ip`) | `0` |
| `--compress` | Compress directories before send | `false` |
| `--encrypt` | Force encryption | `true` |
| `--progress` | Show progress bar | `true` |
| `--speed-limit` | Bandwidth limit (KB/s) | `0` (unlimited) |

---

### `aeroshare receive`

Set up to receive files (typically auto-started by daemon).

```bash
# Set download directory
aeroshare receive --output ~/Downloads/AeroShare/

# Accept from specific peer only
aeroshare receive --from "Yash's Laptop"

# Auto-accept (no prompt)
aeroshare receive --auto-accept

# Reject files larger than 1GB
aeroshare receive --max-size 1G
```

| Flag | Description | Default |
|---|---|---|
| `--output` | Download directory | `~/Downloads/AeroShare/` |
| `--from` | Only accept from specific peer | `*` (any) |
| `--auto-accept` | Accept without prompting | `false` |
| `--max-size` | Max file size | `0` (unlimited) |

---

### `aeroshare status`

View daemon and transfer status.

```bash
# Overall status
aeroshare status

# Active transfers
aeroshare status --transfers

# Peer list
aeroshare status --peers

# JSON output
aeroshare status --json

# Continuous monitoring
aeroshare status --watch
```

---

### `aeroshare cancel`

Cancel an active transfer.

```bash
# Cancel by transfer ID
aeroshare cancel --id abc123

# Cancel all transfers to a peer
aeroshare cancel --peer "Office-PC"

# Cancel all
aeroshare cancel --all
```

---

### `aeroshare config`

Manage configuration.

```bash
# View current config
aeroshare config show

# Set value
aeroshare config set download-dir ~/Downloads/AeroShare

# Set bandwidth limit
aeroshare config set speed-limit 5000

# Reset to defaults
aeroshare config reset
```

---

### `aeroshare version`

Show version information.

```bash
aeroshare version
# Output: AeroShare 0.1.0 (rustc 1.85.0, linux x86_64)
```

---

## Examples

### Quick file transfer

```bash
# Machine A (Receiver - daemon already running)
aeroshare daemon

# Machine B (Sender)
aeroshare send report.pdf --to "Office-PC"

# Output:
# ─────────────────────────────────────────────
#  Sending: report.pdf (2.4 MB)
#  To: Office-PC (192.168.1.15:54231)
#  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 100% 2.4MB
#  Transferred in 0.4s (6.0 MB/s)
#  ✓ Transfer complete — SHA-256 verified
```

### Transfer entire project directory

```bash
aeroshare send ./aeroshare/ --to "Yash's Laptop" --compress

# Output:
# ─────────────────────────────────────────────
#  Archiving: ./aeroshare/ → /tmp/aeroshare.tar.gz
#  Sending: aeroshare.tar.gz (156 KB)
#  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ 100% 156KB
#  ✓ Transfer complete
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
| `1` | General error |
| `2` | Peer not found |
| `3` | Transfer cancelled by user |
| `4` | Disk full on receiver |
| `5` | Checksum mismatch |
| `6` | Peer unreachable |
| `7` | Transfer already in progress |
| `8` | Protocol version mismatch |

---

## Related

- [[Building]] — How to build the CLI
- [[Development-Roadmap]] — Upcoming CLI features
- [[Architecture]] — How CLI talks to daemon
