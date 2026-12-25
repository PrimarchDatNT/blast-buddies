//! Blast Buddies server: serves the web client and runs online rooms over
//! one WebSocket per player, plus a WebRTC data channel for the game.
//!
//! Environment:
//!   BB_ADDR      listen address (default 127.0.0.1:8080; 0.0.0.0:8080 for LAN),
//!                TCP for the page and UDP on the same port for the game
//!   BB_PASSWORD  team password; unset means anyone who can reach the port plays
//!   BB_WEB_DIR   directory with index.html and pkg/ (default ./web)

mod hub;
mod rtc;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::extract::connect_info::{ConnectInfo, Connected};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{HeaderValue, header};
use axum::middleware::map_response;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::serve::IncomingStream;
use bb_proto::C2S;
use futures_util::{SinkExt, StreamExt};
use hub::{HubMsg, Via};
use tokio::sync::mpsc;
use tower_http::services::ServeDir;

static NEXT_CLIENT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct AppState {
    hub: mpsc::UnboundedSender<HubMsg>,
}

/// The server address a connection came to.
#[derive(Clone, Copy)]
struct LocalIp(IpAddr);

impl Connected<IncomingStream<'_, tokio::net::TcpListener>> for LocalIp {
    fn connect_info(stream: IncomingStream<'_, tokio::net::TcpListener>) -> Self {
        let ip = stream.io().local_addr().map(|a| a.ip().to_canonical());
        LocalIp(ip.unwrap_or(Ipv4Addr::UNSPECIFIED.into()))
    }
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
    let rtc = rtc::start(addr, tx.clone())
        .await
        .inspect_err(|e| eprintln!("warning: cannot bind UDP {addr} ({e}): the game goes over the WebSocket only"))
        .ok();
    tokio::spawn(hub::run(rx, password, seed, rtc));

    let app = Router::new()
        .route("/ws", get(upgrade))
        .fallback_service(ServeDir::new(&web))
        // ask again before using a saved file: new code with an old picture
        // sheet, or the reverse, does not work
        .layer(map_response(|mut r: Response| async {
            r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            r
        }))
        .with_state(AppState { hub: tx });
    let listener = tokio::net::TcpListener::bind(addr).await.expect("cannot bind BB_ADDR");
    println!("Blast Buddies: http://{addr}  (web files from {web})");
    axum::serve(listener, app.into_make_service_with_connect_info::<LocalIp>())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server error");
}

async fn upgrade(ws: WebSocketUpgrade, ConnectInfo(LocalIp(ip)): ConnectInfo<LocalIp>, State(state): State<AppState>) -> impl IntoResponse {
    ws.max_message_size(16 * 1024).on_upgrade(move |socket| connection(socket, ip, state.hub))
}

async fn connection(socket: WebSocket, ip: IpAddr, hub: mpsc::UnboundedSender<HubMsg>) {
    let id = NEXT_CLIENT.fetch_add(1, Ordering::Relaxed);
    let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(128);
    if hub.send(HubMsg::Connect { id, ip, tx: out_tx }).is_err() {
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
                let _ = hub.send(match bb_proto::decode::<C2S>(&bytes) {
                    Some(msg) => HubMsg::Msg { id, msg, via: Via::Ws },
                    None => HubMsg::Unreadable { id },
                });
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    let _ = hub.send(HubMsg::Disconnect { id });
    writer.abort();
}
