//! The hub owns every client and room, and runs all games on one 60 Hz
//! loop. Connection tasks only decode frames and forward them here, so no
//! game state is shared between tasks.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;

use bb_proto::{C2S, MAX_NAME, MAX_ROOM_NAME, PROTOCOL, RoomSummary, RoomView, S2C, SlotView, encode};
use bb_sim::{HEROES, Input, MAX_PLAYERS, Mode, PlayerSpec, State, TEAMS, TICK_HZ, ai, maps};
use tokio::sync::mpsc;
use tokio::time::MissedTickBehavior;

pub type ClientId = u64;

pub enum HubMsg {
    Connect { id: ClientId, tx: mpsc::Sender<Vec<u8>> },
    Disconnect { id: ClientId },
    Msg { id: ClientId, msg: C2S },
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

struct Client {
    tx: mpsc::Sender<Vec<u8>>,
    name: String,
    authed: bool,
    room: Option<u32>,
}

struct Slot {
    /// None for a bot.
    client: Option<ClientId>,
    name: String,
    hero: u8,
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
                .map(|s| SlotView { name: s.name.clone(), hero: s.hero, team: s.team, client: s.client.unwrap_or(0) })
                .collect(),
        }
    }

    fn summary(&self) -> RoomSummary {
        RoomSummary { id: self.id, name: self.name.clone(), players: self.slots.len() as u8, in_game: self.game.is_some() }
    }

    fn slot_of(&mut self, id: ClientId) -> Option<&mut Slot> {
        self.slots.iter_mut().find(|s| s.client == Some(id))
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
    seed: u64,
}

fn send(clients: &HashMap<ClientId, Client>, id: ClientId, msg: &S2C) {
    if let Some(c) = clients.get(&id) {
        // A full queue means the client is not keeping up; dropping a
        // snapshot is harmless, the next one carries the whole state.
        let _ = c.tx.try_send(encode(msg));
    }
}

fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

impl Hub {
    pub fn new(password: Option<String>, seed: u64) -> Self {
        Hub { password, clients: HashMap::new(), rooms: BTreeMap::new(), next_room: 1, seed }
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
            HubMsg::Connect { id, tx } => {
                self.clients.insert(id, Client { tx, name: String::new(), authed: false, room: None });
            }
            HubMsg::Disconnect { id } => {
                self.leave_room(id);
                self.clients.remove(&id);
            }
            HubMsg::Msg { id, msg } => self.on_message(id, msg),
        }
    }

    fn on_message(&mut self, id: ClientId, msg: C2S) {
        let Some(client) = self.clients.get_mut(&id) else { return };
        if let C2S::Hello { name, password, protocol } = msg {
            if protocol != PROTOCOL {
                return self.error(id, "Client khác phiên bản server: tải lại trang.");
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
            C2S::Ping { t } => send(&self.clients, id, &S2C::Pong { t }),
            C2S::CreateRoom { name } => {
                self.leave_room(id);
                let rid = self.next_room;
                self.next_room += 1;
                let player = self.clients[&id].name.clone();
                let name = clean(&name, MAX_ROOM_NAME);
                let name = if name.is_empty() { format!("Phòng của {player}") } else { name };
                let room = Room { id: rid, name, host: id, map: 0, slots: vec![Slot::new(Some(id), player, 0, 0)], game: None };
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
            C2S::Input { seq, inputs } => {
                let Some(room) = room_id.and_then(|r| self.rooms.get_mut(&r)) else { return };
                if room.game.is_none() {
                    return;
                }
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
                    let (bomb, needle) = slot.queue.drain(..drop).fold((false, false), |(b, n), (_, i)| (b || i.bomb, n || i.needle));
                    let first = &mut slot.queue[0].1;
                    first.bomb |= bomb;
                    first.needle |= needle;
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
            C2S::SetTeam { team } => {
                if let Some(s) = room.slot_of(id) {
                    s.team = team % TEAMS;
                }
            }
            C2S::SetMap { map } if is_host => room.map = map % maps::MAPS.len() as u8,
            C2S::AddBot if is_host => {
                if room.slots.len() >= MAX_PLAYERS {
                    return self.error(id, "Phòng đã đủ 8 người.");
                }
                let hero = (seed % HEROES.len() as u64) as u8;
                let team = room.free_team();
                room.slots.push(Slot::new(None, format!("Bot {}", HEROES[hero as usize]), hero, team));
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
                if maps::get(room.map).mode == Mode::Battle {
                    if room.slots.len() < 2 {
                        return self.error(id, "Cần ít nhất 2 người chơi (thêm bot nếu thiếu).");
                    }
                    let first = room.slots[0].team;
                    if room.slots.iter().all(|s| s.team == first) {
                        return self.error(id, "Mọi người đang cùng một đội: đổi đội cho ai đó.");
                    }
                }
                let specs: Vec<PlayerSpec> = room.slots.iter().map(|s| PlayerSpec { team: s.team, hero: s.hero }).collect();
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
                for (k, s) in room.slots.iter().enumerate() {
                    if let Some(c) = s.client {
                        send(&self.clients, c, &S2C::GameStart { you: k as u8, names: names.clone(), state: state.clone() });
                    }
                }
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
        let Hub { rooms, clients, .. } = self;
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
                for slot in &room.slots {
                    if let Some(c) = slot.client {
                        send(clients, c, &S2C::Snapshot { ack: slot.ack, state: st.clone() });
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

pub async fn run(mut rx: mpsc::UnboundedReceiver<HubMsg>, password: Option<String>, seed: u64) {
    let mut hub = Hub::new(password, seed);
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
        hub.handle(HubMsg::Connect { id, tx });
        hub.handle(HubMsg::Msg {
            id,
            msg: C2S::Hello { name: name.into(), password: password.into(), protocol: PROTOCOL },
        });
        Fake { id, rx }
    }

    fn say(hub: &mut Hub, f: &Fake, msg: C2S) {
        hub.handle(HubMsg::Msg { id: f.id, msg });
    }

    #[test]
    fn wrong_password_is_refused() {
        let mut hub = Hub::new(Some("team".into()), 1);
        let mut a = connect(&mut hub, 1, "An", "nope");
        assert!(matches!(a.drain().as_slice(), [S2C::Error { .. }]));
        say(&mut hub, &a, C2S::CreateRoom { name: "x".into() });
        assert!(hub.rooms.is_empty());
    }

    #[test]
    fn a_full_round_with_a_human_and_bots() {
        let mut hub = Hub::new(Some("team".into()), 1);
        let mut a = connect(&mut hub, 1, "An", "team");
        let mut b = connect(&mut hub, 2, "Bình", "team");
        say(&mut hub, &a, C2S::CreateRoom { name: "Tối thứ sáu".into() });
        let rid = hub.room_of(1).unwrap().id;
        say(&mut hub, &b, C2S::JoinRoom { room: rid });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &b, C2S::SetHero { hero: 3 });
        // Only the host may start.
        say(&mut hub, &b, C2S::Start);
        assert!(hub.room_of(1).unwrap().game.is_none());
        say(&mut hub, &a, C2S::Start);
        assert!(hub.room_of(1).unwrap().game.is_some());
        let start = a.drain().into_iter().find_map(|m| match m {
            S2C::GameStart { you, names, .. } => Some((you, names)),
            _ => None,
        });
        let (you, names) = start.expect("the host gets GameStart");
        assert_eq!(you, 0);
        assert_eq!(names.len(), 4);
        assert_eq!(names[..2], ["An".to_string(), "Bình".to_string()]);
        assert!(names[2].starts_with("Bot "));
        b.drain();

        // An walks right with its inputs acknowledged in order.
        let right = Input { dir: Some(bb_sim::Dir::Right), ..Input::default() }.to_byte();
        say(&mut hub, &a, C2S::Input { seq: 1, inputs: vec![right; 4] });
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
        let mut hub = Hub::new(None, 1);
        let mut a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::Start);
        assert!(hub.room_of(1).unwrap().game.is_none(), "a battle needs two players");
        let boss = maps::MAPS.iter().position(|m| m.mode == Mode::Boss).unwrap() as u8;
        say(&mut hub, &a, C2S::SetMap { map: boss });
        say(&mut hub, &a, C2S::Start);
        let game = hub.room_of(1).unwrap().game.as_ref().expect("the boss round started");
        assert_eq!(game.mode, Mode::Boss);
        assert!(!game.monsters.is_empty());
        assert!(a.drain().iter().any(|m| matches!(m, S2C::GameStart { .. })));
    }

    #[test]
    fn last_human_leaving_closes_the_room() {
        let mut hub = Hub::new(None, 1);
        let a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::LeaveRoom);
        assert!(hub.rooms.is_empty());
    }

    #[test]
    fn input_backlog_is_trimmed() {
        let mut hub = Hub::new(None, 1);
        let a = connect(&mut hub, 1, "An", "");
        say(&mut hub, &a, C2S::CreateRoom { name: String::new() });
        say(&mut hub, &a, C2S::AddBot);
        say(&mut hub, &a, C2S::Start);
        say(&mut hub, &a, C2S::Input { seq: 1, inputs: vec![0; 20] });
        let slot = &hub.room_of(1).unwrap().slots[0];
        assert_eq!(slot.queue.len(), INPUT_KEEP);
        assert_eq!(slot.queue.back().unwrap().0, 20);
    }
    /// A room of one player and a bot, past the countdown.
    fn playing(hub: &mut Hub) -> Fake {
        let a = connect(hub, 1, "An", "");
        say(hub, &a, C2S::CreateRoom { name: String::new() });
        say(hub, &a, C2S::AddBot);
        say(hub, &a, C2S::Start);
        while !matches!(hub.room_of(1).unwrap().game.as_ref().unwrap().phase, bb_sim::Phase::Playing) {
            hub.tick();
        }
        a
    }

    #[test]
    fn a_bomb_pressed_during_a_stall_is_still_placed() {
        let mut hub = Hub::new(None, 1);
        let a = playing(&mut hub);
        // half a second of input arrives at once, the bomb pressed early in it
        let mut inputs = vec![0; 30];
        inputs[3] = Input { bomb: true, ..Input::default() }.to_byte();
        say(&mut hub, &a, C2S::Input { seq: 1, inputs });
        for _ in 0..INPUT_KEEP {
            hub.tick();
        }
        let game = hub.room_of(1).unwrap().game.as_ref().unwrap();
        assert_eq!(game.bombs.iter().filter(|b| b.owner == 0).count(), 1);
    }

    #[test]
    fn a_player_not_heard_from_stops_walking() {
        let mut hub = Hub::new(None, 1);
        let a = playing(&mut hub);
        let right = Input { dir: Some(bb_sim::Dir::Right), ..Input::default() }.to_byte();
        say(&mut hub, &a, C2S::Input { seq: 1, inputs: vec![right] });
        for _ in 0..TICK_HZ {
            hub.tick();
        }
        let player = &hub.room_of(1).unwrap().game.as_ref().unwrap().players[0];
        assert_eq!(player.input, Input::default());
        assert!(!player.moving);
    }
}
