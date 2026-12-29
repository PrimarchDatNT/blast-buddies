//! Everyone against everyone, or team against team: the last team standing
//! wins, and a round that runs out of time is a draw.

use super::Rules;
use crate::{BATTLE_ODDS, Item, ROUND_TICKS, State, maps};

pub(super) struct Battle;

impl Rules for Battle {
    fn co_op(&self) -> bool {
        false
    }

    fn lives(&self) -> u8 {
        1
    }

    fn round_ticks(&self) -> u32 {
        ROUND_TICKS
    }

    fn item_odds(&self) -> &'static [(Item, u32)] {
        &BATTLE_ODDS
    }

    fn setup(&self, _st: &mut State, _built: &maps::Built) {}

    fn tick(&self, _st: &mut State) {}

    fn outcome(&self, st: &State) -> Option<Option<u8>> {
        let mut teams = 0u32;
        for p in st.players.iter().filter(|p| p.alive) {
            teams |= 1 << p.team;
        }
        if teams.count_ones() <= 1 {
            Some(if teams == 0 { None } else { Some(teams.trailing_zeros() as u8) })
        } else if st.time_left == 0 {
            Some(None)
        } else {
            None
        }
    }
}
