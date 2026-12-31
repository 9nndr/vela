//! All external API providers & parsers:
//! - InnerTube (YouTube Music v1 endpoints + multi-client fallback chain)
//! - All 12 eXMusic Lyrics Sources (URL builders, priority resolver, state tracker)
//! - LRC / Enhanced Word-Sync (`<mm:ss.xx>`) / Apple Music TTML (duet + backing vocals) parser
//! - SponsorBlock (all 9 categories, interval matching & auto-skip)
//! - Piped Sync & GitHub Releases Updater

pub mod http;
pub mod innertube;
pub mod kugou;
pub mod lrclib;
pub mod lyrics_parsers;
pub mod ttml;
pub mod ytdlp;

use http::HttpTransport;
use vela_domain::{
    json::Json, LyricSentence, LyricWord, LyricsProviderState, LyricsSource, SponsorCategory,
    SponsorSegment, VelaResult,
};

/// Simple URL percent-encoder (RFC 3986 unreserved set) with zero dependencies.
pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn clean_title(title: &str) -> String {
    let mut s = title.to_string();
    for tag in [
        "(Official Video)",
        "(Official Audio)",
        "(Official Music Video)",
        "(Lyrics)",
        "(Lyric Video)",
        "[Official Video]",
        "[Official Audio]",
        "[Lyrics]",
    ] {
        s = s.replace(tag, "");
    }
    s.trim().to_string()
}

pub fn clean_artist(artist: &str) -> String {
    artist
        .split(&[',', '&', '×'][..])
        .next()
        .unwrap_or(artist)
        .replace("feat.", "")
        .replace("ft.", "")
        .trim()
        .to_string()
}

/// InnerTube client fallback chain matching eXMusic's playback recovery strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InnerTubeClient {
    AndroidMusic,
    IosMusic,
    WebRemix,
    TvHtml5Simply,
}

impl InnerTubeClient {
    pub const FALLBACK_CHAIN: [InnerTubeClient; 4] = [
        Self::AndroidMusic,
        Self::IosMusic,
        Self::WebRemix,
        Self::TvHtml5Simply,
    ];

    pub fn client_name(self) -> &'static str {
        match self {
            Self::AndroidMusic => "ANDROID_MUSIC",
            Self::IosMusic => "IOS_MUSIC",
            Self::WebRemix => "WEB_REMIX",
            Self::TvHtml5Simply => "TVHTML5_SIMPLY_EMBEDDED_PLAYER",
        }
    }
}

pub const INNERTUBE_BASE: &str = "https://music.youtube.com/youtubei/v1";

pub fn innertube_player_body(video_id: &str, client: InnerTubeClient, visitor_data: &str) -> Json {
    let mut c = Json::obj();
    c.insert("clientName".into(), Json::Str(client.client_name().into()));
    c.insert("hl".into(), Json::Str("en".into()));
    c.insert("gl".into(), Json::Str("US".into()));
    if !visitor_data.is_empty() {
        c.insert("visitorData".into(), Json::Str(visitor_data.into()));
    }
    let mut ctx = Json::obj();
    ctx.insert("client".into(), Json::Obj(c));
    let mut body = Json::obj();
    body.insert("videoId".into(), Json::Str(video_id.into()));
    body.insert("context".into(), Json::Obj(ctx));
    Json::Obj(body)
}

/// Builds the exact request URL for any of the 12 lyrics sources from eXMusic.
pub fn lyrics_source_url(
    source: LyricsSource,
    title: &str,
    artist: &str,
    album: Option<&str>,
    video_id: Option<&str>,
    duration_sec: u64,
) -> Option<String> {
    let ct = url_encode(&clean_title(title));
    let ca = url_encode(&clean_artist(artist));
    let dur = if duration_sec > 0 {
        format!("&d={duration_sec}")
    } else {
        String::new()
    };
    let al = album
        .filter(|s| !s.is_empty())
        .map(|s| format!("&al={}", url_encode(s)))
        .unwrap_or_default();

    match source {
        LyricsSource::LrcRed => Some(format!("https://lrc.red/match.json?title={ct}&artist={ca}")),
        LyricsSource::BetterLyrics => Some(format!("https://lyrics-api.boidu.dev/getLyrics?s={ct}&a={ca}{dur}{al}")),
        LyricsSource::BetterLyricsPortato => Some(format!("https://lyrics-api.boidu.dev/qq/getLyrics?s={ct}&a={ca}{dur}{al}")),
        LyricsSource::LyricsPlus => Some(format!("https://lyricsplus.prjktla.my.id/v2/lyrics/get?title={ct}&artist={ca}&duration={duration_sec}")),
        LyricsSource::BiniLyrics => Some(format!("https://lyrics-api.binimum.org/getLyrics?s={ct}&a={ca}{dur}{al}")),
        LyricsSource::Paxsenix => Some(format!("https://lyrics.paxsenix.org/apple-music/lyrics?title={ct}&artist={ca}&duration={duration_sec}")),
        LyricsSource::YouLyPlus => Some(format!("https://lyricsplus.binimum.org/v2/lyrics/get?title={ct}&artist={ca}&duration={duration_sec}")),
        LyricsSource::Unison => video_id.filter(|v| !v.is_empty()).map(|v| format!("https://unison.betterlyrics.org/lyrics?v={v}")),
        LyricsSource::SimpMusic => video_id.filter(|v| !v.is_empty()).map(|v| format!("https://api-lyrics.simpmusic.org/v1/{v}")),
        LyricsSource::LrcLib => Some(format!("https://lrclib.net/api/get?track_name={ct}&artist_name={ca}{al}&duration={duration_sec}")),
        LyricsSource::KuGou => Some(format!("https://lyrics.kugou.com/search?ver=1&man=yes&client=pc&keyword={ca}%20-%20{ct}&duration={}", duration_sec * 1000)),
        LyricsSource::YouTubeMusic => video_id.filter(|v| !v.is_empty()).map(|v| format!("{INNERTUBE_BASE}/next?videoId={v}")),
    }
}

/// Parses `[mm:ss.xx]` or `<mm:ss.xx>` timestamp into milliseconds.
pub fn parse_timestamp_ms(ts: &str) -> Option<u64> {
    let ts = ts.trim();
    let (mins_s, rest) = ts.split_once(':')?;
    let mins: u64 = mins_s.parse().ok()?;
    let (secs_s, frac_s) = match rest.split_once('.') {
        Some((a, b)) => (a, b),
        None => (rest, "0"),
    };
    let secs: u64 = secs_s.parse().ok()?;
    let frac: u64 = match frac_s.len() {
        0 => 0,
        1 => frac_s.parse::<u64>().ok()? * 100,
        2 => frac_s.parse::<u64>().ok()? * 10,
        _ => frac_s[..3].parse::<u64>().ok()?,
    };
    Some(mins * 60_000 + secs * 1000 + frac)
}

/// Parses standard LRC and enhanced word-synced LRC (`[00:12.00]<00:12.00>Hello <00:12.50>world`).
pub fn parse_lrc(raw: &str) -> Vec<LyricSentence> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if !line.starts_with('[') {
            continue;
        }
        let Some(end_bracket) = line.find(']') else {
            continue;
        };
        let Some(start_ms) = parse_timestamp_ms(&line[1..end_bracket]) else {
            continue;
        };
        let body = line[end_bracket + 1..].trim();
        let mut words = Vec::new();
        let mut plain = String::new();

        if body.contains('<') && body.contains('>') {
            let mut rest = body;
            while let Some(lt) = rest.find('<') {
                let Some(gt) = rest[lt..].find('>').map(|i| lt + i) else {
                    break;
                };
                let word_ts = parse_timestamp_ms(&rest[lt + 1..gt]);
                let after = &rest[gt + 1..];
                let next_lt = after.find('<').unwrap_or(after.len());
                let token = after[..next_lt].trim();
                if let Some(ws) = word_ts {
                    if !token.is_empty() {
                        plain.push_str(token);
                        plain.push(' ');
                        words.push(LyricWord {
                            text: token.to_string(),
                            start_ms: ws,
                            end_ms: ws + 450,
                            is_background: token.starts_with('(') && token.ends_with(')'),
                        });
                    }
                }
                rest = &after[next_lt..];
            }
            for i in 0..words.len().saturating_sub(1) {
                words[i].end_ms = words[i + 1].start_ms.max(words[i].start_ms + 40);
            }
        } else {
            plain.push_str(body);
        }

        let text = plain.trim().to_string();
        if !text.is_empty() {
            out.push(LyricSentence {
                text,
                start_ms,
                end_ms: start_ms + 3000,
                words,
                agent: None,
            });
        }
    }
    for i in 0..out.len().saturating_sub(1) {
        out[i].end_ms = out[i + 1].start_ms.max(out[i].start_ms + 100);
    }
    out
}

pub fn has_word_sync(sentences: &[LyricSentence]) -> bool {
    sentences.iter().any(LyricSentence::is_word_synced)
}

pub fn extract_plain_text(sentences: &[LyricSentence]) -> String {
    sentences
        .iter()
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parses SponsorBlock JSON response into typed `SponsorSegment` intervals.
pub fn parse_sponsorblock_segments(raw_json: &str) -> Vec<SponsorSegment> {
    let Ok(json) = Json::parse(raw_json) else {
        return Vec::new();
    };
    let Some(arr) = json.as_arr() else {
        return Vec::new();
    };
    let mut segments = Vec::new();
    for item in arr {
        let Some(cat_s) = item.get_str("category") else {
            continue;
        };
        let Some(category) = SponsorCategory::from_str(cat_s) else {
            continue;
        };
        let Some(seg) = item.get("segment").and_then(|v| v.as_arr()) else {
            continue;
        };
        if seg.len() < 2 {
            continue;
        }
        let start_ms = (seg[0].as_f64().unwrap_or(0.0) * 1000.0) as u64;
        let end_ms = (seg[1].as_f64().unwrap_or(0.0) * 1000.0) as u64;
        let uuid = item.get_str("UUID").unwrap_or("").to_string();
        if end_ms > start_ms {
            segments.push(SponsorSegment {
                category,
                start_ms,
                end_ms,
                uuid,
            });
        }
    }
    segments
}

/// Provider health snapshot returned to the UI lyrics source picker.
pub fn default_provider_states() -> Vec<(LyricsSource, LyricsProviderState)> {
    LyricsSource::ALL
        .iter()
        .copied()
        .map(|s| (s, LyricsProviderState::NotFetched))
        .collect()
}

pub fn github_latest_release_url(owner: &str, repo: &str) -> String {
    format!("https://api.github.com/repos/{owner}/{repo}/releases/latest")
}

/// Fetches raw lyrics from any of the 12 sources via the supplied `HttpTransport`.
pub fn fetch_lyrics_raw(
    transport: &dyn HttpTransport,
    source: LyricsSource,
    title: &str,
    artist: &str,
    album: Option<&str>,
    video_id: Option<&str>,
    duration_sec: u64,
) -> VelaResult<Option<String>> {
    let Some(url) = lyrics_source_url(source, title, artist, album, video_id, duration_sec) else {
        return Ok(None);
    };
    let body = transport.get(&url)?;
    if body.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(body))
    }
}

/// Fetches SponsorBlock skip segments for a YouTube video ID.
pub fn fetch_sponsorblock_segments(
    transport: &dyn HttpTransport,
    video_id: &str,
) -> VelaResult<Vec<SponsorSegment>> {
    let url = format!(
        "https://sponsor.ajay.app/api/skipSegments?videoID={}",
        url_encode(video_id)
    );
    let body = transport.get(&url)?;
    Ok(parse_sponsorblock_segments(&body))
}

/// Queries GitHub latest release metadata for the in-app updater.
pub fn fetch_github_latest_release(
    transport: &dyn HttpTransport,
    owner: &str,
    repo: &str,
) -> VelaResult<String> {
    transport.get(&github_latest_release_url(owner, repo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_urls_for_all_12_lyrics_sources() {
        for source in LyricsSource::ALL {
            let url = lyrics_source_url(source, "Blinding Lights", "The Weeknd", Some("After Hours"), Some("4NRXx6U8ABQ"), 200);
            assert!(url.is_some(), "source {:?} returned None", source);
        }
    }

    #[test]
    fn parses_word_synced_lrc_and_extracts_plain() {
        let lrc = "[00:01.00]<00:01.00>We <00:01.40>glow <00:01.90>(yeah)\n[00:03.50]Next line\n";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 2);
        assert!(has_word_sync(&lines));
        assert_eq!(lines[0].words.len(), 3);
        assert!(lines[0].words[2].is_background);
        assert_eq!(extract_plain_text(&lines), "We glow (yeah)\nNext line");
    }

    #[test]
    fn parses_sponsorblock_segments() {
        let raw = r#"[{"category":"music_offtopic","segment":[12.5,24.0],"UUID":"u1"}]"#;
        let segs = parse_sponsorblock_segments(raw);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].category, SponsorCategory::MusicOfftopic);
        assert_eq!(segs[0].start_ms, 12500);
        assert_eq!(segs[0].end_ms, 24000);
    }
}
