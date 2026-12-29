//! All players together, three lives each, against a first wave of monsters
//! and then the boss of the map's theme, which lands once the wave is gone.
//! The round is won when the boss is beaten, and lost when nobody is left or
//! time runs out.

use super::Rules;
use crate::monsters::{self, Kind, WAVE_GAP};
use crate::{BOSS_LIVES, BOSS_ODDS, BOSS_ROUND_TICKS, Item, State, maps};

pub(super) struct BossFight;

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
        monsters::first_wave(st, &built.monsters);
    }

    fn tick(&self, st: &mut State) {
        if st.wave == 1 && st.monsters.is_empty() {
            st.wave = 2;
            st.wave_in = WAVE_GAP;
        }
        if st.wave_in > 0 {
            st.wave_in -= 1;
            if st.wave_in == 0 {
                let (lx, ly) = (st.lair.0 as i32, st.lair.1 as i32);
                monsters::spawn(st, Kind::Boss, lx, ly);
            }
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
