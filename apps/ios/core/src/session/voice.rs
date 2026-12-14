use qingjian_core::{NoTranscriber, Transcriber, TranscriptEvent};

use super::Session;
use crate::frame::Frame;
use crate::voice::VoiceSettings;

impl Session {
    pub fn set_voice(&mut self, settings: Option<&VoiceSettings>) {
        let transcriber = settings.map_or_else(
            || Box::new(NoTranscriber) as Box<dyn Transcriber>,
            VoiceSettings::transcriber,
        );
        self.set_transcriber(transcriber);
    }

    pub fn set_transcriber(&mut self, transcriber: Box<dyn Transcriber>) {
        self.transcriber.cancel();
        self.transcriber = transcriber;
    }

    pub fn voice_available(&self) -> bool {
        self.transcriber.available()
    }

    pub fn voice_start(&mut self, sample_rate: u32) {
        self.transcriber.start(sample_rate);
    }

    pub fn voice_feed(&mut self, samples: &[i16]) {
        self.transcriber.feed(samples);
    }

    pub fn voice_finish(&mut self) {
        self.transcriber.finish();
    }

    pub fn voice_cancel(&mut self) {
        self.transcriber.cancel();
    }

    pub fn poll_voice(&mut self) -> Option<TranscriptEvent> {
        self.transcriber.poll()
    }

    pub fn commit_voice(&mut self, text: &str) -> Frame {
        let mut commit = if self.engine.composition().is_empty() {
            String::new()
        } else {
            self.engine.take_raw()
        };
        if let Some(kana) = &mut self.kana {
            commit.push_str(&kana.hiragana());
            kana.clear();
        }
        commit.push_str(&self.engine.commit_voice(text));
        self.refresh(commit)
    }
}
