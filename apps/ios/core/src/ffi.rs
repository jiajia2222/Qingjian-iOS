//! Swift 主应用与键盘扩展调用的稳定 C ABI。

mod clipboard_sync;
mod logging;
mod neural;
mod relay;
mod store;
mod voice;

pub use clipboard_sync::*;
pub use logging::*;
pub use neural::*;
pub use relay::*;
pub use store::*;
pub use voice::*;

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::ptr;
use std::sync::Mutex;

use crate::cloud::CloudSettings;
use crate::handle::Handle;
use crate::options::InputOptions;
use crate::session::Session;
use crate::{assemble, assemble_translation};
use qingjian_core::nine_key::Keypad;

pub struct QJHandle {
    inner: Mutex<Handle>,
}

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

fn with_handle(
    handle: *mut QJHandle,
    operation: impl FnOnce(&mut Handle) -> String,
) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    match catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        let mut inner = handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        operation(&mut inner)
    })) {
        Ok(value) => into_c_string(value),
        Err(_) => {
            tracing::error!("panic crossing the iOS FFI boundary");
            ptr::null_mut()
        }
    }
}

fn with_session(
    handle: *mut QJHandle,
    operation: impl FnOnce(&mut Session) -> crate::frame::Frame,
) -> *mut c_char {
    with_handle(handle, |handle| handle.operate(operation).to_json())
}

fn frame(
    handle: *mut QJHandle,
    operation: impl FnOnce(&mut Session) -> crate::frame::Frame,
) -> *mut c_char {
    with_session(handle, operation)
}

#[unsafe(no_mangle)]
/// Frees a string returned by this module.
///
/// # Safety
/// `value` must be null or a string pointer returned by this module that has not already been freed.
pub unsafe extern "C" fn qj_string_free(value: *mut c_char) {
    if !value.is_null() {
        // SAFETY: every non-null string returned by this module is a CString from `into_c_string`.
        drop(unsafe { CString::from_raw(value) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_engine_create(
    data_dir: *const c_char,
    user_dir: *const c_char,
) -> *mut QJHandle {
    create_engine(data_dir, user_dir, None)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_engine_create_translation(
    data_dir: *const c_char,
    user_dir: *const c_char,
    language: *const c_char,
) -> *mut QJHandle {
    let Some(language) = text(language) else {
        return ptr::null_mut();
    };
    create_engine(data_dir, user_dir, Some(language))
}

fn create_engine(
    data_dir: *const c_char,
    user_dir: *const c_char,
    language: Option<String>,
) -> *mut QJHandle {
    let (Some(data_dir), Some(user_dir)) = (text(data_dir), text(user_dir)) else {
        return ptr::null_mut();
    };
    let data_dir = PathBuf::from(data_dir);
    let user_dir = PathBuf::from(user_dir);
    if let Err(error) = std::fs::create_dir_all(&user_dir) {
        tracing::error!(path = %user_dir.display(), %error, "cannot create iOS user data directory");
        return ptr::null_mut();
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let engine = match language.as_deref() {
            Some(language) => assemble_translation(
                &data_dir,
                &user_dir,
                crate::options::learning_language(language),
            ),
            None => assemble(&data_dir, &user_dir),
        };
        let engine = match engine {
            Ok(engine) => engine,
            Err(error) => {
                tracing::error!(%error, "cannot create iOS input engine");
                return ptr::null_mut();
            }
        };
        let code_table = data_dir.join("codes/stroke.qj");
        let session = Session::new(engine, code_table, data_dir, user_dir);
        Box::into_raw(Box::new(QJHandle {
            inner: Mutex::new(Handle::new(session)),
        }))
    }));
    result.unwrap_or_else(|_| {
        tracing::error!("panic while creating iOS input engine");
        ptr::null_mut()
    })
}

#[unsafe(no_mangle)]
/// Destroys an engine handle created by [`qj_engine_create`].
///
/// # Safety
/// `handle` must be null or a live pointer returned by [`qj_engine_create`], destroyed exactly once.
pub unsafe extern "C" fn qj_engine_destroy(handle: *mut QJHandle) {
    if !handle.is_null() {
        // SAFETY: the pointer is returned by `qj_engine_create` and destroyed exactly once.
        drop(unsafe { Box::from_raw(handle) });
    }
}

#[unsafe(no_mangle)]
/// Clears the active input composition.
///
/// # Safety
/// A non-null `handle` must be a live pointer returned by [`qj_engine_create`] and not concurrently destroyed.
pub unsafe extern "C" fn qj_session_reset(handle: *mut QJHandle) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .session
            .reset();
    }));
}

#[unsafe(no_mangle)]
/// Flushes pending learning data for the engine.
///
/// # Safety
/// A non-null `handle` must be a live pointer returned by [`qj_engine_create`] and not concurrently destroyed.
pub unsafe extern "C" fn qj_session_flush(handle: *mut QJHandle) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .session
            .flush();
    }));
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_push(handle: *mut QJHandle, code_point: u32) -> *mut c_char {
    let Some(character) = char::from_u32(code_point) else {
        return ptr::null_mut();
    };
    frame(handle, |session| session.push(character))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_backspace(handle: *mut QJHandle, repeat: bool) -> *mut c_char {
    frame(handle, |session| session.backspace(repeat))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_select(handle: *mut QJHandle, index: usize) -> *mut c_char {
    frame(handle, |session| session.select(index))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_space(handle: *mut QJHandle) -> *mut c_char {
    frame(handle, Session::space)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_clear(handle: *mut QJHandle) -> *mut c_char {
    frame(handle, Session::clear)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_punctuate(handle: *mut QJHandle, code_point: u32) -> *mut c_char {
    let Some(character) = char::from_u32(code_point) else {
        return ptr::null_mut();
    };
    with_string_session(handle, |session| session.punctuate(character))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_commit_raw(handle: *mut QJHandle) -> *mut c_char {
    frame(handle, Session::commit_raw)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_english_mode(handle: *mut QJHandle, on: bool) -> *mut c_char {
    frame(handle, |session| session.set_english_mode(on))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_nine_key(
    handle: *mut QJHandle,
    on: bool,
    fourteen: bool,
) -> *mut c_char {
    frame(handle, |session| {
        let keypad = if !on {
            None
        } else if fourteen {
            Some(Keypad::Fourteen)
        } else {
            Some(Keypad::Nine)
        };
        session.set_nine_key(keypad)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_shuangpin(
    handle: *mut QJHandle,
    scheme: *const c_char,
    raw_preedit: bool,
) -> *mut c_char {
    let Some(scheme) = text(scheme) else {
        return ptr::null_mut();
    };
    frame(handle, |session| {
        session.set_shuangpin(&scheme, raw_preedit)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_zhuyin(handle: *mut QJHandle, on: bool) -> *mut c_char {
    frame(handle, |session| session.set_zhuyin(on))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_wubi(
    handle: *mut QJHandle,
    on: bool,
    mixed: bool,
    clear_on_empty: bool,
) -> *mut c_char {
    frame(handle, |session| {
        session.set_wubi(on, mixed, clear_on_empty)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_traditional(handle: *mut QJHandle, on: bool) -> *mut c_char {
    frame(handle, |session| session.set_traditional(on))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_japanese(handle: *mut QJHandle, on: bool) -> *mut c_char {
    frame(handle, |session| session.set_japanese(on))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_options(
    handle: *mut QJHandle,
    options_json: *const c_char,
) -> *mut c_char {
    let Some(options_json) = text(options_json) else {
        return ptr::null_mut();
    };
    let Ok(options) = serde_json::from_str::<InputOptions>(&options_json) else {
        tracing::warn!("invalid iOS input options JSON");
        return ptr::null_mut();
    };
    frame(handle, |session| session.set_options(&options))
}

#[unsafe(no_mangle)]
/// Marks whether the current text field is private.
///
/// # Safety
/// A non-null `handle` must be a live pointer returned by [`qj_engine_create`] and not concurrently destroyed.
pub unsafe extern "C" fn qj_session_set_private(handle: *mut QJHandle, is_private: bool) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .session
            .set_private(is_private);
    }));
}

#[unsafe(no_mangle)]
/// Returns whether the current session offers an action.
///
/// # Safety
/// A non-null `handle` must be a live pointer returned by [`qj_engine_create`] and not concurrently destroyed.
pub unsafe extern "C" fn qj_session_has_offer(handle: *mut QJHandle) -> bool {
    if handle.is_null() {
        return false;
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .session
            .has_offer()
    }))
    .unwrap_or(false)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_poll_prediction(handle: *mut QJHandle) -> *mut c_char {
    with_handle(handle, |handle| {
        handle
            .poll_prediction()
            .map_or_else(String::new, |frame| frame.to_json())
    })
}

#[unsafe(no_mangle)]
/// Supplies the text surrounding the keyboard cursor.
///
/// # Safety
/// A non-null `handle` must be a live pointer returned by [`qj_engine_create`] and not concurrently destroyed.
/// Each non-null text pointer must reference a valid NUL-terminated UTF-8 string for this call.
pub unsafe extern "C" fn qj_session_set_surrounding(
    handle: *mut QJHandle,
    before: *const c_char,
    after: *const c_char,
) {
    let (Some(before), Some(after)) = (text(before), text(after)) else {
        return;
    };
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .session
            .set_surrounding(before, after);
    }));
}

#[unsafe(no_mangle)]
/// Configures an OpenAI-compatible prediction service.
///
/// # Safety
/// A non-null `handle` must be a live pointer returned by [`qj_engine_create`] and not concurrently destroyed.
/// A non-null `cloud_json` must reference a valid NUL-terminated UTF-8 string for this call.
pub unsafe extern "C" fn qj_session_set_cloud(
    handle: *mut QJHandle,
    cloud_json: *const c_char,
) -> bool {
    let Some(cloud_json) = text(cloud_json) else {
        return false;
    };
    let Ok(settings) = serde_json::from_str::<CloudSettings>(&cloud_json) else {
        tracing::warn!("invalid iOS cloud settings JSON");
        return false;
    };
    if handle.is_null() {
        return false;
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .session
            .set_cloud(Some(&settings))
    }))
    .unwrap_or(false)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_translate(handle: *mut QJHandle, value: *const c_char) -> bool {
    let Some(value) = text(value) else {
        return false;
    };
    with_bool_handle(handle, |session| session.translate(&value))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_translate_between(
    handle: *mut QJHandle,
    value: *const c_char,
    source: *const c_char,
    target: *const c_char,
) -> bool {
    let (Some(value), Some(source), Some(target)) = (text(value), text(source), text(target))
    else {
        return false;
    };
    with_bool_handle(handle, |session| {
        session.translate_between(&value, &source, &target)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_poll_translation(handle: *mut QJHandle) -> *mut c_char {
    with_handle(handle, |handle| {
        serde_json::to_string(&handle.session.poll_translation())
            .unwrap_or_else(|_| String::from("null"))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_cancel_translation(handle: *mut QJHandle) {
    with_session_void(handle, Session::cancel_translation);
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_cloud_test_connection(cloud_json: *const c_char) -> *mut c_char {
    let Some(cloud_json) = text(cloud_json) else {
        return ptr::null_mut();
    };
    let Ok(settings) = serde_json::from_str::<CloudSettings>(&cloud_json) else {
        return into_c_string(String::from("invalid cloud settings JSON"));
    };
    match catch_unwind(AssertUnwindSafe(|| {
        crate::cloud::test_connection(&settings)
    })) {
        Ok(Ok(message)) => into_c_string(message),
        Ok(Err(error)) => into_c_string(error),
        Err(_) => into_c_string(String::from("cloud connection test panicked")),
    }
}

fn with_bool_handle(handle: *mut QJHandle, operation: impl FnOnce(&mut Session) -> bool) -> bool {
    if handle.is_null() {
        return false;
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        let mut inner = handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        operation(&mut inner.session)
    }))
    .unwrap_or(false)
}

fn with_string_session(
    handle: *mut QJHandle,
    operation: impl FnOnce(&mut Session) -> String,
) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    match catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        let mut inner = handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        operation(&mut inner.session)
    })) {
        Ok(value) => into_c_string(value),
        Err(_) => {
            tracing::error!("panic crossing the iOS FFI boundary");
            ptr::null_mut()
        }
    }
}

fn with_session_void(handle: *mut QJHandle, operation: impl FnOnce(&mut Session)) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: callers must pass a live handle created by `qj_engine_create`.
        let handle = unsafe { &*handle };
        let mut inner = handle
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        operation(&mut inner.session);
    }));
}

#[cfg(test)]
mod tests {
    use super::qj_session_translate_between;
    use std::ffi::CString;
    use std::ptr;

    #[test]
    fn translation_between_rejects_missing_ffi_arguments() {
        let text = CString::new("你好").unwrap();
        let source = CString::new("zh").unwrap();
        let target = CString::new("ja").unwrap();

        assert!(!qj_session_translate_between(
            ptr::null_mut(),
            text.as_ptr(),
            source.as_ptr(),
            target.as_ptr(),
        ));
        assert!(!qj_session_translate_between(
            ptr::null_mut(),
            text.as_ptr(),
            ptr::null(),
            target.as_ptr(),
        ));
    }
}
