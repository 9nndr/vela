//! All 14 relational entities mirroring eXMusic Room schema v32.

use crate::json::Json;

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artists_text: Option<String>,
    pub duration_text: Option<String>,
    pub duration_ms: u64,
    pub thumbnail_url: Option<String>,
    pub liked_at: Option<i64>,
    pub total_play_time_ms: i64,
    pub loudness_boost: Option<f32>,
    pub blacklisted: bool,
    pub explicit: bool,
}

impl Track {
    pub fn is_liked(&self) -> bool {
        self.liked_at.is_some()
    }

    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        o.insert("id".into(), Json::Str(self.id.clone()));
        o.insert("title".into(), Json::Str(self.title.clone()));
        o.insert(
            "artistsText".into(),
            self.artists_text.clone().map(Json::Str).unwrap_or(Json::Null),
        );
        o.insert(
            "durationText".into(),
            self.duration_text.clone().map(Json::Str).unwrap_or(Json::Null),
        );
        o.insert("durationMs".into(), Json::Num(self.duration_ms as f64));
        o.insert(
            "thumbnailUrl".into(),
            self.thumbnail_url.clone().map(Json::Str).unwrap_or(Json::Null),
        );
        o.insert(
            "likedAt".into(),
            self.liked_at.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null),
        );
        o.insert("totalPlayTimeMs".into(), Json::Num(self.total_play_time_ms as f64));
        o.insert(
            "loudnessBoost".into(),
            self.loudness_boost.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null),
        );
        o.insert("blacklisted".into(), Json::Bool(self.blacklisted));
        o.insert("explicit".into(), Json::Bool(self.explicit));
        Json::Obj(o)
    }

    pub fn from_json(j: &Json) -> Option<Self> {
        Some(Self {
            id: j.get_str("id")?.to_string(),
            title: j.get_str("title")?.to_string(),
            artists_text: j.get_str("artistsText").map(str::to_string),
            duration_text: j.get_str("durationText").map(str::to_string),
            duration_ms: j.get_f64("durationMs").unwrap_or(0.0) as u64,
            thumbnail_url: j.get_str("thumbnailUrl").map(str::to_string),
            liked_at: j.get_i64("likedAt"),
            total_play_time_ms: j.get_i64("totalPlayTimeMs").unwrap_or(0),
            loudness_boost: j.get_f64("loudnessBoost").map(|v| v as f32),
            blacklisted: j.get_bool("blacklisted").unwrap_or(false),
            explicit: j.get_bool("explicit").unwrap_or(false),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Album {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    pub year: Option<String>,
    pub authors_text: Option<String>,
    pub share_url: Option<String>,
    pub timestamp: Option<i64>,
    pub bookmarked_at: Option<i64>,
    pub other_info: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Artist {
    pub id: String,
    pub name: Option<String>,
    pub thumbnail_url: Option<String>,
    pub timestamp: Option<i64>,
    pub bookmarked_at: Option<i64>,
    pub monthly_listeners: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub browse_id: Option<String>,
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SongPlaylistMap {
    pub song_id: String,
    pub playlist_id: i64,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SongArtistMap {
    pub song_id: String,
    pub artist_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SongAlbumMap {
    pub song_id: String,
    pub album_id: String,
    pub position: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchQuery {
    pub id: i64,
    pub query: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueuedMediaItem {
    pub id: i64,
    pub track_id: String,
    pub position: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatInfo {
    pub song_id: String,
    pub itag: Option<i32>,
    pub mime_type: Option<String>,
    pub bitrate: Option<i64>,
    pub content_length: Option<i64>,
    pub last_modified: Option<i64>,
    pub loudness_db: Option<f32>,
}

impl FormatInfo {
    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        o.insert("songId".into(), Json::Str(self.song_id.clone()));
        o.insert("itag".into(), self.itag.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null));
        o.insert("mimeType".into(), self.mime_type.clone().map(Json::Str).unwrap_or(Json::Null));
        o.insert("bitrate".into(), self.bitrate.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null));
        o.insert("contentLength".into(), self.content_length.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null));
        o.insert("lastModified".into(), self.last_modified.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null));
        o.insert("loudnessDb".into(), self.loudness_db.map(|v| Json::Num(v as f64)).unwrap_or(Json::Null));
        Json::Obj(o)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayEvent {
    pub id: i64,
    pub song_id: String,
    pub timestamp: i64,
    pub play_time_ms: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LyricsRecord {
    pub song_id: String,
    pub fixed: Option<String>,
    pub synced: Option<String>,
    pub start_time_ms: Option<i64>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PipedSession {
    pub id: i64,
    pub api_base_url: String,
    pub token: String,
    pub username: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelatedSongMap {
    pub song_id: String,
    pub related_song_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SponsorCategory {
    Sponsor,
    SelfPromo,
    Interaction,
    Intro,
    Outro,
    Preview,
    MusicOfftopic,
    Filler,
    PoiHighlight,
}

impl SponsorCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            SponsorCategory::Sponsor => "sponsor",
            SponsorCategory::SelfPromo => "selfpromo",
            SponsorCategory::Interaction => "interaction",
            SponsorCategory::Intro => "intro",
            SponsorCategory::Outro => "outro",
            SponsorCategory::Preview => "preview",
            SponsorCategory::MusicOfftopic => "music_offtopic",
            SponsorCategory::Filler => "filler",
            SponsorCategory::PoiHighlight => "poi_highlight",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "sponsor" => Some(Self::Sponsor),
            "selfpromo" => Some(Self::SelfPromo),
            "interaction" => Some(Self::Interaction),
            "intro" => Some(Self::Intro),
            "outro" => Some(Self::Outro),
            "preview" => Some(Self::Preview),
            "music_offtopic" => Some(Self::MusicOfftopic),
            "filler" => Some(Self::Filler),
            "poi_highlight" => Some(Self::PoiHighlight),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SponsorSegment {
    pub category: SponsorCategory,
    pub start_ms: u64,
    pub end_ms: u64,
    pub uuid: String,
}
