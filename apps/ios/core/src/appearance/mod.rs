mod entry;
mod palette;

use qingjian_render::{Color, Theme};

pub use self::entry::ThemeEntry;
pub use self::palette::KeyboardPalette;

pub fn themes() -> Vec<ThemeEntry> {
    Theme::builtins().iter().map(ThemeEntry::new).collect()
}

pub fn theme(id: &str, dark: bool) -> Theme {
    Theme::builtin(id, dark).unwrap_or_else(|| {
        tracing::warn!(id, "unknown theme, using default");
        Theme::light().with_dark(dark)
    })
}

pub fn palette(id: &str, dark: bool) -> KeyboardPalette {
    KeyboardPalette::new(&theme(id, dark))
}

pub fn argb(color: Color) -> u32 {
    u32::from_be_bytes([color.a, color.r, color.g, color.b])
}
