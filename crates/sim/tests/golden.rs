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
use bb_sim::{Input, Layer, Mode, MountKind, PlayerSpec, State, maps, new_game, step};
use serde::Serialize;

const PLAYERS: usize = 4;
/// No round lasts longer: the boss mode's 5 minutes, the countdown and the
/// end card.
const CAP: u32 = 19_000;
const EVERY: u32 = 240;

/// What a round looks like from outside: everything that plays (not `mode` or
/// `theme`, which only name it). Heroes, bombs and monsters are listed field
/// by field and cells are the ground's only, so that what a later change adds
/// (a hero's layer, the cells of other layers) leaves old maps' lines alone;
/// `layered` holds what differs from the ground, and is empty on old maps.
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
    bombs: Vec<BombSeen<'a>>,
    next_bomb: u32,
    players: Vec<PlayerSeen<'a>>,
    monsters: Vec<MonsterSeen<'a>>,
    next_monster: u32,
    /// Left out while there are none, so that other maps keep their fingerprints.
    #[serde(skip_serializing_if = "no_webs")]
    webs: &'a [bb_sim::Web],
    raid: &'a Option<bb_sim::Raid>,
    raid_in: u32,
    airdrop: &'a Option<bb_sim::airdrop::Airdrop>,
    airdrop_in: u32,
    waves: Option<&'a bb_sim::Waves>,
    layered: Vec<u8>,
}

/// A hero's fields, but the buttons it held last tick (`held`, private): what
/// they do shows in the bombs.
#[derive(Serialize)]
struct PlayerSeen<'a> {
    team: u8,
    hero: u8,
    skin: u8,
    x: i32,
    y: i32,
    facing: &'a bb_sim::Dir,
    moving: bool,
    walk: &'a u16,
    alive: bool,
    trapped: &'a u16,
    invuln: &'a u16,
    frozen: &'a u16,
    thaw: &'a u16,
    #[serde(skip_serializing_if = "grounded")]
    webbed: u16,
    bombs: &'a u8,
    range: &'a u8,
    speed: &'a u8,
    needles: &'a u8,
    kick: bool,
    shield: &'a u8,
    glove: bool,
    remote: bool,
    blinks: &'a u8,
    /// The mount's fuel, left out while 0, so that the rounds played before
    /// there were mounts keep their fingerprints.
    #[serde(skip_serializing_if = "grounded")]
    wings: u16,
    /// What it rides and the hits that has left, left out on foot.
    #[serde(skip_serializing_if = "Option::is_none")]
    ride: Option<(MountKind, u8)>,
    /// Its digs, the ticks left of the one it is down for and whether it holds
    /// the key, left out while there is nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    burrow: Option<(u8, u16, bool)>,
    boost: &'a u16,
    slow: &'a u16,
    dizzy: &'a u16,
    lives: u8,
    respawn: &'a u16,
    home: (u8, u8),
    input: InputSeen<'a>,
}

/// The keys a hero holds; the one that digs is in `PlayerSeen::burrow`.
#[derive(Serialize)]
struct InputSeen<'a> {
    dir: &'a Option<bb_sim::Dir>,
    bomb: bool,
    needle: bool,
    blink: bool,
}

fn grounded(wings: &u16) -> bool {
    *wings == 0
}

fn no_webs(webs: &&[bb_sim::Web]) -> bool {
    webs.is_empty()
}

#[derive(Serialize)]
struct BombSeen<'a> {
    id: u32,
    owner: u8,
    tx: u8,
    ty: u8,
    fuse: u16,
    range: u8,
    pass: u8,
    slide: &'a Option<bb_sim::Dir>,
    off: i32,
    fly: u8,
    from: (u8, u8),
    remote: bool,
}

#[derive(Serialize)]
struct MonsterSeen<'a> {
    id: u32,
    kind: &'a bb_sim::Kind,
    x: i32,
    y: i32,
    facing: &'a bb_sim::Dir,
    moving: bool,
    walk: &'a u16,
    hp: u8,
    max_hp: u8,
    hurt: &'a u16,
    act: &'a bb_sim::Act,
    step_left: i32,
    timer: &'a u16,
    calls: u8,
}

/// Whatever is not on the ground: the layers a map has beyond it, heroes and
/// bombs on other layers, and the cells of other layers that are not empty.
fn off_the_ground(st: &State) -> Vec<u8> {
    let mut out = Vec::new();
    if st.levels != Layer::Ground.bit() {
        out.extend([b'l', st.levels]);
    }
    for (i, p) in st.players.iter().enumerate().filter(|(_, p)| p.layer != Layer::Ground) {
        out.extend([b'p', i as u8, p.layer.slot() as u8]);
    }
    for (i, b) in st.bombs.iter().enumerate().filter(|(_, b)| b.layer != Layer::Ground) {
        out.extend([b'b', i as u8, b.layer.slot() as u8]);
    }
    for c in bb_sim::CELLS..st.tiles.len() {
        let cell = (c as u16, st.tiles[c], st.items[c], st.flames[c], st.flame_shape[c], st.flame_foe[c]);
        if cell.1 != bb_sim::Tile::Floor || cell.2.is_some() || cell.3 > 0 || cell.4 > 0 || cell.5 {
            out.extend(postcard::to_allocvec(&cell).expect("a cell serializes"));
        }
    }
    out
}

fn fingerprint(st: &State) -> u64 {
    let ground = bb_sim::CELLS;
    let seen = Seen {
        tick: st.tick,
        rng: st.rng,
        phase: &st.phase,
        time_left: st.time_left,
        tiles: &st.tiles[..ground],
        items: &st.items[..ground],
        flames: &st.flames[..ground],
        flame_shape: &st.flame_shape[..ground],
        flame_foe: &st.flame_foe[..ground],
        bombs: st
            .bombs
            .iter()
            .map(|b| BombSeen {
                id: b.id,
                owner: b.owner,
                tx: b.tx,
                ty: b.ty,
                fuse: b.fuse,
                range: b.range,
                pass: b.pass,
                slide: &b.slide,
                off: b.off,
                fly: b.fly,
                from: b.from,
                remote: b.remote,
            })
            .collect(),
        next_bomb: st.next_bomb,
        players: st
            .players
            .iter()
            .map(|p| PlayerSeen {
                team: p.team,
                hero: p.hero,
                skin: p.skin,
                x: p.x,
                y: p.y,
                facing: &p.facing,
                moving: p.moving,
                walk: &p.walk,
                alive: p.alive,
                trapped: &p.trapped,
                invuln: &p.invuln,
                frozen: &p.frozen,
                thaw: &p.thaw,
                webbed: p.webbed,
                bombs: &p.bombs,
                range: &p.range,
                speed: &p.speed,
                needles: &p.needles,
                kick: p.kick,
                shield: &p.shield,
                glove: p.glove,
                remote: p.remote,
                blinks: &p.blinks,
                wings: p.fuel(),
                ride: p.mount.map(|m| (m.kind, m.hits)),
                burrow: (p.digs > 0 || p.dug > 0 || p.input.dig).then_some((p.digs, p.dug, p.input.dig)),
                boost: &p.boost,
                slow: &p.slow,
                dizzy: &p.dizzy,
                lives: p.lives,
                respawn: &p.respawn,
                home: p.home,
                input: InputSeen { dir: &p.input.dir, bomb: p.input.bomb, needle: p.input.needle, blink: p.input.blink },
            })
            .collect(),
        monsters: st
            .monsters
            .iter()
            .map(|m| MonsterSeen {
                id: m.id,
                kind: &m.kind,
                x: m.x,
                y: m.y,
                facing: &m.facing,
                moving: m.moving,
                walk: &m.walk,
                hp: m.hp,
                max_hp: m.max_hp,
                hurt: &m.hurt,
                act: &m.act,
                step_left: m.step_left,
                timer: &m.timer,
                calls: m.calls,
            })
            .collect(),
        next_monster: st.next_monster,
        webs: &st.webs,
        raid: &st.raid,
        raid_in: st.raid_in,
        airdrop: &st.airdrop,
        airdrop_in: st.airdrop_in,
        waves: st.waves(),
        layered: off_the_ground(st),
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

/// The maps with rounds to play: a sandbox's never ends.
fn played() -> impl Iterator<Item = u8> {
    (0..maps::MAPS.len() as u8).filter(|&m| maps::get(m).mode != Mode::Sandbox)
}

fn golden_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/replays.txt")
}

#[test]
#[cfg_attr(debug_assertions, ignore = "slow in debug: cargo test -p bb-sim --release --test golden")]
fn replays_match_the_golden_file() {
    let mut now = String::new();
    for map in played() {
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
    for map in played() {
        for (scenario, name) in SCENARIOS.iter().enumerate() {
            let mut lines = String::new();
            let st = play(map, scenario, &mut lines);
            assert!(matches!(st.phase, bb_sim::Phase::Over { left: 0, .. }), "map {map} {name} stops at tick {} in {:?}", st.tick, st.phase);
        }
    }
}

/// The fingerprint reads the ground's cells only: cells of other layers that
/// nobody uses (all empty) leave it as it was, so old maps keep their lines.
#[test]
fn extra_layers_of_cells_leave_the_fingerprint() {
    let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let st = new_game(maps::first(Mode::Battle), 1, &specs);
    let mut more = st.clone();
    let cells = bb_sim::CELLS;
    more.tiles.extend(vec![bb_sim::Tile::Floor; 3 * cells]);
    more.items.extend(vec![None; 3 * cells]);
    more.flames.extend(vec![0; 3 * cells]);
    more.flame_shape.extend(vec![0; 3 * cells]);
    more.flame_foe.extend(vec![false; 3 * cells]);
    assert_eq!(fingerprint(&more), fingerprint(&st));
}
