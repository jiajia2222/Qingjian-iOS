use qingjian_render::{KeyboardColors, Theme};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ThemeEntry {
    pub id: String,
    pub name: String,
    pub locked_light: bool,
}

impl ThemeEntry {
    pub fn new(theme: &Theme) -> Self {
        let locked_light = Theme::builtin(theme.id(), true)
            .map(|t| !KeyboardColors::of(&t).dark)
            .unwrap_or(false);
        Self {
            id: theme.id().to_owned(),
            name: theme.name().to_owned(),
            locked_light,
        }
    }
}
