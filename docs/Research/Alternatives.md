# Alternatives

> Comparison of AeroShare vs. existing LAN file transfer tools.

---

## Overview

| Tool | Discovery | Platform | Encryption | Resume | CLI | Web UI | Open Source | Notes |
|---|---|---|---|---|---|---|---|---|
| **AeroShare** | ✅ mDNS | Linux/macOS/Win | ✅ Noise | ✅ | ✅ | ✅ port 5000 | ✅ | **This project** |
| AirDrop | ✅ Apple proprietary | Apple only | ✅ | ❌ | ❌ | ❌ | ❌ | Ecosystem lock-in |
| LocalSend | ✅ mDNS | Linux/macOS/Win/Android | ✅ | ❌ | ❌ | ✅ | ✅ | GUI-only, Flutter |
| KDE Connect | ✅ mDNS | Linux/Android | ✅ | ❌ | ❌ | ❌ | ✅ | KDE-dependent, heavy |
| Magic Wormhole | ❌ (manual pairing) | Cross-platform | ✅ (PAKE) | ❌ | ✅ | ❌ | ✅ | Needs internet for relay |
| `nc` (netcat) | ❌ (manual IP) | Cross-platform | ❌ | ❌ | ✅ | ❌ | ✅ | No encryption, no UI |
| `rsync` | ❌ (manual path) | Cross-platform | ❌ (SSH wrapper) | ✅ | ✅ | ❌ | ✅ | Not auto-discovery |
| Snapdrop | ✅ (WebRTC) | Browser | ✅ | ❌ | ❌ | ✅ | ✅ | Needs internet STUN, no big files |
| Warp | ❌ (manual code) | Cross-platform | ✅ | ❌ | ✅ | ❌ | ❌ | Freemium, closed source |

---

## Detailed Comparison

### AirDrop (Apple)

| Aspect | AirDrop | AeroShare |
|---|---|---|
| Platform | Apple only | Linux, macOS, Windows |
| Protocol | Apple BLE + AWDL | mDNS + TCP |
| Encryption | Apple ECC | Noise Protocol |
| Open Source | ❌ | ✅ |
| Speed | Hardware-optimized | Full LAN speed |
| Browser access | ❌ | ✅ (port 5000) |

**AeroShare advantage**: Cross-platform. Works on Linux where AirDrop doesn't exist. Non-Apple phones can use the web UI.

---

### LocalSend

| Aspect | LocalSend | AeroShare |
|---|---|---|
| Platform | Mobile + Desktop + Web | Desktop CLI + Web UI for any device |
| UI | Flutter GUI | CLI + TUI + Browser UI |
| Protocol | REST API over HTTPS | Custom binary protocol + HTTP REST |
| Resume | ❌ | ✅ |
| CLI | ❌ | ✅ |
| Scriptable | ❌ | ✅ (`--json`, REST API) |

**AeroShare advantage**: Scriptable, lighter, designed for power users and automation. Browser UI available for devices that can't install apps.

---

### Magic Wormhole

| Aspect | Magic Wormhole | AeroShare |
|---|---|---|
| Network | Requires internet (relay server) | **No internet needed** |
| Setup | Manual code exchange | **Zero-config** |
| Speed | Limited by relay bandwidth | **Full LAN speed** |
| Large files | Slow (relay bottleneck) | **Direct P2P** |

**AeroShare advantage**: True offline capability, LAN speed, no third-party dependency.

---

### netcat (`nc`)

| Aspect | netcat | AeroShare |
|---|---|---|
| Setup | Must know IP + port | Zero-config discovery |
| Encryption | None | Noise Protocol (mandatory) |
| Resume | None | Chunked with resume |
| Progress | None | Progress bar + TUI |
| Multiple peers | Manual | Auto-discovery |
| Browser access | ❌ | ✅ |

**AeroShare advantage**: Everything. `nc` is a raw tool, AeroShare is a complete solution.

---

### Snapdrop

| Aspect | Snapdrop | AeroShare |
|---|---|---|
| Network | WebRTC (often needs STUN/internet) | Direct LAN TCP |
| File size | Browser memory limits (~2 GB) | Only disk-limited |
| Persistence | Vanishes on tab close | Daemon runs 24/7 |
| CLI | ❌ | ✅ |
| Offline | ❌ (needs STUN server) | ✅ (fully offline) |

**AeroShare advantage**: Fully offline, no size limit, persistent daemon, CLI and web UI together.

---

## Why Build AeroShare?

The existing landscape has a clear gap:

1. **CLI-native LAN transfer with auto-discovery** — No tool fills this niche
2. **Cross-platform** — AirDrop is Apple-only, LocalSend is GUI-only
3. **Offline-first** — Magic Wormhole needs internet
4. **Resumable transfers** — Almost no LAN tool supports this
5. **Custom protocol** — Optimized for LAN speeds (no HTTP overhead, no TLS handshake)
6. **Web UI** — Any device with a browser can participate without installing anything

---

## When to NOT use AeroShare

- **You need continuous folder sync** → Syncthing or rsync
- **You need cross-internet transfer** → Magic Wormhole or Syncthing
- **You need mobile send from a native app** → LocalSend or KDE Connect

AeroShare is the **CLI-native, scriptable, resumable LAN transfer tool with browser access** that sits between simple `nc` and heavy GUI apps.

---

## Related

- [[AeroShare]] — Project home
- [[Decisions]] — Architectural decisions influenced by this analysis
