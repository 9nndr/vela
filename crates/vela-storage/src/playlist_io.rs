//! YouTube playlist URL parser and M3U/CSV playlist export helpers.

use vela_domain::Track;

/// Extracts a YouTube/YouTube Music playlist ID (`list=...`) from any shared URL.
pub fn extract_youtube_playlist_id(url: &str) -> Option<String> {
    let idx = url.find("list=")?;
    let rest = &url[idx + 5..];
    let end = rest.find('&').unwrap_or(rest.len());
    let id = rest[..end].trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

/// Extracts a YouTube video ID from `watch?v=...` or `youtu.be/...` links.
pub fn extract_youtube_video_id(url: &str) -> Option<String> {
    if let Some(idx) = url.find("v=") {
        let rest = &url[idx + 2..];
        let end = rest.find('&').unwrap_or(rest.len());
        let id = rest[..end].trim();
        if id.len() >= 6 {
            return Some(id.to_string());
        }
    }
    if let Some(idx) = url.find("youtu.be/") {
        let rest = &url[idx + 9..];
        let end = rest.find(['?', '&', '/']).unwrap_or(rest.len());
        let id = rest[..end].trim();
        if id.len() >= 6 {
            return Some(id.to_string());
        }
    }
    None
}

/// Exports a playlist as standard `#EXTM3U` text.
pub fn export_m3u(tracks: &[Track]) -> String {
    let mut out = String::from("#EXTM3U\n");
    for t in tracks {
        let sec = t.duration_ms / 1000;
        let artist = t.artists_text.as_deref().unwrap_or("Unknown");
        out.push_str(&format!("#EXTINF:{sec},{artist} - {}\n", t.title));
        out.push_str(&format!("https://music.youtube.com/watch?v={}\n", t.id));
    }
    out
}
