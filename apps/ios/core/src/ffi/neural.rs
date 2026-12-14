//! Swift 对本地含章与知意模型的控制入口。

use std::ffi::c_char;
use std::path::Path;
use std::ptr;

use crate::session::neural::benchmark;

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_load_neural_model(
    handle: *mut super::QJHandle,
    model_path: *const c_char,
    kind: *const c_char,
) -> *mut c_char {
    let (Some(model_path), Some(kind)) = (super::text(model_path), super::text(kind)) else {
        return ptr::null_mut();
    };
    super::with_handle(handle, |handle| {
        serde_json::to_string(&handle.session.load_neural(Path::new(&model_path), &kind))
            .unwrap_or_default()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_unload_neural_model(handle: *mut super::QJHandle) {
    super::with_session_void(handle, |session| session.unload_neural());
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_request_rescoring(handle: *mut super::QJHandle) -> bool {
    super::with_bool_handle(handle, |session| session.request_rescoring())
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_session_poll_rescoring(handle: *mut super::QJHandle) -> *mut c_char {
    super::with_handle(handle, |handle| {
        handle
            .poll_rescoring()
            .map_or_else(String::new, |frame| frame.to_json())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_neural_benchmark(
    model_path: *const c_char,
    kind: *const c_char,
) -> *mut c_char {
    let (Some(model_path), Some(kind)) = (super::text(model_path), super::text(kind)) else {
        return ptr::null_mut();
    };
    super::into_c_string(
        serde_json::to_string(&benchmark(Path::new(&model_path), &kind)).unwrap_or_default(),
    )
}
