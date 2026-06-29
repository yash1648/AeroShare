# Contributing to AeroShare

Thanks for your interest! AeroShare is an open-source LAN file transfer tool, and contributions of all kinds are welcome.

---

## Quick Start

```bash
git clone https://github.com/yash1648/aeroshare.git
cd aeroshare
cargo build
cargo test
```

See [Building.md](docs/Building.md) for detailed build instructions and feature flags.

---

## Development Workflow

1. **Pick an issue** — or open a new one to discuss your idea first
2. **Fork and branch** — `git checkout -b feature/my-feature`
3. **Make changes** — follow the code style (see below)
4. **Test** — `cargo test` and `cargo clippy --all-features -- -D warnings`
5. **Commit** — write clear, descriptive commit messages
6. **Push and PR** — open a pull request against `main`

---

## Code Style

- **Rust edition 2024** — the project uses `edition = "2024"` in Cargo.toml
- **Async with tokio** — all I/O is async, no blocking calls
- **Functional where natural** — prefer iterators, `Option`/`Result` combinators over imperative loops
- **No unsafe** — zero `unsafe` code allowed
- **Doc comments** — all public items have `///` docs; use `//!` for module-level docs
- **Tracing** — structured logging with `tracing` (not `println!` or `eprintln!` in library code)

### Formatting

```bash
cargo fmt --check    # Verify formatting
cargo clippy --all-features -- -D warnings   # Lint check
```

---

## Project Structure

```
src/
├── main.rs           # Entrypoint
├── config.rs         # TOML config (load/save/defaults)
├── notify.rs         # Desktop notifications (feature-gated)
├── daemon/           # Daemon orchestrator, shared state (DaemonState)
├── discovery/        # mDNS peer discovery, PeerTable
├── transfer/         # TCP transfer, protocol, chunking, handler
├── crypto/           # Noise handshake, key management
├── cli/              # CLI commands and dispatch (incl. cmd_web)
├── tui/              # Terminal UI (feature-gated)
└── web/              # axum HTTP server, REST API, WebState

static/
└── index.html        # Browser UI — embedded at compile time via include_str!
                      # NOTE: changes here require a recompile
```

---

## Testing

```bash
# Unit tests
cargo test

# With logging
RUST_LOG=debug cargo test

# Lint
cargo clippy --all-features -- -D warnings

# Format check
cargo fmt --check
```

---

## Pull Request Guidelines

- Keep PRs focused on a single concern
- Include tests for new functionality
- Update docs if the CLI, protocol, or architecture changes
- No breaking changes without prior discussion
- Rebase on `main` before final review

---

## Communication

- **Issues**: Bug reports, feature requests, design discussions
- **PR comments**: Code review feedback
- No formal chat channel yet — issues are the best place to reach the maintainers.

---

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
