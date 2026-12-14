//! Rust 日志写入 App Group 共享目录。

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::OnceLock;

use tracing_appender::non_blocking::WorkerGuard;

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

#[unsafe(no_mangle)]
/// Initializes file logging in the supplied directory.
///
/// # Safety
/// `log_dir` must be null or point to a valid NUL-terminated UTF-8 string for this call.
pub unsafe extern "C" fn qj_logging_init(log_dir: *const c_char) {
    if log_dir.is_null() || LOG_GUARD.get().is_some() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the C ABI requires non-null string arguments to point to a terminated UTF-8 string.
        let Ok(log_dir) = (unsafe { CStr::from_ptr(log_dir) }).to_str() else {
            return;
        };
        let directory = PathBuf::from(log_dir);
        if let Err(error) = std::fs::create_dir_all(&directory) {
            eprintln!(
                "cannot create log directory {}: {error}",
                directory.display()
            );
            return;
        }
        let appender = tracing_appender::rolling::daily(directory, "qingjian.log");
        let (writer, guard) = tracing_appender::non_blocking(appender);
        if tracing_subscriber::fmt()
            .with_env_filter("info")
            .with_ansi(false)
            .with_writer(writer)
            .try_init()
            .is_ok()
        {
            let _ = LOG_GUARD.set(guard);
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_logging_write(
    level: *const c_char,
    tag: *const c_char,
    message: *const c_char,
) {
    let (Some(level), Some(tag), Some(message)) = (text(level), text(tag), text(message)) else {
        return;
    };
    match level.as_str() {
        "trace" => tracing::trace!(%tag, %message, "swift log"),
        "debug" => tracing::debug!(%tag, %message, "swift log"),
        "warn" => tracing::warn!(%tag, %message, "swift log"),
        "error" => tracing::error!(%tag, %message, "swift log"),
        _ => tracing::info!(%tag, %message, "swift log"),
    }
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
