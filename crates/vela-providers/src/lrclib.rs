//! Native Rust port of eXMusic's `providers/lrclib` (search, get, duration-tolerance matcher).

use crate::url_encode;
use vela_domain::json::Json;

#[derive(Debug, Clone, PartialEq)]
pub struct LrcLibTrack {
    pub id: i64,
    pub track_name: String,
    pub artist_name: String,
    pub album_name: Option<String>,
    pub duration_sec: f64,
    pub synced_lyrics: Option<String>,
    pub plain_lyrics: Option<String>,
}

pub fn search_url(query: &str) -> String {
    format!("https://lrclib.net/api/search?q={}", url_encode(query))
}

pub fn get_url(artist: &str, title: &str, album: Option<&str>, duration_sec: u64) -> String {
    let mut url = format!(
        "https://lrclib.net/api/get?artist_name={}&track_name={}&duration={duration_sec}",
        url_encode(artist),
        url_encode(title)
    );
    if let Some(a) = album.filter(|s| !s.is_empty()) {
        url.push_str("&album_name=");
        url.push_str(&url_encode(a));
    }
    url
}

pub fn parse_search_results(raw: &str) -> Vec<LrcLibTrack> {
    let Ok(json) = Json::parse(raw) else {
        return Vec::new();
    };
    let Some(arr) = json.as_arr() else {
        return Vec::new();
    };
    arr.iter().filter_map(parse_track_obj).collect()
}

fn parse_track_obj(item: &Json) -> Option<LrcLibTrack> {
    Some(LrcLibTrack {
        id: item.get_i64("id").unwrap_or(0),
        track_name: item.get_str("trackName")?.to_string(),
        artist_name: item.get_str("artistName")?.to_string(),
        album_name: item.get_str("albumName").map(str::to_string),
        duration_sec: item.get_f64("duration").unwrap_or(0.0),
        synced_lyrics: item.get_str("syncedLyrics").filter(|s| !s.trim().is_empty()).map(str::to_string),
        plain_lyrics: item.get_str("plainLyrics").filter(|s| !s.trim().is_empty()).map(str::to_string),
    })
}

pub fn pick_best_match(tracks: &[LrcLibTrack], target_duration_sec: u64, synced: bool) -> Option<&LrcLibTrack> {
    tracks
        .iter()
        .filter(|t| {
            let has_text = if synced { t.synced_lyrics.is_some() } else { t.plain_lyrics.is_some() };
            let dur_ok = target_duration_sec == 0 || (t.duration_sec - target_duration_sec as f64).abs() <= 5.0;
            has_text && dur_ok
        })
        .min_by(|a, b| {
            let da = (a.duration_sec - target_duration_sec as f64).abs();
            let db = (b.duration_sec - target_duration_sec as f64).abs();
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
}
