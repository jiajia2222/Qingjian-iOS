//! Swift 对 Rust 语音识别会话的控制入口。

use std::ffi::c_char;
use std::ptr;

use crate::frame::VoiceEvent;
use crate::voice::VoiceSettings;

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_set_voice(handle: *mut super::QJHandle, settings_json: *const c_char) {
    if handle.is_null() {
        return;
    }
    let settings = super::text(settings_json)
        .and_then(|value| serde_json::from_str::<VoiceSettings>(&value).ok());
    super::with_session_void(handle, |session| session.set_voice(settings.as_ref()));
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_voice_available(handle: *mut super::QJHandle) -> bool {
    super::with_bool_handle(handle, |session| session.voice_available())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_voice_start(handle: *mut super::QJHandle, sample_rate: u32) {
    super::with_session_void(handle, |session| session.voice_start(sample_rate));
}

#[unsafe(no_mangle)]
/// Sends audio samples to the active voice session.
///
/// # Safety
/// If `count` is nonzero, `samples` must point to `count` readable samples for the duration of this call.
pub unsafe extern "C" fn qj_session_voice_feed(
    handle: *mut super::QJHandle,
    samples: *const i16,
    count: usize,
) {
    if count > 0 && samples.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `samples` references `count` readable samples for this call.
    let samples = if count == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(samples, count) }
    };
    super::with_session_void(handle, |session| session.voice_feed(samples));
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_voice_finish(handle: *mut super::QJHandle) {
    super::with_session_void(handle, |session| session.voice_finish());
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_voice_cancel(handle: *mut super::QJHandle) {
    super::with_session_void(handle, |session| session.voice_cancel());
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_poll_voice(handle: *mut super::QJHandle) -> *mut c_char {
    super::with_handle(handle, |handle| {
        handle
            .session
            .poll_voice()
            .map(|event| serde_json::to_string(&VoiceEvent::from(event)).unwrap_or_default())
            .unwrap_or_default()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_commit_voice(
    handle: *mut super::QJHandle,
    value: *const c_char,
) -> *mut c_char {
    let Some(value) = super::text(value) else {
        return ptr::null_mut();
    };
    super::frame(handle, |session| session.commit_voice(&value))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_voice_test_connection(settings_json: *const c_char) -> *mut c_char {
    let Some(settings_json) = super::text(settings_json) else {
        return ptr::null_mut();
    };
    let Ok(settings) = serde_json::from_str::<VoiceSettings>(&settings_json) else {
        return super::into_c_string(String::from("invalid voice settings JSON"));
    };
    match crate::voice::test_voice(&settings) {
        Ok(value) => super::into_c_string(value),
        Err(error) => super::into_c_string(error),
    }
}
