//! Zero-dependency JSON helper + core domain entities, preferences, and enums
//! covering 100% of the eXMusic Room schema v32 and settings surface.

pub mod json;
pub mod models;
pub mod prefs;
pub mod lyrics;

pub use models::*;
pub use prefs::*;
pub use lyrics::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VelaError {
    NotFound(String),
    InvalidInput(String),
    Network(String),
    Parse(String),
    Storage(String),
    Cipher(String),
}

impl std::fmt::Display for VelaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VelaError::NotFound(m) => write!(f, "not found: {m}"),
            VelaError::InvalidInput(m) => write!(f, "invalid input: {m}"),
            VelaError::Network(m) => write!(f, "network error: {m}"),
            VelaError::Parse(m) => write!(f, "parse error: {m}"),
            VelaError::Storage(m) => write!(f, "storage error: {m}"),
            VelaError::Cipher(m) => write!(f, "cipher error: {m}"),
        }
    }
}

impl std::error::Error for VelaError {}

pub type VelaResult<T> = Result<T, VelaError>;
