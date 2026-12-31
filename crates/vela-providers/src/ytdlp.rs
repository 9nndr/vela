//! Native Rust port of eXMusic's `YouTubeDLResponse.kt` fallback stream parser.

use vela_domain::{json::Json, FormatInfo};

#[derive(Debug, Clone, PartialEq)]
pub struct YtDlpFormat {
    pub url: String,
    pub format: FormatInfo,
    pub abr_kbps: f64,
}

/// Parses `yt-dlp -j` JSON output and returns the best audio-only stream URL.
pub fn pick_best_ytdlp_audio(video_id: &str, raw_json: &str) -> Option<YtDlpFormat> {
    let root = Json::parse(raw_json).ok()?;
    let formats = root.get("formats")?.as_arr()?;
    let mut best: Option<YtDlpFormat> = None;

    for f in formats {
        let vcodec = f.get_str("vcodec").unwrap_or("none");
        let acodec = f.get_str("acodec").unwrap_or("none");
        if vcodec != "none" || acodec == "none" {
            continue;
        }
        let Some(url) = f.get_str("url").filter(|s| !s.is_empty()) else {
            continue;
        };
        let abr = f.get_f64("abr").unwrap_or(0.0);
        let candidate = YtDlpFormat {
            url: url.to_string(),
            abr_kbps: abr,
            format: FormatInfo {
                song_id: video_id.to_string(),
                itag: f.get_str("format_id").and_then(|s| s.parse().ok()),
                mime_type: f.get_str("ext").map(|e| format!("audio/{e}")),
                bitrate: Some((abr * 1000.0) as i64),
                content_length: f.get_i64("filesize"),
                last_modified: None,
                loudness_db: None,
            },
        };
        match &best {
            Some(prev) if prev.abr_kbps >= abr => {}
            _ => best = Some(candidate),
        }
    }
    best
}
