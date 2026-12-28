//! Gift planes: now and then a cargo plane flies along a row or a column and
//! drops random power-ups by parachute on free cells near its path. Nobody is
//! aimed at, and never while an air raid is on.

use serde::{Deserialize, Serialize};

use crate::raid::Path;
use crate::{H, Item, State, TICK_HZ, Tile, W, idx, in_bounds, roll_item_with};

/// Ticks between the announcement and the plane reaching the board.
pub const GIFT_WARN: u16 = 120;
/// Ticks the plane takes to cross one cell: it is in less of a hurry than a bomber.
pub const GIFT_STEP: u16 = 6;
/// Ticks a gift hangs from its parachute before it lands.
pub const GIFT_FALL: u16 = 78;
/// Ticks the parachute takes to fold up on the floor.
pub const GIFT_FOLD: u16 = 24;
/// Ticks into a round before the first plane, and between planes.
pub const GIFT_FIRST: u32 = 25 * TICK_HZ;
const GIFT_GAP_MIN: u32 = 45 * TICK_HZ;
const GIFT_GAP_MAX: u32 = 60 * TICK_HZ;
/// Gifts one plane drops, at least and at most.
pub const GIFTS_MIN: u32 = 3;
pub const GIFTS_MAX: u32 = 5;
/// Cells to the side of its path a gift may drift.
const DRIFT: i32 = 2;
/// Cells past the edge at which the plane is out of sight.
pub const GIFT_EXIT: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gift {
    pub item: Item,
    /// The step of the path it leaves the plane at.
    pub k: u8,
    /// The cell it lands on.
    pub to: (u8, u8),
}

impl Gift {
    /// When (in `Airdrop::t`) it leaves the plane, and when it lands.
    pub fn drops(&self) -> u16 {
        GIFT_WARN + self.k as u16 * GIFT_STEP
    }

    pub fn lands(&self) -> u16 {
        self.drops() + GIFT_FALL
    }

    pub fn cell(&self) -> usize {
        idx(self.to.0 as i32, self.to.1 as i32)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Airdrop {
    pub path: Path,
    /// Ticks since it was announced.
    pub t: u16,
    pub gifts: Vec<Gift>,
}

impl Airdrop {
    /// Where the plane is along its path, in cells; negative before it
    /// reaches the board.
    pub fn plane(&self) -> f64 {
        (self.t as f64 - GIFT_WARN as f64) / GIFT_STEP as f64
    }

    /// What is on its way down to cell `c`, and the ticks until it is there.
    pub fn falling(&self, c: usize) -> Option<(Item, u16)> {
        self.gifts.iter().find(|g| g.cell() == c && (g.drops()..g.lands()).contains(&self.t)).map(|g| (g.item, g.lands() - self.t))
    }

    /// Whether it is over: the plane is gone and every parachute folded.
    fn done(&self) -> bool {
        self.t >= GIFT_WARN + (self.path.steps() + GIFT_EXIT) as u16 * GIFT_STEP && self.gifts.iter().all(|g| self.t >= g.lands() + GIFT_FOLD)
    }
}

/// Runs the airdrop under way, or sends the next plane when it is time.
pub(crate) fn update(st: &mut State) {
    if st.raid.is_some() {
        return;
    }
    if let Some(mut a) = st.airdrop.take() {
        a.t += 1;
        for g in a.gifts.iter().filter(|g| g.lands() == a.t) {
            // lost in a fire, or where something lies already
            let c = g.cell();
            if st.flames[c] == 0 && st.items[c].is_none() {
                st.items[c] = Some(g.item);
            }
        }
        st.airdrop = (!a.done()).then_some(a);
        return;
    }
    st.airdrop_in = st.airdrop_in.saturating_sub(1);
    if st.airdrop_in > 0 {
        return;
    }
    st.airdrop_in = GIFT_GAP_MIN + st.rand() % (GIFT_GAP_MAX - GIFT_GAP_MIN);
    let vertical = st.rand().is_multiple_of(2);
    let back = st.rand().is_multiple_of(2);
    let lines = if vertical { W } else { H };
    let line = (DRIFT + (st.rand() % (lines - 2 * DRIFT) as u32) as i32) as u8;
    let path = Path { vertical, line, back };
    let gifts = load(st, path);
    if !gifts.is_empty() {
        st.airdrop = Some(Airdrop { path, t: 0, gifts });
    }
}

/// The gifts of a plane on `path`: the path is cut into as many stretches, and
/// one lands beside each that has a free cell.
fn load(st: &mut State, path: Path) -> Vec<Gift> {
    let n = (GIFTS_MIN + st.rand() % (GIFTS_MAX - GIFTS_MIN + 1)) as i32;
    let mut gifts = Vec::new();
    for j in 0..n {
        let mut free = Vec::new();
        for k in j * path.steps() / n..(j + 1) * path.steps() / n {
            let (x, y) = path.cell(k);
            for s in -DRIFT..=DRIFT {
                let (x, y) = if path.vertical { (x + s, y) } else { (x, y + s) };
                if in_bounds(x, y) && st.tile(x, y) == Tile::Floor && st.bomb_at(x, y).is_none() && st.items[idx(x, y)].is_none() {
                    free.push((k as u8, (x as u8, y as u8)));
                }
            }
        }
        if free.is_empty() {
            continue;
        }
        let (k, to) = free[st.rand() as usize % free.len()];
        if let Some(item) = roll_item_with(st, 100) {
            gifts.push(Gift { item, k, to });
        }
    }
    gifts
}
