# Vela

A music app for Android: a Rust core (`vela-domain`, `vela-storage`, `vela-cipher`,
`vela-providers`, `vela-audio`, `vela-ffi`) behind a thin Java host and a self-contained
web UI (`android/app/src/main/assets/web`), styled as **Obsidian Aurora**.

- Package: `app.vela.music`
- Version: 1.0.0 (versionCode 1)
- Min SDK 24, target SDK 35, arm64-v8a
- Release APKs are built and signed by GitHub Actions (`.github/workflows/build.yml`)
  and published as releases on this repo.

## Layout

| Path | Purpose |
|---|---|
| `crates/vela-domain` | JSON engine, 14 schema-v32 entities, preferences, 12 lyrics sources |
| `crates/vela-storage` | SQLite v32 DDL, offline cache manager, CSV playlist importer, backups |
| `crates/vela-cipher` | Player-config validation, STS extraction, sig/n handling |
| `crates/vela-providers` | InnerTube request builders, 12 lyrics sources, SponsorBlock, LRC/TTML parsing |
| `crates/vela-audio` | Queue state machine, crossfade curves, normalization, skip-silence |
| `crates/vela-ffi` | C-ABI + JNI bridge (`libvela_core.so`) |
| `android/` | Android host app, resources, web UI assets |

## Build

```bash
cargo test --workspace
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release -p vela-ffi
cd android && ./gradlew :app:assembleRelease
```

Signing material comes from `android/keystore.properties` (CI writes it from repository
secrets); without it the release build is signed with the debug key.

## Docs

- [docs/architecture.md](docs/architecture.md)
- [docs/features.md](docs/features.md)
- [.interface-design/system.md](.interface-design/system.md)
