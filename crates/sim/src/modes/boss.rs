//! All players together, three lives each, against a first wave of monsters
//! and then the boss of the map's theme, which lands once the wave is gone.
//! The round is won when the boss is beaten, and lost when nobody is left or
//! time runs out.

use serde::{Deserialize, Serialize};

use super::Rules;
use crate::monsters::{self, Kind, WAVE_GAP};
use crate::{BOSS_LIVES, BOSS_ODDS, BOSS_ROUND_TICKS, Item, State, maps};

pub(super) struct BossFight;

/// Where a boss round is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waves {
    /// 1 while the first monsters are out, 2 once the boss is coming or here.
    pub wave: u8,
    /// Ticks until the boss lands; 0 when it is not on its way.
    pub wave_in: u16,
    /// Top-left cell of the 2×2 spot where the boss lands.
    pub lair: (u8, u8),
}

impl Rules for BossFight {
    fn co_op(&self) -> bool {
        true
    }

    fn lives(&self) -> u8 {
        BOSS_LIVES
    }

    fn round_ticks(&self) -> u32 {
        BOSS_ROUND_TICKS
    }

    fn item_odds(&self) -> &'static [(Item, u32)] {
        &BOSS_ODDS
    }

    fn setup(&self, st: &mut State, built: &maps::Built) {
        st.waves = Some(Waves { wave: 1, wave_in: 0, lair: (built.lair.0 as u8, built.lair.1 as u8) });
        monsters::first_wave(st, &built.monsters);
    }

    fn tick(&self, st: &mut State) {
        let Some(mut w) = st.waves else { return };
        if w.wave == 1 && st.monsters.is_empty() {
            w.wave = 2;
            w.wave_in = WAVE_GAP;
        }
        let lands = w.wave_in == 1;
        w.wave_in = w.wave_in.saturating_sub(1);
        st.waves = Some(w);
        if lands {
            monsters::spawn(st, Kind::Boss, w.lair.0 as i32, w.lair.1 as i32);
        }
    }

    fn outcome(&self, st: &State) -> Option<Option<u8>> {
        if !st.players.iter().any(|p| p.alive || p.respawn > 0) {
            Some(None)
        } else if monsters::boss_beaten(st) {
            Some(Some(0))
        } else if st.time_left == 0 {
            Some(None)
        } else {
            None
        }
    }

    fn straight(&self, st: &mut State) {
        st.monsters.clear();
    }
}
