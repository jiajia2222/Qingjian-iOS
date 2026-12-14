use qingjian_core::{Candidate, Translation};
use serde::Deserialize;

use super::Session;

#[derive(Debug, Deserialize)]
pub struct DisplayHit {
    pub candidate: usize,
    pub sense: Option<usize>,
}

impl Session {
    pub fn note_displayed(&mut self, hits: &[DisplayHit]) {
        let candidates: Vec<Candidate> = self
            .candidates
            .items
            .iter()
            .enumerate()
            .filter(|(index, _)| {
                hits.iter()
                    .any(|hit| hit.candidate == *index && hit.sense.is_none())
            })
            .map(|(index, candidate)| {
                let mut candidate = candidate.clone();
                candidate.translation = candidate.translation.take().and_then(|translation| {
                    let senses: Vec<_> = translation
                        .senses()
                        .iter()
                        .enumerate()
                        .filter(|(sense, _)| {
                            hits.iter()
                                .any(|hit| hit.candidate == index && hit.sense == Some(*sense))
                        })
                        .map(|(_, sense)| sense.clone())
                        .collect();
                    (!senses.is_empty()).then(|| Translation::new(translation.language, senses))
                });
                candidate
            })
            .collect();
        self.engine.note_displayed(candidates.iter());
    }
}
