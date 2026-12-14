use qingjian_render::{KeyboardColors, Theme};
use serde::Serialize;

use super::argb;

#[derive(Debug, Serialize)]
pub struct KeyboardPalette {
    pub dark: bool,
    pub board: u32,
    pub key: u32,
    pub function_key: u32,
    pub pressed: u32,
    pub brand: u32,
    pub on_brand: u32,
    pub shadow: u32,
    pub text: u32,
    pub gloss: u32,
    pub faint: u32,
    pub fresh: u32,
    pub cloud: u32,
    pub key_radius: Option<f32>,
    pub radius: Option<f32>,
}

impl KeyboardPalette {
    pub fn new(theme: &Theme) -> Self {
        let colors = KeyboardColors::of(theme);
        Self {
            dark: colors.dark,
            board: argb(colors.board),
            key: argb(colors.key),
            function_key: argb(colors.function_key),
            pressed: argb(colors.pressed),
            brand: argb(colors.brand),
            on_brand: argb(colors.on_brand),
            shadow: argb(colors.shadow),
            text: argb(colors.text),
            gloss: argb(colors.gloss),
            faint: argb(colors.faint),
            fresh: argb(colors.fresh),
            cloud: argb(colors.cloud),
            key_radius: colors.touch_key_radius,
            radius: colors.touch_radius,
        }
    }
}
