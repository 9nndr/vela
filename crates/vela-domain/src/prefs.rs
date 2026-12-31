//! Complete preferences covering eXMusic's PlayerPreferences, AppearancePreferences,
//! and DataPreferences.

use crate::json::Json;
use crate::lyrics::LyricsSource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamSource {
    YouTubeMusicWithFallback,
    YouTubeMusic,
    YouTubeDl,
}

impl StreamSource {
    pub fn use_youtube_music(self) -> bool {
        matches!(self, Self::YouTubeMusicWithFallback | Self::YouTubeMusic)
    }

    pub fn use_yt_dlp(self) -> bool {
        matches!(self, Self::YouTubeMusicWithFallback | Self::YouTubeDl)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::YouTubeMusicWithFallback => "YouTubeMusicWithFallback",
            Self::YouTubeMusic => "YouTubeMusic",
            Self::YouTubeDl => "YouTubeDl",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerLayout {
    Classic,
    Modern,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekBarStyle {
    Static,
    Wavy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReverbPreset {
    None = 0,
    SmallRoom = 1,
    MediumRoom = 2,
    LargeRoom = 3,
    MediumHall = 4,
    LargeHall = 5,
    Plate = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSource {
    Default,
    Dynamic,
    MaterialYou,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Darkness {
    Normal,
    PureBlack,
    Amoled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoBackupPeriod {
    Off,
    Daily,
    Weekly,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VelaPreferences {
    // Player
    pub track_loop: bool,
    pub queue_loop: bool,
    pub skip_silence: bool,
    pub volume_normalization: bool,
    pub volume_normalization_base_gain_db: f32,
    pub bass_boost: bool,
    pub bass_boost_level: u16,
    pub reverb: ReverbPreset,
    pub resume_on_device_connected: bool,
    pub speed: f32,
    pub pitch: f32,
    pub min_silence_us: u64,
    pub persistent_queue: bool,
    pub stop_when_closed: bool,
    pub stop_on_min_volume: bool,
    pub skip_on_error: bool,
    pub handle_audio_focus: bool,
    pub pause_cache: bool,
    pub sponsor_block_enabled: bool,
    pub crossfade_duration_sec: u8,
    pub stream_source: StreamSource,
    pub player_layout: PlayerLayout,
    pub seek_bar_style: SeekBarStyle,
    pub show_like: bool,
    pub show_remaining: bool,
    pub horizontal_swipe_to_close: bool,
    pub horizontal_swipe_to_remove: bool,
    // Lyrics
    pub lyrics_keep_screen_awake: bool,
    pub lyrics_show_system_bars: bool,
    pub lyrics_blur: bool,
    pub prioritize_word_synced_lyrics: bool,
    pub lyrics_source_order: Vec<LyricsSource>,
    pub disabled_lyrics_sources: Vec<LyricsSource>,
    // Appearance
    pub color_source: ColorSource,
    pub color_mode: ColorMode,
    pub darkness: Darkness,
    pub aurora_enabled: bool,
    pub swipe_actions: bool,
    pub hide_explicit: bool,
    pub auto_pip: bool,
    pub haptic_feedback: bool,
    // Data
    pub image_cache_max_mb: u64,
    pub audio_cache_max_mb: u64,
    pub pause_history: bool,
    pub pause_playtime: bool,
    pub pause_search_history: bool,
    pub top_list_length: u32,
    pub auto_sync_playlists: bool,
    pub auto_backup_period: AutoBackupPeriod,
    pub auto_backup_max_count: u32,
    pub visitor_data: String,
}

impl Default for VelaPreferences {
    fn default() -> Self {
        Self {
            track_loop: false,
            queue_loop: true,
            skip_silence: false,
            volume_normalization: false,
            volume_normalization_base_gain_db: 5.0,
            bass_boost: false,
            bass_boost_level: 300,
            reverb: ReverbPreset::None,
            resume_on_device_connected: false,
            speed: 1.0,
            pitch: 1.0,
            min_silence_us: 2_000_000,
            persistent_queue: true,
            stop_when_closed: false,
            stop_on_min_volume: true,
            skip_on_error: true,
            handle_audio_focus: true,
            pause_cache: false,
            sponsor_block_enabled: false,
            crossfade_duration_sec: 0,
            stream_source: StreamSource::YouTubeMusicWithFallback,
            player_layout: PlayerLayout::Modern,
            seek_bar_style: SeekBarStyle::Wavy,
            show_like: true,
            show_remaining: false,
            horizontal_swipe_to_close: false,
            horizontal_swipe_to_remove: true,
            lyrics_keep_screen_awake: false,
            lyrics_show_system_bars: true,
            lyrics_blur: true,
            prioritize_word_synced_lyrics: true,
            lyrics_source_order: LyricsSource::ALL.to_vec(),
            disabled_lyrics_sources: Vec::new(),
            color_source: ColorSource::Dynamic,
            color_mode: ColorMode::Dark,
            darkness: Darkness::Normal,
            aurora_enabled: true,
            swipe_actions: true,
            hide_explicit: false,
            auto_pip: false,
            haptic_feedback: true,
            image_cache_max_mb: 128,
            audio_cache_max_mb: 2048,
            pause_history: false,
            pause_playtime: false,
            pause_search_history: false,
            top_list_length: 50,
            auto_sync_playlists: true,
            auto_backup_period: AutoBackupPeriod::Off,
            auto_backup_max_count: 10,
            visitor_data: String::new(),
        }
    }
}

impl VelaPreferences {
    pub fn active_lyrics_sources(&self) -> Vec<LyricsSource> {
        self.lyrics_source_order
            .iter()
            .copied()
            .filter(|s| !self.disabled_lyrics_sources.contains(s))
            .collect()
    }

    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        o.insert("trackLoop".into(), Json::Bool(self.track_loop));
        o.insert("queueLoop".into(), Json::Bool(self.queue_loop));
        o.insert("skipSilence".into(), Json::Bool(self.skip_silence));
        o.insert("volumeNormalization".into(), Json::Bool(self.volume_normalization));
        o.insert("volumeNormalizationBaseGainDb".into(), Json::Num(self.volume_normalization_base_gain_db as f64));
        o.insert("bassBoost".into(), Json::Bool(self.bass_boost));
        o.insert("bassBoostLevel".into(), Json::Num(self.bass_boost_level as f64));
        o.insert("reverb".into(), Json::Num((self.reverb as u8) as f64));
        o.insert("speed".into(), Json::Num(self.speed as f64));
        o.insert("pitch".into(), Json::Num(self.pitch as f64));
        o.insert("sponsorBlockEnabled".into(), Json::Bool(self.sponsor_block_enabled));
        o.insert("crossfadeDurationSec".into(), Json::Num(self.crossfade_duration_sec as f64));
        o.insert("streamSource".into(), Json::Str(self.stream_source.as_str().into()));
        o.insert("seekBarStyle".into(), Json::Str(if self.seek_bar_style == SeekBarStyle::Wavy { "wavy" } else { "static" }.into()));
        o.insert("playerLayout".into(), Json::Str(if self.player_layout == PlayerLayout::Modern { "modern" } else { "classic" }.into()));
        o.insert("lyricsBlur".into(), Json::Bool(self.lyrics_blur));
        o.insert("prioritizeWordSyncedLyrics".into(), Json::Bool(self.prioritize_word_synced_lyrics));
        o.insert("auroraEnabled".into(), Json::Bool(self.aurora_enabled));
        o.insert("swipeActions".into(), Json::Bool(self.swipe_actions));
        o.insert("hapticFeedback".into(), Json::Bool(self.haptic_feedback));
        o.insert("hideExplicit".into(), Json::Bool(self.hide_explicit));
        o.insert("pauseCache".into(), Json::Bool(self.pause_cache));
        o.insert("audioCacheMaxMb".into(), Json::Num(self.audio_cache_max_mb as f64));
        o.insert("imageCacheMaxMb".into(), Json::Num(self.image_cache_max_mb as f64));
        o.insert(
            "lyricsSourceOrder".into(),
            Json::Arr(
                self.lyrics_source_order
                    .iter()
                    .map(|s| Json::Str(s.id().into()))
                    .collect(),
            ),
        );
        o.insert(
            "disabledLyricsSources".into(),
            Json::Arr(
                self.disabled_lyrics_sources
                    .iter()
                    .map(|s| Json::Str(s.id().into()))
                    .collect(),
            ),
        );
        Json::Obj(o)
    }
}
