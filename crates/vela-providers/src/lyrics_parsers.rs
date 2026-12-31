//! Response unwrappers & parsers for SimpMusic, BetterLyrics, LRCLIB, KuGou, and Piped.

use vela_domain::json::Json;

/// Unwraps BetterLyrics / Bini Lyrics JSON wrappers (`ttml`, `lyrics`, `lrc`, `data`) or raw TTML/LRC.
pub fn unwrap_better_lyrics(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if !trimmed.starts_with('{') {
        return Some(trimmed.to_string());
    }
    let obj = Json::parse(trimmed).ok()?;
    for key in ["ttml", "lyrics", "lrc", "data"] {
        if let Some(val) = obj.get_str(key).filter(|s| !s.trim().is_empty()) {
            return Some(val.to_string());
        }
    }
    None
}

/// Picks the closest duration match from SimpMusic JSON response (within 10s tolerance).
pub fn parse_simpmusic_response(raw: &str, target_duration_sec: u64) -> Option<String> {
    let root = Json::parse(raw).ok()?;
    if !root.get_bool("success").unwrap_or(false) {
        return None;
    }
    let data = root.get("data")?.as_arr()?;
    let mut best: Option<(u64, String)> = None;
    for item in data {
        let item_dur = item.get_f64("duration").unwrap_or(0.0) as u64;
        let diff = if target_duration_sec > 0 && item_dur > 0 {
            target_duration_sec.abs_diff(item_dur)
        } else {
            0
        };
        if target_duration_sec > 0 && item_dur > 0 && diff > 10 {
            continue;
        }
        let lyrics = item
            .get_str("richSyncLyrics")
            .filter(|s| !s.trim().is_empty())
            .or_else(|| item.get_str("syncedLyrics").filter(|s| !s.trim().is_empty()));
        if let Some(l) = lyrics {
            match &best {
                Some((d, _)) if *d <= diff => {}
                _ => best = Some((diff, l.to_string())),
            }
        }
    }
    best.map(|(_, l)| l)
}

/// Parses Piped `/user/playlists` response into `(id, name, thumbnail)` tuples.
pub fn parse_piped_playlists(raw: &str) -> Vec<(String, String, Option<String>)> {
    let Ok(json) = Json::parse(raw) else {
        return Vec::new();
    };
    let Some(arr) = json.as_arr() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            let id = item.get_str("id")?.to_string();
            let name = item.get_str("name")?.to_string();
            let thumb = item.get_str("thumbnail").map(str::to_string);
            Some((id, name, thumb))
        })
        .collect()
}

/// Extracts latest tag name and arm64 APK URL from GitHub Releases API JSON.
pub fn parse_github_release(raw: &str) -> Option<(String, Option<String>)> {
    let root = Json::parse(raw).ok()?;
    let tag = root.get_str("tag_name")?.to_string();
    let apk_url = root
        .get("assets")
        .and_then(|a| a.as_arr())
        .and_then(|assets| {
            assets.iter().find_map(|a| {
                let name = a.get_str("name")?;
                if name.ends_with(".apk") && name.contains("arm64") {
                    a.get_str("browser_download_url").map(str::to_string)
                } else {
                    None
                }
            })
        });
    Some((tag, apk_url))
}
