# Alternatives

> Comparison of AeroShare vs. existing LAN file transfer tools.

---

## Overview

| Tool | Discovery | Platform | Encryption | Resume | CLI | Open Source | Notes |
|---|---|---|---|---|---|---|---|
| **AeroShare** | ✅ mDNS | Linux/macOS/Win | ✅ Noise | ✅ | ✅ | ✅ | **This project** |
| AirDrop | ✅ Apple proprietary | Apple only | ✅ | ❌ | ❌ | ❌ | Ecosystem lock-in |
| LocalSend | ✅ mDNS | Linux/macOS/Win/Android | ✅ | ❌ | ❌ | ✅ | GUI-only, Flutter |
| KDE Connect | ✅ mDNS | Linux/Android | ✅ | ❌ | ❌ | ✅ | KDE-dependent, heavy |
| Magic Wormhole | ❌ (manual pairing) | Cross-platform | ✅ (PAKE) | ❌ | ✅ | ✅ | Needs internet for relay |
| `nc` (netcat) | ❌ (manual IP) | Cross-platform | ❌ | ❌ | ✅ | ✅ | No encryption, no UI |
| `rsync` | ❌ (manual path) | Cross-platform | ❌ (SSH wrapper) | ✅ | ✅ | ✅ | Not auto-discovery |
| Snapdrop | ✅ (WebRTC) | Browser | ✅ | ❌ | ❌ | ✅ | Needs browser, no big files |
| Warp | ❌ (manual code) | Cross-platform | ✅ | ❌ | ✅ | ❌ | Freemium, closed source |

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

**AeroShare advantage**: Cross-platform. Works on Linux where AirDrop doesn't exist.

---

### LocalSend

| Aspect | LocalSend | AeroShare |
|---|---|---|
| Platform | Mobile + Desktop + Web | Desktop (CLI-first) |
| UI | Flutter GUI | CLI + TUI |
| Protocol | REST API over HTTPS | Custom binary protocol |
| Resume | ❌ | ✅ (Phase 2) |
| CLI | ❌ | ✅ |

**AeroShare advantage**: Scriptable, lighter, designed for power users and automation.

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

**AeroShare advantage**: Everything. `nc` is a raw tool, AeroShare is a complete solution.

---

### Snapdrop

| Aspect | Snapdrop | AeroShare |
|---|---|---|
| Network | WebRTC (often needs STUN) | Direct LAN TCP |
| File size | Browser memory limits (2GB) | Only disk-limited |
| Persistence | Vanishes on tab close | Daemon runs 24/7 |
| CLI | ❌ | ✅ |

**AeroShare advantage**: No browser needed, no size limit, persistent daemon.

---

## Why Build AeroShare?

The existing landscape has a clear gap:

1. **CLI-native LAN transfer with auto-discovery** — No tool fills this niche
2. **Cross-platform** — AirDrop is Apple-only, LocalSend is GUI-only
3. **Offline-first** — Magic Wormhole needs internet
4. **Resumable transfers** — Almost no LAN tool supports this
5. **Custom protocol** — Optimized for LAN speeds (no HTTP overhead, no TLS handshake)

---

## When to NOT use AeroShare

- **You need mobile phone transfer** → LocalSend or KDE Connect
- **You need cross-internet transfer** → Magic Wormhole or Syncthing
- **You need continuous folder sync** → Syncthing or rsync
- **You prefer a GUI** → LocalSend or Warp

AeroShare is the **CLI-native, scriptable, resumable LAN transfer tool** that sits between simple `nc` and heavy GUI apps.

---

## Related

- [[AeroShare]] — Project home
- [[Decisions]] — Architectural decisions influenced by this analysis
