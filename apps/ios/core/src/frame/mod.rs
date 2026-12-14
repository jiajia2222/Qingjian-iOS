mod candidate;
mod sense;
mod voice;

use serde::Serialize;

pub use self::candidate::FrameCandidate;
pub use self::sense::FrameSense;
pub use self::voice::VoiceEvent;

#[derive(Debug, Serialize)]
pub struct Frame {
    pub commit: String,
    pub replace: usize,
    pub preedit: String,
    pub preedit_cursor: usize,
    pub preedit_pinned: (usize, usize),
    pub notice: String,
    pub pinyin_choices: Vec<String>,
    pub candidates: Vec<FrameCandidate>,
    pub expression: bool,
    pub single_chars: bool,
    pub rescoring_pending: bool,
}

impl Frame {
    pub const MAX_CANDIDATES: usize = 60;

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|error| {
            tracing::error!(%error, "frame serialization failed");
            String::from(
                r#"{"commit":"","replace":0,"preedit":"","preedit_cursor":0,"preedit_pinned":[0,0],"notice":"","pinyin_choices":[],"candidates":[],"expression":false,"single_chars":false,"rescoring_pending":false}"#,
            )
        })
    }
}
