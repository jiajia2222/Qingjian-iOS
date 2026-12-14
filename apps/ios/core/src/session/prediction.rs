use qingjian_core::{CandidateList, CloudWord, SurroundingText};

use super::Session;
use crate::frame::Frame;

impl Session {
    pub fn set_surrounding(&mut self, before: String, after: String) {
        self.engine.set_rescoring_context(Some(before.clone()));
        self.surrounding = Some(SurroundingText { before, after });
        if !self.engine.composition().is_empty() {
            self.request_prediction();
        }
    }

    pub(super) fn request_prediction(&mut self) {
        self.sentence_at = None;
        if self.tools_open
            || !self.engine.prediction_enabled()
            || !self.engine.prediction_policy().automatic
        {
            return;
        }
        if self.engine.composition().is_empty() {
            self.engine.cancel_composition_prediction();
            self.surrounding = None;
            return;
        }
        self.engine
            .request_prediction(self.surrounding.clone(), &self.candidates.items);
    }

    pub fn poll_prediction(&mut self) -> Option<Frame> {
        if self.tools_open || !self.engine.prediction_enabled() {
            return None;
        }
        let prediction = self.engine.poll_prediction()?;
        if self.engine.composition().is_empty() || self.kana.is_some() {
            return None;
        }
        let local = &self.candidates.items;
        let fresh = |text: &str| !local.iter().any(|candidate| candidate.text == text);
        let sentence = prediction
            .sentence
            .filter(|text| !text.is_empty() && fresh(text) && self.sentence_at.is_none());
        let mut words = CandidateList {
            items: prediction
                .words
                .into_iter()
                .filter(|word| fresh(&word.text) && sentence.as_deref() != Some(&word.text))
                .map(CloudWord::into_candidate)
                .collect(),
        };
        if sentence.is_none() && words.items.is_empty() {
            return None;
        }
        self.engine.annotate(&mut words);
        let mut at = usize::from(!self.candidates.items.is_empty());
        if let Some(text) = sentence {
            let candidate = CloudWord {
                text,
                ..CloudWord::default()
            }
            .into_candidate();
            self.candidates.items.insert(at, candidate);
            self.sentence_at = Some(at);
            at += 1;
        }
        for word in words.items {
            self.candidates.items.insert(at, word);
            at += 1;
        }
        Some(self.frame(String::new()))
    }

    pub(super) fn select_sentence(&mut self, index: usize) -> Option<String> {
        if self.sentence_at != Some(index) {
            return None;
        }
        let text = self.candidates.items.get(index)?.text.clone();
        self.sentence_at = None;
        Some(self.engine.accept_prediction(&text))
    }
}
