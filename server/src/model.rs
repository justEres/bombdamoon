//! Kleine API-Typen. Plattform und Schwierigkeit werden beim Start festgelegt,
//! nicht nachträglich zusammen mit dem Score vom Client neu gewählt.
use serde::{Deserialize, Serialize};

pub const RULESET: &str = "weather-v1";
pub const RUN_TTL_MS: i64 = 24 * 60 * 60 * 1000;
pub const MIN_DURATION_MS: u64 = 1_000;
pub const MAX_DURATION_MS: u64 = 6 * 60 * 60 * 1000;
pub const CLOCK_GRACE_MS: u64 = 5_000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Browser,
    Desktop,
}
impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Browser => "browser",
            Self::Desktop => "desktop",
        }
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}
impl Difficulty {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartRun {
    pub platform: Platform,
    pub difficulty: Difficulty,
}
#[derive(Debug, Serialize)]
pub struct StartedRun {
    pub run_token: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitScore {
    pub run_token: String,
    pub name: String,
    pub elapsed_ms: u64,
}
/// Ohne Filter entsteht eine gemeinsame Bestenliste. Leere CSV-Auswahl bedeutet
/// keine sichtbaren Kategorien; einzelne Werte bleiben abwärtskompatibel.
#[derive(Debug, Deserialize)]
pub struct BoardQuery {
    pub platform: Option<String>,
    pub difficulty: Option<String>,
    #[serde(default)]
    pub offset: u32,
    #[serde(default = "default_page_size")]
    pub limit: u32,
}
const fn default_page_size() -> u32 {
    100
}
impl Default for BoardQuery {
    fn default() -> Self {
        Self {
            platform: None,
            difficulty: None,
            offset: 0,
            limit: default_page_size(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: i64,
    pub name: String,
    pub platform: String,
    pub difficulty: String,
    pub elapsed_ms: u64,
    pub submitted_at: i64,
    pub ruleset: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Board {
    pub entries: Vec<Entry>,
    pub total: u64,
    pub offset: u32,
    pub limit: u32,
}
