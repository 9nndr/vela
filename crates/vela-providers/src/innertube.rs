//! Full InnerTube v1 request builders & response parsers for YouTube Music:
//! - Search & Live Search Suggestions
//! - Player adaptive audio format selector (preferring Opus/AAC highest bitrate)
//! - Browse / Home / Next / Queue endpoints

use crate::{InnerTubeClient, INNERTUBE_BASE};
use vela_domain::{json::Json, FormatInfo};

pub fn endpoint_url(path: &str) -> String {
    format!("{INNERTUBE_BASE}/{path}?prettyPrint=false")
}

pub fn search_body(query: &str, params: Option<&str>, visitor_data: &str) -> Json {
    let mut client = Json::obj();
    client.insert("clientName".into(), Json::Str(InnerTubeClient::WebRemix.client_name().into()));
    client.insert("clientVersion".into(), Json::Str("1.20250101.01.00".into()));
    client.insert("hl".into(), Json::Str("en".into()));
    client.insert("gl".into(), Json::Str("US".into()));
    if !visitor_data.is_empty() {
        client.insert("visitorData".into(), Json::Str(visitor_data.into()));
    }
    let mut ctx = Json::obj();
    ctx.insert("client".into(), Json::Obj(client));
    let mut body = Json::obj();
    body.insert("context".into(), Json::Obj(ctx));
    body.insert("query".into(), Json::Str(query.into()));
    if let Some(p) = params.filter(|s| !s.is_empty()) {
        body.insert("params".into(), Json::Str(p.into()));
    }
    Json::Obj(body)
}

pub fn search_suggestions_body(input: &str, visitor_data: &str) -> Json {
    let mut client = Json::obj();
    client.insert("clientName".into(), Json::Str(InnerTubeClient::WebRemix.client_name().into()));
    client.insert("clientVersion".into(), Json::Str("1.20250101.01.00".into()));
    if !visitor_data.is_empty() {
        client.insert("visitorData".into(), Json::Str(visitor_data.into()));
    }
    let mut ctx = Json::obj();
    ctx.insert("client".into(), Json::Obj(client));
    let mut body = Json::obj();
    body.insert("context".into(), Json::Obj(ctx));
    body.insert("input".into(), Json::Str(input.into()));
    Json::Obj(body)
}

pub fn browse_body(browse_id: &str, params: Option<&str>, visitor_data: &str) -> Json {
    let mut client = Json::obj();
    client.insert("clientName".into(), Json::Str(InnerTubeClient::WebRemix.client_name().into()));
    client.insert("clientVersion".into(), Json::Str("1.20250101.01.00".into()));
    if !visitor_data.is_empty() {
        client.insert("visitorData".into(), Json::Str(visitor_data.into()));
    }
    let mut ctx = Json::obj();
    ctx.insert("client".into(), Json::Obj(client));
    let mut body = Json::obj();
    body.insert("context".into(), Json::Obj(ctx));
    body.insert("browseId".into(), Json::Str(browse_id.into()));
    if let Some(p) = params.filter(|s| !s.is_empty()) {
        body.insert("params".into(), Json::Str(p.into()));
    }
    Json::Obj(body)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedStream {
    pub url: String,
    pub format: FormatInfo,
}

/// Extracts the best audio-only stream from an InnerTube `/player` JSON response.
/// Prefers `audio/webm` (Opus) then `audio/mp4` (AAC), picking the highest bitrate.
pub fn pick_best_audio_stream(video_id: &str, player_json: &str) -> Option<ResolvedStream> {
    let root = Json::parse(player_json).ok()?;
    let loudness_db = root
        .get("playerConfig")
        .and_then(|p| p.get("audioConfig"))
        .and_then(|a| a.get_f64("loudnessDb"))
        .map(|v| v as f32);

    let formats = root
        .get("streamingData")
        .and_then(|s| s.get("adaptiveFormats"))
        .and_then(|a| a.as_arr())?;

    let mut best: Option<(i32, i64, ResolvedStream)> = None;
    for f in formats {
        let mime = f.get_str("mimeType").unwrap_or("");
        if !mime.starts_with("audio/") {
            continue;
        }
        let Some(url) = f.get_str("url").filter(|s| !s.is_empty()) else {
            continue;
        };
        let codec_rank = if mime.contains("opus") { 2 } else { 1 };
        let bitrate = f.get_i64("bitrate").unwrap_or(0);
        let candidate = ResolvedStream {
            url: url.to_string(),
            format: FormatInfo {
                song_id: video_id.to_string(),
                itag: f.get_i64("itag").map(|v| v as i32),
                mime_type: Some(mime.to_string()),
                bitrate: Some(bitrate),
                content_length: f.get_str("contentLength").and_then(|s| s.parse().ok()),
                last_modified: f.get_str("lastModified").and_then(|s| s.parse().ok()),
                loudness_db,
            },
        };
        match &best {
            Some((br, bb, _)) if (*br, *bb) >= (codec_rank, bitrate) => {}
            _ => best = Some((codec_rank, bitrate, candidate)),
        }
    }
    best.map(|(_, _, s)| s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_highest_bitrate_opus_audio_stream() {
        let raw = r#"{
          "playerConfig":{"audioConfig":{"loudnessDb":-3.5}},
          "streamingData":{"adaptiveFormats":[
            {"itag":140,"mimeType":"audio/mp4; codecs=\"mp4a.40.2\"","bitrate":128000,"url":"https://a.test/aac"},
            {"itag":251,"mimeType":"audio/webm; codecs=\"opus\"","bitrate":160000,"contentLength":"4200000","url":"https://a.test/opus"}
          ]}
        }"#;
        let stream = pick_best_audio_stream("vid1", raw).unwrap();
        assert_eq!(stream.format.itag, Some(251));
        assert_eq!(stream.url, "https://a.test/opus");
        assert_eq!(stream.format.loudness_db, Some(-3.5));
    }
}
