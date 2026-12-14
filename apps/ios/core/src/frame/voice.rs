use qingjian_core::TranscriptEvent;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VoiceEvent {
    Interim { text: String },
    Final { text: String },
    Error { message: String },
}

impl From<TranscriptEvent> for VoiceEvent {
    fn from(event: TranscriptEvent) -> Self {
        match event {
            TranscriptEvent::Partial(text) => Self::Interim { text },
            TranscriptEvent::Final(text) => Self::Final { text },
            TranscriptEvent::Error(message) => Self::Error { message },
        }
    }
}
