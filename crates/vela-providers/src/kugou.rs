//! Native Rust port of eXMusic's `providers/kugou` (KuGou search + lyrics hash + Base64 decoder).

use crate::url_encode;
use vela_domain::json::Json;

pub fn search_song_url(artist: &str, title: &str, duration_sec: u64) -> String {
    let kw = url_encode(&format!("{artist} - {title}"));
    format!(
        "https://lyrics.kugou.com/search?ver=1&man=yes&client=pc&keyword={kw}&duration={}",
        duration_sec * 1000
    )
}

pub fn search_lyrics_by_hash_url(hash: &str, duration_sec: u64) -> String {
    format!(
        "https://lyrics.kugou.com/search?ver=1&man=yes&client=pc&keyword=&duration={}&hash={}",
        duration_sec * 1000,
        url_encode(hash)
    )
}

pub fn download_lyrics_url(id: &str, access_key: &str) -> String {
    format!(
        "https://lyrics.kugou.com/download?ver=1&client=pc&id={}&accesskey={}&fmt=lrc&charset=utf8",
        url_encode(id),
        url_encode(access_key)
    )
}

/// Zero-dependency RFC 4648 Base64 decoder used for KuGou's `content` field.
pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut buf = 0u32;
    let mut bits = 0u8;
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        buf = (buf << 6) | val as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

/// Extracts `(id, accesskey)` of the best candidate from KuGou `/search` JSON.
pub fn parse_kugou_candidates(raw: &str) -> Vec<(String, String)> {
    let Ok(json) = Json::parse(raw) else {
        return Vec::new();
    };
    let Some(arr) = json.get("candidates").and_then(|c| c.as_arr()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|c| {
            let id = c.get_str("id")?.to_string();
            let key = c.get_str("accesskey")?.to_string();
            Some((id, key))
        })
        .collect()
}

/// Decodes Base64 LRC payload from KuGou `/download` JSON response.
pub fn parse_kugou_download(raw: &str) -> Option<String> {
    let json = Json::parse(raw).ok()?;
    let b64 = json.get_str("content")?;
    let bytes = base64_decode(b64)?;
    String::from_utf8(bytes).ok()
}
