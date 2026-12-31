//! Native Rust port of eXMusic's `zemer-cipher` core:
//! - Strict player_configs.json schema validation (v1 parity fixtures)
//! - Signature timestamp (STS) extractor
//! - Cipher operation transform pipeline (reverse, swap, slice)
//! - Renderer recovery policy

use std::collections::HashSet;
use vela_domain::{json::Json, VelaError, VelaResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CipherOp {
    Reverse,
    Swap(usize),
    Slice(usize),
}

impl CipherOp {
    pub fn apply(&self, chars: &mut Vec<char>) {
        match *self {
            CipherOp::Reverse => chars.reverse(),
            CipherOp::Swap(b) => {
                if !chars.is_empty() {
                    let idx = b % chars.len();
                    chars.swap(0, idx);
                }
            }
            CipherOp::Slice(n) => {
                if n < chars.len() {
                    chars.drain(0..n);
                } else {
                    chars.clear();
                }
            }
        }
    }
}

pub fn apply_cipher(signature: &str, ops: &[CipherOp]) -> String {
    let mut chars: Vec<char> = signature.chars().collect();
    for op in ops {
        op.apply(&mut chars);
    }
    chars.into_iter().collect()
}

/// Validates a `player_configs.json` document using the same strict rules
/// as zemer-cipher's config parity test suite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerConfigEntry {
    pub id: String,
    pub aliases: Vec<String>,
    pub sts: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerConfigDocument {
    pub schema_version: u32,
    pub players: Vec<PlayerConfigEntry>,
}

pub const SUPPORTED_SCHEMA_VERSION: u32 = 1;

pub fn parse_player_config(raw: &str) -> VelaResult<PlayerConfigDocument> {
    let json = Json::parse(raw).map_err(VelaError::Parse)?;
    let obj = json
        .as_obj()
        .ok_or_else(|| VelaError::Cipher("player config root must be an object".into()))?;
    let schema_version = obj
        .get("schema_version")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| VelaError::Cipher("missing or invalid schema_version".into()))?
        as u32;
    if schema_version == 0 || schema_version > SUPPORTED_SCHEMA_VERSION {
        return Err(VelaError::Cipher(format!(
            "unsupported schema_version: {schema_version}"
        )));
    }
    let players_arr = obj
        .get("players")
        .and_then(|v| v.as_arr())
        .ok_or_else(|| VelaError::Cipher("missing players array".into()))?;

    let mut seen_ids = HashSet::new();
    let mut players = Vec::with_capacity(players_arr.len());
    for item in players_arr {
        let id = item
            .get_str("id")
            .filter(|s| !s.is_empty())
            .ok_or_else(|| VelaError::Cipher("player entry missing id".into()))?
            .to_string();
        if !seen_ids.insert(id.clone()) {
            return Err(VelaError::Cipher(format!("duplicate player id/alias: {id}")));
        }
        let mut aliases = Vec::new();
        if let Some(arr) = item.get("aliases").and_then(|v| v.as_arr()) {
            for a in arr {
                let alias = a
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| VelaError::Cipher("invalid alias".into()))?
                    .to_string();
                if !seen_ids.insert(alias.clone()) {
                    return Err(VelaError::Cipher(format!(
                        "alias collision detected: {alias}"
                    )));
                }
                aliases.push(alias);
            }
        }
        let sts = item.get_str("sts").map(str::to_string);
        players.push(PlayerConfigEntry { id, aliases, sts });
    }
    Ok(PlayerConfigDocument {
        schema_version,
        players,
    })
}

/// Extracts `signatureTimestamp` (STS) from YouTube player JS source.
pub fn extract_sts(player_js: &str) -> Option<String> {
    for needle in ["signatureTimestamp:", "sts:"] {
        if let Some(idx) = player_js.find(needle) {
            let rest = &player_js[idx + needle.len()..];
            let digits: String = rest
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if digits.len() >= 4 {
                return Some(digits);
            }
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    RetrySameRenderer,
    SwitchClientFallback,
    RefreshPlayerConfig,
    FallbackYtDlp,
}

#[derive(Debug, Clone)]
pub struct RendererRecoveryPolicy {
    pub max_retries: u32,
}

impl Default for RendererRecoveryPolicy {
    fn default() -> Self {
        Self { max_retries: 2 }
    }
}

impl RendererRecoveryPolicy {
    pub fn next_action(&self, attempt: u32, http_status: u16, has_yt_dlp: bool) -> RecoveryAction {
        match http_status {
            403 => {
                if attempt == 0 {
                    RecoveryAction::RefreshPlayerConfig
                } else if attempt <= self.max_retries {
                    RecoveryAction::SwitchClientFallback
                } else if has_yt_dlp {
                    RecoveryAction::FallbackYtDlp
                } else {
                    RecoveryAction::SwitchClientFallback
                }
            }
            429 | 500..=599 if attempt < self.max_retries => RecoveryAction::RetrySameRenderer,
            _ if has_yt_dlp && attempt >= self.max_retries => RecoveryAction::FallbackYtDlp,
            _ => RecoveryAction::SwitchClientFallback,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cipher_ops_transform_deterministically() {
        let out = apply_cipher(
            "abcdefg",
            &[CipherOp::Reverse, CipherOp::Slice(1), CipherOp::Swap(2)],
        );
        // reverse -> gfedcba, slice(1) -> fedcba, swap(2) -> defcba
        assert_eq!(out, "defcba");
    }

    #[test]
    fn config_rejects_alias_collision_and_future_version() {
        let bad_ver = r#"{"schema_version":9,"players":[]}"#;
        assert!(parse_player_config(bad_ver).is_err());

        let collision = r#"{"schema_version":1,"players":[{"id":"p1","aliases":["a1"]},{"id":"p2","aliases":["a1"]}]}"#;
        assert!(parse_player_config(collision).is_err());

        let ok = r#"{"schema_version":1,"players":[{"id":"p1","aliases":["legacy"],"sts":"20123"}]}"#;
        let doc = parse_player_config(ok).unwrap();
        assert_eq!(doc.players[0].sts.as_deref(), Some("20123"));
    }

    #[test]
    fn extracts_sts_from_player_js() {
        assert_eq!(extract_sts("var x={signatureTimestamp:20155,foo:1};"), Some("20155".into()));
    }
}
