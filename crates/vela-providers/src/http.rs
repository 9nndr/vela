//! Pluggable HTTPS transport used by InnerTube, 12 Lyrics Sources, SponsorBlock,
//! Piped, and GitHub Releases updater. Uses `curl` when available on Linux/Termux/Android
//! CLI, and allows Android hosts to inject an `HttpURLConnection` bridge cleanly.

use std::process::Command;
use vela_domain::{VelaError, VelaResult};

pub trait HttpTransport {
    fn get(&self, url: &str) -> VelaResult<String>;
    fn post_json(&self, url: &str, body: &str) -> VelaResult<String>;
}

/// Zero-dependency HTTPS transport backed by the system `curl` binary (OpenSSL TLS 1.3).
pub struct CurlTransport;

impl CurlTransport {
    fn curl_bin() -> &'static str {
        const PREFIX_CURL: &str = "/data/user/0/com.agy/files/usr/bin/curl";
        if std::path::Path::new(PREFIX_CURL).exists() {
            PREFIX_CURL
        } else {
            "curl"
        }
    }
}

impl HttpTransport for CurlTransport {
    fn get(&self, url: &str) -> VelaResult<String> {
        let out = Command::new(Self::curl_bin())
            .args([
                "-fsSL",
                "--max-time",
                "10",
                "-H",
                "User-Agent: Vela/1.0 (Android; Rust)",
                url,
            ])
            .output()
            .map_err(|e| VelaError::Network(format!("curl spawn failed: {e}")))?;
        if !out.status.success() {
            return Err(VelaError::Network(format!(
                "HTTP GET failed ({}): {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        String::from_utf8(out.stdout).map_err(|e| VelaError::Parse(e.to_string()))
    }

    fn post_json(&self, url: &str, body: &str) -> VelaResult<String> {
        let out = Command::new(Self::curl_bin())
            .args([
                "-fsSL",
                "--max-time",
                "12",
                "-X",
                "POST",
                "-H",
                "Content-Type: application/json",
                "-H",
                "User-Agent: Vela/1.0 (Android; Rust)",
                "--data",
                body,
                url,
            ])
            .output()
            .map_err(|e| VelaError::Network(format!("curl spawn failed: {e}")))?;
        if !out.status.success() {
            return Err(VelaError::Network(format!(
                "HTTP POST failed ({}): {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        String::from_utf8(out.stdout).map_err(|e| VelaError::Parse(e.to_string()))
    }
}
