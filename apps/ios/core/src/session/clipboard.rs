use std::path::Path;

use super::Session;

impl Session {
    pub fn pieces(&self, text: &str) -> Vec<String> {
        qingjian_core::sentence::text_pieces(text, self.engine.language_model())
    }

    pub fn reload_phrases(&mut self, user_dir: &Path) {
        crate::assembly::load_phrases(&mut self.engine, user_dir);
    }
}
