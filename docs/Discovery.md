# Peer Discovery

> mDNS/DNS-SD based zero-configuration peer discovery for AeroShare.

---

## How It Works

AeroShare uses **Multicast DNS (mDNS)** combined with **DNS Service Discovery (DNS-SD)** — the same technology behind Apple's Bonjour/AirDrop. No central server, no configuration, no DHCP dependency.

---

## Service Registration

Each AeroShare instance registers as:

```
Service type:  _aeroshare._tcp.local.
Instance name: aeroshare-<hostname>
Port:          <dynamic, 49152-65535>
```

### TXT Records

| Key | Value | Example |
|---|---|---|
| `os` | Operating system | `linux`, `macos`, `windows` |
| `version` | AeroShare version | `0.1.0` |
| `hostname` | Machine hostname | `yash-laptop` |
| `capabilities` | Feature flags | `encrypted,resume` |
| `device_id` | SHA-256 fingerprint of static public key | `a1b2c3d4...` |

### Example mDNS Record

```
aeroshare-yash-laptop.local. _aeroshare._tcp.local.
    TXT "os=linux" "version=0.1.0" "hostname=yash-laptop"
         "capabilities=encrypted,resume" "device_id=a1b2..."
    SRV 0 0 54231 yash-laptop.local.
    A   192.168.1.42
```

---

## Discovery Flow

```
Daemon Start
     │
     ├──► Register _aeroshare._tcp.local. (announce presence)
     │
     ├──► Browse _aeroshare._tcp.local. (find existing peers)
     │       │
     │       ▼
     │   ServiceResolved events ──► Convert to Peer ──► upsert into PeerTable
     │
     └──► Subscribe to live browse events
             │
             ▼
         New peer joins ──► upsert into PeerTable
```

---

## Peer Lifecycle

| Event | Action |
|---|---|
| **ServiceResolved** event received | Convert to `Peer`, `upsert` into `PeerTable` |
| **Peer responds** to ongoing browse | Update `last_seen_epoch`, set `is_reachable = true` |
| **TTL expires** (>30s since last seen) | Periodic expiry task removes stale peers |
| **Peer goes silent** | Evicted after 30s by expiry timer (runs every 15s) |

---

## Peer Data Structure

```rust
#[derive(Clone, Serialize, Deserialize)]
struct Peer {
    id: PeerId,                          // device_id from TXT record
    hostname: String,
    display_name: String,                // Same as hostname (Phase 1)
    ip: Ipv4Addr,
    port: u16,
    os: String,
    version: semver::Version,
    capabilities: HashSet<Capability>,
    last_seen_epoch: u64,                // Unix timestamp (not Instant)
    is_reachable: bool,
}

#[derive(Hash, Eq, PartialEq, Serialize, Deserialize)]
struct PeerId(String);                   // SHA-256 fingerprint of public key

enum Capability {
    Encrypted,
    Resume,
    Multicast,
    Clipboard,
}
```

---

## CLI Integration

```bash
# List all peers on the network
aeroshare discover

# Output:
# ┌──────────────┬───────────────┬──────────┬──────────┐
# │ Name         │ IP            │ OS       │ Status   │
# ├──────────────┼───────────────┼──────────┼──────────┤
# │ yash-laptop  │ 192.168.1.42  │ linux    │ Online   │
# │ office-pc    │ 192.168.1.15  │ windows  │ Online   │
# └──────────────┴───────────────┴──────────┴──────────┘
# 2 peer(s) found

# JSON output (for scripting)
aeroshare discover --json

# Filter by OS
aeroshare discover --os linux

# Longer discovery timeout
aeroshare discover --timeout 5
```

---

## Network Requirements

| Requirement | Detail |
|---|---|
| Protocol | mDNS (RFC 6762), DNS-SD (RFC 6763) |
| Multicast address | 224.0.0.251 (IPv4), FF02::FB (IPv6) |
| Port | 5353 UDP |
| Scope | Link-local (same subnet / broadcast domain) |
| Firewall | Must allow UDP 5353 and TCP (dynamic high port) |

---

## Limitations (v1)

- **Same subnet only** — mDNS doesn't cross routers. Cross-subnet is a v2 goal.
- **IPv4 primary** — IPv6 support is experimental
- **No relay mode** — For peers behind restrictive NATs
- **No authentication** — Any peer on the subnet can discover you (encryption still prevents eavesdropping)

---

## Related

- [[Architecture]] — How discovery fits in the system
- [[Protocol]] — What happens after discovery
- [[Decisions]] — ADR-002: Why mDNS over central registry
