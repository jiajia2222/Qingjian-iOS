//! iOS 主应用运行官方 Noise/SPAKE2 剪贴板同步服务。

use std::ffi::c_char;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use qingjian_clipboard_sync::default_name::default_device_name;
use qingjian_clipboard_sync::discovery::Found;
use qingjian_clipboard_sync::{
    Identity, PeerStatus, RecordKind, Replica, SyncEvent, SyncOptions, SyncService,
};
use serde_json::json;

use crate::store::HistoryReplica;

struct Running {
    service: SyncService,

    reader: HistoryReplica,

    events: Arc<Mutex<Receiver<SyncEvent>>>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

fn running() -> MutexGuard<'static, Option<Running>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn relay_device_id() -> Option<String> {
    running()
        .as_ref()
        .map(|running| running.service.device_id())
}

pub(super) fn relay_incoming(stream: std::net::TcpStream, address: SocketAddr) -> bool {
    let task = {
        let guard = running();
        guard
            .as_ref()
            .map(|running| running.service.handle_relayed_incoming(stream, address))
    };
    task.is_some_and(|task| task.join().is_ok())
}

pub(super) fn relay_join_pairing(
    stream: std::net::TcpStream,
    address: SocketAddr,
    code: String,
) -> bool {
    let guard = running();
    let Some(running) = guard.as_ref() else {
        return false;
    };
    running
        .service
        .join_pairing_over_stream(stream, address, code);
    true
}

pub(super) fn relay_sync_peer(
    stream: std::net::TcpStream,
    address: SocketAddr,
    device_id: &str,
) -> bool {
    let guard = running();
    let Some(running) = guard.as_ref() else {
        return false;
    };
    running
        .service
        .sync_peer_over_stream(device_id, stream, address);
    true
}

fn identity_path(user_dir: &str) -> PathBuf {
    Path::new(user_dir)
        .join("clipboard-sync")
        .join("identity.key")
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_default_name(
    user_dir: *const c_char,
    chinese: bool,
) -> *mut c_char {
    let Some(user_dir) = super::text(user_dir) else {
        return ptr::null_mut();
    };
    match Identity::load_or_create(&identity_path(&user_dir)) {
        Ok(identity) => super::into_c_string(default_device_name(&identity.public, chinese)),
        Err(error) => {
            tracing::warn!(%error, "clipboard sync identity failed");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_start(
    user_dir: *const c_char,
    name: *const c_char,
    model: *const c_char,
    limit: i32,
) -> bool {
    let (Some(user_dir), Some(name), Some(model)) =
        (super::text(user_dir), super::text(name), super::text(model))
    else {
        return false;
    };
    std::panic::catch_unwind(|| {
        *running() = None;
        let directory = Path::new(&user_dir);
        let limit = usize::try_from(limit).unwrap_or(1).max(1);
        let (sender, events) = channel();
        let service = SyncService::start(
            SyncOptions {
                directory: directory.join("clipboard-sync"),
                name,
                model,
                // iOS uses Apple's Bonjour APIs through Swift; the raw mDNS socket in mdns-sd
                // would require Apple's multicast entitlement and is not used by this target.
                own_discovery: !cfg!(target_os = "ios"),
            },
            Box::new(HistoryReplica::new(directory, limit)),
            sender,
        )?;
        *running() = Some(Running {
            service,
            reader: HistoryReplica::new(directory, limit),
            events: Arc::new(Mutex::new(events)),
        });
        Ok::<(), qingjian_clipboard_sync::SyncError>(())
    })
    .is_ok_and(|result| match result {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "clipboard sync did not start");
            false
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_stop() {
    let _ = std::panic::catch_unwind(|| *running() = None);
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_info() -> *mut c_char {
    let info = std::panic::catch_unwind(|| {
        let guard = running();
        let service = &guard.as_ref()?.service;
        Some(json!({"id": service.device_id(), "port": service.port()}).to_string())
    });
    match info {
        Ok(Some(value)) => super::into_c_string(value),
        _ => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_found(
    device_id: *const c_char,
    name: *const c_char,
    model: *const c_char,
    address: *const c_char,
) {
    let (Some(device_id), Some(name), Some(model), Some(address)) = (
        super::text(device_id),
        super::text(name),
        super::text(model),
        super::text(address),
    ) else {
        return;
    };
    let Ok(address) = address.parse::<SocketAddr>() else {
        return;
    };
    let _ = std::panic::catch_unwind(|| {
        if let Some(running) = running().as_ref() {
            running.service.report(Found::Seen {
                device_id,
                name,
                model,
                address,
            });
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_gone(device_id: *const c_char) {
    let Some(device_id) = super::text(device_id) else {
        return;
    };
    let _ = std::panic::catch_unwind(|| {
        if let Some(running) = running().as_ref() {
            running.service.report(Found::Gone { device_id });
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_changed() {
    let _ = std::panic::catch_unwind(|| {
        if let Some(running) = running().as_ref() {
            running.service.notify_changed();
        }
    });
}

fn event_json(event: SyncEvent, reader: Option<&HistoryReplica>) -> serde_json::Value {
    match event {
        SyncEvent::NearbyChanged => json!({"type": "nearby"}),
        SyncEvent::Paired { name } => json!({"type": "paired", "name": name}),
        SyncEvent::PairFailed => json!({"type": "pair_failed"}),
        SyncEvent::ReceiveStarted { .. } => json!({"type": "started"}),
        SyncEvent::ReceiveProgress {
            bytes_per_second, ..
        } => json!({"type": "progress", "speed": bytes_per_second}),
        SyncEvent::ReceiveFinished { newest, .. } => {
            let kind = newest.as_ref().map(|item| match item.kind {
                RecordKind::Text => "text",
                RecordKind::Image => "image",
            });
            let text = newest
                .filter(|item| item.kind == RecordKind::Text)
                .and_then(|item| reader?.record(&item.id).ok()?)
                .map(|record| record.text);
            json!({"type": "finished", "kind": kind, "text": text})
        }
        SyncEvent::ReceiveFailed { .. } | SyncEvent::SendFailed { .. } => {
            json!({"type": "failed"})
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_poll(timeout_millis: i32) -> *mut c_char {
    let wait = Duration::from_millis(u64::try_from(timeout_millis).unwrap_or(0));
    let polled = std::panic::catch_unwind(|| {
        let events = running().as_ref().map(|running| running.events.clone())?;
        let event = events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recv_timeout(wait);
        match event {
            Ok(event) => {
                let guard = running();
                let reader = guard.as_ref().map(|running| &running.reader);
                Some(event_json(event, reader).to_string())
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => None,
        }
    });
    match polled {
        Ok(Some(value)) => super::into_c_string(value),
        _ => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_devices() -> *mut c_char {
    let devices = std::panic::catch_unwind(|| {
        let guard = running();
        let service = &guard.as_ref()?.service;
        let peers: Vec<_> = service
            .peer_states()
            .into_iter()
            .map(|state| {
                let status = match state.status {
                    PeerStatus::Connected => "connected",
                    PeerStatus::Connecting => "connecting",
                    PeerStatus::Unreachable => "unreachable",
                };
                json!({
                    "id": state.peer.device_id,
                    "name": state.peer.name,
                    "status": status,
                    "last_seen": state.peer.last_seen,
                })
            })
            .collect();
        let nearby: Vec<_> = service
            .nearby()
            .iter()
            .map(|device| {
                json!({
                    "id": device.device_id,
                    "name": device.name,
                    "model": device.model,
                    "address": device.address.to_string(),
                })
            })
            .collect();
        Some(json!({"peers": peers, "nearby": nearby}).to_string())
    });
    match devices {
        Ok(Some(value)) => super::into_c_string(value),
        _ => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_watch(watching: bool) {
    let _ = std::panic::catch_unwind(|| {
        if let Some(running) = running().as_ref() {
            running.service.set_watching(watching);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_begin_pairing() -> *mut c_char {
    let code = std::panic::catch_unwind(|| running().as_ref()?.service.begin_pairing().ok());
    match code {
        Ok(Some(code)) => super::into_c_string(code),
        _ => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_cancel_pairing() {
    let _ = std::panic::catch_unwind(|| {
        if let Some(running) = running().as_ref() {
            running.service.cancel_pairing();
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_join(address: *const c_char, code: *const c_char) -> bool {
    let (Some(address), Some(code)) = (super::text(address), super::text(code)) else {
        return false;
    };
    let Ok(address) = address.trim().parse::<SocketAddr>() else {
        return false;
    };
    std::panic::catch_unwind(|| {
        let guard = running();
        let Some(running) = guard.as_ref() else {
            return false;
        };
        running.service.join_pairing(address, code);
        true
    })
    .unwrap_or(false)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_sync_unpair(device_id: *const c_char) {
    let Some(device_id) = super::text(device_id) else {
        return;
    };
    let _ = std::panic::catch_unwind(|| {
        if let Some(running) = running().as_ref()
            && let Err(error) = running.service.unpair(&device_id)
        {
            tracing::warn!(%error, "cannot unpair clipboard sync device");
        }
    });
}
