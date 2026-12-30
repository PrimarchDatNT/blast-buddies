//! Digging in: a hero goes down from the ground to the layer under it and digs
//! its own way there, through the rock, for a while. Being on another layer is
//! all there is to it: the ground's fire, bombs, monsters and heroes are not on
//! its layer, so they do not touch it, nor it them. A map with tunnels has them
//! on that layer, with what is in them; on the others it is empty.

use crate::{Layer, Player, State, TICK_HZ, land};

/// Ticks a hero stays under the ground, unless it comes up before.
pub const BURROW_TICKS: u16 = 4 * TICK_HZ as u16;
/// Times to dig in that a player can carry.
pub const MAX_DIGS: u8 = 2;

impl Player {
    /// Whether it is digging its way under the ground.
    pub fn burrowing(&self) -> bool {
        self.dug > 0
    }

    /// Whether it could dig itself in now: on the ground, or in a tunnel, from
    /// where it goes on into the rock.
    pub fn can_dig(&self) -> bool {
        self.digs > 0 && self.trapped == 0 && !self.burrowing() && !self.flying() && matches!(self.layer, Layer::Ground | Layer::Under)
    }
}

/// Player `i` pressed the key: down into the ground, or up out of it.
pub(crate) fn dig(st: &mut State, i: usize) {
    let p = &mut st.players[i];
    if p.burrowing() {
        surface(st, i);
    } else if p.can_dig() {
        p.digs -= 1;
        p.dug = BURROW_TICKS;
        p.layer = Layer::Under;
    }
}

/// One tick less under the ground for player `i`, and up after the last.
pub(crate) fn wear(st: &mut State, i: usize) {
    let p = &mut st.players[i];
    if p.burrowing() {
        p.dug -= 1;
        if p.dug == 0 {
            surface(st, i);
        }
    }
}

/// Player `i` comes up on the ground where it is, or beside what stands there.
fn surface(st: &mut State, i: usize) {
    let p = &mut st.players[i];
    p.dug = 0;
    p.layer = Layer::Ground;
    land(st, i);
}
