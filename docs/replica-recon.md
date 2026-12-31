# Vela — eXMusic Complete Functional Recon

> Built from scratch in **Rust** (`vela-*` modular workspace) + thin Android JNI host (`app.vela.music`).
> Reference studied: `exilonium/eXMusic` (not forked; completely different architecture & UI system).

## Core Feature Matrix (1:1 Parity)

| Domain | Features |
|---|---|
| **Playback & Audio** | Multi-client InnerTube stream resolver with fallback chain (`YouTubeMusicWithFallback`, `YouTubeMusic`, `YouTubeDl`), offline LRU cache with configurable byte limit & swipe-to-remove, crossfade (0–12s equal-power envelope), volume normalization (dB base gain), skip silence, playback speed & pitch, bass boost (0–1000) & 7 reverb presets, sleep timer, SponsorBlock auto-skip (9 categories), audio focus handling, skip on error, persistent queue, stop when closed / on min volume, background media service, PiP, Android Auto, Stats for Nerds |
| **Lyrics (12 Sources)** | `LRCRed`, `BetterLyrics`, `BetterLyrics Portato`, `LyricsPlus`, `Bini Lyrics`, `Paxsenix`, `YouLyPlus`, `Unison`, `SimpMusic`, `LRCLIB`, `KuGou`, `YouTube Music` — drag-reorderable priority, enable/disable toggles, per-provider state (`NotFetched`, `Fetching`, `Found`, `NotFound`), word-by-word & syllable sync, TTML duet agent alignment, backing vocals (`x-bg`), tap-to-seek, timing offset dial, blur toggle, keep screen awake, manual picker & source switcher |
| **Discovery & Search** | Quick Picks & Speed Dial home feed with offline persistence & pull-to-refresh, mood chips, charts, related songs, shared search bar with live playable suggestions, `All` summary tab + Songs / Albums / Artists / Playlists / Videos / Featured, local song search |
| **Library & Sync** | 14 relational tables (`Song`, `Album`, `Artist`, `Playlist`, `SongPlaylistMap`, `SongArtistMap`, `SongAlbumMap`, `SearchQuery`, `QueuedMediaItem`, `Format`, `Event`, `Lyrics`, `PipedSession`, `RelatedSongMap`), date-grouped listening history, favorites, local audio library, Piped playlist sync, CSV playlist import (Exportify / TuneMyMusic) + YouTube playlist URL import, scheduled auto-backup (Off / Daily / Weekly, max count), in-app GitHub Releases updater |
| **UX & Gestures** | Swipe right to Play Next, swipe left to Enqueue, deep swipe left to Remove/Hide with Undo snackbar, hold-and-slide miniplayer seek, drag ticks, global haptics toggle, copy title on long press, Aurora dynamic backdrop, Glass Queue sheet, Wavy & Static seekbars, Classic & Modern player layouts |
| **Settings** | Appearance (ColorSource, ColorMode, Darkness/AMOLED, Aurora, ThumbnailRoundness, FontFamily, Haptics, Hide Explicit, Auto PiP), Player (StreamSource, Crossfade, SkipSilence, Normalization, BassBoost, Reverb, Speed/Pitch, SponsorBlock, Layout, SeekBarStyle), Lyrics (Order, Enabled, Word-Sync Priority, Blur, KeepAwake, SystemBars), Cache (Image & Audio cache limits, Pause cache, Clear cache), Database & Backup, Import (CSV / YouTube), Sync (Piped), Logs, About & Updater |
