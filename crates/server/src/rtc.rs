//! The WebRTC data channel: unordered and never retransmitted, so a lost
//! snapshot or input does not hold back the ones behind it. One task owns
//! one UDP socket for everyone. The WebSocket carries the offer and answer,
//! and stays in use for a client whose channel never opens.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

use bb_proto::{C2S, S2C, encode};
use str0m::change::SdpOffer;
use str0m::channel::ChannelId;
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

use crate::hub::{ClientId, HubMsg, Via};

/// Bytes one client may have on the way, sent but not yet acknowledged ones
/// included: about half a second of snapshots. What does not fit is dropped,
/// or a slow link would show the game as it was seconds ago.
const MAX_WAITING: usize = 8 * 1024;

pub enum Cmd {
    /// `ip` is the server address the client's WebSocket came to, so the
    /// client can reach it; the answer goes back through `ws`.
    Offer { id: ClientId, ip: IpAddr, sdp: String, ws: mpsc::Sender<Vec<u8>> },
    Send { id: ClientId, bytes: Vec<u8> },
    Close { id: ClientId },
}

struct Peer {
    rtc: Rtc,
    /// The address offered to this client.
    local: SocketAddr,
    channel: Option<ChannelId>,
    /// When `rtc` next wants the time.
    wake: Instant,
}

struct Server {
    socket: UdpSocket,
    port: u16,
    ipv6: bool,
    hub: mpsc::UnboundedSender<HubMsg>,
    peers: HashMap<ClientId, Peer>,
}

/// Binds the UDP socket and starts the task.
pub async fn start(addr: SocketAddr, hub: mpsc::UnboundedSender<HubMsg>) -> io::Result<mpsc::UnboundedSender<Cmd>> {
    let socket = UdpSocket::bind(addr).await?;
    let local = socket.local_addr()?;
    let (tx, rx) = mpsc::unbounded_channel();
    let server = Server { socket, port: local.port(), ipv6: local.is_ipv6(), hub, peers: HashMap::new() };
    tokio::spawn(server.run(rx));
    Ok(tx)
}

impl Server {
    async fn run(mut self, mut cmds: mpsc::UnboundedReceiver<Cmd>) {
        let mut buf = vec![0; 2000];
        loop {
            let wake = self.peers.values().map(|p| p.wake).min().unwrap_or_else(|| Instant::now() + Duration::from_secs(1));
            tokio::select! {
                got = self.socket.recv_from(&mut buf) => if let Ok((n, source)) = got {
                    self.receive(&buf[..n], source);
                },
                cmd = cmds.recv() => match cmd {
                    Some(cmd) => self.command(cmd),
                    None => break,
                },
                _ = tokio::time::sleep_until(wake.into()) => {
                    let now = Instant::now();
                    let due: Vec<ClientId> = self.peers.iter().filter(|(_, p)| p.wake <= now).map(|(&id, _)| id).collect();
                    for id in due {
                        self.feed(id, Input::Timeout(now));
                    }
                }
            }
        }
    }

    fn receive(&mut self, bytes: &[u8], source: SocketAddr) {
        let source = SocketAddr::new(source.ip().to_canonical(), source.port());
        let Ok(contents) = bytes.try_into() else { return };
        let mut input = Input::Receive(Instant::now(), Receive { proto: Protocol::Udp, source, destination: source, contents });
        // The socket does not say which of our addresses was used: ask each
        // peer as if it was the one offered to it.
        let id = self.peers.iter().find_map(|(&id, p)| {
            if let Input::Receive(_, r) = &mut input {
                r.destination = p.local;
            }
            p.rtc.accepts(&input).then_some(id)
        });
        if let Some(id) = id {
            self.feed(id, input);
        }
    }

    fn command(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Offer { id, ip, sdp, ws } => {
                // a new offer replaces whatever the client had
                self.peers.remove(&id);
                if let Some((peer, sdp)) = answer(SocketAddr::new(ip, self.port), &sdp) {
                    let _ = ws.try_send(encode(&S2C::Answer { sdp }));
                    self.peers.insert(id, peer);
                    self.drain(id);
                }
            }
            Cmd::Send { id, bytes } => {
                if let Some(p) = self.peers.get_mut(&id)
                    && let Some(mut channel) = p.channel.and_then(|c| p.rtc.channel(c))
                    && channel.buffered_amount() + bytes.len() <= MAX_WAITING
                {
                    let _ = channel.write(true, &bytes);
                    self.drain(id);
                }
            }
            Cmd::Close { id } => {
                self.peers.remove(&id);
            }
        }
    }

    fn feed(&mut self, id: ClientId, input: Input) {
        let Some(p) = self.peers.get_mut(&id) else { return };
        if p.rtc.handle_input(input).is_err() {
            p.rtc.disconnect();
        }
        self.drain(id);
    }

    /// Sends and reports everything `rtc` has to say; str0m wants this after
    /// every change.
    fn drain(&mut self, id: ClientId) {
        let Some(p) = self.peers.get_mut(&id) else { return };
        while p.rtc.is_alive() {
            match p.rtc.poll_output() {
                Ok(Output::Timeout(t)) => {
                    p.wake = t;
                    return;
                }
                Ok(Output::Transmit(t)) => {
                    let mut to = t.destination;
                    if let (true, IpAddr::V4(v4)) = (self.ipv6, to.ip()) {
                        to.set_ip(v4.to_ipv6_mapped().into());
                    }
                    // a datagram that cannot go is a lost one
                    let _ = self.socket.try_send_to(&t.contents, to);
                }
                Ok(Output::Event(Event::ChannelOpen(channel, _))) => p.channel = Some(channel),
                Ok(Output::Event(Event::ChannelData(data))) => {
                    if let Some(msg) = bb_proto::decode::<C2S>(&data.data) {
                        let _ = self.hub.send(HubMsg::Msg { id, msg, via: Via::Rtc });
                    }
                }
                Ok(Output::Event(Event::IceConnectionStateChange(IceConnectionState::Disconnected))) => p.rtc.disconnect(),
                Ok(Output::Event(_)) => {}
                Err(_) => break,
            }
        }
        self.peers.remove(&id);
    }
}

/// A peer for the offer, and the answer to send back. None for SDP that
/// cannot be answered.
fn answer(local: SocketAddr, offer: &str) -> Option<(Peer, String)> {
    let offer = SdpOffer::from_sdp_string(offer).ok()?;
    let now = Instant::now();
    // ICE-lite: the browser does the checking, and we learn its address from
    // that. The MTU keeps a whole snapshot in one datagram.
    let mut rtc = Rtc::builder().set_ice_lite(true).set_mtu(1200..=1280).build(now);
    rtc.add_local_candidate(Candidate::host(local, "udp").ok()?)?;
    let answer = rtc.sdp_api().accept_offer(offer).ok()?.to_sdp_string();
    Some((Peer { rtc, local, channel: None, wake: now }, answer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use str0m::change::SdpAnswer;
    use str0m::channel::{ChannelConfig, Reliability};

    /// The browser's side of a channel.
    struct Browser {
        rtc: Rtc,
        socket: UdpSocket,
        channel: Option<ChannelId>,
        got: Vec<Vec<u8>>,
    }

    impl Browser {
        async fn connect(server: &mpsc::UnboundedSender<Cmd>, id: ClientId) -> Browser {
            let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let mut rtc = Rtc::builder().build(Instant::now());
            rtc.add_local_candidate(Candidate::host(socket.local_addr().unwrap(), "udp").unwrap());
            let mut api = rtc.sdp_api();
            api.add_channel_with_config(ChannelConfig {
                label: "game".into(),
                ordered: false,
                reliability: Reliability::MaxRetransmits { retransmits: 0 },
                ..Default::default()
            });
            let (offer, pending) = api.apply().unwrap();
            let (ws, mut answers) = mpsc::channel(1);
            server.send(Cmd::Offer { id, ip: "127.0.0.1".parse().unwrap(), sdp: offer.to_sdp_string(), ws }).unwrap();
            let Some(S2C::Answer { sdp }) = bb_proto::decode(&answers.recv().await.unwrap()) else { panic!("no answer") };
            rtc.sdp_api().accept_answer(pending, SdpAnswer::from_sdp_string(&sdp).unwrap()).unwrap();
            let mut b = Browser { rtc, socket, channel: None, got: Vec::new() };
            for _ in 0..100 {
                if b.channel.is_none() {
                    b.listen(Duration::from_millis(50)).await;
                }
            }
            b
        }

        async fn listen(&mut self, time: Duration) {
            let end = Instant::now() + time;
            let mut buf = vec![0; 2000];
            while Instant::now() < end {
                let wake = match self.rtc.poll_output().unwrap() {
                    Output::Timeout(t) => t.min(end),
                    Output::Transmit(t) => {
                        self.socket.send_to(&t.contents, t.destination).await.unwrap();
                        continue;
                    }
                    Output::Event(Event::ChannelOpen(c, _)) => {
                        self.channel = Some(c);
                        continue;
                    }
                    Output::Event(Event::ChannelData(d)) => {
                        self.got.push(d.data);
                        continue;
                    }
                    Output::Event(_) => continue,
                };
                let input = match tokio::time::timeout_at(wake.into(), self.socket.recv_from(&mut buf)).await {
                    Ok(Ok((n, source))) => {
                        let destination = self.socket.local_addr().unwrap();
                        Input::Receive(Instant::now(), Receive { proto: Protocol::Udp, source, destination, contents: buf[..n].try_into().unwrap() })
                    }
                    _ => Input::Timeout(Instant::now()),
                };
                self.rtc.handle_input(input).unwrap();
            }
        }
    }

    #[tokio::test]
    async fn a_client_that_falls_behind_misses_snapshots_instead_of_getting_old_ones() {
        let (hub, mut msgs) = mpsc::unbounded_channel();
        let server = start("127.0.0.1:0".parse().unwrap(), hub).await.unwrap();
        let mut b = Browser::connect(&server, 7).await;
        let channel = b.channel.expect("the channel opens");
        b.rtc.channel(channel).unwrap().write(true, &encode(&C2S::Ping { t: 1.0 })).unwrap();
        b.listen(Duration::from_millis(50)).await;
        assert!(matches!(msgs.try_recv(), Ok(HubMsg::Msg { id: 7, msg: C2S::Ping { .. }, via: Via::Rtc })));

        // seconds of snapshots while the client does not answer
        for _ in 0..100 {
            server.send(Cmd::Send { id: 7, bytes: vec![1; 1000] }).unwrap();
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        b.listen(Duration::from_secs(1)).await;
        assert!((1..=8).contains(&b.got.len()), "{} snapshots", b.got.len());
        // and it is served again once it has caught up
        b.got.clear();
        server.send(Cmd::Send { id: 7, bytes: vec![2; 1000] }).unwrap();
        b.listen(Duration::from_millis(300)).await;
        assert_eq!(b.got, [vec![2; 1000]]);
    }

    #[test]
    fn bad_sdp_gets_no_answer() {
        let local = "127.0.0.1:9".parse().unwrap();
        for sdp in ["", "hello", "v=0\r\n", "v=0\r\no=- 1 1 IN IP4 0.0.0.0\r\ns=-\r\nt=0 0\r\nm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n"] {
            assert!(answer(local, sdp).is_none(), "{sdp:?}");
        }
    }

    /// Cargo only warns when an update leaves the patched copy unused, and
    /// the game would freeze for a second after a loss again.
    #[test]
    fn the_patched_sctp_is_the_one_built() {
        let lock = include_str!("../../../Cargo.lock");
        let entry = lock.split("[[package]]").find(|p| p.contains("name = \"sctp-proto\"")).expect("str0m uses sctp-proto");
        assert!(!entry.contains("source ="), "{entry}");
    }
}
