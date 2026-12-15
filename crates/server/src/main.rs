//! Blast Buddies server: serves the web client and runs online rooms over
//! one WebSocket per player.
//!
//! Environment:
//!   BB_ADDR      listen address (default 127.0.0.1:8080; 0.0.0.0:8080 for LAN)
//!   BB_PASSWORD  team password; unset means anyone who can reach the port plays
//!   BB_WEB_DIR   directory with index.html and pkg/ (default ./web)

mod hub;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::get;
use bb_proto::C2S;
use futures_util::{SinkExt, StreamExt};
use hub::HubMsg;
use tokio::sync::mpsc;
use tower_http::services::ServeDir;

static NEXT_CLIENT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct AppState {
    hub: mpsc::UnboundedSender<HubMsg>,
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| default.to_string())
}

#[tokio::main]
async fn main() {
    let addr: SocketAddr = env_or("BB_ADDR", "127.0.0.1:8080").parse().expect("BB_ADDR must be host:port");
    let web = env_or("BB_WEB_DIR", "web");
    let password = std::env::var("BB_PASSWORD").ok().filter(|p| !p.is_empty());
    if password.is_none() {
        eprintln!("warning: BB_PASSWORD is not set: anyone who can reach {addr} can join");
    }
    if !std::path::Path::new(&web).join("pkg").exists() {
        eprintln!("warning: {web}/pkg is missing: run scripts/build-web.sh first");
    }
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);

    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(hub::run(rx, password, seed));

    let app = Router::new()
        .route("/ws", get(upgrade))
        .fallback_service(ServeDir::new(&web))
        .with_state(AppState { hub: tx });
    let listener = tokio::net::TcpListener::bind(addr).await.expect("cannot bind BB_ADDR");
    println!("Blast Buddies: http://{addr}  (web files from {web})");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server error");
}

async fn upgrade(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.max_message_size(16 * 1024).on_upgrade(move |socket| connection(socket, state.hub))
}

async fn connection(socket: WebSocket, hub: mpsc::UnboundedSender<HubMsg>) {
    let id = NEXT_CLIENT.fetch_add(1, Ordering::Relaxed);
    let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(128);
    if hub.send(HubMsg::Connect { id, tx: out_tx }).is_err() {
        return;
    }
    let (mut sink, mut stream) = socket.split();
    let writer = tokio::spawn(async move {
        while let Some(bytes) = out_rx.recv().await {
            if sink.send(Message::Binary(bytes.into())).await.is_err() {
                break;
            }
        }
    });
    while let Some(Ok(msg)) = stream.next().await {
        match msg {
            Message::Binary(bytes) => {
                if let Some(msg) = bb_proto::decode::<C2S>(&bytes) {
                    let _ = hub.send(HubMsg::Msg { id, msg });
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    let _ = hub.send(HubMsg::Disconnect { id });
    writer.abort();
}
