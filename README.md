# Vela — Rust-First Android Music Streaming Client

A **brand-new, greenfield Rust + Android project** (not a fork of `eXMusic`) engineered with a completely different 6-crate workspace architecture and a new **Obsidian Aurora** design system, targeting full feature parity with `exilonium/eXMusic`.

## Workspace Architecture

| Crate | Purpose |
|---|---|
| `crates/vela-domain` | Zero-dependency JSON engine, all 14 eXMusic v32 entities, preferences, 12 lyrics source enums |
| `crates/vela-storage` | Exact SQLite v32 DDL, LRU offline cache manager, Exportify/TuneMyMusic CSV importer, snapshot backup |
| `crates/vela-cipher` | Native Rust `zemer-cipher` parity: config schema validator, STS extractor, sig/n ops, recovery policy |
| `crates/vela-providers` | InnerTube fallback chain, 12 lyrics source URL builders, enhanced word-synced LRC parser, SponsorBlock (9 categories), GitHub updater |
| `crates/vela-audio` | Queue state machine (play next, enqueue, remove/undo, repeat/shuffle), equal-power crossfade, normalization, skip-silence RMS, SponsorBlock skip trigger |
| `crates/vela-ffi` | C-ABI JSON RPC bridge (`libvela_core.so`) |

## Build & Test

```bash
# Run all unit tests across all 6 Rust crates
cargo test --workspace

# Build native ARM64 shared library for Android
cargo build --release -p vela-ffi
```

## Design System & Docs
- [docs/replica-recon.md](docs/replica-recon.md)
- [docs/architecture.md](docs/architecture.md)
- [.interface-design/system.md](.interface-design/system.md)
