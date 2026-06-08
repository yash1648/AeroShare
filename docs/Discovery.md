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
Instance name: <hostname>-<random_suffix>
Port:          <dynamic, 49152-65535>
```

### TXT Records

| Key | Value | Example |
|---|---|---|
| `os` | Operating system | `linux`, `macos`, `windows` |
| `version` | AeroShare version | `0.1.0` |
| `hostname` | Machine hostname | `yash-laptop` |
| `capabilities` | Feature flags | `encrypted,resume,multicast` |
| `device_id` | Static identity fingerprint (SHA-256 of public key) | `a1b2c3d4...` |

### Example mDNS Record

```
aeroshare-yash-laptop._aeroshare._tcp.local.
    TXT "os=linux" "version=0.1.0" "hostname=yash-laptop"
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
     ├──► Query _aeroshare._tcp.local. (find existing peers)
     │       │
     │       ▼
     │   Receive responses ──► Add to peer list
     │
     └──► Listen for new registrations
             │
             ▼
         New peer joins ──► Add to peer list ──► Notify UI
```

### Probe (Startup)
```rust
// Pseudo-code
service.register("_aeroshare._tcp.local", port, txt_records)?;
for response in service.query("_aeroshare._tcp.local", Duration::from_secs(3)) {
    peer_list.insert(Peer::from(response));
}
```

---

## Peer Lifecycle

| Event | Action |
|---|---|
| **New peer discovered** | Add to `peer_list`, fire `PeerDiscovered` event |
| **Peer responds to query** | Update TTL, refresh timestamp |
| **TTL expires** (no response) | Mark as `Unreachable`, keep in list for 30s |
| **Peer sends goodbye** (TTL=0) | Remove from `peer_list` immediately |
| **Peer goes silent** (>30s) | Remove from `peer_list`, fire `PeerLost` event |

---

## Peer Data Structure

```rust
#[derive(Clone, Serialize, Deserialize)]
struct Peer {
    id: PeerId,                    // device_id from TXT record
    hostname: String,
    display_name: String,          // "Yash's Laptop"
    ip: Ipv4Addr,
    port: u16,
    os: String,
    version: semver::Version,
    capabilities: HashSet<Capability>,
    last_seen: Instant,
    is_reachable: bool,
}

#[derive(Hash, Eq, PartialEq, Serialize, Deserialize)]
struct PeerId(String);  // SHA-256 of static public key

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
# ┌─────────────────────┬──────────┬──────────┬────────┐
# │ Name                │ IP       │ OS       │ Status │
# ├─────────────────────┼──────────┼──────────┼────────┤
# │ Yash's Laptop       │ 192.168. │ linux    │ Online │
# │                     │ 1.42     │          │        │
# │ Office-PC           │ 192.168. │ windows  │ Online │
# │                     │ 1.15     │          │        │
# │ Media-Server        │ 192.168. │ linux    │ Away   │
# │                     │ 1.200    │          │        │
# └─────────────────────┴──────────┴──────────┴────────┘

# Continuous watch mode
aeroshare discover --watch

# Filter by OS
aeroshare discover --os linux

# Show details
aeroshare discover --verbose
```

---

## TUI Integration

In TUI mode, peers appear in a live-updating sidebar:

```
┌─────────────────────────────────┐
│  AeroShare v0.1.0              │
│  ┌───────────────────────────┐  │
│  │ Connected Peers (3)       │  │
│  │ ● Yash's Laptop   [linux] │  │
│  │ ● Office-PC      [win]   │  │
│  │ ○ Media-Server   [linux] │  │
│  └───────────────────────────┘  │
│  ┌───────────────────────────┐  │
│  │ Select peer → [Enter]     │  │
│  │ Send file   → [Ctrl+S]    │  │
│  │ Refresh     → [R]         │  │
│  └───────────────────────────┘  │
└─────────────────────────────────┘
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
