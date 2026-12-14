use qingjian_core::{SwipeKey, SwipeLexicon, SwipePoint};

use super::Session;
use crate::frame::Frame;

impl Session {
    pub fn decode_swipe(&self, trace: &[SwipePoint], keys: &[SwipeKey]) -> String {
        self.decode_with(trace, keys, self.english_lexicon())
    }

    pub fn swipe(&mut self, trace: &[SwipePoint], keys: &[SwipeKey]) -> Frame {
        let letters = if self.kana.is_some() {
            self.decode_with(trace, keys, &SwipeLexicon::default())
        } else if self.engine.english_mode() {
            self.decode_with(trace, keys, self.english_lexicon())
        } else {
            let pinyin = self
                .swipe_pinyin
                .get_or_init(|| SwipeLexicon::from_dictionary(self.engine.dictionary()));
            self.decode_with(trace, keys, pinyin)
        };
        for letter in letters.chars() {
            match &mut self.kana {
                Some(kana) => {
                    kana.push(letter);
                }
                None => {
                    self.engine.push(letter);
                }
            }
        }
        self.refresh(String::new())
    }

    fn english_lexicon(&self) -> &SwipeLexicon {
        self.swipe_english.get_or_init(|| {
            self.engine
                .english_words()
                .map(SwipeLexicon::from_word_list)
                .unwrap_or_default()
        })
    }

    fn decode_with(
        &self,
        trace: &[SwipePoint],
        keys: &[SwipeKey],
        lexicon: &SwipeLexicon,
    ) -> String {
        self.swipe_decoder
            .decode(trace, keys, lexicon)
            .into_iter()
            .next()
            .unwrap_or_default()
    }
}
