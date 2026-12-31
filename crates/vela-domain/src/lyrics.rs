//! All 12 lyrics sources from eXMusic + synchronized word/line/duet structures.

use crate::json::Json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LyricsProviderState {
    NotFetched,
    Fetching,
    Found,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LyricsSource {
    LrcRed,
    BetterLyrics,
    BetterLyricsPortato,
    LyricsPlus,
    BiniLyrics,
    Paxsenix,
    YouLyPlus,
    Unison,
    SimpMusic,
    LrcLib,
    KuGou,
    YouTubeMusic,
}

impl LyricsSource {
    pub const ALL: [LyricsSource; 12] = [
        Self::LrcRed,
        Self::BetterLyrics,
        Self::BetterLyricsPortato,
        Self::LyricsPlus,
        Self::BiniLyrics,
        Self::Paxsenix,
        Self::YouLyPlus,
        Self::Unison,
        Self::SimpMusic,
        Self::LrcLib,
        Self::KuGou,
        Self::YouTubeMusic,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::LrcRed => "LRCRED",
            Self::BetterLyrics => "BETTER_LYRICS",
            Self::BetterLyricsPortato => "BETTER_LYRICS_PORTATO",
            Self::LyricsPlus => "LYRICS_PLUS",
            Self::BiniLyrics => "BINI_LYRICS",
            Self::Paxsenix => "PAXSENIX",
            Self::YouLyPlus => "YOULYPLUS",
            Self::Unison => "UNISON",
            Self::SimpMusic => "SIMP_MUSIC",
            Self::LrcLib => "LRCLIB",
            Self::KuGou => "KUGOU",
            Self::YouTubeMusic => "YOUTUBE_MUSIC",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::LrcRed => "LRCRed",
            Self::BetterLyrics => "BetterLyrics",
            Self::BetterLyricsPortato => "BetterLyrics Portato",
            Self::LyricsPlus => "LyricsPlus",
            Self::BiniLyrics => "Bini Lyrics",
            Self::Paxsenix => "Paxsenix",
            Self::YouLyPlus => "YouLyPlus",
            Self::Unison => "Unison",
            Self::SimpMusic => "SimpMusic",
            Self::LrcLib => "LRCLIB",
            Self::KuGou => "KuGou",
            Self::YouTubeMusic => "YouTube Music",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::LrcRed => "Apple Music timings by recording",
            Self::BetterLyrics => "Apple Music TTML, word by word",
            Self::BetterLyricsPortato => "QQ Music karaoke timings",
            Self::LyricsPlus => "Syllable-synced community mirrors",
            Self::BiniLyrics => "Binimum Apple Music TTML",
            Self::Paxsenix => "Apple Music syllable & line sync",
            Self::YouLyPlus => "Multi-server KPoe word sync",
            Self::Unison => "Listener-contributed word sync",
            Self::SimpMusic => "Matched by video ID",
            Self::LrcLib => "Line-synced & plain lyrics",
            Self::KuGou => "Line-synced, strong outside English",
            Self::YouTubeMusic => "Official plain lyrics tab",
        }
    }

    pub fn word_synced(self) -> bool {
        !matches!(self, Self::LrcLib | Self::KuGou | Self::YouTubeMusic)
    }

    pub fn from_id(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.id() == s.trim())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub is_background: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricSentence {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub words: Vec<LyricWord>,
    pub agent: Option<String>,
}

impl LyricSentence {
    pub fn is_word_synced(&self) -> bool {
        !self.words.is_empty()
    }

    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        o.insert("text".into(), Json::Str(self.text.clone()));
        o.insert("startMs".into(), Json::Num(self.start_ms as f64));
        o.insert("endMs".into(), Json::Num(self.end_ms as f64));
        o.insert(
            "agent".into(),
            self.agent.clone().map(Json::Str).unwrap_or(Json::Null),
        );
        o.insert(
            "words".into(),
            Json::Arr(
                self.words
                    .iter()
                    .map(|w| {
                        let mut wo = Json::obj();
                        wo.insert("text".into(), Json::Str(w.text.clone()));
                        wo.insert("startMs".into(), Json::Num(w.start_ms as f64));
                        wo.insert("endMs".into(), Json::Num(w.end_ms as f64));
                        wo.insert("bg".into(), Json::Bool(w.is_background));
                        Json::Obj(wo)
                    })
                    .collect(),
            ),
        );
        Json::Obj(o)
    }
}
