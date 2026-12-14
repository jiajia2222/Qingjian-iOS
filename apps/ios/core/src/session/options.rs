use qingjian_core::{Language, NoTranslator, PairEdit, TraditionalVariant};

use super::Session;
use super::dictionaries::mounted;
use crate::assembly::{glossary_path, load_translator};
use crate::frame::Frame;
use crate::options::InputOptions;

impl Session {
    pub fn set_options(&mut self, options: &InputOptions) -> Frame {
        self.engine.set_fuzzy(options.fuzzy_rules());
        self.engine
            .set_full_width_punctuation(options.full_width_punctuation);
        self.engine
            .set_pair_punctuation(options.pair_punctuation, options.english_pair_punctuation);
        self.engine
            .set_english_in_chinese(options.english_in_chinese);
        self.engine
            .set_english_max_in_chinese(options.english_max_in_chinese);
        self.engine
            .set_english_min_position(options.english_min_position);
        self.engine.set_chinese_first(options.chinese_first);
        self.set_learning_language(options.learning_language());
        self.engine.set_learning(options.learning);
        self.engine
            .set_auto_phrase(options.auto_phrase, options.auto_phrase_max_chars);
        self.engine.set_hold_selections(options.hold_selections);
        self.engine.set_emoji_limit(usize::from(options.emoji));
        self.engine.set_kaomoji_limit(usize::from(options.kaomoji));
        self.engine.set_symbol_limit(usize::from(options.symbols));
        self.engine
            .set_spelling_correction(options.spelling_correction);
        self.engine
            .set_zero_initial_abbreviation(options.zero_initial_abbreviation);
        self.follow_ups = options.follow_ups;
        self.candidate_diff_highlight = options.candidate_diff_highlight;
        self.traditional_variant = options.traditional_variant();
        if self.engine.traditional() != TraditionalVariant::Off {
            self.engine.set_traditional(self.traditional_variant);
        }
        self.sync_dictionaries(options);
        self.refresh(String::new())
    }

    fn set_learning_language(&mut self, language: Option<Language>) {
        let current = Some(self.engine.learning_language()).filter(|l| *l != Language::Chinese);
        let glossary = language
            .map(|language| mounted(glossary_path(&self.data_dir, &self.user_dir, language)));
        if current == language && glossary == self.glossary {
            return;
        }
        let translator = match language {
            Some(language) => match load_translator(&self.data_dir, &self.user_dir, language) {
                Some(translator) => translator,
                None => return,
            },
            None => Box::new(NoTranslator),
        };
        self.engine.flush_learning();
        self.engine.set_translator(translator);
        self.glossary = glossary;
    }

    pub fn set_private(&mut self, private: bool) {
        self.engine.set_private(private);
    }

    pub fn pair_punctuation(&mut self, text: &str, english: bool) -> Option<String> {
        Some(match self.engine.pair_punctuation(text, english)? {
            PairEdit::Insert { text, back } => format!("insert:{back}:{text}"),
            PairEdit::Skip { closer } => format!("skip:{closer}"),
        })
    }

    pub fn pair_backspace(&mut self) -> Option<String> {
        self.engine
            .pair_backspace()
            .map(|(open, close)| format!("{open}{close}"))
    }

    pub fn punctuate(&mut self, c: char) -> String {
        match self.engine.punctuate(c) {
            Some(text) => text.to_owned(),
            None => {
                self.engine.note_passthrough(c);
                c.to_string()
            }
        }
    }
}
