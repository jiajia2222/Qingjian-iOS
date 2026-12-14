//! 自建中继的 TCP rendezvous 客户端；应用端到端加密仍由官方同步协议负责。

use std::ffi::c_char;
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const READ_TIMEOUT: Duration = Duration::from_secs(1);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const RETRY_DELAY: Duration = Duration::from_secs(2);

struct RelayThread {
    stop: Arc<AtomicBool>,
    active: Arc<Mutex<Option<TcpStream>>>,
    thread: JoinHandle<()>,
}

static RELAY: Mutex<Option<RelayThread>> = Mutex::new(None);

fn relay() -> std::sync::MutexGuard<'static, Option<RelayThread>> {
    RELAY.lock().unwrap_or_else(PoisonError::into_inner)
}

fn stop_current() {
    let current = relay().take();
    if let Some(current) = current {
        current.stop.store(true, Ordering::Relaxed);
        if let Some(stream) = current
            .active
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = stream.shutdown(Shutdown::Both);
        }
        let _ = current.thread.join();
    }
}

fn read_line(stream: &mut TcpStream, stop: Option<&AtomicBool>) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        if stop.is_some_and(|stop| stop.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        match stream.read(&mut byte) {
            Ok(0) => return Ok(None),
            Ok(_) if byte[0] == b'\n' => {
                return String::from_utf8(bytes)
                    .map(Some)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error));
            }
            Ok(_) => {
                if bytes.len() == 256 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "relay header too long",
                    ));
                }
                bytes.push(byte[0]);
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
}

fn channel_id(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 128
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

fn relay_command(address: SocketAddr, command: &str) -> io::Result<TcpStream> {
    let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    stream.set_write_timeout(Some(READ_TIMEOUT))?;
    stream.write_all(command.as_bytes())?;
    Ok(stream)
}

fn dial(address: SocketAddr, token: &str, target_device_id: &str) -> io::Result<TcpStream> {
    if !channel_id(target_device_id) || token.chars().any(char::is_whitespace) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid relay channel or token",
        ));
    }
    let suffix = if token.is_empty() {
        String::new()
    } else {
        format!(" token={token}")
    };
    let command = format!("DIAL {target_device_id}{suffix}\n");
    let mut stream = relay_command(address, &command)?;
    match read_line(&mut stream, None)? {
        Some(line) if line == "OK" => Ok(stream),
        Some(line) => Err(io::Error::new(io::ErrorKind::NotConnected, line)),
        None => Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "relay disconnected",
        )),
    }
}

fn host_once(
    address: SocketAddr,
    token: &str,
    device_id: &str,
    stop: &AtomicBool,
) -> io::Result<Option<TcpStream>> {
    if !channel_id(device_id) || token.chars().any(char::is_whitespace) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid relay channel or token",
        ));
    }
    let suffix = if token.is_empty() {
        String::new()
    } else {
        format!(" token={token}")
    };
    let command = format!("HOST {device_id}{suffix}\n");
    let mut stream = relay_command(address, &command)?;
    if read_line(&mut stream, Some(stop))?.as_deref() != Some("WAIT") {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "relay rejected host",
        ));
    }
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        match read_line(&mut stream, Some(stop))? {
            Some(line) if line == "PEER" => return Ok(Some(stream)),
            Some(line) => return Err(io::Error::new(io::ErrorKind::ConnectionAborted, line)),
            None if stop.load(Ordering::Relaxed) => return Ok(None),
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "relay disconnected",
                ));
            }
        }
    }
}

fn host_loop(
    address: SocketAddr,
    token: String,
    device_id: String,
    stop: Arc<AtomicBool>,
    active: Arc<Mutex<Option<TcpStream>>>,
) {
    while !stop.load(Ordering::Relaxed) {
        match host_once(address, &token, &device_id, &stop) {
            Ok(Some(stream)) => {
                let active_stream = match stream.try_clone() {
                    Ok(stream) => stream,
                    Err(error) => {
                        tracing::debug!(%error, "cannot track active clipboard relay stream");
                        continue;
                    }
                };
                *active.lock().unwrap_or_else(PoisonError::into_inner) = Some(active_stream);
                let _ = super::clipboard_sync::relay_incoming(stream, address);
                active.lock().unwrap_or_else(PoisonError::into_inner).take();
            }
            Ok(None) => break,
            Err(error) => tracing::debug!(%error, "clipboard relay host reconnecting"),
        }
        thread::sleep(RETRY_DELAY);
    }
}

fn text(value: *const c_char) -> Option<String> {
    super::text(value)
}

fn address_and_token(
    relay_address: *const c_char,
    token: *const c_char,
) -> Option<(SocketAddr, String)> {
    let address = text(relay_address)?.trim().parse().ok()?;
    let token = text(token)?.trim().to_owned();
    Some((address, token))
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_relay_start(
    relay_address: *const c_char,
    token: *const c_char,
) -> bool {
    let Some((address, token)) = address_and_token(relay_address, token) else {
        return false;
    };
    let Some(device_id) = super::clipboard_sync::relay_device_id() else {
        return false;
    };
    if token.chars().any(char::is_whitespace) || !channel_id(&device_id) {
        return false;
    }
    stop_current();
    let stop = Arc::new(AtomicBool::new(false));
    let active = Arc::new(Mutex::new(None));
    let thread_stop = stop.clone();
    let thread_active = active.clone();
    let thread =
        thread::spawn(move || host_loop(address, token, device_id, thread_stop, thread_active));
    *relay() = Some(RelayThread {
        stop,
        active,
        thread,
    });
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_relay_stop() {
    stop_current();
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_relay_join(
    relay_address: *const c_char,
    token: *const c_char,
    target_device_id: *const c_char,
    code: *const c_char,
) -> bool {
    let Some((address, token)) = address_and_token(relay_address, token) else {
        return false;
    };
    let (Some(target_device_id), Some(code)) = (text(target_device_id), text(code)) else {
        return false;
    };
    let Ok(stream) = dial(address, &token, &target_device_id) else {
        return false;
    };
    super::clipboard_sync::relay_join_pairing(stream, address, code)
}

#[unsafe(no_mangle)]
pub extern "C" fn qj_clipboard_relay_sync_peer(
    relay_address: *const c_char,
    token: *const c_char,
    target_device_id: *const c_char,
) -> bool {
    let Some((address, token)) = address_and_token(relay_address, token) else {
        return false;
    };
    let Some(target_device_id) = text(target_device_id) else {
        return false;
    };
    let Ok(stream) = dial(address, &token, &target_device_id) else {
        return false;
    };
    super::clipboard_sync::relay_sync_peer(stream, address, &target_device_id)
}
