//! A practice ground for one, to try things out: no bots, no monsters, no
//! planes overhead, and no end. Every power-up lies on the shelf (the map's
//! `i` cells) and is back once whoever took it steps off; the map's `X`
//! crates come back after a while, and so does a hero who was caught.

use super::Rules;
use crate::{BATTLE_ODDS, H, Item, Layer, ROUND_TICKS, State, TICK_HZ, Tile, W, idx, maps};

pub(super) struct Sandbox;

/// Ticks from one time the broken crates come back to the next.
pub const RESTOCK: u32 = 15 * TICK_HZ;
/// None comes back within this many cells of a hero, who would be boxed in.
const CLEAR: i32 = 2;

impl Rules for Sandbox {
    fn co_op(&self) -> bool {
        false
    }

    fn solo(&self) -> bool {
        true
    }

    /// One to show; `tick` keeps another in hand, so the hero always comes back.
    fn lives(&self) -> u8 {
        1
    }

    fn round_ticks(&self) -> u32 {
        ROUND_TICKS
    }

    fn item_odds(&self) -> &'static [(Item, u32)] {
        &BATTLE_ODDS
    }

    fn setup(&self, st: &mut State, _built: &maps::Built) {
        fill_shelf(st);
    }

    fn tick(&self, st: &mut State) {
        // the clock stands, past the "start!" card and far from the last seconds
        st.time_left = st.time_left.max(ROUND_TICKS / 2);
        for p in &mut st.players {
            p.lives = 2;
        }
        fill_shelf(st);
        if st.tick.is_multiple_of(RESTOCK) {
            restock(st);
        }
    }

    fn outcome(&self, _st: &State) -> Option<Option<u8>> {
        None
    }

    fn raids(&self) -> bool {
        false
    }

    fn airdrops(&self) -> bool {
        false
    }
}

/// The cells of the map marked `mark`, row by row.
fn marked(map: u8, mark: char) -> impl Iterator<Item = (i32, i32)> {
    let rows = &maps::get(map).rows;
    (0..H).flat_map(move |y| rows[y as usize].chars().zip(0..W).filter(move |&(ch, _)| ch == mark).map(move |(_, x)| (x, y)))
}

/// Whether nothing lies, burns or stands on the ground's cell (x, y).
fn bare(st: &State, x: i32, y: i32) -> bool {
    let c = idx(x, y);
    st.tiles[c] == Tile::Floor && st.flames[c] == 0 && st.bomb_on(Layer::Ground, x, y).is_none()
}

/// Lays each kind of power-up on its cell of the shelf, unless something is on
/// it: whoever steps off and on again takes another.
fn fill_shelf(st: &mut State) {
    for ((x, y), (item, _)) in marked(st.map, 'i').zip(BATTLE_ODDS.iter().cycle()) {
        if bare(st, x, y) && !(0..st.players.len()).any(|i| st.players[i].alive && st.player_tile(i) == (x, y)) {
            st.items[idx(x, y)] = Some(*item);
        }
    }
}

/// Puts the broken crates back, over whatever they had held.
fn restock(st: &mut State) {
    for (x, y) in marked(st.map, 'X') {
        let near = |i: usize| {
            let (px, py) = st.player_tile(i);
            (px - x).abs().max((py - y).abs()) <= CLEAR
        };
        if bare(st, x, y) && !(0..st.players.len()).any(near) {
            st.tiles[idx(x, y)] = Tile::Crate;
            st.items[idx(x, y)] = None;
        }
    }
}
