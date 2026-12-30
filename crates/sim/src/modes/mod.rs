//! What a mode decides on its own: who plays with whom, how many lives, how
//! long a round lasts, what crates hold, what happens each tick (the boss
//! mode's waves) and when a round is over. Everything else, the board, bombs,
//! fire and heroes, is the same in every mode. A new mode is a new `Rules`.

mod battle;
mod boss;
mod sandbox;

pub use boss::Waves;
pub use sandbox::RESTOCK;

use crate::{Item, Mode, State, maps};

pub trait Rules: Sync {
    /// Everyone on one team, against the monsters: no two sides needed.
    fn co_op(&self) -> bool;
    /// A mode for one player, offline only: no bots, and no room online.
    fn solo(&self) -> bool {
        false
    }
    /// Lives each player starts with.
    fn lives(&self) -> u8;
    /// Ticks a round lasts.
    fn round_ticks(&self) -> u32;
    /// Odds of each item from a broken crate.
    fn item_odds(&self) -> &'static [(Item, u32)];
    /// After the board is built and the players placed: the boss mode's first wave.
    fn setup(&self, st: &mut State, built: &maps::Built);
    /// Once a tick, just before the monsters move: waves, the boss landing.
    fn tick(&self, st: &mut State);
    /// The round's end once decided: Some(winning team), or Some(None) for nobody.
    fn outcome(&self, st: &State) -> Option<Option<u8>>;
    /// The offline "straight to the boss" start: no first wave.
    fn straight(&self, _st: &mut State) {}
    /// Whether air raids come.
    fn raids(&self) -> bool {
        true
    }
    /// Whether planes drop gifts.
    fn airdrops(&self) -> bool {
        true
    }
}

impl Mode {
    /// The rules this mode plays by.
    pub fn rules(self) -> &'static dyn Rules {
        match self {
            Mode::Battle => &battle::Battle,
            Mode::Boss => &boss::BossFight,
            Mode::Sandbox => &sandbox::Sandbox,
        }
    }
}
