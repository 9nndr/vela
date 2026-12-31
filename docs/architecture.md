# Vela — Rust-First Android Architecture

## Completely New Structural Layout (Not a Fork)

Whereas `the reference app` is a 17-module Kotlin/Gradle/Compose/Room/Media3 app, **Vela** cleanly isolates 100% of business logic, data modeling, storage, cryptography/deobfuscation, provider protocols, lyrics parsing, and audio DSP/queue math inside a **6-crate pure Rust workspace**:

```
vela-android/
├── Cargo.toml                  # Rust workspace root
├── crates/
│   ├── vela-domain/            # 14 DB models, preferences, enums, error types, UI DTOs
│   ├── vela-storage/           # Exact SQL DDL v32, repository engine, LRU cache, CSV importer, backup
│   ├── vela-cipher/            # Player config schema validator, STS extractor, sig/n deobfuscator, recovery policy
│   ├── vela-providers/         # InnerTube API, 12-source Lyrics Engine, LRC/TTML parser, SponsorBlock, Piped, GitHub
│   ├── vela-audio/             # Queue engine, equal-power crossfade, normalization, skip-silence, SponsorBlock skipper, FX
│   └── vela-ffi/               # C-ABI + Android JNI bridge (libvela_core.so) with JSON command/event bus
├── android/                    # Thin Android shell + Astryx/Obsidian-Aurora UI host
│   ├── AndroidManifest.xml
│   ├── build.gradle.kts
│   └── app/src/main/
│       ├── java/app/vela/music/
│       │   ├── VelaNative.java
│       │   ├── VelaMediaService.java
│       │   └── MainActivity.java
│       └── assets/web/         # Zero-dependency high-FPS interactive UI (Astryx tokens + ui-moments motion)
│           ├── index.html
│           ├── styles.css
│           └── app.js
├── .interface-design/
│   └── system.md               # Persistent design system memory
└── docs/
    ├── replica-recon.md
    └── architecture.md
```

## Design Principles
- **Zero-fake architecture:** Every button, toggle, queue action, lyrics provider fetch, CSV import, SponsorBlock skip, crossfade curve, cache eviction, and preference persists and executes through the real Rust crates via `VelaNative` JSON IPC (with graceful JS fallback only if loaded standalone in a desktop browser preview).
- **Single-source-of-truth schema:** `vela-storage` generates SQL DDL matching all 14 entities with foreign keys, indexes, and transactional mutations, plus a portable file-backed snapshot store for immediate Android compatibility without external C library build failures.
- **Deterministic testability:** Every Rust crate ships with comprehensive unit tests runnable directly on `aarch64-linux-android` via `cargo test`.
