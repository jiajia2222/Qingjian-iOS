//! iOS system fonts discovered through CoreText instead of private, version-specific font paths.

use std::path::PathBuf;

use objc2_core_foundation::{CFRange, CFString, CFURL};
use objc2_core_text::{CTFont, CTFontUIFontType, kCTFontURLAttribute};

fn system_font(language: &str) -> Option<objc2_core_foundation::CFRetained<CTFont>> {
    let language = CFString::from_str(language);
    // SAFETY: CoreText accepts a valid UI font type, size zero for its default size, and a live BCP-47 string.
    unsafe { CTFont::new_ui_font_for_language(CTFontUIFontType::System, 0.0, Some(&language)) }
}

fn font_path(font: &CTFont) -> Option<PathBuf> {
    // SAFETY: kCTFontURLAttribute is a CoreText key whose documented value is a retained CFURL.
    let attribute = unsafe { font.attribute(kCTFontURLAttribute) }?;
    attribute.downcast_ref::<CFURL>()?.to_file_path()
}

fn fallback_font_path(language: &str, sample_text: &str) -> Option<PathBuf> {
    let base = system_font("en")?;
    let sample = CFString::from_str(sample_text);
    let language = CFString::from_str(language);
    let range = CFRange::new(0, sample.length());
    // SAFETY: the range covers the complete CFString and the language string remains alive for the call.
    let font = unsafe { base.for_string_with_language(&sample, range, Some(&language)) };
    font_path(&font)
}

pub(super) fn ui_fonts() -> Vec<PathBuf> {
    system_font("en")
        .and_then(|font| font_path(&font))
        .into_iter()
        .collect()
}

/// System UI fonts are variable or provide their own weight selection.
pub(super) fn ui_weight_fonts() -> Vec<PathBuf> {
    Vec::new()
}

/// Ask CoreText for locale-specific fallback fonts instead of assuming filesystem names.
pub(super) fn script_fonts() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for (language, sample) in [("zh-Hans", "汉"), ("ja", "漢"), ("ko", "한")] {
        if let Some(path) = fallback_font_path(language, sample)
            && !paths.contains(&path)
        {
            paths.push(path);
        }
    }
    paths
}

pub(super) fn emoji_fonts() -> Vec<PathBuf> {
    fallback_font_path("en", "😀").into_iter().collect()
}
