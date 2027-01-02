//! The spider's webs: traps it throws on the floor around the players. Whoever steps onto one
//! on foot is tied up for a while; a shield takes it instead, and is gone with the web. It
//! holds one player, then it is torn. Any fire burns it away, and left alone it falls apart by
//! itself.

use serde::{Deserialize, Serialize};

use crate::*;

/// Ticks a web holds a player.
pub const WEBBED_TICKS: u16 = 180;
/// Ticks a web is in the air, its cell marked, before it lies there and holds.
pub const WEB_FLY: u8 = 36;
/// Ticks it lies there.
pub const WEB_LIFE: u16 = 720;
/// Webs of one throw, and once the spider is down to a third.
const THROWN: usize = 4;
const ANGRY_THROWN: usize = 6;
/// At most so many at a time; with more than half of them about it throws no more.
pub(crate) const MAX_WEBS: usize = 12;
/// Centre distance at which a web gets hold of a player: well on it, not at its edge.
const WEB_REACH: i32 = 330;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Web {
    pub x: u8,
    pub y: u8,
    /// Ticks until it is down; 0 once it lies there.
    pub fly: u8,
    /// Ticks it has left there.
    pub left: u16,
}

impl Web {
    pub fn cell(&self) -> usize {
        idx(self.x as i32, self.y as i32)
    }
}

/// Boss `k` throws webs around the players, a step or two from them: never on one.
pub(crate) fn throw(st: &mut State, k: usize, targets: &[(i32, i32)]) {
    if targets.is_empty() {
        return;
    }
    let m = st.monsters[k].clone();
    let foot = m.cells();
    for n in 0..if m.angry() { ANGRY_THROWN } else { THROWN } {
        if st.webs.len() >= MAX_WEBS {
            break;
        }
        let (px, py) = targets[n % targets.len()];
        let free = |&(x, y): &(i32, i32)| {
            let taken = st.webs.iter().any(|w| (w.x as i32, w.y as i32) == (x, y)) || foot.contains(&(x, y)) || targets.contains(&(x, y));
            !taken && st.tile(x, y) == Tile::Floor && st.bomb_at(x, y).is_none()
        };
        let about = (-2..=2i32).flat_map(|dy| (-2..=2i32).map(move |dx| (dx, dy))).filter(|(dx, dy)| dx.abs() + dy.abs() <= 2);
        let spots: Vec<(i32, i32)> = about.map(|(dx, dy)| (px + dx, py + dy)).filter(free).collect();
        if spots.is_empty() {
            continue;
        }
        let (x, y) = spots[st.rand() as usize % spots.len()];
        st.webs.push(Web { x: x as u8, y: y as u8, fly: WEB_FLY, left: WEB_LIFE });
    }
}

/// A tick of the webs: they come down, hold whoever is on them, burn and wear off.
pub(crate) fn update(st: &mut State) {
    if st.webs.is_empty() {
        return;
    }
    let mut webs = std::mem::take(&mut st.webs);
    webs.retain_mut(|w| {
        if w.fly > 0 {
            w.fly -= 1;
            return true;
        }
        w.left = w.left.saturating_sub(1);
        if w.left == 0 || st.flames[w.cell()] > 0 {
            return false;
        }
        let (x, y) = (center(w.x as i32), center(w.y as i32));
        let on = |p: &Player| p.can_be_tied() && (p.x - x).abs() <= WEB_REACH && (p.y - y).abs() <= WEB_REACH;
        match st.players.iter_mut().find(|p| on(p)) {
            Some(p) => {
                p.tie();
                false
            }
            None => true,
        }
    });
    st.webs = webs;
}

impl Player {
    /// On foot on the ground, free, and not just hit.
    fn can_be_tied(&self) -> bool {
        self.alive && self.trapped == 0 && self.invuln == 0 && self.webbed == 0 && self.mount.is_none() && self.layer == Layer::Ground
    }

    /// A web has the player: it is tied up, unless its shield takes the web with it.
    fn tie(&mut self) {
        if self.shield > 0 {
            self.hit();
        } else {
            self.webbed = WEBBED_TICKS;
            self.moving = false;
        }
    }

    /// Held where it is, in ice or in a web: it cannot move or act.
    pub fn held_fast(&self) -> bool {
        self.frozen > 0 || self.webbed > 0
    }
}
