//! Golden replays: rounds on every map played by bots to their end, with a
//! fingerprint of the game every few seconds, checked against
//! `golden/replays.txt`. A change that
//! is only meant to move code around must leave every fingerprint as it was.
//!
//!     cargo test -p bb-sim --release --test golden
//!     GOLDEN_BLESS=1 cargo test -p bb-sim --release --test golden   # rewrite the file
//!
//! Bless only on code whose behaviour is the reference.

use std::fmt::Write as _;
use std::path::PathBuf;

use bb_sim::ai::{Brain, think};
use bb_sim::{Input, Mode, PlayerSpec, State, maps, new_game, step};
use serde::Serialize;

const PLAYERS: usize = 4;
/// No round lasts longer: the boss mode's 5 minutes, the countdown and the
/// end card.
const CAP: u32 = 19_000;
const EVERY: u32 = 240;

/// What a round looks like from outside: everything that plays (not `mode` or
/// `theme`, which only name it).
#[derive(Serialize)]
struct Seen<'a> {
    tick: u32,
    rng: u64,
    phase: &'a bb_sim::Phase,
    time_left: u32,
    tiles: &'a [bb_sim::Tile],
    items: &'a [Option<bb_sim::Item>],
    flames: &'a [u8],
    flame_shape: &'a [u8],
    flame_foe: &'a [bool],
    bombs: &'a [bb_sim::Bomb],
    next_bomb: u32,
    players: &'a [bb_sim::Player],
    monsters: &'a [bb_sim::monsters::Monster],
    next_monster: u32,
    raid: &'a Option<bb_sim::Raid>,
    raid_in: u32,
    airdrop: &'a Option<bb_sim::airdrop::Airdrop>,
    airdrop_in: u32,
    waves: Option<&'a bb_sim::Waves>,
}

fn fingerprint(st: &State) -> u64 {
    let seen = Seen {
        tick: st.tick,
        rng: st.rng,
        phase: &st.phase,
        time_left: st.time_left,
        tiles: &st.tiles,
        items: &st.items,
        flames: &st.flames,
        flame_shape: &st.flame_shape,
        flame_foe: &st.flame_foe,
        bombs: &st.bombs,
        next_bomb: st.next_bomb,
        players: &st.players,
        monsters: &st.monsters,
        next_monster: st.next_monster,
        raid: &st.raid,
        raid_in: st.raid_in,
        airdrop: &st.airdrop,
        airdrop_in: st.airdrop_in,
        waves: st.waves(),
    };
    let bytes = postcard::to_allocvec(&seen).expect("a game serializes");
    // FNV-1a, 64 bits: the same on every machine and every Rust release
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The three rounds of a map: everyone on their own, two teams, and (on a
/// boss map) straight to the boss, as the offline menu's box does.
const SCENARIOS: [&str; 3] = ["each", "teams", "straight"];

fn play(map: u8, scenario: usize, out: &mut String) -> State {
    let seed = scenario as u64 + 1;
    let specs: Vec<PlayerSpec> =
        (0..PLAYERS).map(|i| PlayerSpec { team: if scenario == 1 { (i % 2) as u8 } else { i as u8 }, hero: i as u8, skin: 0 }).collect();
    let mut st = new_game(map, seed, &specs);
    if scenario == 2 {
        st.mode.rules().straight(&mut st);
    }
    let mut brains: Vec<Brain> = (0..PLAYERS).map(|i| Brain::new(seed ^ ((i as u64) << 20))).collect();
    for t in 1..=CAP {
        let inputs: Vec<Input> = brains.iter_mut().enumerate().map(|(i, b)| think(&st, i, b)).collect();
        step(&mut st, &inputs);
        let over = matches!(st.phase, bb_sim::Phase::Over { left: 0, .. });
        if t % EVERY == 0 || over || t == CAP {
            writeln!(out, "{map} {} {t} {:016x}", SCENARIOS[scenario], fingerprint(&st)).unwrap();
        }
        if over {
            break;
        }
    }
    st
}

fn golden_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/replays.txt")
}

#[test]
#[cfg_attr(debug_assertions, ignore = "slow in debug: cargo test -p bb-sim --release --test golden")]
fn replays_match_the_golden_file() {
    let mut now = String::new();
    for map in 0..maps::MAPS.len() as u8 {
        for scenario in 0..SCENARIOS.len() {
            play(map, scenario, &mut now);
        }
    }
    let path = golden_file();
    if std::env::var_os("GOLDEN_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let was = std::fs::read_to_string(&path).expect("tests/golden/replays.txt: run once with GOLDEN_BLESS=1");
    if let Some((a, b)) = was.lines().zip(now.lines()).find(|(a, b)| a != b) {
        panic!("the game plays otherwise: expected `{a}`, got `{b}` (map, scenario, tick, fingerprint)");
    }
    assert_eq!(was.lines().count(), now.lines().count(), "the golden file has another number of rounds: maps added or removed?");
}

#[test]
fn fingerprint_sees_a_change() {
    let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let mut st = new_game(maps::first(Mode::Battle), 1, &specs);
    let before = fingerprint(&st);
    st.players[0].x += 1;
    assert_ne!(fingerprint(&st), before);
}

/// Every golden round is played to its end, so that the end of a round (a
/// team winning, a draw, the boss beaten or the players losing) is checked too.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow in debug: cargo test -p bb-sim --release --test golden")]
fn golden_rounds_play_to_the_end() {
    for map in 0..maps::MAPS.len() as u8 {
        for (scenario, name) in SCENARIOS.iter().enumerate() {
            let mut lines = String::new();
            let st = play(map, scenario, &mut lines);
            assert!(matches!(st.phase, bb_sim::Phase::Over { left: 0, .. }), "map {map} {name} stops at tick {} in {:?}", st.tick, st.phase);
        }
    }
}
