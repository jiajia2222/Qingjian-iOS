mod clipboard;
mod cloud;
mod contacts;
mod dictionaries;
mod display;
mod follow_up;
mod keys;
pub mod neural;
mod options;
mod prediction;
mod scheme;
mod swipe;
mod voice;

use std::path::PathBuf;
use std::sync::OnceLock;

use qingjian_core::{
    CandidateList, Engine, NoTranscriber, RomajiComposer, ShapeDecoder, SurroundingText,
    SwipeDecoder, SwipeLexicon, TraditionalVariant, Transcriber, differs_from_lead,
};

use crate::frame::{Frame, FrameCandidate};
use dictionaries::Mounted;

pub struct Session {
    pub(crate) engine: Engine,
    pub(crate) candidates: CandidateList,
    pub(crate) preedit: String,
    pub(crate) preedit_cursor: usize,
    pub(crate) preedit_pinned: (usize, usize),
    pub(crate) pinyin_choices: Vec<String>,
    pub(crate) completions: Vec<(usize, String)>,
    pub(crate) kana: Option<RomajiComposer>,
    pub(crate) code_table: PathBuf,
    pub(crate) data_dir: PathBuf,
    pub(crate) user_dir: PathBuf,
    pub(crate) traditional_variant: TraditionalVariant,
    pub(crate) dictionaries: Vec<Mounted>,
    pub(crate) glossary: Option<Mounted>,
    pub(crate) surrounding: Option<SurroundingText>,
    pub(crate) sentence_at: Option<usize>,
    pub(crate) contact_details: bool,
    pub(crate) after_contact: Option<String>,
    pub(crate) follow_ups: bool,
    pub(crate) candidate_diff_highlight: bool,
    pub(crate) after_commit: Option<String>,
    pub(crate) follow_up_at: Option<usize>,
    pub(crate) cleared: Option<String>,
    pub(crate) tools_open: bool,
    pub(crate) transcriber: Box<dyn Transcriber>,
    pub(crate) swipe_decoder: Box<dyn SwipeDecoder>,
    pub(crate) swipe_pinyin: OnceLock<SwipeLexicon>,
    pub(crate) swipe_english: OnceLock<SwipeLexicon>,
}

impl Session {
    pub fn new(engine: Engine, code_table: PathBuf, data_dir: PathBuf, user_dir: PathBuf) -> Self {
        Self {
            code_table,
            data_dir,
            user_dir,
            engine,
            candidates: CandidateList::default(),
            preedit: String::new(),
            preedit_cursor: 0,
            preedit_pinned: (0, 0),
            pinyin_choices: Vec::new(),
            completions: Vec::new(),
            kana: None,
            traditional_variant: TraditionalVariant::Taiwan,
            dictionaries: Vec::new(),
            glossary: None,
            surrounding: None,
            sentence_at: None,
            tools_open: false,
            contact_details: false,
            after_contact: None,
            follow_ups: true,
            candidate_diff_highlight: true,
            after_commit: None,
            follow_up_at: None,
            cleared: None,
            transcriber: Box::new(NoTranscriber),
            swipe_decoder: Box::new(ShapeDecoder),
            swipe_pinyin: OnceLock::new(),
            swipe_english: OnceLock::new(),
        }
    }

    pub fn flush(&mut self) {
        self.engine.flush_learning();
    }

    pub fn reset(&mut self) {
        self.engine.clear();
        self.engine.break_chain();
        self.engine.note_displayed(std::iter::empty());
        self.engine.flush_learning();
        self.candidates.items.clear();
        self.preedit.clear();
        self.preedit_cursor = 0;
        self.pinyin_choices.clear();
        self.surrounding = None;
        self.sentence_at = None;
        self.completions.clear();
        self.after_contact = None;
        self.after_commit = None;
        self.follow_up_at = None;
        self.cleared = None;
        if let Some(kana) = &mut self.kana {
            kana.clear();
        }
    }

    pub(crate) fn refresh(&mut self, commit: String) -> Frame {
        self.pinyin_choices.clear();
        self.preedit_pinned = (0, 0);
        self.completions.clear();
        self.after_contact = None;
        self.after_commit = None;
        self.follow_up_at = None;
        self.cleared = None;
        if let Some(kana) = &self.kana {
            self.preedit = kana.preedit();
            self.preedit_cursor = self.preedit.chars().count();
            let candidates = kana
                .candidates()
                .iter()
                .map(|text| FrameCandidate::plain(text))
                .collect();
            self.candidates.items.clear();
            return Frame {
                commit,
                replace: 0,
                preedit: self.preedit.clone(),
                preedit_cursor: self.preedit_cursor,
                preedit_pinned: (0, 0),
                notice: String::new(),
                pinyin_choices: Vec::new(),
                candidates,
                expression: false,
                single_chars: false,
                rescoring_pending: false,
            };
        }
        if self.engine.composition().is_empty() {
            self.candidates.items.clear();
            self.preedit.clear();
            self.preedit_cursor = 0;
        } else {
            match self.engine.query() {
                Ok(mut query) => {
                    query.candidates.items.truncate(Frame::MAX_CANDIDATES);
                    self.engine.annotate(&mut query.candidates);
                    self.preedit = query.marked_text();
                    self.preedit_cursor = query.marked_cursor();
                    let held = query.held.chars().count();
                    self.preedit_pinned = (held, held + self.engine.nine_key_pinned());
                    self.pinyin_choices = std::mem::take(&mut query.pinyin_choices);
                    self.candidates = query.candidates;
                }
                Err(error) => {
                    tracing::debug!(%error, "query failed, keeping raw preedit");
                    self.preedit = self.engine.held_text() + self.engine.composition().text();
                    self.preedit_cursor = self.preedit.chars().count();
                    self.candidates.items.clear();
                }
            }
        }
        self.request_prediction();
        self.frame(commit)
    }

    pub(crate) fn frame(&self, commit: String) -> Frame {
        Frame {
            commit,
            replace: 0,
            preedit: self.preedit.clone(),
            preedit_cursor: self.preedit_cursor,
            preedit_pinned: self.preedit_pinned,
            notice: String::new(),
            pinyin_choices: self.pinyin_choices.clone(),
            candidates: self
                .candidates
                .items
                .iter()
                .map(|candidate| {
                    let diff = if self.candidate_diff_highlight {
                        self.candidates
                            .items
                            .first()
                            .map_or_else(Vec::new, |lead| differs_from_lead(lead, candidate))
                    } else {
                        Vec::new()
                    };
                    FrameCandidate::from(candidate)
                        .with_contact(self.engine.is_contact(&candidate.text))
                        .with_diff(diff)
                })
                .collect(),
            expression: self.engine.expression_mode() || self.engine.unicode_entry(),
            single_chars: self.engine.composition().single_chars(),
            rescoring_pending: self.engine.rescoring_pending(),
        }
    }
}
