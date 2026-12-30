//! The hub owns every client and room, and runs all games on one 60 Hz
//! loop. Connection tasks only decode frames and forward them here, so no
//! game state is shared between tasks.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::IpAddr;
use std::time::Duration;

use bb_proto::{C2S, MAX_NAME, MAX_ROOM_NAME, PROTOCOL, RoomSummary, RoomView, S2C, SlotView, encode};
use bb_sim::{BOMB_SKINS, HEROES, Input, MAX_PLAYERS, Mode, PlayerSpec, State, TEAMS, TICK_HZ, Tile, ai, maps};
use tokio::sync::mpsc;
use tokio::time::MissedTickBehavior;

use crate::rtc;

pub type ClientId = u64;

pub enum HubMsg {
    Connect { id: ClientId, ip: IpAddr, tx: mpsc::Sender<Vec<u8>> },
    Disconnect { id: ClientId },
    Msg { id: ClientId, msg: C2S, via: Via },
    /// A WebSocket frame that is no message of this protocol version.
    Unreadable { id: ClientId },
}

/// The path a frame takes: the WebSocket or the data channel.
#[derive(Clone, Copy)]
pub enum Via {
    Ws,
    Rtc,
}

/// Snapshots go out every second tick (30 Hz).
const SNAPSHOT_EVERY: u32 = 2;
/// A client further ahead than this many queued inputs is trimmed back to
/// INPUT_KEEP, so a stall does not leave it with lasting input lag.
const INPUT_BACKLOG: usize = 8;
const INPUT_KEEP: usize = 3;
const MAX_INPUTS_PER_MSG: usize = 32;
/// A player not heard from for this many ticks stands still instead of
/// repeating its last input.
const SILENCE: u32 = TICK_HZ / 4;

const OUTDATED: &str = "Client khác phiên bản server: tải lại trang.";

struct Client {
    tx: mpsc::Sender<Vec<u8>>,
    /// The server address this client connected to.
    ip: IpAddr,
    /// Where its last input came from; snapshots go back the same way.
    input_via: Via,
    name: String,
    authed: bool,
    room: Option<u32>,
}

struct Slot {
    /// None for a bot.
    client: Option<ClientId>,
    name: String,
    hero: u8,
    skin: u8,
    team: u8,
    brain: Option<ai::Brain>,
    queue: VecDeque<(u32, Input)>,
    last_seq: u32,
    last: Input,
    /// Ticks since an input of this player was last played.
    silent: u32,
    ack: u32,
    /// The player left during a round: a bot plays on, and the slot is
    /// removed when the round ends.
    left: bool,
}

impl Slot {
    fn new(client: Option<ClientId>, name: String, hero: u8, team: u8) -> Self {
        Slot {
            client,
            name,
            hero,
            skin: 0,
            team,
            brain: None,
            queue: VecDeque::new(),
            last_seq: 0,
            last: Input::default(),
            silent: 0,
            ack: 0,
            left: false,
        }
    }
}

struct Room {
    id: u32,
    name: String,
    host: ClientId,
    map: u8,
    slots: Vec<Slot>,
    game: Option<State>,
    /// The cells the game began with: snapshots carry the cells against them
    /// (`bb_proto::against`).
    base: Vec<Tile>,
    /// Numbers the current game, so that late packets of another are known.
    round: u32,
}

impl Room {
    fn view(&self) -> RoomView {
        RoomView {
            id: self.id,
            name: self.name.clone(),
            host: self.host,
            map: self.map,
            in_game: self.game.is_some(),
            slots: self
                .slots
                .iter()
                .map(|s| SlotView { name: s.name.clone(), hero: s.hero, skin: s.skin, team: s.team, client: s.client.unwrap_or(0) })
                .collect(),
        }
    }

    fn summary(&self) -> RoomSummary {
        RoomSummary { id: self.id, name: self.name.clone(), players: self.slots.len() as u8, in_game: self.game.is_some() }
    }

    fn slot_of(&mut self, id: ClientId) -> Option<&mut Slot> {
        self.slots.iter_mut().find(|s| s.client == Some(id))
    }

    /// Gives the bot in slot `k` a hero picked by `roll`, one nobody else in
    /// the room plays while there is one, and a name.
    fn cast_bot(&mut self, k: usize, roll: u32) {
        let others = || self.slots.iter().enumerate().filter(|&(i, _)| i != k).map(|(_, s)| s);
        let taken: Vec<u8> = others().map(|s| s.hero).collect();
        let names: Vec<String> = others().map(|s| s.name.clone()).collect();
        (self.slots[k].hero, self.slots[k].name) = bb_sim::cast_bot(&taken, &names, roll);
    }

    /// The first team nobody in the room uses yet, so new players start
    /// as opponents.
    fn free_team(&self) -> u8 {
        (0..TEAMS).find(|t| self.slots.iter().all(|s| s.team != *t)).unwrap_or(0)
    }
}

pub struct Hub {
    password: Option<String>,
    clients: HashMap<ClientId, Client>,
    rooms: BTreeMap<u32, Room>,
    next_room: u32,
    /// One count for all rooms: a client may change rooms.
    rounds: u32,
    seed: u64,
    /// None when the UDP socket could not be bound.
    rtc: Option<mpsc::UnboundedSender<rtc::Cmd>>,
}

fn send(clients: &HashMap<ClientId, Client>, id: ClientId, msg: &S2C) {
    if let Some(c) = clients.get(&id) {
        // A full queue means the client is not keeping up; dropping a
        // snapshot is harmless, the next one carries the whole state.
        let _ = c.tx.try_send(encode(msg));
    }
}

/// Snapshots and pongs may go by the data channel; the rest must arrive.
fn send_via(clients: &HashMap<ClientId, Client>, rtc: &Option<mpsc::UnboundedSender<rtc::Cmd>>, id: ClientId, via: Via, msg: &S2C) {
    match (via, rtc) {
        (Via::Rtc, Some(rtc)) => {
            let _ = rtc.send(rtc::Cmd::Send { id, bytes: encode(msg) });
        }
        _ => send(clients, id, msg),
    }
}

fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

impl Hub {
    pub fn new(password: Option<String>, seed: u64, rtc: Option<mpsc::UnboundedSender<rtc::Cmd>>) -> Self {
        Hub { password, clients: HashMap::new(), rooms: BTreeMap::new(), next_room: 1, rounds: 0, seed, rtc }
    }

    fn next_seed(&mut self) -> u64 {
        self.seed = bb_sim::splitmix(self.seed);
        self.seed
    }

    fn error(&self, id: ClientId, msg: &str) {
        send(&self.clients, id, &S2C::Error { msg: msg.to_string() });
    }

    fn rooms_msg(&self) -> S2C {
        S2C::Rooms { rooms: self.rooms.values().map(Room::summary).collect() }
    }

    fn broadcast_rooms(&self) {
        let msg = self.rooms_msg();
        for (&id, c) in &self.clients {
            if c.authed && c.room.is_none() {
                send(&self.clients, id, &msg);
            }
        }
    }

    fn broadcast_room(&self, rid: u32) {
        let Some(room) = self.rooms.get(&rid) else { return };
        let msg = S2C::Room { room: room.view() };
        for s in &room.slots {
            if let Some(id) = s.client {
                send(&self.clients, id, &msg);
            }
        }
    }

    pub fn handle(&mut self, msg: HubMsg) {
        match msg {
            HubMsg::Connect { id, ip, tx } => {
                self.clients.insert(id, Client { tx, ip, input_via: Via::Ws, name: String::new(), authed: false, room: None });
            }
            HubMsg::Disconnect { id } => {
                self.leave_room(id);
                self.clients.remove(&id);
                if let Some(rtc) = &self.rtc {
                    let _ = rtc.send(rtc::Cmd::Close { id });
                }
            }
            HubMsg::Msg { id, msg, via } => self.on_message(id, msg, via),
            // the login of a page from before an update
            HubMsg::Unreadable { id } => {
                if self.clients.get(&id).is_some_and(|c| !c.authed) {
                    self.error(id, OUTDATED);
                }
            }
        }
    }

    fn on_message(&mut self, id: ClientId, msg: C2S, via: Via) {
        let Some(client) = self.clients.get_mut(&id) else { return };
        if let C2S::Hello { name, password, protocol } = msg {
            if protocol != PROTOCOL {
                return self.error(id, OUTDATED);
            }
            if self.password.as_ref().is_some_and(|p| *p != password) {
                return self.error(id, "Sai mật khẩu.");
            }
            let name = clean(&name, MAX_NAME);
            client.name = if name.is_empty() { format!("Người chơi {id}") } else { name };
            client.authed = true;
            send(&self.clients, id, &S2C::Welcome { id });
            send(&self.clients, id, &self.rooms_msg());
            return;
        }
        if !client.authed {
            return self.error(id, "Chưa đăng nhập.");
        }
        let room_id = client.room;
        match msg {
            C2S::Hello { .. } => {}
            C2S::Ping { t } => send_via(&self.clients, &self.rtc, id, via, &S2C::Pong { t }),
            C2S::Offer { sdp } => {
                if let Some(rtc) = &self.rtc {
                    let _ = rtc.send(rtc::Cmd::Offer { id, ip: client.ip, sdp, ws: client.tx.clone() });
                }
            }
            C2S::CreateRoom { name } => {
                self.leave_room(id);
                let rid = self.next_room;
                self.next_room += 1;
                let player = self.clients[&id].name.clone();
                let name = clean(&name, MAX_ROOM_NAME);
                let name = if name.is_empty() { format!("Phòng của {player}") } else { name };
                let slots = vec![Slot::new(Some(id), player, 0, 0)];
                let room = Room { id: rid, name, host: id, map: maps::first(Mode::Battle), slots, game: None, base: Vec::new(), round: 0 };
                self.rooms.insert(rid, room);
                self.clients.get_mut(&id).unwrap().room = Some(rid);
                self.broadcast_room(rid);
                self.broadcast_rooms();
            }
            C2S::JoinRoom { room: rid } => {
                if room_id == Some(rid) {
                    return;
                }
                let Some(room) = self.rooms.get(&rid) else { return self.error(id, "Phòng không còn.") };
                if room.game.is_some() {
                    return self.error(id, "Phòng đang chơi, đợi ván sau.");
                }
                if room.slots.len() >= MAX_PLAYERS {
                    return self.error(id, "Phòng đã đủ 8 người.");
                }
                self.leave_room(id);
                let name = self.clients[&id].name.clone();
                let room = self.rooms.get_mut(&rid).unwrap();
                let slot = Slot::new(Some(id), name, room.slots.len() as u8 % HEROES.len() as u8, room.free_team());
                room.slots.push(slot);
                self.clients.get_mut(&id).unwrap().room = Some(rid);
                self.broadcast_room(rid);
                self.broadcast_rooms();
            }
            C2S::LeaveRoom => {
                self.leave_room(id);
                send(&self.clients, id, &S2C::LeftRoom);
                send(&self.clients, id, &self.rooms_msg());
            }
            C2S::Input { round, seq, inputs } => {
                let Some(room) = room_id.and_then(|r| self.rooms.get_mut(&r)) else { return };
                if room.game.is_none() || round != room.round {
                    return;
                }
                client.input_via = via;
                let Some(slot) = room.slot_of(id) else { return };
                for (k, &b) in inputs.iter().take(MAX_INPUTS_PER_MSG).enumerate() {
                    let s = seq.wrapping_add(k as u32);
                    if s > slot.last_seq {
                        slot.queue.push_back((s, Input::from_byte(b)));
                        slot.last_seq = s;
                    }
                }
                if slot.queue.len() > INPUT_BACKLOG {
                    let drop = slot.queue.len() - INPUT_KEEP;
                    // a press among the inputs dropped is still a press
                    let dropped: Vec<Input> = slot.queue.drain(..drop).map(|(_, i)| i).collect();
                    let first = &mut slot.queue[0].1;
                    first.bomb |= dropped.iter().any(|i| i.bomb);
                    first.needle |= dropped.iter().any(|i| i.needle);
                    first.blink |= dropped.iter().any(|i| i.blink);
                    first.dig |= dropped.iter().any(|i| i.dig);
                }
            }
            other => self.on_room_message(id, room_id, other),
        }
    }

    /// Lobby changes; only valid between rounds.
    fn on_room_message(&mut self, id: ClientId, room_id: Option<u32>, msg: C2S) {
        let Some(rid) = room_id else { return };
        let seed = self.next_seed();
        let room = self.rooms.get_mut(&rid).expect("a client's room exists");
        if room.game.is_some() {
            return;
        }
        let is_host = room.host == id;
        match msg {
            C2S::SetHero { hero } => {
                if let Some(s) = room.slot_of(id) {
                    s.hero = hero % HEROES.len() as u8;
                }
            }
            C2S::SetSkin { skin } => {
                if let Some(s) = room.slot_of(id) {
                    s.skin = skin % BOMB_SKINS.len() as u8;
                }
            }
            C2S::SetTeam { team } => {
                if let Some(s) = room.slot_of(id) {
                    s.team = team % TEAMS;
                }
            }
            C2S::SetMap { map } if is_host => {
                let map = map % maps::MAPS.len() as u8;
                // one to play alone is not for a room
                if !maps::get(map).mode.rules().solo() {
                    room.map = map;
                }
            }
            C2S::AddBot if is_host => {
                if room.slots.len() >= MAX_PLAYERS {
                    return self.error(id, "Phòng đã đủ 8 người.");
                }
                let mut bot = Slot::new(None, String::new(), 0, room.free_team());
                bot.skin = ((seed >> 8) % BOMB_SKINS.len() as u64) as u8;
                room.slots.push(bot);
                room.cast_bot(room.slots.len() - 1, (seed >> 20) as u32);
            }
            C2S::RemoveSlot { slot } if is_host => {
                let k = slot as usize;
                let Some(s) = room.slots.get(k) else { return };
                if s.client == Some(id) {
                    return;
                }
                let kicked = s.client;
                room.slots.remove(k);
                if let Some(c) = kicked {
                    self.clients.get_mut(&c).unwrap().room = None;
                    send(&self.clients, c, &S2C::LeftRoom);
                    send(&self.clients, c, &self.rooms_msg());
                }
            }
            C2S::Start if is_host => {
                // the boss mode is co-operative: one player and one team are fine
                if !maps::get(room.map).mode.rules().co_op() {
                    if room.slots.len() < 2 {
                        return self.error(id, "Cần ít nhất 2 người chơi (thêm bot nếu thiếu).");
                    }
                    let first = room.slots[0].team;
                    if room.slots.iter().all(|s| s.team == first) {
                        return self.error(id, "Mọi người đang cùng một đội: đổi đội cho ai đó.");
                    }
                }
                let specs: Vec<PlayerSpec> = room.slots.iter().map(|s| PlayerSpec { team: s.team, hero: s.hero, skin: s.skin }).collect();
                let state = bb_sim::new_game(room.map, seed, &specs);
                let names: Vec<String> = room.slots.iter().map(|s| s.name.clone()).collect();
                for (k, s) in room.slots.iter_mut().enumerate() {
                    s.queue.clear();
                    s.last_seq = 0;
                    s.ack = 0;
                    s.last = Input::default();
                    s.silent = 0;
                    s.brain = s.client.is_none().then(|| ai::Brain::new(seed ^ ((k as u64 + 1) * 0x9E37)));
                }
                self.rounds += 1;
                room.round = self.rounds;
                for (k, s) in room.slots.iter().enumerate() {
                    if let Some(c) = s.client {
                        send(&self.clients, c, &S2C::GameStart { you: k as u8, names: names.clone(), state: state.clone(), round: room.round });
                    }
                }
                room.base = state.tiles.clone();
                room.game = Some(state);
                self.broadcast_rooms();
            }
            _ => return,
        }
        self.broadcast_room(rid);
    }

    fn leave_room(&mut self, id: ClientId) {
        let Some(rid) = self.clients.get_mut(&id).and_then(|c| c.room.take()) else { return };
        let seed = self.next_seed();
        let Some(room) = self.rooms.get_mut(&rid) else { return };
        if let Some(k) = room.slots.iter().position(|s| s.client == Some(id)) {
            if room.game.is_some() {
                let s = &mut room.slots[k];
                s.client = None;
                s.left = true;
                s.brain = Some(ai::Brain::new(seed));
                s.name.push_str(" (bot)");
            } else {
                room.slots.remove(k);
            }
        }
        match room.slots.iter().find_map(|s| s.client) {
            None => {
                self.rooms.remove(&rid);
            }
            Some(first) => {
                if room.host == id {
                    room.host = first;
                }
                self.broadcast_room(rid);
            }
        }
        self.broadcast_rooms();
    }

    /// Advances every running game by one tick.
    pub fn tick(&mut self) {
        let mut finished = Vec::new();
        let Hub { clients, rooms, rtc, .. } = self;
        for room in rooms.values_mut() {
            let Some(st) = room.game.as_mut() else { continue };
            let inputs: Vec<Input> = room
                .slots
                .iter_mut()
                .enumerate()
                .map(|(k, slot)| match slot.brain.as_mut() {
                    Some(brain) => ai::think(st, k, brain),
                    None => {
                        if let Some((seq, input)) = slot.queue.pop_front() {
                            slot.ack = seq;
                            slot.last = input;
                            slot.silent = 0;
                        } else {
                            slot.silent += 1;
                            if slot.silent > SILENCE {
                                slot.last = Input::default();
                            }
                        }
                        slot.last
                    }
                })
                .collect();
            bb_sim::step(st, &inputs);
            let over = st.is_over();
            if st.tick % SNAPSHOT_EVERY == 0 || over {
                let mut wire = st.clone();
                bb_proto::against(&mut wire.tiles, &room.base);
                for slot in &room.slots {
                    if let Some(c) = slot.client {
                        // nothing follows the last one, so it must arrive
                        let via = if over { Via::Ws } else { clients[&c].input_via };
                        send_via(clients, rtc, c, via, &S2C::Snapshot { ack: slot.ack, round: room.round, state: wire.clone() });
                    }
                }
            }
            if over {
                finished.push(room.id);
            }
        }
        for rid in finished {
            let room = self.rooms.get_mut(&rid).unwrap();
            room.game = None;
            room.slots.retain(|s| !s.left);
            for s in &mut room.slots {
                s.brain = None;
            }
            self.broadcast_room(rid);
            self.broadcast_rooms();
        }
    }

    #[cfg(test)]
    fn room_of(&self, id: ClientId) -> Option<&Room> {
        self.clients[&id].room.and_then(|r| self.rooms.get(&r))
    }
}

pub async fn run(mut rx: mpsc::UnboundedReceiver<HubMsg>, password: Option<String>, seed: u64, rtc: Option<mpsc::UnboundedSender<rtc::Cmd>>) {
    let mut hub = Hub::new(password, seed, rtc);
    let mut clock = tokio::time::interval(Duration::from_nanos(1_000_000_000 / TICK_HZ as u64));
    clock.set_missed_tick_behavior(MissedTickBehavior::Burst);
    loop {
        tokio::select! {
            _ = clock.tick() => hub.tick(),
            msg = rx.recv() => match msg {
                Some(m) => hub.handle(m),
                None => break,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_proto::decode;
    use std::net::Ipv4Addr;

    struct Fake {
        id: ClientId,
        rx: mpsc::Receiver<Vec<u8>>,
    }

    impl Fake {
        fn drain(&mut self) -> Vec<S2C> {
            let mut out = Vec::new();
            while let Ok(b) = self.rx.try_recv() {
                out.push(decode::<S2C>(&b).expect("server sends valid frames"));
            }
            out
        }
    }

    fn connect(hub: &mut Hub, id: ClientId, name: &str, password: &str) -> Fake {
        let (tx, rx) = mpsc::channel(4096);
        hub.handle(HubMsg::Connect { id, ip: Ipv4Addr::LOCALHOST.into(), tx });
        let f = Fake { id, rx };
        say(hub, &f, C2S::Hello { name: name.into(), password: password.into(), protocol: PROTOCOL });
        f
    }

    fn say(hub: &mut Hub, f: &Fake, msg: C2S) {
        hub.handle(HubMsg::Msg { id: f.id, msg, via: Via::Ws });
    }

    #[test]
    fn wrong_password_is_refused() {
        let mut hub = Hub::new(Some("team".into()), 1, None);
        let mut a = connect(&mut hub, 1, "An", "nope");
        assert!(matches!(a.drain().as_slice(), [S2C::Error { .. }]));
        say(&mut hub, &a, C2S::CreateRoom { name: "x".into() });
        assert!(hub.rooms.is_empty());
    }

    /// Protocol 8 did not pack zeros, so its Hello may not decode at all.
    #[test]
    fn a_page_from_before_an_update_is_told_to_reload() {
        let mut hub = Hub::new(None, 1, None);
        let (tx, rx) = mpsc::channel(8);
        hub.handle(HubMsg::Connect { id: 1, ip: Ipv4Addr::LOCALHOST.into(), tx });
        let mut a = Fake { id: 1, rx };
        assert!(decode::<C2S>(&[0, 2, b'A', b'n', 0, 8]).is_none());
        hub.handle(HubMsg::Unreadable { id: 1 });
        assert!(matches!(a.drain().as_slice(), [S2C::Error { msg }] if msg == OUTDATED));
    }

    #[test]
    fn a_full_round_with_a_human_and_bots() {
        let mut hub = Hub::new(Some("team".into()), 1, None);
        let mut a = connect(&mut hub, 1, "An", "team");
        let mut b = connect(&mut hub, 2, "Bình", "team");
        say(&mut hub, &a, C2S::CreateRoom { name: "Tối thứ sáu".into() });
        let rid = hub.room_of(1).unwrap().id;
        say(&mut hub, &b, C2S::JoinRoom { room: rid });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &b, C2S::SetHero { hero: 3 });
        say(&mut hub, &b, C2S::SetSkin { skin: 2 });
        // Only the host may start.
        say(&mut hub, &b, C2S::Start);
        assert!(hub.room_of(1).unwrap().game.is_none());
        say(&mut hub, &a, C2S::Start);
        assert!(hub.room_of(1).unwrap().game.is_some());
        let start = a.drain().into_iter().find_map(|m| match m {
            S2C::GameStart { you, names, state, .. } => Some((you, names, state)),
            _ => None,
        });
        let (you, names, state) = start.expect("the host gets GameStart");
        assert_eq!(you, 0);
        assert_eq!(names.len(), 4);
        assert_eq!((state.players[1].hero, state.players[1].skin), (3, 2), "everyone sees the bombs Bình picked");
        assert_eq!(names[..2], ["An".to_string(), "Bình".to_string()]);
        assert!(names[2].starts_with("Bot "));
        b.drain();

        // An walks right with its inputs acknowledged in order.
        let right = Input { dir: Some(bb_sim::Dir::Right), ..Input::default() }.to_byte();
        say(&mut hub, &a, C2S::Input { round: 1, seq: 1, inputs: vec![right; 4] });
        for _ in 0..4 {
            hub.tick();
        }
        let acks: Vec<u32> = a.drain().into_iter().filter_map(|m| if let S2C::Snapshot { ack, .. } = m { Some(ack) } else { None }).collect();
        assert_eq!(acks, vec![2, 4]);

        // Bình drops out: a bot takes over until the round ends.
        hub.handle(HubMsg::Disconnect { id: b.id });
        assert!(hub.room_of(1).unwrap().slots[1].brain.is_some());
        let mut ticks = 0;
        let mut back_in_lobby = false;
        while hub.room_of(1).unwrap().game.is_some() {
            hub.tick();
            ticks += 1;
            assert!(ticks < 20_000, "round never ended");
            if ticks % 100 == 0 {
                a.drain();
            }
        }
        back_in_lobby |= a.drain().iter().any(|m| matches!(m, S2C::Room { room } if !room.in_game));
        let room = hub.room_of(1).unwrap();
        assert_eq!(room.slots.len(), 3, "the departed player's slot is removed after the round");
        assert!(back_in_lobby);
    }

    #[test]
    fn a_boss_round_starts_with_one_player() {
        let mut hub = Hub::new(None, 1, None);
        let mut a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::Start);
        assert!(hub.room_of(1).unwrap().game.is_none(), "a battle needs two players");
        say(&mut hub, &a, C2S::SetMap { map: maps::first(Mode::Boss) });
        say(&mut hub, &a, C2S::Start);
        let game = hub.room_of(1).unwrap().game.as_ref().expect("the boss round started");
        assert_eq!(game.mode, Mode::Boss);
        assert!(!game.monsters.is_empty());
        assert!(a.drain().iter().any(|m| matches!(m, S2C::GameStart { .. })));
    }

    #[test]
    fn a_room_never_plays_a_map_for_one() {
        let mut hub = Hub::new(None, 1, None);
        let a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::SetMap { map: maps::first(Mode::Boss) });
        say(&mut hub, &a, C2S::SetMap { map: maps::first(Mode::Sandbox) });
        assert_eq!(hub.room_of(1).unwrap().map, maps::first(Mode::Boss), "the choice before it stays");
    }

    /// Bots get heroes nobody in the room plays, and keep them when the
    /// map changes.
    #[test]
    fn bots_get_free_heroes_and_keep_them() {
        let mut hub = Hub::new(None, 1, None);
        let a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::SetHero { hero: 6 });
        for _ in 0..3 {
            say(&mut hub, &a, C2S::AddBot);
        }
        let slots = |hub: &Hub| -> Vec<(String, u8)> { hub.room_of(1).unwrap().slots.iter().map(|s| (s.name.clone(), s.hero)).collect() };
        let before = slots(&hub);
        let heroes: std::collections::HashSet<u8> = before.iter().map(|s| s.1).collect();
        assert_eq!(heroes.len(), 4, "four different heroes: {before:?}");
        for (name, hero) in &before[1..] {
            assert_eq!(*name, format!("Bot {}", HEROES[*hero as usize]));
        }
        for map in [5, 6, 0] {
            say(&mut hub, &a, C2S::SetMap { map });
            assert_eq!(slots(&hub), before);
        }
    }

    #[test]
    fn last_human_leaving_closes_the_room() {
        let mut hub = Hub::new(None, 1, None);
        let a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::LeaveRoom);
        assert!(hub.rooms.is_empty());
    }

    /// A hub with a data channel task to look into, and An playing a round
    /// against a bot.
    fn playing() -> (Hub, Fake, mpsc::UnboundedReceiver<rtc::Cmd>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut hub = Hub::new(None, 1, Some(tx));
        let mut a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::Start);
        a.drain();
        (hub, a, rx)
    }

    fn by_rtc(hub: &mut Hub, f: &Fake, msg: C2S) {
        hub.handle(HubMsg::Msg { id: f.id, msg, via: Via::Rtc });
    }

    /// What the hub asked to have sent on the data channel.
    fn drain_rtc(rx: &mut mpsc::UnboundedReceiver<rtc::Cmd>) -> Vec<S2C> {
        let mut out = Vec::new();
        while let Ok(cmd) = rx.try_recv() {
            if let rtc::Cmd::Send { bytes, .. } = cmd {
                out.push(decode::<S2C>(&bytes).expect("server sends valid frames"));
            }
        }
        out
    }

    fn input(round: u32, seq: u32) -> C2S {
        C2S::Input { round, seq, inputs: vec![0] }
    }

    fn snapshots(msgs: &[S2C]) -> usize {
        msgs.iter().filter(|m| matches!(m, S2C::Snapshot { .. })).count()
    }

    #[test]
    fn snapshots_and_pongs_follow_the_path_they_were_asked_by() {
        let (mut hub, mut a, mut rtc) = playing();
        by_rtc(&mut hub, &a, input(1, 1));
        by_rtc(&mut hub, &a, C2S::Ping { t: 1.0 });
        hub.tick();
        hub.tick();
        let msgs = drain_rtc(&mut rtc);
        assert!(matches!(msgs.as_slice(), [S2C::Pong { .. }, S2C::Snapshot { .. }]), "{msgs:?}");
        assert_eq!(snapshots(&a.drain()), 0);

        // the channel died: the next input comes by the WebSocket
        say(&mut hub, &a, input(1, 2));
        say(&mut hub, &a, C2S::Ping { t: 2.0 });
        hub.tick();
        hub.tick();
        let msgs = a.drain();
        assert!(matches!(msgs.as_slice(), [S2C::Pong { .. }, S2C::Snapshot { .. }]), "{msgs:?}");
        assert!(drain_rtc(&mut rtc).is_empty());
    }

    #[test]
    fn the_last_snapshot_of_a_round_goes_by_the_websocket() {
        let (mut hub, mut a, mut rtc) = playing();
        by_rtc(&mut hub, &a, input(1, 1));
        let mut ticks = 0;
        while hub.room_of(1).unwrap().game.is_some() {
            hub.tick();
            ticks += 1;
            assert!(ticks < 20_000, "round never ended");
        }
        let last = a.drain();
        let Some(S2C::Snapshot { state, .. }) = last.iter().find(|m| matches!(m, S2C::Snapshot { .. })) else { panic!("{last:?}") };
        assert!(state.is_over() && snapshots(&last) == 1);
        assert!(snapshots(&drain_rtc(&mut rtc)) > 0);
    }

    #[test]
    fn an_input_of_an_earlier_round_is_ignored() {
        let (mut hub, a, _rtc) = playing();
        hub.rooms.get_mut(&1).unwrap().game = None;
        say(&mut hub, &a, C2S::Start);
        by_rtc(&mut hub, &a, input(1, 9));
        assert!(hub.room_of(1).unwrap().slots[0].queue.is_empty());
        assert!(matches!(hub.clients[&1].input_via, Via::Ws));
        say(&mut hub, &a, input(2, 1));
        assert_eq!(hub.room_of(1).unwrap().slots[0].last_seq, 1);
    }

    #[test]
    fn an_offer_needs_a_login() {
        let (tx, mut rtc) = mpsc::unbounded_channel();
        let mut hub = Hub::new(Some("team".into()), 1, Some(tx));
        let mut a = connect(&mut hub, 1, "An", "nope");
        say(&mut hub, &a, C2S::Offer { sdp: "v=0".into() });
        assert!(rtc.try_recv().is_err());
        assert!(!a.drain().iter().any(|m| matches!(m, S2C::Answer { .. })));
        let b = connect(&mut hub, 2, "Bình", "team");
        say(&mut hub, &b, C2S::Offer { sdp: "v=0".into() });
        assert!(matches!(rtc.try_recv(), Ok(rtc::Cmd::Offer { id: 2, .. })));
    }

    #[test]
    fn input_backlog_is_trimmed() {
        let mut hub = Hub::new(None, 1, None);
        let a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::Start);
        say(&mut hub, &a, C2S::Input { round: 1, seq: 1, inputs: vec![0; 20] });
        let slot = &hub.room_of(1).unwrap().slots[0];
        assert_eq!(slot.queue.len(), INPUT_KEEP);
        assert_eq!(slot.queue.back().unwrap().0, 20);
    }

    /// Plays on to the end of the countdown.
    fn count_down(hub: &mut Hub) {
        while !matches!(hub.room_of(1).unwrap().game.as_ref().unwrap().phase, bb_sim::Phase::Playing) {
            hub.tick();
        }
    }

    #[test]
    fn a_button_pressed_during_a_stall_still_counts() {
        let (mut hub, a, _rtc) = playing();
        count_down(&mut hub);
        // half a second of input arrives at once, the buttons pressed early in it
        let mut inputs = vec![0; 30];
        inputs[3] = Input { bomb: true, ..Input::default() }.to_byte();
        inputs[5] = Input { needle: true, ..Input::default() }.to_byte();
        inputs[7] = Input { blink: true, ..Input::default() }.to_byte();
        inputs[9] = Input { dig: true, ..Input::default() }.to_byte();
        say(&mut hub, &a, C2S::Input { round: 1, seq: 1, inputs });
        let first = hub.room_of(1).unwrap().slots[0].queue[0].1;
        assert_eq!(first, Input { dir: None, bomb: true, needle: true, blink: true, dig: true });
        for _ in 0..INPUT_KEEP {
            hub.tick();
        }
        let game = hub.room_of(1).unwrap().game.as_ref().unwrap();
        assert_eq!(game.bombs.iter().filter(|b| b.owner == 0).count(), 1);
    }

    #[test]
    fn a_player_not_heard_from_stops_walking() {
        let (mut hub, a, _rtc) = playing();
        count_down(&mut hub);
        let right = Input { dir: Some(bb_sim::Dir::Right), ..Input::default() }.to_byte();
        say(&mut hub, &a, C2S::Input { round: 1, seq: 1, inputs: vec![right] });
        for _ in 0..TICK_HZ {
            hub.tick();
        }
        let player = &hub.room_of(1).unwrap().game.as_ref().unwrap().players[0];
        assert_eq!(player.input, Input::default());
        assert!(!player.moving);
    }
}
