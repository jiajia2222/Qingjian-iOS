//! 键盘设置里影响候选的选项，与 PC 配置文件及 Android 版保持一致。

use qingjian_core::{ENGLISH_CANDIDATES_MAX, FuzzyRules, Language, TraditionalVariant};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct InputOptions {
    #[serde(default)]
    pub fuzzy: Vec<String>,

    pub full_width_punctuation: bool,

    #[serde(default = "default_true")]
    pub pair_punctuation: bool,

    #[serde(default)]
    pub english_pair_punctuation: bool,

    #[serde(default)]
    pub blocked: Vec<String>,

    pub english_in_chinese: bool,

    #[serde(default = "default_english_max_in_chinese")]
    pub english_max_in_chinese: usize,

    #[serde(default = "default_english_min_position")]
    pub english_min_position: usize,

    pub chinese_first: bool,

    #[serde(default = "default_learning_language")]
    pub learning_language: String,

    #[serde(default = "default_traditional_variant")]
    pub traditional_variant: TraditionalVariant,

    #[serde(default = "default_true")]
    pub learning: bool,

    #[serde(default = "default_true")]
    pub auto_phrase: bool,

    #[serde(default = "default_phrase_chars")]
    pub auto_phrase_max_chars: usize,

    #[serde(default = "default_domains")]
    pub domains: Vec<String>,

    #[serde(default)]
    pub disabled_dictionaries: Vec<String>,

    #[serde(default = "default_true")]
    pub hold_selections: bool,

    #[serde(default = "default_true")]
    pub spelling_correction: bool,

    #[serde(default)]
    pub zero_initial_abbreviation: bool,

    #[serde(default = "default_true")]
    pub follow_ups: bool,

    #[serde(default = "default_true")]
    pub candidate_diff_highlight: bool,

    #[serde(default = "default_emoji")]
    pub emoji: u8,

    #[serde(default = "default_kaomoji")]
    pub kaomoji: u8,

    #[serde(default = "default_symbols")]
    pub symbols: u8,
}

pub const DEFAULT_ENGLISH_MAX_IN_CHINESE: usize = ENGLISH_CANDIDATES_MAX;
pub const DEFAULT_ENGLISH_MIN_POSITION: usize = 1;
pub const MAX_ENGLISH_MIN_POSITION: usize = 9;
pub const DEFAULT_LEARNING_LANGUAGE: &str = "en";
pub const DEFAULT_TRADITIONAL_VARIANT: TraditionalVariant = TraditionalVariant::Taiwan;
pub const DEFAULT_DOMAINS: [&str; 1] = ["idioms"];
pub const EXTRA_COUNTS: [u8; 4] = [0, 1, 2, 3];
pub const DEFAULT_EMOJI: u8 = 3;
pub const DEFAULT_KAOMOJI: u8 = 1;
pub const DEFAULT_SYMBOLS: u8 = 1;

fn default_english_max_in_chinese() -> usize {
    DEFAULT_ENGLISH_MAX_IN_CHINESE
}
fn default_english_min_position() -> usize {
    DEFAULT_ENGLISH_MIN_POSITION
}
fn default_emoji() -> u8 {
    DEFAULT_EMOJI
}
fn default_kaomoji() -> u8 {
    DEFAULT_KAOMOJI
}
fn default_symbols() -> u8 {
    DEFAULT_SYMBOLS
}
fn default_learning_language() -> String {
    DEFAULT_LEARNING_LANGUAGE.to_owned()
}
fn default_traditional_variant() -> TraditionalVariant {
    DEFAULT_TRADITIONAL_VARIANT
}
fn default_true() -> bool {
    true
}
fn default_phrase_chars() -> usize {
    4
}
fn default_domains() -> Vec<String> {
    DEFAULT_DOMAINS.map(str::to_owned).to_vec()
}

impl InputOptions {
    pub fn fuzzy_rules(&self) -> FuzzyRules {
        let mut rules = FuzzyRules::default();
        for name in &self.fuzzy {
            if !rules.enable(name) {
                tracing::warn!(name, "unknown fuzzy rule");
            }
        }
        rules
    }

    pub fn learning_language(&self) -> Option<Language> {
        learning_language(&self.learning_language)
    }

    pub fn traditional_variant(&self) -> TraditionalVariant {
        match self.traditional_variant {
            TraditionalVariant::Off => TraditionalVariant::Taiwan,
            variant => variant,
        }
    }
}

pub fn learning_language(code: &str) -> Option<Language> {
    if code.trim().eq_ignore_ascii_case("off") {
        return None;
    }
    match code.parse() {
        Ok(Language::Chinese) | Err(_) => Some(Language::English),
        Ok(language) => Some(language),
    }
}
