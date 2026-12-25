//! Messages between the browser client and the server. Both directions
//! travel as postcard-encoded binary WebSocket frames.

use bb_sim::State;
use serde::{Deserialize, Serialize};

pub const PROTOCOL: u16 = 7;
pub const MAX_NAME: usize = 16;
pub const MAX_ROOM_NAME: usize = 24;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum C2S {
    Hello { name: String, password: String, protocol: u16 },
    CreateRoom { name: String },
    JoinRoom { room: u32 },
    LeaveRoom,
    SetHero { hero: u8 },
    /// The look of the player's bombs.
    SetSkin { skin: u8 },
    SetTeam { team: u8 },
    /// Host only.
    SetMap { map: u8 },
    /// Host only.
    AddBot,
    /// Host only: removes a bot, or kicks a player.
    RemoveSlot { slot: u8 },
    /// Host only.
    Start,
    /// Inputs for consecutive ticks; `seq` numbers the first one. A new
    /// round starts again from 1.
    Input { seq: u32, inputs: Vec<u8> },
    Ping { t: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum S2C {
    Welcome { id: u64 },
    Error { msg: String },
    Rooms { rooms: Vec<RoomSummary> },
    Room { room: RoomView },
    LeftRoom,
    GameStart { you: u8, names: Vec<String>, state: State },
    /// `ack` is the last of this client's input sequence numbers applied
    /// in `state`.
    Snapshot { ack: u32, state: State },
    Pong { t: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomSummary {
    pub id: u32,
    pub name: String,
    pub players: u8,
    pub in_game: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomView {
    pub id: u32,
    pub name: String,
    pub host: u64,
    pub map: u8,
    pub in_game: bool,
    pub slots: Vec<SlotView>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SlotView {
    pub name: String,
    pub hero: u8,
    pub skin: u8,
    pub team: u8,
    /// 0 for a bot.
    pub client: u64,
}

pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    postcard::to_allocvec(msg).expect("postcard encoding of an in-memory message cannot fail")
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}
