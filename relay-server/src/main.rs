//! Zero-knowledge TCP rendezvous relay for Qingjian Clipboard Sync.
//!
//! Protocol (single UTF-8 header line terminated by `\n`, before raw encrypted Noise/SPAKE2 traffic):
//!   - `HOST <channel_id> [token=<secret>]\n` -> replies `WAIT\n`, then `PEER\n` when paired
//!   - `DIAL <channel_id> [token=<secret>]\n` -> replies `OK\n` when paired or `ERR offline\n`
//!
//! Once paired, the relay forwards raw bytes bidirectionally without inspecting or decrypting
//! the SPAKE2 / Noise XX / Clipboard Sync payload.

use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, oneshot};
use tokio::time::timeout;
use tracing::{info, warn};

const DEFAULT_LISTEN: &str = "0.0.0.0:53320";
const HEADER_TIMEOUT: Duration = Duration::from_secs(10);
const WAIT_TTL: Duration = Duration::from_secs(300);
const MAX_WAITERS_PER_CHANNEL: usize = 4;

type Waiter = oneshot::Sender<TcpStream>;

#[derive(Default)]
struct State {
    waiters: HashMap<String, VecDeque<Waiter>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let listen = std::env::var("RELAY_LISTEN").unwrap_or_else(|_| DEFAULT_LISTEN.to_owned());
    let token = std::env::var("RELAY_TOKEN")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    let listener = TcpListener::bind(&listen).await?;
    info!(address = %listen, token_required = token.is_some(), "qingjian-clipboard-relay listening");

    let state = Arc::new(Mutex::new(State::default()));
    let token = Arc::new(token);

    loop {
        let (stream, peer_addr) = listener.accept().await?;
        let state = state.clone();
        let token = token.clone();
        tokio::spawn(async move {
            if let Err(err) = handle_client(stream, peer_addr, state, token).await {
                warn!(%peer_addr, error = %err, "relay client ended");
            }
        });
    }
}

async fn handle_client(
    stream: TcpStream,
    peer_addr: SocketAddr,
    state: Arc<Mutex<State>>,
    required_token: Arc<Option<String>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = stream.set_nodelay(true);
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    let read_res = timeout(HEADER_TIMEOUT, reader.read_line(&mut line)).await;
    match read_res {
        Ok(Ok(0)) => return Ok(()),
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return Err(Box::new(e)),
        Err(_) => {
            let mut s = reader.into_inner();
            let _ = s.write_all(b"ERR timeout\n").await;
            return Ok(());
        }
    }

    let parts: Vec<&str> = line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        let mut s = reader.into_inner();
        let _ = s.write_all(b"ERR bad_request\n").await;
        return Ok(());
    }
    let cmd = parts[0];
    let channel = parts[1];
    if channel.is_empty()
        || channel.len() > 128
        || !channel
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        let mut s = reader.into_inner();
        let _ = s.write_all(b"ERR invalid_channel\n").await;
        return Ok(());
    }

    let provided_token = parts.iter().skip(2).find_map(|p| p.strip_prefix("token="));
    if let Some(expected) = required_token.as_deref()
        && provided_token != Some(expected)
    {
        let mut s = reader.into_inner();
        let _ = s.write_all(b"ERR unauthorized\n").await;
        return Ok(());
    }

    let mut stream = reader.into_inner();
    match cmd {
        "HOST" => {
            let (tx, rx) = oneshot::channel();
            {
                let mut guard = state.lock().await;
                let queue = guard.waiters.entry(channel.to_owned()).or_default();
                while queue.len() >= MAX_WAITERS_PER_CHANNEL {
                    queue.pop_front();
                }
                queue.push_back(tx);
            }
            stream.write_all(b"WAIT\n").await?;
            stream.flush().await?;

            match timeout(WAIT_TTL, rx).await {
                Ok(Ok(mut peer_stream)) => {
                    stream.write_all(b"PEER\n").await?;
                    stream.flush().await?;
                    peer_stream.write_all(b"OK\n").await?;
                    peer_stream.flush().await?;
                    info!(%channel, %peer_addr, "bridging relayed session");
                    let _ = tokio::io::copy_bidirectional(&mut stream, &mut peer_stream).await;
                }
                _ => {
                    let mut guard = state.lock().await;
                    if let Some(queue) = guard.waiters.get_mut(channel) {
                        queue.retain(|w| !w.is_closed());
                        if queue.is_empty() {
                            guard.waiters.remove(channel);
                        }
                    }
                }
            }
        }
        "DIAL" => {
            let waiter = {
                let mut guard = state.lock().await;
                let popped = guard.waiters.get_mut(channel).and_then(|q| {
                    while let Some(w) = q.pop_front() {
                        if !w.is_closed() {
                            return Some(w);
                        }
                    }
                    None
                });
                if guard.waiters.get(channel).is_some_and(VecDeque::is_empty) {
                    guard.waiters.remove(channel);
                }
                popped
            };
            match waiter {
                Some(tx) => {
                    if tx.send(stream).is_err() {
                        warn!(%channel, "host disappeared before bridge");
                    }
                }
                None => {
                    stream.write_all(b"ERR offline\n").await?;
                    stream.flush().await?;
                }
            }
        }
        _ => {
            stream.write_all(b"ERR unknown_command\n").await?;
            stream.flush().await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

    #[tokio::test]
    async fn authenticated_host_and_dial_bridge_raw_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(State::default()));
        let token = Arc::new(Some("test-secret".to_owned()));
        let server_state = state.clone();
        let server_token = token.clone();
        let accept = tokio::spawn(async move {
            for _ in 0..2 {
                let (stream, peer) = listener.accept().await.unwrap();
                tokio::spawn(handle_client(
                    stream,
                    peer,
                    server_state.clone(),
                    server_token.clone(),
                ));
            }
        });

        let mut host = BufReader::new(TcpStream::connect(address).await.unwrap());
        host.get_mut()
            .write_all(b"HOST device-1 token=test-secret\n")
            .await
            .unwrap();
        let mut line = String::new();
        tokio::time::timeout(Duration::from_secs(2), host.read_line(&mut line))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(line, "WAIT\n");

        let mut dial = BufReader::new(TcpStream::connect(address).await.unwrap());
        dial.get_mut()
            .write_all(b"DIAL device-1 token=test-secret\n")
            .await
            .unwrap();
        line.clear();
        tokio::time::timeout(Duration::from_secs(2), host.read_line(&mut line))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(line, "PEER\n");
        line.clear();
        tokio::time::timeout(Duration::from_secs(2), dial.read_line(&mut line))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(line, "OK\n");

        let mut host = host.into_inner();
        let mut dial = dial.into_inner();
        let payload = b"encrypted clipboard bytes";
        dial.write_all(payload).await.unwrap();
        let mut received = vec![0; payload.len()];
        tokio::time::timeout(Duration::from_secs(2), host.read_exact(&mut received))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(received, payload);
        drop(host);
        drop(dial);
        accept.await.unwrap();
    }

    #[tokio::test]
    async fn relay_rejects_a_missing_access_token() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(State::default()));
        let token = Arc::new(Some("required".to_owned()));
        let server = tokio::spawn(async move {
            let (stream, peer) = listener.accept().await.unwrap();
            handle_client(stream, peer, state, token).await.unwrap();
        });
        let mut client = BufReader::new(TcpStream::connect(address).await.unwrap());
        client
            .get_mut()
            .write_all(b"HOST device-1\n")
            .await
            .unwrap();
        let mut line = String::new();
        tokio::time::timeout(Duration::from_secs(2), client.read_line(&mut line))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(line, "ERR unauthorized\n");
        server.await.unwrap();
    }
}
