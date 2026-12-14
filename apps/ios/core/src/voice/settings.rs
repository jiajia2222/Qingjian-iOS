use qingjian_core::{NoTranscriber, Transcriber};
use qingjian_voice::{VolcengineConfig, VolcengineTranscriber};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct VoiceSettings {
    pub provider: String,
    pub api_key: String,
    #[serde(default)]
    pub resource_id: String,
}

impl VoiceSettings {
    pub fn volcengine(&self) -> Option<VolcengineConfig> {
        if self.provider != PROVIDER_VOLCENGINE {
            return None;
        }
        let resource = if self.resource_id.trim().is_empty() {
            VolcengineConfig::HOURLY
        } else {
            self.resource_id.as_str()
        };
        Some(VolcengineConfig::new(self.api_key.as_str(), resource))
    }

    pub fn transcriber(&self) -> Box<dyn Transcriber> {
        match self.volcengine() {
            Some(config) => Box::new(VolcengineTranscriber::new(config)),
            None => Box::new(NoTranscriber),
        }
    }
}

const PROVIDER_VOLCENGINE: &str = "volcengine";
