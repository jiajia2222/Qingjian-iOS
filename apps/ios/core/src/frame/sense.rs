use qingjian_core::Sense;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct FrameSense {
    pub pos: Option<&'static str>,
    pub text: String,
    pub reading: Option<String>,
    pub fresh: bool,
}

impl From<&Sense> for FrameSense {
    fn from(sense: &Sense) -> Self {
        Self {
            pos: sense.part_of_speech.map(|pos| pos.abbreviation()),
            text: sense.text.clone(),
            reading: sense.reading.clone(),
            fresh: sense.fresh,
        }
    }
}
