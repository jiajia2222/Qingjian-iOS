use super::Session;
use crate::frame::{Frame, FrameCandidate};

const FOLLOW_UP_COUNT: usize = 8;

impl Session {
    pub(super) fn offer_follow_ups(&mut self, committed: &str, frame: &mut Frame) {
        if !self.follow_ups
            || self.tools_open
            || self.kana.is_some()
            || committed.is_empty()
            || !self.engine.composition().is_empty()
        {
            return;
        }
        let words = self.engine.follow_ups(FOLLOW_UP_COUNT);
        if words.is_empty() {
            return;
        }
        self.follow_up_at = Some(self.completions.len());
        for word in words {
            frame.candidates.push(FrameCandidate::plain(&word));
            self.completions.push((0, word));
        }
        self.after_commit = Some(committed.to_owned());
    }

    pub(super) fn select_follow_up(&mut self, word: &str) -> Frame {
        let commit = self.engine.commit_follow_up(word);
        let mut frame = self.refresh(commit.clone());
        self.offer_follow_ups(&commit, &mut frame);
        frame
    }
}
