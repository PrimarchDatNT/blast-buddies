//! Air raids: now and then a plane flies along a row or a column and
//! carpet-bombs it. The cells it will hit are announced first; its fire goes
//! through walls, breaks crates and sets off the bombs it reaches.

use serde::{Deserialize, Serialize};

use crate::{FLAME_CENTER, FLAME_H, FLAME_LAVA, FLAME_TICKS, FLAME_V, H, State, TICK_HZ, Tile, W, idx, in_bounds, roll_item};

/// Ticks between the warning and the plane reaching the board.
pub const RAID_WARN: u16 = 150;
/// Ticks the plane takes to cross one cell.
pub const RAID_STEP: u16 = 4;
/// Ticks a dropped bomb falls before it goes off.
pub const RAID_FALL: u16 = 24;
/// Ticks into a round before the first raid, and between raids.
pub const RAID_FIRST: u32 = 40 * TICK_HZ;
const RAID_GAP_MIN: u32 = 30 * TICK_HZ;
const RAID_GAP_MAX: u32 = 45 * TICK_HZ;

/// The way a plane flies over the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Path {
    /// Along a column instead of a row.
    pub vertical: bool,
    /// The row or column it flies over.
    pub line: u8,
    /// Right to left, or bottom to top.
    pub back: bool,
}

impl Path {
    /// Cells along it.
    pub fn steps(&self) -> i32 {
        if self.vertical { H } else { W }
    }

    /// The cell `k` steps along it.
    pub fn cell(&self, k: i32) -> (i32, i32) {
        let i = if self.back { self.steps() - 1 - k } else { k };
        if self.vertical { (self.line as i32, i) } else { (i, self.line as i32) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raid {
    /// Flies along a column instead of a row.
    pub vertical: bool,
    /// The row or column it flies over.
    pub line: u8,
    /// Flies right to left, or bottom to top.
    pub back: bool,
    /// Ticks since it was announced.
    pub t: u16,
}

impl Raid {
    pub fn path(&self) -> Path {
        Path { vertical: self.vertical, line: self.line, back: self.back }
    }

    /// Cells along its path.
    pub fn steps(&self) -> i32 {
        self.path().steps()
    }

    /// The cell `k` steps along its path.
    pub fn cell(&self, k: i32) -> (i32, i32) {
        self.path().cell(k)
    }

    /// When (in `t`) the bomb dropped over step `k` goes off.
    pub fn lands(k: i32) -> u16 {
        RAID_WARN + k as u16 * RAID_STEP + RAID_FALL
    }

    /// Where the plane is along its path, in cells; negative before it
    /// reaches the board.
    pub fn plane(&self) -> f64 {
        (self.t as f64 - RAID_WARN as f64) / RAID_STEP as f64
    }

    /// Every cell it sets on fire: (x, y, step, flame shape). The whole
    /// path burns, and every other step also the cells either side.
    pub fn targets(&self) -> Vec<(i32, i32, i32, u8)> {
        let (along, across) = if self.vertical { (FLAME_V, FLAME_H) } else { (FLAME_H, FLAME_V) };
        let mut out = Vec::new();
        for k in 0..self.steps() {
            let (x, y) = self.cell(k);
            let bomb = k % 2 == 0;
            out.push((x, y, k, along | if bomb { FLAME_CENTER | across } else { 0 }));
            if bomb {
                let (dx, dy) = if self.vertical { (1, 0) } else { (0, 1) };
                for s in [-1, 1] {
                    if in_bounds(x + dx * s, y + dy * s) {
                        out.push((x + dx * s, y + dy * s, k, across));
                    }
                }
            }
        }
        out
    }

    /// Whether it is over: every bomb has gone off.
    fn done(&self) -> bool {
        self.t > Raid::lands(self.steps() - 1)
    }
}

/// Runs the raid under way, or starts the next one when it is time.
pub(crate) fn update(st: &mut State) {
    if let Some(mut r) = st.raid {
        r.t += 1;
        for (x, y, _, shape) in r.targets().into_iter().filter(|t| Raid::lands(t.2) == r.t) {
            burn(st, x, y, shape);
        }
        st.raid = if r.done() { None } else { Some(r) };
        return;
    }
    st.raid_in = st.raid_in.saturating_sub(1);
    // one plane at a time: it waits for the one with the gifts to be gone
    if st.raid_in > 0 || st.airdrop.is_some() {
        return;
    }
    // it flies over a player, who has the warning's time to get out of the way
    let targets: Vec<usize> = (0..st.players.len()).filter(|&i| st.players[i].alive).collect();
    st.raid_in = RAID_GAP_MIN + st.rand() % (RAID_GAP_MAX - RAID_GAP_MIN);
    if targets.is_empty() {
        return;
    }
    let who = targets[st.rand() as usize % targets.len()];
    let (tx, ty) = st.player_tile(who);
    let vertical = st.rand().is_multiple_of(2);
    let back = st.rand().is_multiple_of(2);
    st.raid = Some(Raid { vertical, line: if vertical { tx } else { ty } as u8, back, t: 0 });
}

/// Sets a cell on fire, walls or not: crates break and bombs go off.
fn burn(st: &mut State, x: i32, y: i32, shape: u8) {
    let c = idx(x, y);
    st.flames[c] = FLAME_TICKS;
    st.flame_shape[c] = st.flame_shape[c] & !FLAME_LAVA | shape;
    st.flame_foe[c] = false;
    if st.tiles[c] == Tile::Crate {
        st.tiles[c] = Tile::Floor;
        st.items[c] = roll_item(st);
    } else {
        st.items[c] = None;
    }
    for b in st.bombs.iter_mut().filter(|b| b.layer == crate::Layer::Ground && (b.tx as i32, b.ty as i32) == (x, y)) {
        b.fuse = b.fuse.min(1);
    }
}
