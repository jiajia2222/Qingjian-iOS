use std::str::FromStr;

use qingjian_core::nine_key::Keypad;
use qingjian_core::{CodeScheme, RomajiComposer, ShuangpinScheme, TraditionalVariant};
use qingjian_dictionary::CodeTable;

use super::Session;
use crate::frame::Frame;

const WUBI_LOG_KEY: &str = "wubi";

impl Session {
    pub fn set_nine_key(&mut self, keypad: Option<Keypad>) -> Frame {
        let raw = self.engine.take_raw();
        self.engine.set_nine_key(keypad.is_some());
        if let Some(keypad) = keypad {
            self.engine.set_keypad(keypad);
        }
        self.refresh(raw)
    }

    pub fn set_zhuyin(&mut self, on: bool) -> Frame {
        let raw = self.engine.take_raw();
        self.engine.set_zhuyin_mode(on);
        self.refresh(raw)
    }

    pub fn set_shuangpin(&mut self, scheme: &str, raw_preedit: bool) -> Frame {
        let raw = self.engine.take_raw();
        self.engine
            .set_shuangpin(ShuangpinScheme::from_str(scheme).ok());
        self.engine.set_shuangpin_raw_preedit(raw_preedit);
        self.refresh(raw)
    }

    pub fn set_wubi(&mut self, on: bool, mixed: bool, clear_on_empty: bool) -> Frame {
        let raw = self.engine.take_raw();
        let scheme = if on {
            CodeTable::from_path(&self.code_table)
                .inspect_err(|error| {
                    tracing::error!(%error, path = %self.code_table.display(), "wubi table failed to load");
                })
                .map(|table| {
                    let mut scheme = CodeScheme::new(WUBI_LOG_KEY, table);
                    scheme.wubi_phrases = true;
                    scheme.clear_on_empty = clear_on_empty;
                    scheme
                })
                .ok()
        } else {
            None
        };
        self.engine.set_phonetic(scheme.is_none() || mixed);
        self.engine.set_code_scheme(scheme);
        self.refresh(raw)
    }

    pub fn set_traditional(&mut self, on: bool) -> Frame {
        let variant = if on {
            self.traditional_variant
        } else {
            TraditionalVariant::Off
        };
        self.engine.set_traditional(variant);
        self.refresh(String::new())
    }

    pub fn set_japanese(&mut self, on: bool) -> Frame {
        let mut commit = self.engine.take_raw();
        if let Some(kana) = self.kana.take() {
            commit.push_str(&kana.hiragana());
        }
        self.kana = on.then(RomajiComposer::default);
        self.refresh(commit)
    }

    pub fn set_english_mode(&mut self, on: bool) -> Frame {
        let raw = self.engine.take_raw();
        self.engine.set_english_mode(on);
        self.refresh(raw)
    }
}
