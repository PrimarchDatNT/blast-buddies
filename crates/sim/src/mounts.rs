//! What a hero rides: a mount of some kind, with the fuel and the hits it has
//! left. Every kind flies over walls, crates and bombs (`State::solid_for`)
//! until its fuel runs out or it has taken its hits (`Player::hit`), and then
//! comes down (`land`). Kinds differ only in the numbers of their spec: a new
//! kind is a variant, its spec and the item that brings it.

use serde::{Deserialize, Serialize};

use crate::{Item, TICK_HZ};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MountKind {
    /// Two tanks on the hero's back.
    Jetpack,
    /// A small plane under the hero: faster, longer and tougher than the
    /// jetpack, and rarer.
    Plane,
}

/// What a kind of mount gives its rider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountSpec {
    /// Ticks a full tank lasts.
    pub fuel: u16,
    /// Hits it takes for its rider before it is lost.
    pub hits: u8,
    /// Speed levels it adds to its rider's own (`Player::pace`).
    pub speed: u8,
}

impl MountKind {
    pub const fn spec(self) -> &'static MountSpec {
        match self {
            MountKind::Jetpack => &MountSpec { fuel: 10 * TICK_HZ as u16, hits: 1, speed: 0 },
            MountKind::Plane => &MountSpec { fuel: 15 * TICK_HZ as u16, hits: 2, speed: 3 },
        }
    }

    /// The power-up that brings it.
    pub const fn item(self) -> Item {
        match self {
            MountKind::Jetpack => Item::Jetpack,
            MountKind::Plane => Item::Plane,
        }
    }
}

impl Item {
    /// The kind of mount this power-up brings, if it brings one.
    pub fn mount(self) -> Option<MountKind> {
        match self {
            Item::Jetpack => Some(MountKind::Jetpack),
            Item::Plane => Some(MountKind::Plane),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mount {
    pub kind: MountKind,
    /// Ticks of flight left; never 0 on a mount still ridden.
    pub fuel: u16,
    /// Hits it still takes; at 0 it comes down on the next tick.
    pub hits: u8,
}

impl Mount {
    /// A fresh one: a full tank and every hit still to take.
    pub const fn new(kind: MountKind) -> Mount {
        let s = kind.spec();
        Mount { kind, fuel: s.fuel, hits: s.hits }
    }
}
