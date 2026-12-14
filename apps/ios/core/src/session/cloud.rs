use qingjian_core::{NoGlossFiller, NoPredictor};
use qingjian_predict::{CloudGlossFiller, CloudPredictor};

use super::Session;
use crate::cloud::CloudSettings;

impl Session {
    pub fn set_cloud(&mut self, settings: Option<&CloudSettings>) -> bool {
        let predictor = settings.map(|settings| CloudPredictor::new(&settings.predict_config()));
        match predictor {
            Some(Ok(predictor)) => {
                self.engine.set_predictor(Box::new(predictor));
                true
            }
            Some(Err(error)) => {
                tracing::warn!(%error, "cloud predictor failed to start");
                self.engine.set_predictor(Box::new(NoPredictor));
                false
            }
            None => {
                self.engine.set_predictor(Box::new(NoPredictor));
                false
            }
        }
    }

    pub fn translate(&mut self, text: &str) -> bool {
        self.engine.request_translation(text).is_some()
    }

    pub fn translate_between(&mut self, text: &str, source: &str, target: &str) -> bool {
        let (Ok(source), Ok(target)) = (
            source.parse::<qingjian_core::Language>(),
            target.parse::<qingjian_core::Language>(),
        ) else {
            return false;
        };
        self.engine
            .request_translation_between(text, source, target)
            .is_some()
    }

    pub fn poll_translation(&mut self) -> Option<String> {
        self.engine
            .poll_prediction()
            .map(|prediction| prediction.sentence.unwrap_or_default())
    }

    pub fn set_metered(&mut self, metered: bool) {
        self.engine.set_metered(metered);
        self.tools_open = !metered;
    }

    pub fn cancel_translation(&mut self) {
        self.engine.cancel_sentence_translation();
    }

    pub fn set_gloss_fill(&mut self, settings: Option<&CloudSettings>) -> bool {
        let filler = settings.map(|settings| CloudGlossFiller::new(&settings.predict_config()));
        match filler {
            Some(Ok(filler)) => {
                self.engine.set_gloss_filler(Box::new(filler));
                true
            }
            Some(Err(error)) => {
                tracing::warn!(%error, "gloss filler failed to start");
                self.engine.set_gloss_filler(Box::new(NoGlossFiller));
                false
            }
            None => {
                self.engine.set_gloss_filler(Box::new(NoGlossFiller));
                false
            }
        }
    }

    pub fn poll_glosses(&mut self) {
        self.engine.poll_glosses();
    }
}
