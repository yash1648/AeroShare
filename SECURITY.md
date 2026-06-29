# Security Policy

## Supported Versions

| Version | Supported |
|---|---|
| `1.0.x` | ✅ Active |
| `< 1.0` | ❌ No patches |

---

## Reporting a Vulnerability

**Please do not open a public GitHub issue for security vulnerabilities.**

Report privately by emailing the maintainer or opening a [GitHub Security Advisory](https://github.com/yash1648/aeroshare/security/advisories/new).

Include:
- A description of the vulnerability and its potential impact
- Steps to reproduce (proof of concept if possible)
- Affected version(s)
- Any suggested mitigations you've identified

You will receive an acknowledgement within **72 hours** and a status update within **7 days**.

---

## Security Model

AeroShare is designed for **trusted LAN environments**. Understanding the threat model helps you use it safely.

### What AeroShare protects against

| Threat | Mitigation |
|---|---|
| Eavesdropping on the network | All file data encrypted with **ChaCha20-Poly1305** after Noise Protocol XX handshake |
| Man-in-the-middle (active MITM) | Static identity keypair — peer fingerprint (`device_id`) is visible in `aeroshare discover` and can be verified out-of-band |
| Corrupted files | SHA-256 checksum verified on every transfer; mismatched files are deleted |
| Runaway transfers | Per-connection semaphore limits concurrent transfers (`--max-transfers`) |
| Oversized uploads | `--max-size` flag rejects files above the configured limit |
| Unwanted senders | `--from <fingerprint>` restricts incoming connections to a specific peer |

### What AeroShare does NOT protect against

| Limitation | Notes |
|---|---|
| **Untrusted LAN peers** | Any AeroShare peer on the same subnet can initiate a transfer. Use `--from` to restrict. |
| **No web UI authentication** | The HTTP server on port 5000 has no login/PIN. Do not run `aeroshare web` on public or untrusted networks. |
| **mDNS metadata exposure** | Hostname, OS, version, and device fingerprint are broadcast in plaintext via mDNS TXT records to anyone on the subnet. |
| **Local privilege escalation** | AeroShare runs as the current user and writes files to the configured output directory. It does not sandbox received files. |
| **Cross-subnet attacks** | mDNS is link-local, so cross-router threats do not apply in normal deployments. |

### Recommended safe usage

- Run on **trusted home or office LAN** segments only.
- Use `--from <fingerprint>` when running `aeroshare daemon` or `aeroshare web` in shared environments.
- Use `--max-size` to prevent unexpectedly large files from filling disk.
- Verify the `device_id` fingerprint shown in `aeroshare discover` matches the expected peer before accepting sensitive transfers.
- Do not expose port 5000 (web UI) or the TCP transfer port to the public internet via port forwarding.

---

## Cryptographic Primitives

| Primitive | Library | Purpose |
|---|---|---|
| Key exchange | Noise Protocol XX (`snowstorm` crate → `snow`) | Session establishment, forward secrecy |
| Symmetric encryption | ChaCha20-Poly1305 | Authenticated encryption of all frame payloads |
| Hash / integrity | SHA-256 (`sha2` crate) | End-of-transfer checksum |
| Key storage | Raw bytes on disk (`~/.config/aeroshare/identity.key`) | Persistent static identity |

AeroShare uses **pure-Rust cryptography** — no OpenSSL, no system crypto libraries.

---

## Disclosure Policy

- Vulnerabilities will be patched in a new release as soon as a fix is ready.
- A security advisory will be published on GitHub with CVE (if applicable) once the fix is released.
- Credit will be given to reporters unless anonymity is requested.
