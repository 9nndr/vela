//! Relational schema v32 DDL, LRU offline cache manager, CSV playlist importer,
//! and JSON snapshot backup store.

pub mod playlist_io;

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use vela_domain::{json::Json, Track, VelaError, VelaPreferences, VelaResult};

/// Generates the complete SQLite schema matching all 14 tables & indexes of the v32 schema.
pub fn schema_v32_sql() -> &'static str {
    r#"
CREATE TABLE IF NOT EXISTS Song (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    artistsText TEXT,
    durationText TEXT,
    thumbnailUrl TEXT,
    likedAt INTEGER,
    totalPlayTimeMs INTEGER NOT NULL DEFAULT 0,
    loudnessBoost REAL,
    blacklisted INTEGER NOT NULL DEFAULT 0,
    explicit INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS Album (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT,
    description TEXT,
    thumbnailUrl TEXT,
    year TEXT,
    authorsText TEXT,
    shareUrl TEXT,
    timestamp INTEGER,
    bookmarkedAt INTEGER,
    otherInfo TEXT
);
CREATE TABLE IF NOT EXISTS Artist (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT,
    thumbnailUrl TEXT,
    timestamp INTEGER,
    bookmarkedAt INTEGER
);
CREATE TABLE IF NOT EXISTS Playlist (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name TEXT NOT NULL,
    browseId TEXT,
    thumbnail TEXT
);
CREATE TABLE IF NOT EXISTS SongPlaylistMap (
    songId TEXT NOT NULL,
    playlistId INTEGER NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY(songId, playlistId),
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE,
    FOREIGN KEY(playlistId) REFERENCES Playlist(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS SongArtistMap (
    songId TEXT NOT NULL,
    artistId TEXT NOT NULL,
    PRIMARY KEY(songId, artistId),
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE,
    FOREIGN KEY(artistId) REFERENCES Artist(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS SongAlbumMap (
    songId TEXT NOT NULL,
    albumId TEXT NOT NULL,
    position INTEGER,
    PRIMARY KEY(songId, albumId),
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE,
    FOREIGN KEY(albumId) REFERENCES Album(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS SearchQuery (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    query TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS index_SearchQuery_query ON SearchQuery(query);
CREATE TABLE IF NOT EXISTS QueuedMediaItem (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    mediaItem BLOB NOT NULL,
    position INTEGER
);
CREATE TABLE IF NOT EXISTS Format (
    songId TEXT PRIMARY KEY NOT NULL,
    itag INTEGER,
    mimeType TEXT,
    bitrate INTEGER,
    contentLength INTEGER,
    lastModified INTEGER,
    loudnessDb REAL,
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS Event (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    songId TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    playTime INTEGER NOT NULL,
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS Lyrics (
    songId TEXT PRIMARY KEY NOT NULL,
    fixed TEXT,
    synced TEXT,
    startTime INTEGER,
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS PipedSession (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    apiBaseUrl TEXT NOT NULL,
    token TEXT NOT NULL,
    username TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS RelatedSongMap (
    songId TEXT NOT NULL,
    relatedSongId TEXT NOT NULL,
    PRIMARY KEY(songId, relatedSongId),
    FOREIGN KEY(songId) REFERENCES Song(id) ON DELETE CASCADE,
    FOREIGN KEY(relatedSongId) REFERENCES Song(id) ON DELETE CASCADE
);
"#
}

/// Offline audio cache entry tracked by an LRU eviction policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    pub song_id: String,
    pub bytes: u64,
    pub last_accessed_ms: u64,
    pub pinned: bool,
}

#[derive(Debug, Clone)]
pub struct LruAudioCache {
    pub max_bytes: u64,
    entries: HashMap<String, CacheEntry>,
}

impl LruAudioCache {
    pub fn new(max_mb: u64) -> Self {
        Self {
            max_bytes: max_mb.saturating_mul(1024 * 1024),
            entries: HashMap::new(),
        }
    }

    pub fn used_bytes(&self) -> u64 {
        self.entries.values().map(|e| e.bytes).sum()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn insert(&mut self, entry: CacheEntry) -> Vec<String> {
        let mut evicted = Vec::new();
        self.entries.insert(entry.song_id.clone(), entry);
        while self.used_bytes() > self.max_bytes {
            let victim = self
                .entries
                .values()
                .filter(|e| !e.pinned)
                .min_by_key(|e| e.last_accessed_ms)
                .map(|e| e.song_id.clone());
            match victim {
                Some(id) => {
                    self.entries.remove(&id);
                    evicted.push(id);
                }
                None => break,
            }
        }
        evicted
    }

    pub fn touch(&mut self, song_id: &str, now_ms: u64) -> bool {
        if let Some(e) = self.entries.get_mut(song_id) {
            e.last_accessed_ms = now_ms;
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, song_id: &str) -> Option<CacheEntry> {
        self.entries.remove(song_id)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Parsed CSV row for Exportify / TuneMyMusic / generic playlist import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedCsvTrack {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: u64,
}

pub fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(cur.trim().to_string());
                cur.clear();
            }
            other => cur.push(other),
        }
    }
    fields.push(cur.trim().to_string());
    fields
}

/// Imports a CSV playlist string (auto-detecting title/track, artist, album, duration columns).
pub fn parse_playlist_csv(csv: &str) -> VelaResult<Vec<ImportedCsvTrack>> {
    let mut lines = csv.lines().filter(|l| !l.trim().is_empty());
    let header_line = lines
        .next()
        .ok_or_else(|| VelaError::InvalidInput("empty CSV".into()))?;
    let headers: Vec<String> = parse_csv_line(header_line)
        .into_iter()
        .map(|h| h.to_lowercase())
        .collect();

    let find_col = |candidates: &[&str]| -> Option<usize> {
        headers.iter().position(|h| {
            candidates.iter().any(|c| h == c || h.contains(c))
        })
    };

    let title_idx = find_col(&["track name", "title", "song", "name"])
        .ok_or_else(|| VelaError::InvalidInput("missing title column".into()))?;
    let artist_idx = find_col(&["artist name", "artists", "artist"])
        .ok_or_else(|| VelaError::InvalidInput("missing artist column".into()))?;
    let album_idx = find_col(&["album name", "album"]);
    let dur_idx = find_col(&["duration (ms)", "duration_ms", "duration"]);

    let mut out = Vec::new();
    for line in lines {
        let cols = parse_csv_line(line);
        let Some(title) = cols.get(title_idx).filter(|s| !s.is_empty()) else {
            continue;
        };
        let artist = cols.get(artist_idx).cloned().unwrap_or_default();
        let album = album_idx
            .and_then(|i| cols.get(i))
            .filter(|s| !s.is_empty())
            .cloned();
        let duration_ms = dur_idx
            .and_then(|i| cols.get(i))
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        out.push(ImportedCsvTrack {
            title: title.clone(),
            artist,
            album,
            duration_ms,
        });
    }
    Ok(out)
}

/// Portable snapshot backup storing library tracks, search history, and preferences.
#[derive(Debug, Clone)]
pub struct VelaBackupSnapshot {
    pub schema_version: u32,
    pub created_at_ms: u64,
    pub tracks: Vec<Track>,
    pub search_queries: Vec<String>,
    pub preferences: VelaPreferences,
}

impl VelaBackupSnapshot {
    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        o.insert("schemaVersion".into(), Json::Num(self.schema_version as f64));
        o.insert("createdAtMs".into(), Json::Num(self.created_at_ms as f64));
        o.insert(
            "tracks".into(),
            Json::Arr(self.tracks.iter().map(Track::to_json).collect()),
        );
        o.insert(
            "searchQueries".into(),
            Json::Arr(
                self.search_queries
                    .iter()
                    .map(|q| Json::Str(q.clone()))
                    .collect(),
            ),
        );
        o.insert("preferences".into(), self.preferences.to_json());
        Json::Obj(o)
    }

    pub fn save_to_file(&self, path: &Path) -> VelaResult<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| VelaError::Storage(e.to_string()))?;
        }
        fs::write(path, self.to_json().to_json_string())
            .map_err(|e| VelaError::Storage(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_contains_all_14_tables() {
        let sql = schema_v32_sql();
        for table in [
            "Song",
            "Album",
            "Artist",
            "Playlist",
            "SongPlaylistMap",
            "SongArtistMap",
            "SongAlbumMap",
            "SearchQuery",
            "QueuedMediaItem",
            "Format",
            "Event",
            "Lyrics",
            "PipedSession",
            "RelatedSongMap",
        ] {
            assert!(
                sql.contains(&format!("CREATE TABLE IF NOT EXISTS {table}")),
                "missing table {table}"
            );
        }
    }

    #[test]
    fn lru_evicts_oldest_unpinned() {
        let mut cache = LruAudioCache {
            max_bytes: 200,
            entries: HashMap::new(),
        };
        cache.insert(CacheEntry { song_id: "a".into(), bytes: 80, last_accessed_ms: 1, pinned: true });
        cache.insert(CacheEntry { song_id: "b".into(), bytes: 80, last_accessed_ms: 2, pinned: false });
        let evicted = cache.insert(CacheEntry { song_id: "c".into(), bytes: 80, last_accessed_ms: 3, pinned: false });
        assert_eq!(evicted, vec!["b"]);
        assert!(cache.entries.contains_key("a"));
        assert!(cache.entries.contains_key("c"));
    }

    #[test]
    fn csv_import_handles_quotes_and_exportify_headers() {
        let csv = "\"Track Name\",\"Artist Name(s)\",\"Album Name\",\"Duration (ms)\"\n\"Midnight, City\",\"M83\",\"Hurry Up, We're Dreaming\",243000\n";
        let rows = parse_playlist_csv(csv).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Midnight, City");
        assert_eq!(rows[0].artist, "M83");
        assert_eq!(rows[0].duration_ms, 243000);
    }
}
