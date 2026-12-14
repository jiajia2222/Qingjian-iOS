use std::ops::Range;

use qingjian_core::{Candidate, CandidateKind};
use serde::Serialize;

use super::sense::FrameSense;

#[derive(Debug, Serialize)]
pub struct FrameCandidate {
    pub text: String,
    pub senses: Vec<FrameSense>,
    pub forgettable: bool,
    pub cloud: bool,
    pub contact: bool,
    /// Differing character ranges relative to lead candidate in UTF-16 [start, length] for NSAttributedString.
    pub diff_utf16: Vec<[usize; 2]>,
}

impl FrameCandidate {
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            senses: Vec::new(),
            forgettable: false,
            cloud: false,
            contact: false,
            diff_utf16: Vec::new(),
        }
    }

    pub fn with_diff(mut self, diff: Vec<Range<usize>>) -> Self {
        self.diff_utf16 = diff
            .into_iter()
            .filter_map(|range| {
                let prefix = self.text.get(..range.start)?;
                let slice = self.text.get(range)?;
                let start = prefix.encode_utf16().count();
                let len = slice.encode_utf16().count();
                Some([start, len])
            })
            .collect();
        self
    }

    pub fn with_contact(mut self, contact: bool) -> Self {
        self.contact = contact;
        self
    }
}

impl From<&Candidate> for FrameCandidate {
    fn from(candidate: &Candidate) -> Self {
        Self {
            text: candidate.text.clone(),
            senses: candidate
                .translation
                .iter()
                .flat_map(|translation| translation.senses())
                .map(FrameSense::from)
                .collect(),
            forgettable: candidate.kind.forgettable(),
            cloud: candidate.kind == CandidateKind::Cloud,
            contact: false,
            diff_utf16: Vec::new(),
        }
    }
}
