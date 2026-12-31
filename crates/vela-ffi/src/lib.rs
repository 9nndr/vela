//! Clean C-ABI JSON command dispatcher bridging the Android host (`VelaNative.java`)
//! to the real Rust crates (`vela-domain`, `vela-storage`, `vela-cipher`, `vela-providers`, `vela-audio`).

pub mod jni;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::{Mutex, OnceLock};
use vela_audio::{crossfade_gains, AudioEngineState};
use vela_cipher::{extract_sts, parse_player_config};
use vela_domain::{json::Json, LyricsSource};
use vela_providers::{
    http::{CurlTransport, HttpTransport},
    innertube::{pick_best_audio_stream, search_body},
    lyrics_parsers::parse_github_release,
    ttml::parse_ttml,
    github_latest_release_url, lyrics_source_url, parse_lrc, parse_sponsorblock_segments,
};
use vela_storage::{parse_playlist_csv, schema_v32_sql};

static ENGINE: OnceLock<Mutex<AudioEngineState>> = OnceLock::new();

fn engine() -> &'static Mutex<AudioEngineState> {
    ENGINE.get_or_init(|| Mutex::new(AudioEngineState::default()))
}

/// Core JSON RPC entrypoint called by both C-ABI consumers and JNI wrappers.
pub fn dispatch_command(cmd_json: &str) -> String {
    let Ok(req) = Json::parse(cmd_json) else {
        return r#"{"ok":false,"error":"invalid json"}"#.into();
    };
    let action = req.get_str("action").unwrap_or("");
    let mut out = Json::obj();

    match action {
        "ping" => {
            out.insert("ok".into(), Json::Bool(true));
            out.insert("engine".into(), Json::Str("vela-core-rust".into()));
            out.insert("version".into(), Json::Str("1.0.0".into()));
            out.insert("schemaTables".into(), Json::Num(14.0));
            out.insert("lyricsSources".into(), Json::Num(LyricsSource::ALL.len() as f64));
        }
        "schema_sql" => {
            out.insert("ok".into(), Json::Bool(true));
            out.insert("sql".into(), Json::Str(schema_v32_sql().into()));
        }
        "lyrics_sources" => {
            let arr = LyricsSource::ALL
                .iter()
                .map(|s| {
                    let mut o = Json::obj();
                    o.insert("id".into(), Json::Str(s.id().into()));
                    o.insert("label".into(), Json::Str(s.label().into()));
                    o.insert("detail".into(), Json::Str(s.detail().into()));
                    o.insert("wordSynced".into(), Json::Bool(s.word_synced()));
                    Json::Obj(o)
                })
                .collect();
            out.insert("ok".into(), Json::Bool(true));
            out.insert("sources".into(), Json::Arr(arr));
        }
        "lyrics_url" => {
            let src = req.get_str("source").and_then(LyricsSource::from_id);
            let title = req.get_str("title").unwrap_or("");
            let artist = req.get_str("artist").unwrap_or("");
            let album = req.get_str("album");
            let video_id = req.get_str("videoId");
            let dur = req.get_f64("durationSec").unwrap_or(0.0) as u64;
            match src.and_then(|s| lyrics_source_url(s, title, artist, album, video_id, dur)) {
                Some(url) => {
                    out.insert("ok".into(), Json::Bool(true));
                    out.insert("url".into(), Json::Str(url));
                }
                None => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str("source requires videoId or invalid id".into()));
                }
            }
        }
        "parse_lrc" => {
            let raw = req.get_str("raw").unwrap_or("");
            let lines = parse_lrc(raw);
            out.insert("ok".into(), Json::Bool(true));
            out.insert(
                "sentences".into(),
                Json::Arr(lines.iter().map(|s| s.to_json()).collect()),
            );
        }
        "parse_sponsorblock" => {
            let raw = req.get_str("raw").unwrap_or("[]");
            let segs = parse_sponsorblock_segments(raw);
            out.insert("ok".into(), Json::Bool(true));
            out.insert("count".into(), Json::Num(segs.len() as f64));
        }
        "import_csv" => {
            let csv = req.get_str("csv").unwrap_or("");
            match parse_playlist_csv(csv) {
                Ok(rows) => {
                    out.insert("ok".into(), Json::Bool(true));
                    out.insert("count".into(), Json::Num(rows.len() as f64));
                    out.insert(
                        "tracks".into(),
                        Json::Arr(
                            rows.into_iter()
                                .map(|r| {
                                    let mut o = Json::obj();
                                    o.insert("title".into(), Json::Str(r.title));
                                    o.insert("artist".into(), Json::Str(r.artist));
                                    o.insert("durationMs".into(), Json::Num(r.duration_ms as f64));
                                    Json::Obj(o)
                                })
                                .collect(),
                        ),
                    );
                }
                Err(e) => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str(e.to_string()));
                }
            }
        }
        "crossfade_curve" => {
            let t = req.get_f64("t").unwrap_or(0.5) as f32;
            let (out_g, in_g) = crossfade_gains(t);
            out.insert("ok".into(), Json::Bool(true));
            out.insert("outgoing".into(), Json::Num(out_g as f64));
            out.insert("incoming".into(), Json::Num(in_g as f64));
        }
        "validate_cipher_config" => {
            let raw = req.get_str("raw").unwrap_or("");
            match parse_player_config(raw) {
                Ok(doc) => {
                    out.insert("ok".into(), Json::Bool(true));
                    out.insert("schemaVersion".into(), Json::Num(doc.schema_version as f64));
                    out.insert("playerCount".into(), Json::Num(doc.players.len() as f64));
                }
                Err(e) => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str(e.to_string()));
                }
            }
        }
        "extract_sts" => {
            let js = req.get_str("js").unwrap_or("");
            out.insert("ok".into(), Json::Bool(true));
            out.insert(
                "sts".into(),
                extract_sts(js).map(Json::Str).unwrap_or(Json::Null),
            );
        }
        "get_prefs" => {
            let guard = engine().lock().unwrap();
            out.insert("ok".into(), Json::Bool(true));
            out.insert("prefs".into(), guard.prefs.to_json());
        }
        "set_crossfade" => {
            let secs = req.get_f64("seconds").unwrap_or(0.0).clamp(0.0, 12.0) as u8;
            let mut guard = engine().lock().unwrap();
            guard.prefs.crossfade_duration_sec = secs;
            out.insert("ok".into(), Json::Bool(true));
            out.insert("crossfadeDurationSec".into(), Json::Num(secs as f64));
        }
        "fetch_lyrics" => {
            let src = req.get_str("source").and_then(LyricsSource::from_id);
            let title = req.get_str("title").unwrap_or("");
            let artist = req.get_str("artist").unwrap_or("");
            let album = req.get_str("album");
            let video_id = req.get_str("videoId");
            let dur = req.get_f64("durationSec").unwrap_or(0.0) as u64;
            match src.and_then(|s| lyrics_source_url(s, title, artist, album, video_id, dur)) {
                Some(url) => match CurlTransport.get(&url) {
                    Ok(body) => {
                        out.insert("ok".into(), Json::Bool(true));
                        out.insert("url".into(), Json::Str(url));
                        out.insert("body".into(), Json::Str(body));
                    }
                    Err(e) => {
                        out.insert("ok".into(), Json::Bool(false));
                        out.insert("error".into(), Json::Str(e.to_string()));
                    }
                },
                None => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str("invalid source or missing videoId".into()));
                }
            }
        }
        "fetch_github_release" => {
            let owner = req.get_str("owner").unwrap_or("exilonium");
            let repo = req.get_str("repo").unwrap_or("eXMusic");
            let url = github_latest_release_url(owner, repo);
            match CurlTransport.get(&url) {
                Ok(body) => {
                    out.insert("ok".into(), Json::Bool(true));
                    out.insert("body".into(), Json::Str(body));
                }
                Err(e) => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str(e.to_string()));
                }
            }
        }
        "parse_ttml" => {
            let xml = req.get_str("xml").unwrap_or("");
            let lines = parse_ttml(xml);
            out.insert("ok".into(), Json::Bool(true));
            out.insert(
                "sentences".into(),
                Json::Arr(lines.iter().map(|s| s.to_json()).collect()),
            );
        }
        "pick_audio_stream" => {
            let vid = req.get_str("videoId").unwrap_or("");
            let raw = req.get_str("playerJson").unwrap_or("{}");
            match pick_best_audio_stream(vid, raw) {
                Some(stream) => {
                    out.insert("ok".into(), Json::Bool(true));
                    out.insert("url".into(), Json::Str(stream.url));
                    out.insert("format".into(), stream.format.to_json());
                }
                None => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str("no playable audio stream".into()));
                }
            }
        }
        "innertube_search_body" => {
            let q = req.get_str("query").unwrap_or("");
            let vd = req.get_str("visitorData").unwrap_or("");
            out.insert("ok".into(), Json::Bool(true));
            out.insert("body".into(), search_body(q, None, vd));
        }
        "parse_github_release" => {
            let raw = req.get_str("raw").unwrap_or("{}");
            match parse_github_release(raw) {
                Some((tag, apk)) => {
                    out.insert("ok".into(), Json::Bool(true));
                    out.insert("tag".into(), Json::Str(tag));
                    out.insert("apkUrl".into(), apk.map(Json::Str).unwrap_or(Json::Null));
                }
                None => {
                    out.insert("ok".into(), Json::Bool(false));
                    out.insert("error".into(), Json::Str("invalid release json".into()));
                }
            }
        }
        _ => {
            out.insert("ok".into(), Json::Bool(false));
            out.insert("error".into(), Json::Str(format!("unknown action: {action}")));
        }
    }

    Json::Obj(out).to_json_string()
}

/// C-ABI entrypoint: caller must free returned pointer with `vela_free_string`.
#[no_mangle]
pub extern "C" fn vela_dispatch(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return CString::new(r#"{"ok":false,"error":"null input"}"#)
            .unwrap()
            .into_raw();
    }
    let c_str = unsafe { CStr::from_ptr(input) };
    let resp = match c_str.to_str() {
        Ok(s) => dispatch_command(s),
        Err(_) => r#"{"ok":false,"error":"invalid utf-8"}"#.into(),
    };
    CString::new(resp)
        .unwrap_or_else(|_| CString::new(r#"{"ok":false,"error":"nul byte"}"#).unwrap())
        .into_raw()
}

/// Frees a string allocated by `vela_dispatch`.
#[no_mangle]
pub extern "C" fn vela_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_and_lyrics_sources_round_trip() {
        let ping = Json::parse(&dispatch_command(r#"{"action":"ping"}"#)).unwrap();
        assert_eq!(ping.get_bool("ok"), Some(true));
        assert_eq!(ping.get_i64("lyricsSources"), Some(12));
        assert_eq!(ping.get_i64("schemaTables"), Some(14));

        let sources = Json::parse(&dispatch_command(r#"{"action":"lyrics_sources"}"#)).unwrap();
        assert_eq!(sources.get("sources").unwrap().as_arr().unwrap().len(), 12);
    }
}
