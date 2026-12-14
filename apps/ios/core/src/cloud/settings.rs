use serde::Deserialize;

use qingjian_predict::PredictConfig;

#[derive(Deserialize)]
pub struct CloudSettings {
    pub base_url: String,
    pub model: String,
    pub api_key: String,

    #[serde(default)]
    pub predict: bool,

    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

fn default_timeout_ms() -> u64 {
    10_000
}

impl CloudSettings {
    pub fn predict_config(&self) -> PredictConfig {
        PredictConfig {
            enabled: true,
            automatic: self.predict,
            base_url: self.base_url.trim().to_owned(),
            model: self.model.trim().to_owned(),
            api_key: Some(self.api_key.trim().to_owned()),
            slots: if self.predict { SLOTS } else { 0 },
            sentence: self.predict,
            vocabulary_translation: false,
            timeout_ms: self.timeout_ms.clamp(1_500, 60_000),
            debounce_ms: DEBOUNCE_MS,
            min_interval_ms: if self.predict {
                PREDICT_INTERVAL_MS
            } else {
                MIN_INTERVAL_MS
            },
            ..PredictConfig::default()
        }
    }
}

const MIN_INTERVAL_MS: u64 = 300;
const PREDICT_INTERVAL_MS: u64 = 1_000;
const DEBOUNCE_MS: u64 = 450;
const SLOTS: usize = 2;
