//! Messages between the browser client and the server. Both directions
//! travel as binary frames: postcard with the runs of zeros packed, over
//! the WebSocket or (inputs, snapshots, pings) a WebRTC data channel.

use bb_sim::State;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub const PROTOCOL: u16 = 18;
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
    /// Inputs for consecutive ticks of round `round`; `seq` numbers the
    /// first one. A new round starts again from 1.
    Input { round: u32, seq: u32, inputs: Vec<u8> },
    Ping { t: f64 },
    /// Asks for a data channel.
    Offer { sdp: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum S2C {
    Welcome { id: u64 },
    Error { msg: String },
    Rooms { rooms: Vec<RoomSummary> },
    Room { room: RoomView },
    LeftRoom,
    GameStart { you: u8, names: Vec<String>, state: State, round: u32 },
    /// `ack` is the last of this client's input sequence numbers applied
    /// in `state`. `round` tells a late packet of an earlier round apart.
    Snapshot { ack: u32, round: u32, state: State },
    Pong { t: f64 },
    Answer { sdp: String },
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

/// What a received frame may unpack to; far above any real message.
const MAX_UNPACKED: usize = 64 * 1024;

pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    pack(&postcard::to_allocvec(msg).expect("postcard encoding of an in-memory message cannot fail"))
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    postcard::from_bytes(&unpack(bytes)?).ok()
}

/// Writes each run of zeros as `0, count`, the count in 7-bit groups, low
/// first, the high bit set on all but the last (a run of a thousand zeros, an
/// empty layer of cells, takes three bytes). A snapshot is mostly zeros, and
/// packed it fits in one datagram: split in two, a loss would count twice.
fn pack(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut rest = raw;
    while let Some((&b, tail)) = rest.split_first() {
        out.push(b);
        rest = tail;
        if b == 0 {
            let more = rest.iter().take_while(|&&b| b == 0).count();
            rest = &rest[more..];
            let mut n = 1 + more;
            while n >= 0x80 {
                out.push(0x80 | (n & 0x7f) as u8);
                n >>= 7;
            }
            out.push(n as u8);
        }
    }
    out
}

/// The bytes of `pack`, or None if they are not its, or unpack too large.
fn unpack(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut bytes = bytes.iter();
    while let Some(&b) = bytes.next() {
        let mut n = 1;
        if b == 0 {
            n = 0;
            for shift in (0..).step_by(7).take(3) {
                let g = *bytes.next()?;
                n |= ((g & 0x7f) as usize) << shift;
                if g & 0x80 == 0 {
                    break;
                }
            }
        }
        if n == 0 || out.len() + n > MAX_UNPACKED {
            return None;
        }
        out.resize(out.len() + n, b);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Input, PlayerSpec, ai};

    /// What a game's state looks like on the wire, as a hash of one fixed boss
    /// round: a page and a server only understand each other when it is the
    /// same, so a change to it needs a new PROTOCOL (old pages then hear
    /// "tải lại trang" instead of getting stuck in the lobby). When this
    /// fails: if State or what it holds changed, raise PROTOCOL and put the
    /// new hash here; if only the boss map's own contents changed, the hash
    /// alone.
    #[test]
    fn the_state_on_the_wire_belongs_to_this_protocol() {
        let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: 0, hero: i, skin: 0 }).collect();
        let st = bb_sim::new_game(bb_sim::maps::first(bb_sim::Mode::Boss), 1, &specs);
        let bytes = postcard::to_allocvec(&st).unwrap();
        let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
        assert_eq!((PROTOCOL, hash), (18, 0xeee5_c884_8e3a_22d1));
    }

    #[test]
    fn a_long_run_of_zeros_packs_in_three_bytes() {
        // the empty layers of a game are runs of a thousand zeros and more
        assert_eq!(pack(&[0; 1035]).len(), 3);
        assert_eq!(unpack(&pack(&[0; 1035])), Some(vec![0; 1035]));
        assert_eq!(pack(&[0; 127]).len(), 2);
    }

    #[test]
    fn packing_round_trips() {
        let mut long_runs = vec![0; 1000];
        long_runs[300] = 7;
        for raw in [vec![], vec![1, 2, 3], vec![0], vec![0; 255], vec![0; 256], long_runs] {
            assert_eq!(unpack(&pack(&raw)), Some(raw.clone()), "{} bytes", raw.len());
        }
        assert!(pack(&[0; 345]).len() <= 4);
    }

    #[test]
    fn bad_packing_is_refused() {
        assert_eq!(unpack(&[1, 0]), None, "a run without its length");
        assert_eq!(unpack(&[0, 0]), None, "an empty run");
        assert_eq!(unpack(&[0, 0xff, 0x7f].repeat(5)), None, "unpacks past the cap");
        let whole = encode(&C2S::Ping { t: 1.0 });
        for cut in 0..whole.len() {
            assert!(decode::<C2S>(&whole[..cut]).is_none(), "truncated to {cut}");
        }
    }

    #[test]
    fn a_busy_snapshot_fits_one_datagram() {
        let mut largest = 0;
        // battle and boss maps: monsters take room too
        for map in 0..bb_sim::maps::MAPS.len() as u8 {
            let boss = bb_sim::maps::get(map).mode.rules().co_op();
            let specs: Vec<PlayerSpec> = (0..8).map(|i| PlayerSpec { team: if boss { 0 } else { i }, hero: i, skin: 0 }).collect();
            let mut st = bb_sim::new_game(map, 1, &specs);
            let mut brains: Vec<ai::Brain> = (0..8).map(ai::Brain::new).collect();
            for _ in 0..3600 {
                let inputs: Vec<Input> = brains.iter_mut().enumerate().map(|(i, b)| ai::think(&st, i, b)).collect();
                bb_sim::step(&mut st, &inputs);
                largest = largest.max(encode(&S2C::Snapshot { ack: 100_000, round: 100_000, state: st.clone() }).len());
                if st.is_over() {
                    break;
                }
            }
        }
        println!("largest snapshot: {largest} bytes");
        assert!(largest < 1100, "{largest} bytes");
    }
}
