//! iOS 主应用使用的无会话数据接口。

use std::ffi::{CStr, CString, c_char};
use std::path::Path;
use std::ptr;

use serde::Serialize;

use crate::appearance;
use crate::store;

fn text(value: *const c_char) -> Option<String> {
    if value.is_null() {
        return None;
    }
    // SAFETY: the C ABI requires non-null string arguments to point to a terminated UTF-8 string.
    unsafe { CStr::from_ptr(value) }
        .to_str()
        .ok()
        .map(str::to_owned)
}

fn into_c_string(value: String) -> *mut c_char {
    CString::new(value.replace('\0', "�"))
        .unwrap_or_default()
        .into_raw()
}

fn json(value: &impl Serialize) -> *mut c_char {
    serde_json::to_string(value)
        .map(into_c_string)
        .unwrap_or_else(|error| {
            tracing::error!(%error, "store response serialization failed");
            ptr::null_mut()
        })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_setting_choices() -> *mut c_char {
    json(&store::setting_choices())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_shuangpin_choices() -> *mut c_char {
    json(&store::shuangpin_choices())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_shuangpin_keycaps(scheme: *const c_char) -> *mut c_char {
    let Some(scheme) = text(scheme) else {
        return ptr::null_mut();
    };
    json(&store::shuangpin_keycaps(&scheme))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_catalog() -> *mut c_char {
    into_c_string(store::catalog::catalog_json())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_catalog_common(
    user_dir: *const c_char,
    group: *const c_char,
) -> *mut c_char {
    let (Some(user_dir), Some(group)) = (text(user_dir), text(group)) else {
        return ptr::null_mut();
    };
    json(&store::catalog::common(Path::new(&user_dir), &group))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_catalog_record_use(user_dir: *const c_char, item: *const c_char) {
    let (Some(user_dir), Some(item)) = (text(user_dir), text(item)) else {
        return;
    };
    store::catalog::record_use(Path::new(&user_dir), &item);
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_themes() -> *mut c_char {
    json(&appearance::themes())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_keyboard_palette(theme_id: *const c_char, dark: bool) -> *mut c_char {
    let Some(theme_id) = text(theme_id) else {
        return ptr::null_mut();
    };
    json(&appearance::palette(&theme_id, dark))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_clipboard(
    user_dir: *const c_char,
    request_json: *const c_char,
    limit: usize,
) -> *mut c_char {
    let (Some(user_dir), Some(request_json)) = (text(user_dir), text(request_json)) else {
        return ptr::null_mut();
    };
    let request = serde_json::from_str(&request_json).unwrap_or_else(|error| {
        tracing::warn!(%error, "invalid clipboard request JSON");
        store::ClipboardRequest::List
    });
    json(&store::clipboard(Path::new(&user_dir), request, limit))
}

#[unsafe(no_mangle)]
/// Adds an image byte buffer to the clipboard history.
///
/// # Safety
/// `user_dir` and `extension` must be null or valid NUL-terminated UTF-8 strings. If `len` is
/// nonzero, `bytes` must point to `len` readable bytes for the duration of this call.
pub unsafe extern "C" fn qj_store_clipboard_add_image(
    user_dir: *const c_char,
    bytes: *const u8,
    len: usize,
    extension: *const c_char,
    limit: usize,
) -> *mut c_char {
    let (Some(user_dir), Some(extension)) = (text(user_dir), text(extension)) else {
        return ptr::null_mut();
    };
    if len > 0 && bytes.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: `bytes` must point to `len` readable bytes for the duration of this call.
    let bytes = if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(bytes, len) }
    };
    json(&store::clipboard_add_image(
        Path::new(&user_dir),
        bytes,
        &extension,
        limit,
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_code_view(value: *const c_char) -> *mut c_char {
    let Some(value) = text(value) else {
        return ptr::null_mut();
    };
    json(&store::code_view(&value))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_phrases(
    user_dir: *const c_char,
    request_json: *const c_char,
) -> *mut c_char {
    let (Some(user_dir), Some(request_json)) = (text(user_dir), text(request_json)) else {
        return ptr::null_mut();
    };
    let request = serde_json::from_str(&request_json).unwrap_or_else(|error| {
        tracing::warn!(%error, "invalid phrase request JSON");
        store::PhraseRequest::List
    });
    json(&store::phrases(Path::new(&user_dir), request))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_phrase_rules() -> *mut c_char {
    json(&store::phrase_rules())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_dictionaries(
    data_dir: *const c_char,
    user_dir: *const c_char,
    request_json: *const c_char,
) -> *mut c_char {
    let (Some(data_dir), Some(user_dir), Some(request_json)) =
        (text(data_dir), text(user_dir), text(request_json))
    else {
        return ptr::null_mut();
    };
    into_c_string(crate::store::dictionaries::dictionaries_json(
        Path::new(&data_dir),
        Path::new(&user_dir),
        &request_json,
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_downloads(
    user_dir: *const c_char,
    request_json: *const c_char,
) -> *mut c_char {
    let (Some(user_dir), Some(request_json)) = (text(user_dir), text(request_json)) else {
        return ptr::null_mut();
    };
    into_c_string(crate::store::downloads::downloads_json(
        Path::new(&user_dir),
        &request_json,
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_stats(user_dir: *const c_char) -> *mut c_char {
    let Some(user_dir) = text(user_dir) else {
        return ptr::null_mut();
    };
    into_c_string(crate::store::stats::stats_json(Path::new(&user_dir)))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_stats_detail(
    data_dir: *const c_char,
    user_dir: *const c_char,
    language: *const c_char,
) -> *mut c_char {
    let (Some(data_dir), Some(user_dir), Some(language)) =
        (text(data_dir), text(user_dir), text(language))
    else {
        return ptr::null_mut();
    };
    into_c_string(crate::store::stats::stats_detail_json(
        Path::new(&data_dir),
        Path::new(&user_dir),
        &language,
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_vocabulary(
    data_dir: *const c_char,
    user_dir: *const c_char,
    request_json: *const c_char,
) -> *mut c_char {
    let (Some(data_dir), Some(user_dir), Some(request_json)) =
        (text(data_dir), text(user_dir), text(request_json))
    else {
        return ptr::null_mut();
    };
    into_c_string(crate::store::vocabulary::vocabulary_json(
        Path::new(&data_dir),
        Path::new(&user_dir),
        &request_json,
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_export_files(user_dir: *const c_char) -> *mut c_char {
    let Some(user_dir) = text(user_dir) else {
        return ptr::null_mut();
    };
    into_c_string(crate::store::learning::export_files_json(Path::new(
        &user_dir,
    )))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_store_clear_learning(
    user_dir: *const c_char,
    habits: bool,
    vocabulary: bool,
) -> usize {
    let Some(user_dir) = text(user_dir) else {
        return 0;
    };
    store::clear_learning(Path::new(&user_dir), habits, vocabulary)
}
