use super::Session;
use crate::frame::{Frame, FrameCandidate};

const UNDO_LABEL: &str = "撤销";

impl Session {
    pub fn complete(&mut self, before_cursor: &str) -> Frame {
        if !self.engine.composition().is_empty()
            || self.kana.as_ref().is_some_and(|kana| !kana.is_empty())
        {
            return self.refresh(String::new());
        }
        let after_contact = self.after_contact.take();
        let after_commit = self.after_commit.take();
        let cleared = self.cleared.take();
        let mut frame = self.refresh(String::new());
        if let Some(text) = cleared.filter(|_| before_cursor.is_empty()) {
            self.offer_undo(text, &mut frame);
        }
        if let Some(name) = after_contact.filter(|name| before_cursor.ends_with(name.as_str())) {
            self.offer_contact(&name, &mut frame);
        }
        if let Some(text) = after_commit.filter(|text| before_cursor.ends_with(text.as_str())) {
            self.offer_follow_ups(&text, &mut frame);
        }
        let mut labels = Vec::new();
        for completion in qingjian_core::email_completions(before_cursor) {
            labels.push(completion.domain.to_owned());
            self.completions.push((0, completion.insert));
        }
        for completion in qingjian_core::calculation_completions(before_cursor) {
            labels.push(completion.label);
            self.completions
                .push((completion.replace, completion.insert));
        }
        frame
            .candidates
            .extend(labels.iter().map(|label| FrameCandidate::plain(label)));
        frame
    }

    pub fn push(&mut self, c: char) -> Frame {
        if let Some(kana) = &mut self.kana {
            kana.push(c);
            return self.refresh(String::new());
        }
        if self.engine.code_clears_empty(c) {
            self.engine.clear();
        }
        self.engine.push(c);
        self.refresh(String::new())
    }

    pub fn backspace(&mut self, repeat: bool) -> Frame {
        if let Some(kana) = &mut self.kana {
            kana.backspace();
            return self.refresh(String::new());
        }
        if self.engine.composition().cursor() == 0 {
            self.engine.move_cursor_end();
        }
        self.engine.backspace(repeat);
        self.refresh(String::new())
    }

    pub fn move_caret(&mut self, index: usize) -> Frame {
        if self.kana.is_none()
            && let Ok(query) = self.engine.query()
            && self.engine.move_cursor_to_marked(&query, index)
        {
            return self.refresh(String::new());
        }
        self.frame(String::new())
    }

    pub fn select(&mut self, index: usize) -> Frame {
        if !self.completions.is_empty() {
            let (replace, commit) = self.completions.get(index).cloned().unwrap_or_default();
            if self.follow_up_at.is_some_and(|at| index >= at) {
                return self.select_follow_up(&commit);
            }
            let mut frame = self.refresh(commit);
            frame.replace = replace;
            return frame;
        }
        if let Some(kana) = &mut self.kana {
            let commit = kana.candidates().get(index).cloned().unwrap_or_default();
            if !commit.is_empty() {
                kana.clear();
            }
            return self.refresh(commit);
        }
        if let Some(commit) = self.select_sentence(index) {
            return self.refresh(commit);
        }
        let Some(candidate) = self.candidates.items.get(index).cloned() else {
            return self.refresh(String::new());
        };
        let commit = self.engine.commit(&candidate);
        let mut frame = self.refresh(commit.clone());
        if self.engine.is_contact(&candidate.text) {
            self.offer_contact(&candidate.text, &mut frame);
        } else {
            self.offer_follow_ups(&commit, &mut frame);
        }
        frame
    }

    pub fn select_translation(&mut self, index: usize, sense: usize) -> Frame {
        let commit = self
            .candidates
            .items
            .get(index)
            .and_then(|candidate| self.engine.commit_translation(candidate, sense))
            .unwrap_or_default();
        self.refresh(commit)
    }

    pub fn forget(&mut self, index: usize) -> Frame {
        let Some(candidate) = self.candidates.items.get(index).cloned() else {
            return self.refresh(String::new());
        };
        let forgotten = self.engine.forget(&candidate);
        let notice = forgotten.describe(&candidate.text);
        let mut frame = self.refresh(String::new());
        frame.notice = notice;
        frame
    }

    pub fn commit_raw(&mut self) -> Frame {
        if let Some(kana) = &mut self.kana {
            let hiragana = kana.hiragana();
            kana.clear();
            return self.refresh(hiragana);
        }
        let raw = self.engine.take_raw();
        self.refresh(raw)
    }

    pub fn toggle_single_chars(&mut self) -> Frame {
        self.engine.toggle_single_chars();
        self.refresh(String::new())
    }

    pub fn clear(&mut self) -> Frame {
        if let Some(kana) = &mut self.kana {
            kana.clear();
        }
        self.engine.clear();
        self.refresh(String::new())
    }

    pub fn space(&mut self) -> Frame {
        if self.engine.zhuyin_needs_tone() {
            return self.push(' ');
        }
        let selectable = match &self.kana {
            Some(kana) => !kana.candidates().is_empty(),
            None => !self.candidates.items.is_empty(),
        };
        if selectable {
            self.select(0)
        } else {
            self.commit_raw()
        }
    }

    pub fn cleared(&mut self, text: &str) -> Frame {
        let mut frame = self.refresh(String::new());
        if !text.is_empty() {
            self.offer_undo(text.to_owned(), &mut frame);
        }
        frame
    }

    pub fn has_offer(&self) -> bool {
        self.after_contact.is_some() || self.after_commit.is_some() || self.cleared.is_some()
    }

    fn offer_undo(&mut self, text: String, frame: &mut Frame) {
        frame.candidates.push(FrameCandidate::plain(UNDO_LABEL));
        self.completions.push((0, text.clone()));
        self.cleared = Some(text);
    }

    pub fn pin(&mut self, alternative: &str) -> Frame {
        self.engine.pin_nine_key(alternative);
        self.refresh(String::new())
    }
}
