//! Zero-dependency Apple Music TTML XML parser supporting:
//! - Line-level `<p begin="..." end="...">` timing
//! - Word/syllable-level `<span begin="..." end="...">` timing
//! - Duet alignment (`ttm:agent="v1"` / `"v2"`)
//! - Backing vocals (`ttm:role="x-bg"`)

use vela_domain::{LyricSentence, LyricWord};

/// Parses a TTML timestamp (`HH:MM:SS.mmm`, `MM:SS.mmm`, `SS.mmm`, or `1234ms`) into ms.
pub fn parse_ttml_time_ms(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if let Some(ms) = s.strip_suffix("ms") {
        return ms.parse::<f64>().ok().map(|v| v.max(0.0) as u64);
    }
    if let Some(sec) = s.strip_suffix('s') {
        return sec.parse::<f64>().ok().map(|v| (v.max(0.0) * 1000.0) as u64);
    }
    let parts: Vec<&str> = s.split(':').collect();
    match parts.as_slice() {
        [sec] => sec.parse::<f64>().ok().map(|v| (v.max(0.0) * 1000.0) as u64),
        [min, sec] => {
            let m = min.parse::<u64>().ok()?;
            let s = sec.parse::<f64>().ok()?;
            Some(m * 60_000 + (s.max(0.0) * 1000.0) as u64)
        }
        [hr, min, sec] => {
            let h = hr.parse::<u64>().ok()?;
            let m = min.parse::<u64>().ok()?;
            let s = sec.parse::<f64>().ok()?;
            Some(h * 3_600_000 + m * 60_000 + (s.max(0.0) * 1000.0) as u64)
        }
        _ => None,
    }
}

fn attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    if let Some(idx) = tag.find(&needle) {
        let rest = &tag[idx + needle.len()..];
        let end = rest.find('"')?;
        return Some(&rest[..end]);
    }
    let needle_sq = format!("{name}='");
    if let Some(idx) = tag.find(&needle_sq) {
        let rest = &tag[idx + needle_sq.len()..];
        let end = rest.find('\'')?;
        return Some(&rest[..end]);
    }
    None
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

/// Parses Apple Music / BetterLyrics / Bini Lyrics TTML XML into `Vec<LyricSentence>`.
pub fn parse_ttml(xml: &str) -> Vec<LyricSentence> {
    let mut sentences = Vec::new();
    let mut cursor = xml;

    while let Some(p_start_rel) = cursor.find("<p ") {
        let p_start = &cursor[p_start_rel..];
        let Some(open_end) = p_start.find('>') else {
            break;
        };
        let open_tag = &p_start[..open_end + 1];
        let after_open = &p_start[open_end + 1..];
        let Some(close_rel) = after_open.find("</p>") else {
            break;
        };
        let inner = &after_open[..close_rel];
        cursor = &after_open[close_rel + 4..];

        let begin_ms = attr_value(open_tag, "begin")
            .and_then(parse_ttml_time_ms)
            .unwrap_or(0);
        let end_ms = attr_value(open_tag, "end")
            .and_then(parse_ttml_time_ms)
            .unwrap_or(begin_ms + 3000);
        let agent = attr_value(open_tag, "ttm:agent").map(str::to_string);

        let mut words = Vec::new();
        let mut plain = String::new();
        let mut w_cursor = inner;
        let mut in_bg = false;

        while let Some(lt) = w_cursor.find('<') {
            let before = w_cursor[..lt].trim();
            if !before.is_empty() {
                plain.push_str(&decode_xml_entities(before));
                plain.push(' ');
            }
            let rest = &w_cursor[lt..];
            let Some(gt) = rest.find('>') else {
                break;
            };
            let tag = &rest[..gt + 1];
            w_cursor = &rest[gt + 1..];

            if tag.starts_with("<span") {
                if attr_value(tag, "ttm:role") == Some("x-bg") {
                    in_bg = true;
                }
                if let (Some(wb), Some(we)) = (
                    attr_value(tag, "begin").and_then(parse_ttml_time_ms),
                    attr_value(tag, "end").and_then(parse_ttml_time_ms),
                ) {
                    if let Some(span_close) = w_cursor.find("</span>") {
                        let raw_word = w_cursor[..span_close].trim();
                        let decoded = decode_xml_entities(raw_word);
                        if !decoded.is_empty() {
                            plain.push_str(&decoded);
                            plain.push(' ');
                            words.push(LyricWord {
                                text: decoded,
                                start_ms: wb,
                                end_ms: we.max(wb + 20),
                                is_background: in_bg,
                            });
                        }
                        w_cursor = &w_cursor[span_close + 7..];
                    }
                }
            } else if tag.starts_with("</span") {
                in_bg = false;
            }
        }

        let tail = w_cursor.trim();
        if !tail.is_empty() && words.is_empty() {
            plain.push_str(&decode_xml_entities(tail));
        }

        let text = plain.split_whitespace().collect::<Vec<_>>().join(" ");
        if !text.is_empty() {
            sentences.push(LyricSentence {
                text,
                start_ms: begin_ms,
                end_ms: end_ms.max(begin_ms + 100),
                words,
                agent,
            });
        }
    }

    sentences
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ttml_duet_and_backing_vocals() {
        let xml = r#"<tt><body><div>
          <p begin="00:01.000" end="00:03.500" ttm:agent="v1">
            <span begin="00:01.000" end="00:01.400">Hello</span>
            <span begin="00:01.500" end="00:02.100">world</span>
            <span ttm:role="x-bg"><span begin="00:02.200" end="00:03.000">(oh yeah)</span></span>
          </p>
          <p begin="00:04.000" end="00:06.000" ttm:agent="v2">Second voice</p>
        </div></body></tt>"#;
        let lines = parse_ttml(xml);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].agent.as_deref(), Some("v1"));
        assert_eq!(lines[0].words.len(), 3);
        assert!(lines[0].words[2].is_background);
        assert_eq!(lines[1].agent.as_deref(), Some("v2"));
        assert_eq!(lines[1].text, "Second voice");
    }
}
