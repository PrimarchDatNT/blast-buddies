//! Monsters and the boss of the boss mode.
//!
//! They live in the same deterministic simulation as the players: integer
//! positions and the state's random generator. A monster walks from cell
//! centre to cell centre and picks its next direction when it arrives; the
//! boss covers 2×2 cells and stops on cell corners instead. Fire from the
//! players' bombs hurts them. Touching one traps a player in a bubble, and
//! a monster still touching a bubble after a moment pops it.
//!
//! A boss round starts with a wave of monsters; once they are all gone the
//! boss lands on its lair. The players win when it is beaten.

use serde::{Deserialize, Serialize};

use crate::ai::{SAFE, danger_map};
use crate::*;

/// Which boss a map has, and with it the move that is only its own. All of
/// them stomp and roar for help; the turtle and the crab also slide in their
/// shells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boss {
    /// Rains lava bombs.
    Turtle,
    /// Sends a wave of ice spikes.
    Crab,
    /// Pounces.
    Leopard,
    /// Digs in, follows a player underground and comes up under them.
    Mole,
    /// Calls lightning down the row and the column of every player, and throws
    /// webs about them that hold whoever steps in (`webs`).
    Spider,
    /// Blasts a jet of water along a lane, which washes bombs away.
    Hippo,
    /// Swims under the sand with its fin out, comes up under a player and whirls
    /// about as a sandstorm.
    Sandfin,
}

impl Boss {
    pub fn of(theme: u8) -> Boss {
        match maps::base(theme) {
            maps::MEADOW => Boss::Mole,
            // no boss map is a Christmas one yet: the crab carries ice, so it would fit
            maps::FROST | maps::CHRISTMAS => Boss::Crab,
            maps::WORKSHOP => Boss::Spider,
            maps::JUNGLE => Boss::Leopard,
            maps::LAKE => Boss::Hippo,
            maps::DESERT => Boss::Sandfin,
            _ => Boss::Turtle,
        }
    }

    /// Has a shell to spin and slide in.
    pub fn shell(self) -> bool {
        matches!(self, Boss::Turtle | Boss::Crab)
    }

    /// Lands on players and then sits there dazed or whirls about over them, so
    /// they get longer to get out of their bubble.
    pub fn sits(self) -> bool {
        matches!(self, Boss::Leopard | Boss::Mole | Boss::Sandfin)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// Wanders, mostly straight on.
    Slime,
    /// Walks toward players it can reach and keeps out of blasts.
    Shroom,
    /// Fast and erratic.
    Bee,
    /// Takes two hits; walks toward players.
    Beetle,
    /// The map's `Boss`: 2×2 cells, crushes crates, stomps, calls for help
    /// and has a move of its own.
    Boss,
    /// What is left of an angry sandfin's storm: fast, fire does not hurt it, and
    /// it blows over after `Monster::timer` ticks.
    Twister,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    Roam,
    /// Dropping in; ticks left. It cannot touch or be hurt yet.
    Land(u16),
    /// Crouching before a stomp, which sets `stomp_cells` on fire.
    Stomp(u16),
    /// The volcano rumbling before bombs rain down near the players.
    Erupt(u16),
    /// The crab's ice wave: it gathers itself, then spikes come out of
    /// `frost_cells` ring by ring. `t` counts up from the start; `range` is
    /// set then, so a wave never grows past what it warned of.
    Frost { t: u16, range: u8 },
    /// The leopard crouching, then in the air (the last LEAP_TICKS) toward
    /// `to`, the top-left cell it will land on; `left` more pounces follow.
    Pounce { t: u16, to: (u8, u8), left: u8 },
    /// The mole or the sandfin digging in where it stands; ticks left.
    Dig(u16),
    /// The digger under the ground, heading for the nearest player through
    /// anything; ticks left before it has to come up.
    Tunnel(u16),
    /// The digger coming up at `to`, the top-left cell it will stand on: it
    /// gets there in `t` ticks and catches whoever is there.
    Rise { t: u16, to: (u8, u8) },
    /// The spider's lightning: the rows and columns of the cells in `at`
    /// are marked, then struck at ZAP_CHARGE. `t` counts up from the start.
    Zap { t: u16, at: [Option<(u8, u8)>; 4] },
    /// The hippo filling its cheeks, then from SPRAY_CHARGE blasting water
    /// along `spray_cells` toward `dir`. `t` counts up from the start.
    Spray { t: u16, dir: Dir },
    /// The sandfin, just up, whirling as a sandstorm that fire does not hurt:
    /// faster and faster on the spot for STORM_SPIN ticks, then after the players.
    /// Ticks left; at 0 it goes on to the next cell corner and is dazed.
    Storm(u16),
    /// Spinning up in its shell before sliding along `facing`.
    Spin(u16),
    Slide,
    /// Dazed after sliding into a wall, its last pounce or its storm.
    Dazed(u16),
    /// Roaring for help; monsters appear around it at the end.
    Roar(u16),
    /// Ticks left before it disappears.
    Dying(u16),
    /// The spider, its pod up, spinning the webs it throws at the end; ticks left.
    Weave(u16),
}

pub const LAND_TICKS: u16 = 60;
pub const STOMP_TICKS: u16 = 54;
pub const ERUPT_TICKS: u16 = 48;
pub const SPIN_TICKS: u16 = 40;
pub const FROST_CHARGE: u16 = 48;
/// Ticks the ice wave takes to run one cell further.
pub const FROST_STEP: u16 = 6;
/// Ticks each spike stays up.
pub const SPIKE_TICKS: u16 = 12;
const FROST_RANGE: u8 = 6;
pub const CROUCH_TICKS: u16 = 40;
pub const LEAP_TICKS: u16 = 28;
/// Pounces in a row, and once the leopard is down to a third.
const POUNCES: u8 = 2;
const ANGRY_POUNCES: u8 = 3;
pub const DIG_TICKS: u16 = 36;
const TUNNEL_TICKS: u16 = 240;
const TUNNEL_SPEED: i32 = 44;
const ANGRY_TUNNEL_SPEED: i32 = 54;
pub const RISE_TICKS: u16 = 40;
pub const ZAP_CHARGE: u16 = 60;
/// Ticks the lightning shows after the strike.
pub const ZAP_SHOW: u16 = 18;
pub const WEAVE_TICKS: u16 = 48;
pub const SPRAY_CHARGE: u16 = 50;
pub const SPRAY_TICKS: u16 = 45;
pub const STORM_TICKS: u16 = 210;
/// Ticks a storm takes to get up to speed, in which it stays where it is.
pub const STORM_SPIN: u16 = 28;
/// How fast it goes after the players, all of whom can outrun it.
const STORM_SPEED: i32 = 46;
const ANGRY_STORM_SPEED: i32 = 54;
/// Twisters left of the storm of a sandfin down to a third.
const TWISTERS: usize = 2;
pub const TWISTER_LIFE: u16 = 420;
pub const ROAR_TICKS: u16 = 60;
pub const DYING_TICKS: u16 = 36;
pub const BOSS_DYING_TICKS: u16 = 150;
pub const DAZED_TICKS: u16 = 100;
/// Ticks between clearing the first monsters and the boss landing.
pub const WAVE_GAP: u16 = 150;
const HURT_TICKS: u16 = 45;
pub const BOSS_HURT_TICKS: u16 = 36;
/// Ticks between the boss's attacks, and once it is down to a third.
const ATTACK_GAP: u16 = 210;
const ANGRY_ATTACK_GAP: u16 = 140;
const SLIDE_SPEED: i32 = 150;
/// How long the lava burns that the tortoise leaves where it has slid.
pub const LAVA_TICKS: u8 = 120;
const STOMP_RANGE: i32 = 3;
const RAIN_FUSE: u16 = 110;
const RAIN_RANGE: u8 = 2;
const MAX_RAIN: usize = 8;
/// Centre distance at which a monster touches a player.
const TOUCH_SMALL: i32 = 600;
const TOUCH_BOSS: i32 = TILE + 100;
/// A bubble a monster touches pops once it has held its player this long.
const POP_AFTER: u16 = 75;
const MAX_MONSTERS: usize = 14;
/// Steps within which chasers notice a player.
const CHASE_STEPS: u32 = 9;
/// Chance in percent that a monster leaves an item behind.
const DROP_CHANCE: u32 = 30;

/// Kinds of the first wave, in order of the shuffled start cells.
const FIRST_WAVE: [Kind; 12] = [
    Kind::Slime,
    Kind::Slime,
    Kind::Bee,
    Kind::Shroom,
    Kind::Slime,
    Kind::Beetle,
    Kind::Bee,
    Kind::Shroom,
    Kind::Slime,
    Kind::Beetle,
    Kind::Bee,
    Kind::Shroom,
];
const HELPERS: [Kind; 4] = [Kind::Slime, Kind::Bee, Kind::Shroom, Kind::Beetle];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Monster {
    pub id: u32,
    pub kind: Kind,
    /// Centre in world units. At rest that is a cell centre, or a cell
    /// corner for the boss.
    pub x: i32,
    pub y: i32,
    pub facing: Dir,
    pub moving: bool,
    pub walk: u16,
    pub hp: u8,
    pub max_hp: u8,
    /// Ticks left of flashing after a hit, while fire cannot hurt it.
    pub hurt: u16,
    pub act: Act,
    /// Units left to the next stopping point along `facing`.
    pub step_left: i32,
    /// Boss: ticks until its next attack.
    pub timer: u16,
    /// Boss: how many times it has called for help.
    pub calls: u8,
}

impl Monster {
    pub fn big(&self) -> bool {
        self.kind == Kind::Boss
    }

    /// Not dying.
    pub fn alive(&self) -> bool {
        !matches!(self.act, Act::Dying(_))
    }

    /// Whether it touches players and can be hurt.
    pub fn solid(&self) -> bool {
        !matches!(self.act, Act::Dying(_) | Act::Land(_)) && !self.airborne() && !self.underground()
    }

    /// In the middle of a pounce.
    pub fn airborne(&self) -> bool {
        matches!(self.act, Act::Pounce { t, .. } if t <= LEAP_TICKS)
    }

    /// A digger between digging in and coming up.
    pub fn underground(&self) -> bool {
        matches!(self.act, Act::Tunnel(_) | Act::Rise { .. })
    }

    /// Fire can hurt it.
    pub fn hurtable(&self) -> bool {
        self.kind != Kind::Twister && !matches!(self.act, Act::Storm(_))
    }

    fn touches(&self, p: &Player) -> bool {
        if p.layer != Layer::Ground {
            return false;
        }
        let reach = if self.big() { TOUCH_BOSS } else { TOUCH_SMALL };
        (p.x - self.x).abs() < reach && (p.y - self.y).abs() < reach
    }

    /// Down to a third of its health.
    pub fn angry(&self) -> bool {
        self.hp as u32 * 3 <= self.max_hp as u32
    }

    /// Cells it covers: the cell of its centre, or for the boss 2×2 cells
    /// at rest and 2×3 while moving.
    pub fn cells(&self) -> Vec<(i32, i32)> {
        if !self.big() {
            return vec![(tile_of(self.x), tile_of(self.y))];
        }
        let (x0, x1) = (tile_of(self.x - TILE + 1), tile_of(self.x + TILE - 1));
        let (y0, y1) = (tile_of(self.y - TILE + 1), tile_of(self.y + TILE - 1));
        let mut out = Vec::with_capacity(6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                if in_bounds(x, y) {
                    out.push((x, y));
                }
            }
        }
        out
    }

    /// The boss's top-left cell when at rest.
    pub fn anchor(&self) -> (i32, i32) {
        (self.x.div_euclid(TILE) - 1, self.y.div_euclid(TILE) - 1)
    }

    fn speed(&self) -> i32 {
        match self.kind {
            Kind::Slime => 24,
            Kind::Shroom => 32,
            Kind::Bee => 52,
            Kind::Beetle => 28,
            Kind::Twister => 40,
            Kind::Boss if self.act == Act::Slide => SLIDE_SPEED,
            Kind::Boss if matches!(self.act, Act::Storm(_)) => if self.angry() { ANGRY_STORM_SPEED } else { STORM_SPEED },
            Kind::Boss if self.angry() => 30,
            Kind::Boss => 22,
        }
    }
}

/// The boss's health for a round with `players` players. Much more than 6 for each, and eight
/// of them run out of the round's 5 minutes.
pub fn boss_hp(players: usize) -> u8 {
    (10 + 6 * players) as u8
}

fn opposite(d: Dir) -> Dir {
    match d {
        Dir::Up => Dir::Down,
        Dir::Down => Dir::Up,
        Dir::Left => Dir::Right,
        Dir::Right => Dir::Left,
    }
}

/// Adds a monster on cell (tx, ty), or the boss with its top-left cell
/// there.
pub(crate) fn spawn(st: &mut State, kind: Kind, tx: i32, ty: i32) {
    let hp = match kind {
        Kind::Beetle => 2,
        Kind::Boss => boss_hp(st.players.len()),
        _ => 1,
    };
    let timer = if kind == Kind::Twister { TWISTER_LIFE } else { ATTACK_GAP };
    let (x, y) = if kind == Kind::Boss { ((tx + 1) * TILE, (ty + 1) * TILE) } else { (center(tx), center(ty)) };
    let act = if kind == Kind::Boss { Act::Land(LAND_TICKS) } else { Act::Roam };
    st.monsters.push(Monster {
        id: st.next_monster,
        kind,
        x,
        y,
        facing: Dir::Down,
        moving: false,
        walk: 0,
        hp,
        max_hp: hp,
        hurt: 0,
        act,
        step_left: 0,
        timer,
        calls: 0,
    });
    st.next_monster = st.next_monster.wrapping_add(1);
}

/// Puts the first monsters on some of the map's start cells.
pub(crate) fn first_wave(st: &mut State, starts: &[(i32, i32)]) {
    let mut cells = starts.to_vec();
    for i in (1..cells.len()).rev() {
        let j = st.rand() as usize % (i + 1);
        cells.swap(i, j);
    }
    let n = (3 + 2 * st.players.len()).min(cells.len());
    for (k, &(x, y)) in cells.iter().take(n).enumerate() {
        spawn(st, FIRST_WAVE[k % FIRST_WAVE.len()], x, y);
    }
}

pub(crate) fn boss_beaten(st: &State) -> bool {
    st.waves.is_some_and(|w| w.wave == 2 && w.wave_in == 0) && !st.monsters.iter().any(|m| m.kind == Kind::Boss)
}

/// Whether the boss fits with its top-left cell at (ax, ay). Crates do
/// not stop it; it crushes them.
fn boss_fits(st: &State, ax: i32, ay: i32) -> bool {
    [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|&(i, j)| st.tile(ax + i, ay + j) != Tile::Wall)
}

/// Whether monster `m`, at rest, can step toward `d`; with `danger`, only
/// into cells outside every blast.
fn open(st: &State, m: &Monster, d: Dir, danger: Option<&[u16]>) -> bool {
    let (dx, dy) = d.delta();
    if m.big() {
        let (ax, ay) = m.anchor();
        return boss_fits(st, ax + dx, ay + dy);
    }
    let (tx, ty) = (tile_of(m.x) + dx, tile_of(m.y) + dy);
    st.tile(tx, ty) == Tile::Floor && st.bomb_at(tx, ty).is_none() && danger.is_none_or(|dm| dm[idx(tx, ty)] == SAFE)
}

/// Breaks the crates on the given cells, which may leave items.
fn crush(st: &mut State, cells: &[(i32, i32)]) {
    for &(x, y) in cells {
        if st.tile(x, y) == Tile::Crate {
            let c = idx(x, y);
            st.tiles[c] = Tile::Floor;
            st.items[c] = roll_item(st);
        }
    }
}

/// The tortoise sliding `d` leaves the two cells behind it under lava. What lies there stays.
fn spill(st: &mut State, (ax, ay): (i32, i32), d: Dir) {
    let cells = match d {
        Dir::Right => [(ax, ay), (ax, ay + 1)],
        Dir::Left => [(ax + 1, ay), (ax + 1, ay + 1)],
        Dir::Down => [(ax, ay), (ax + 1, ay)],
        Dir::Up => [(ax, ay + 1), (ax + 1, ay + 1)],
    };
    for (x, y) in cells {
        let c = idx(x, y);
        st.flames[c] = LAVA_TICKS;
        st.flame_shape[c] = FLAME_LAVA;
        st.flame_foe[c] = true;
    }
}

/// Moves the monsters and runs the boss's attacks (the boss mode brings them
/// in: `modes::boss`).
pub(crate) fn act(st: &mut State) {
    if st.monsters.is_empty() {
        return;
    }
    let danger = danger_map(st, None);
    let targets: Vec<(i32, i32)> =
        st.players.iter().filter(|p| p.alive && p.trapped == 0 && p.layer == Layer::Ground).map(|p| (tile_of(p.x), tile_of(p.y))).collect();
    for k in 0..st.monsters.len() {
        update(st, k, &danger, &targets);
    }
}

/// Back to walking, with the next attack a while off.
fn calm(m: &mut Monster) {
    m.act = Act::Roam;
    m.timer = if m.angry() { ANGRY_ATTACK_GAP } else { ATTACK_GAP };
}

fn update(st: &mut State, k: usize, danger: &[u16], targets: &[(i32, i32)]) {
    let m = &mut st.monsters[k];
    m.moving = false;
    match m.act {
        Act::Dying(_) => return,
        Act::Land(t) => {
            if t > 1 {
                m.act = Act::Land(t - 1);
            } else {
                calm(m);
                let cells = m.cells();
                crush(st, &cells);
            }
            return;
        }
        Act::Stomp(t) => {
            if t > 1 {
                m.act = Act::Stomp(t - 1);
            } else {
                calm(m);
                stomp(st, k);
            }
            return;
        }
        Act::Erupt(t) => {
            if t > 1 {
                m.act = Act::Erupt(t - 1);
            } else {
                calm(m);
                rain(st, k, targets);
            }
            return;
        }
        Act::Frost { t, range } => {
            m.act = Act::Frost { t: t + 1, range };
            frost(st, k, t + 1, range);
            return;
        }
        Act::Dig(t) => {
            m.act = if t > 1 { Act::Dig(t - 1) } else { Act::Tunnel(TUNNEL_TICKS) };
            return;
        }
        Act::Tunnel(t) => {
            tunnel(st, k, t, targets);
            return;
        }
        Act::Rise { t, to } => {
            m.x += ((to.0 as i32 + 1) * TILE - m.x) / t as i32;
            m.y += ((to.1 as i32 + 1) * TILE - m.y) / t as i32;
            if t > 1 {
                m.act = Act::Rise { t: t - 1, to };
            } else {
                m.act = if Boss::of(st.theme) == Boss::Sandfin { Act::Storm(STORM_TICKS) } else { Act::Dazed(DAZED_TICKS) };
                let cells = m.cells();
                crush(st, &cells);
            }
            return;
        }
        Act::Zap { t, at } => {
            m.act = Act::Zap { t: t + 1, at };
            if t + 1 == ZAP_CHARGE {
                zap(st, k);
            } else if t + 1 >= ZAP_CHARGE + ZAP_SHOW {
                calm(m);
            }
            return;
        }
        Act::Weave(t) => {
            if t > 1 {
                m.act = Act::Weave(t - 1);
            } else {
                calm(m);
                webs::throw(st, k, targets);
            }
            return;
        }
        Act::Spray { t, dir } => {
            m.act = Act::Spray { t: t + 1, dir };
            if t + 1 >= SPRAY_CHARGE + SPRAY_TICKS {
                calm(m);
            } else if t + 1 >= SPRAY_CHARGE {
                spray(st, k, t + 1 == SPRAY_CHARGE);
            }
            return;
        }
        Act::Storm(t) => {
            m.act = Act::Storm(t.saturating_sub(1));
            if t > STORM_TICKS - STORM_SPIN {
                return;
            }
        }
        Act::Pounce { t, to, left } => {
            if t <= LEAP_TICKS {
                // integer steps that end exactly on the target
                m.x += ((to.0 as i32 + 1) * TILE - m.x) / t as i32;
                m.y += ((to.1 as i32 + 1) * TILE - m.y) / t as i32;
            }
            if t > 1 {
                m.act = Act::Pounce { t: t - 1, to, left };
                return;
            }
            let cells = m.cells();
            crush(st, &cells);
            // whoever it touches is caught this very tick: go for someone else
            let m = &st.monsters[k];
            let free = st.players.iter().filter(|p| p.alive && p.trapped == 0 && p.layer == Layer::Ground && !m.touches(p));
            let others: Vec<(i32, i32)> = free.map(|p| (tile_of(p.x), tile_of(p.y))).collect();
            if left == 0 || !pounce(st, k, &others, left - 1) {
                st.monsters[k].act = Act::Dazed(DAZED_TICKS);
            }
            return;
        }
        Act::Roar(t) => {
            if t > 1 {
                m.act = Act::Roar(t - 1);
            } else {
                calm(m);
                summon(st, k);
            }
            return;
        }
        Act::Spin(t) => {
            m.act = if t > 1 { Act::Spin(t - 1) } else { Act::Slide };
            return;
        }
        Act::Dazed(t) => {
            if t > 1 {
                m.act = Act::Dazed(t - 1);
            } else {
                calm(m);
            }
            return;
        }
        Act::Roam => m.timer = m.timer.saturating_sub(1),
        Act::Slide => {}
    }
    if st.monsters[k].kind == Kind::Twister && st.monsters[k].timer == 0 {
        st.monsters[k].act = Act::Dying(DYING_TICKS);
        return;
    }

    if st.monsters[k].step_left == 0 && st.monsters[k].act == Act::Storm(0) {
        st.monsters[k].act = Act::Dazed(DAZED_TICKS);
        if st.monsters[k].angry() {
            twisters(st, k);
        }
        return;
    }
    if st.monsters[k].step_left == 0 {
        let m = &st.monsters[k];
        if m.kind == Kind::Boss && m.act == Act::Roam && m.timer == 0 {
            start_attack(st, k, targets);
            if st.monsters[k].act != Act::Roam {
                return;
            }
        }
        let m = &st.monsters[k];
        let dir = if m.act == Act::Slide {
            if !open(st, m, m.facing, None) {
                st.monsters[k].act = Act::Dazed(DAZED_TICKS);
                return;
            }
            Some(m.facing)
        } else {
            choose(st, k, danger, targets)
        };
        if let Some(d) = dir {
            let m = &mut st.monsters[k];
            m.facing = d;
            m.step_left = TILE;
            if m.big() {
                let ((ax, ay), slides) = (m.anchor(), m.act == Act::Slide);
                let (dx, dy) = d.delta();
                let (nx, ny) = (ax + dx, ay + dy);
                if slides && Boss::of(st.theme) == Boss::Turtle {
                    spill(st, (ax, ay), d);
                }
                crush(st, &[(nx, ny), (nx + 1, ny), (nx, ny + 1), (nx + 1, ny + 1)]);
            }
        }
    } else if !st.monsters[k].big() && st.monsters[k].step_left > HALF {
        // a bomb dropped in its way turns it round
        let m = &st.monsters[k];
        let (dx, dy) = m.facing.delta();
        let (tx, ty) = (tile_of(m.x + dx * m.step_left), tile_of(m.y + dy * m.step_left));
        if st.tile(tx, ty) != Tile::Floor || st.bomb_at(tx, ty).is_some() {
            let m = &mut st.monsters[k];
            m.facing = opposite(m.facing);
            m.step_left = TILE - m.step_left;
        }
    }

    let m = &mut st.monsters[k];
    if m.step_left > 0 {
        let s = m.speed().min(m.step_left);
        let (dx, dy) = m.facing.delta();
        m.x += dx * s;
        m.y += dy * s;
        m.step_left -= s;
        m.moving = true;
        m.walk = m.walk.wrapping_add(1);
    }
}

/// The next step of a monster at rest.
fn choose(st: &mut State, k: usize, danger: &[u16], targets: &[(i32, i32)]) -> Option<Dir> {
    let m = st.monsters[k].clone();
    match m.kind {
        Kind::Slime => wander(st, &m, None, 70),
        Kind::Bee => wander(st, &m, None, 35),
        Kind::Shroom | Kind::Beetle => chase(st, &m, danger, targets).or_else(|| wander(st, &m, Some(danger), 60)),
        Kind::Boss => hunt(st, &m, targets).or_else(|| wander(st, &m, None, 50)),
        Kind::Twister => {
            let chasing = st.rand() % 100 < 45;
            chasing.then(|| chase(st, &m, danger, targets)).flatten().or_else(|| wander(st, &m, None, 40))
        }
    }
}

/// A random open direction: straight on `straight` percent of the time,
/// and back only when nothing else is open.
fn wander(st: &mut State, m: &Monster, danger: Option<&[u16]>, straight: u32) -> Option<Dir> {
    let opts: Vec<Dir> = Dir::ALL.into_iter().filter(|&d| open(st, m, d, danger)).collect();
    if opts.is_empty() {
        return None;
    }
    if opts.contains(&m.facing) && st.rand() % 100 < straight {
        return Some(m.facing);
    }
    let ahead: Vec<Dir> = opts.iter().copied().filter(|&d| d != opposite(m.facing)).collect();
    let pool = if ahead.is_empty() { &opts } else { &ahead };
    Some(pool[st.rand() as usize % pool.len()])
}

/// First step on the shortest safe path to a player within CHASE_STEPS.
fn chase(st: &State, m: &Monster, danger: &[u16], targets: &[(i32, i32)]) -> Option<Dir> {
    if targets.is_empty() {
        return None;
    }
    let start = (tile_of(m.x), tile_of(m.y));
    let mut dist = vec![u32::MAX; CELLS];
    let mut first: Vec<Option<Dir>> = vec![None; CELLS];
    let mut order = vec![start];
    dist[idx(start.0, start.1)] = 0;
    let mut k = 0;
    while k < order.len() {
        let (x, y) = order[k];
        k += 1;
        let here = idx(x, y);
        if dist[here] >= CHASE_STEPS {
            continue;
        }
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let (nx, ny) = (x + dx, y + dy);
            if st.tile(nx, ny) != Tile::Floor || st.bomb_at(nx, ny).is_some() {
                continue;
            }
            let n = idx(nx, ny);
            if dist[n] != u32::MAX || danger[n] != SAFE {
                continue;
            }
            dist[n] = dist[here] + 1;
            first[n] = if (x, y) == start { Some(d) } else { first[here] };
            if targets.contains(&(nx, ny)) {
                return first[n];
            }
            order.push((nx, ny));
        }
    }
    None
}

/// The boss's first step toward the nearest player it can reach.
fn hunt(st: &State, m: &Monster, targets: &[(i32, i32)]) -> Option<Dir> {
    let (aw, ah) = (W - 1, H - 1);
    let at = |x: i32, y: i32| (y * aw + x) as usize;
    let covers = |ax: i32, ay: i32| targets.iter().any(|&(tx, ty)| (ax..=ax + 1).contains(&tx) && (ay..=ay + 1).contains(&ty));
    let start = m.anchor();
    if targets.is_empty() || covers(start.0, start.1) || !(0..aw).contains(&start.0) || !(0..ah).contains(&start.1) {
        return None;
    }
    let mut seen = vec![false; (aw * ah) as usize];
    let mut first: Vec<Option<Dir>> = vec![None; (aw * ah) as usize];
    let mut order = vec![start];
    seen[at(start.0, start.1)] = true;
    let mut k = 0;
    while k < order.len() {
        let (x, y) = order[k];
        k += 1;
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let (nx, ny) = (x + dx, y + dy);
            if !(0..aw).contains(&nx) || !(0..ah).contains(&ny) || seen[at(nx, ny)] || !boss_fits(st, nx, ny) {
                continue;
            }
            seen[at(nx, ny)] = true;
            first[at(nx, ny)] = if (x, y) == start { Some(d) } else { first[at(x, y)] };
            if covers(nx, ny) {
                return first[at(nx, ny)];
            }
            order.push((nx, ny));
        }
    }
    None
}

/// A direction in which the boss, sliding from where it stands, would run
/// into a player.
fn lined_up(st: &State, m: &Monster, targets: &[(i32, i32)]) -> Option<Dir> {
    let (ax, ay) = m.anchor();
    for &(tx, ty) in targets {
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            for s in 1..=10 {
                let (x, y) = (ax + dx * s, ay + dy * s);
                if !boss_fits(st, x, y) {
                    break;
                }
                if (x..=x + 1).contains(&tx) && (y..=y + 1).contains(&ty) {
                    return Some(d);
                }
            }
        }
    }
    None
}

fn start_attack(st: &mut State, k: usize, targets: &[(i32, i32)]) {
    let m = st.monsters[k].clone();
    let (hp, max) = (m.hp as u32, m.max_hp as u32);
    let call = (m.calls == 0 && hp * 3 <= max * 2) || (m.calls == 1 && hp * 3 <= max);
    let near = stomp_cells(st, &m).iter().any(|&(c, _)| targets.iter().any(|&(x, y)| idx(x, y) == c));
    let boss = Boss::of(st.theme);
    let act = if call && st.monsters.len() + 2 < MAX_MONSTERS {
        Act::Roar(ROAR_TICKS)
    } else if let Some(d) = lined_up(st, &m, targets).filter(|_| boss.shell() && st.rand() % 100 < 55) {
        st.monsters[k].facing = d;
        Act::Spin(SPIN_TICKS)
    } else if st.rand() % 100 < if near { 75 } else { 25 } {
        Act::Stomp(STOMP_TICKS)
    } else {
        match boss {
            Boss::Turtle => Act::Erupt(ERUPT_TICKS),
            Boss::Crab => Act::Frost { t: 0, range: frost_range(&m) },
            Boss::Leopard => {
                let jumps = if m.angry() { ANGRY_POUNCES } else { POUNCES };
                if pounce(st, k, targets, jumps - 1) {
                    return;
                }
                Act::Stomp(STOMP_TICKS)
            }
            Boss::Mole | Boss::Sandfin if !targets.is_empty() => Act::Dig(DIG_TICKS),
            Boss::Spider if !targets.is_empty() && st.webs.len() <= webs::MAX_WEBS / 2 && st.rand().is_multiple_of(2) => Act::Weave(WEAVE_TICKS),
            Boss::Spider if !targets.is_empty() => {
                let mut cells = targets.to_vec();
                for i in (1..cells.len()).rev() {
                    let j = st.rand() as usize % (i + 1);
                    cells.swap(i, j);
                }
                let mut at = [None; 4];
                for (slot, &(x, y)) in at.iter_mut().zip(&cells) {
                    *slot = Some((x as u8, y as u8));
                }
                Act::Zap { t: 0, at }
            }
            Boss::Hippo if !targets.is_empty() => {
                let dir = aim(&m, targets);
                st.monsters[k].facing = dir;
                Act::Spray { t: 0, dir }
            }
            Boss::Mole | Boss::Spider | Boss::Hippo | Boss::Sandfin => Act::Stomp(STOMP_TICKS),
        }
    };
    st.monsters[k].act = act;
}

/// Starts a pounce on a player, mostly the nearest: the boss will land on
/// a 2×2 spot over them that has no wall. False when nobody has one.
fn pounce(st: &mut State, k: usize, targets: &[(i32, i32)], left: u8) -> bool {
    let (ax, ay) = st.monsters[k].anchor();
    let mut order = targets.to_vec();
    order.sort_by_key(|&(x, y)| (x - ax).abs() + (y - ay).abs());
    if order.len() > 1 && st.rand() % 100 < 30 {
        let j = 1 + st.rand() as usize % (order.len() - 1);
        order.swap(0, j);
    }
    for (px, py) in order {
        let fits: Vec<(i32, i32)> = [(px - 1, py - 1), (px, py - 1), (px - 1, py), (px, py)]
            .into_iter()
            .filter(|&(x, y)| boss_fits(st, x, y))
            .collect();
        if fits.is_empty() {
            continue;
        }
        let (x, y) = fits[st.rand() as usize % fits.len()];
        let m = &mut st.monsters[k];
        // it leaps facing left or right
        if x != ax {
            m.facing = if x < ax { Dir::Left } else { Dir::Right };
        } else if !matches!(m.facing, Dir::Left | Dir::Right) {
            m.facing = Dir::Left;
        }
        m.act = Act::Pounce { t: CROUCH_TICKS + LEAP_TICKS, to: (x as u8, y as u8), left };
        return true;
    }
    false
}

/// The top-left cell of the 2×2 spot without walls whose middle is nearest
/// to the point (x, y).
fn nearest_spot(st: &State, x: i32, y: i32) -> (i32, i32) {
    let mut best = (i64::MAX, (0, 0));
    for ay in 0..H - 1 {
        for ax in 0..W - 1 {
            if !boss_fits(st, ax, ay) {
                continue;
            }
            let (dx, dy) = (((ax + 1) * TILE - x) as i64, ((ay + 1) * TILE - y) as i64);
            let d = dx * dx + dy * dy;
            if d < best.0 {
                best = (d, (ax, ay));
            }
        }
    }
    best.1
}

/// A digger under the ground heads straight for the nearest player, and
/// comes up when it is under them or out of time.
fn tunnel(st: &mut State, k: usize, t: u16, targets: &[(i32, i32)]) {
    let m = &st.monsters[k];
    let goal = targets
        .iter()
        .map(|&(tx, ty)| (center(tx), center(ty)))
        .min_by_key(|&(gx, gy)| (gx - m.x).abs() + (gy - m.y).abs());
    let speed = if m.angry() { ANGRY_TUNNEL_SPEED } else { TUNNEL_SPEED };
    let m = &mut st.monsters[k];
    let mut there = goal.is_none();
    if let Some((gx, gy)) = goal {
        let (dx, dy) = (gx - m.x, gy - m.y);
        let far = dx.abs().max(dy.abs());
        if far <= speed {
            (m.x, m.y) = (gx, gy);
            there = true;
        } else {
            m.x += dx * speed / far;
            m.y += dy * speed / far;
        }
        m.facing = if dx.abs() > dy.abs() {
            if dx < 0 { Dir::Left } else { Dir::Right }
        } else if dy < 0 {
            Dir::Up
        } else {
            Dir::Down
        };
        m.moving = true;
        m.walk = m.walk.wrapping_add(1);
    }
    if there || t <= 1 {
        let (x, y) = (m.x, m.y);
        let (ax, ay) = nearest_spot(st, x, y);
        st.monsters[k].act = Act::Rise { t: RISE_TICKS, to: (ax as u8, ay as u8) };
    } else {
        st.monsters[k].act = Act::Tunnel(t - 1);
    }
}

/// The cells from (x, y) on along (dx, dy) up to the first wall, as the
/// first and the last; None when (x, y) is a wall.
fn run(st: &State, (x, y): (i32, i32), (dx, dy): (i32, i32)) -> Option<((i32, i32), (i32, i32))> {
    if st.tile(x, y) == Tile::Wall {
        return None;
    }
    let mut r = 0;
    while st.tile(x + dx * (r + 1), y + dy * (r + 1)) != Tile::Wall {
        r += 1;
    }
    Some(((x, y), (x + dx * r, y + dy * r)))
}

/// The cells of a run, first to last.
fn run_cells(((x0, y0), (x1, y1)): ((i32, i32), (i32, i32))) -> impl Iterator<Item = usize> {
    let n = (x1 - x0).abs().max((y1 - y0).abs());
    let (dx, dy) = ((x1 - x0).signum(), (y1 - y0).signum());
    (0..=n).map(move |r| idx(x0 + dx * r, y0 + dy * r))
}

/// Where the spider's lightning runs: the row and the column of each marked
/// cell out to the walls, as their first and last cells, rows first. Crates
/// do not stop it.
pub fn zap_lanes(st: &State, m: &Monster) -> Vec<((i32, i32), (i32, i32))> {
    let Act::Zap { at, .. } = m.act else { return Vec::new() };
    let mut out = Vec::new();
    for (x, y) in at.into_iter().flatten() {
        let (x, y) = (x as i32, y as i32);
        for (dx, dy) in [(1, 0), (0, 1)] {
            let (Some((_, a)), Some((_, b))) = (run(st, (x, y), (-dx, -dy)), run(st, (x, y), (dx, dy))) else { continue };
            out.push((a, b));
        }
    }
    out
}

/// Cells the lightning strikes, with their flame shape.
pub fn zap_cells(st: &State, m: &Monster) -> Vec<(usize, u8)> {
    let mut out = Vec::new();
    for lane in zap_lanes(st, m) {
        let shape = if lane.0.1 == lane.1.1 && lane.0.0 != lane.1.0 { FLAME_H } else { FLAME_V };
        out.extend(run_cells(lane).map(|c| (c, shape)));
    }
    out
}

/// The strike: fire on the zap cells that hurts players, not monsters;
/// crates there break and bombs go off.
fn zap(st: &mut State, k: usize) {
    let m = st.monsters[k].clone();
    let revealed = vec![false; CELLS];
    for (c, shape) in zap_cells(st, &m) {
        ignite(st, c, shape, true, &revealed);
        if st.tiles[c] == Tile::Crate {
            st.tiles[c] = Tile::Floor;
            st.items[c] = roll_item(st);
        }
        let (x, y) = (c as i32 % W, c as i32 / W);
        if let Some(b) = st.bomb_at(x, y) {
            st.bombs[b].fuse = st.bombs[b].fuse.min(1);
        }
    }
}

/// Which way the hippo blasts: along a lane a player stands in, else toward
/// the nearest player.
fn aim(m: &Monster, targets: &[(i32, i32)]) -> Dir {
    let (ax, ay) = m.anchor();
    let near = targets.iter().min_by_key(|&&(x, y)| (x - ax).abs() + (y - ay).abs()).copied().unwrap_or((ax, ay + 3));
    let in_cols = |x: i32| (ax..=ax + 1).contains(&x);
    let in_rows = |y: i32| (ay..=ay + 1).contains(&y);
    let lined = targets.iter().find(|&&(x, y)| in_cols(x) || in_rows(y)).copied();
    let (x, y) = lined.unwrap_or(near);
    let (dx, dy) = (x - ax - (x > ax) as i32, y - ay - (y > ay) as i32);
    if in_cols(x) || (!in_rows(y) && dy.abs() >= dx.abs()) {
        if dy < 0 { Dir::Up } else { Dir::Down }
    } else if dx < 0 {
        Dir::Left
    } else {
        Dir::Right
    }
}

/// Where the hippo's jet runs: the two lanes leaving its `dir` side out to
/// the walls, as their first and last cells. Crates do not stop it; it
/// breaks them.
pub fn spray_lanes(st: &State, m: &Monster) -> Vec<((i32, i32), (i32, i32))> {
    let Act::Spray { dir, .. } = m.act else { return Vec::new() };
    let (ax, ay) = m.anchor();
    let starts = match dir {
        Dir::Left => [(ax - 1, ay), (ax - 1, ay + 1)],
        Dir::Right => [(ax + 2, ay), (ax + 2, ay + 1)],
        Dir::Up => [(ax, ay - 1), (ax + 1, ay - 1)],
        Dir::Down => [(ax, ay + 2), (ax + 1, ay + 2)],
    };
    starts.into_iter().filter_map(|s| run(st, s, dir.delta())).collect()
}

/// The cells of the jet.
pub fn spray_cells(st: &State, m: &Monster) -> Vec<usize> {
    spray_lanes(st, m).into_iter().flat_map(run_cells).collect()
}

/// A tick of the jet: it catches players in it and washes away the bombs on
/// the ground there; the first one breaks the crates.
fn spray(st: &mut State, k: usize, first: bool) {
    let m = st.monsters[k].clone();
    let cells = spray_cells(st, &m);
    if first {
        for &c in &cells {
            if st.tiles[c] == Tile::Crate {
                st.tiles[c] = Tile::Floor;
                st.items[c] = roll_item(st);
            }
        }
    }
    st.bombs.retain(|b| b.fly > 0 || !cells.contains(&idx(b.tx as i32, b.ty as i32)));
    for p in st.players.iter_mut().filter(|p| p.alive && p.trapped == 0 && p.invuln == 0 && p.layer == Layer::Ground) {
        if cells.contains(&idx(tile_of(p.x), tile_of(p.y))) {
            p.hit();
        }
    }
}

/// Twisters are left on free cells around the sandfin.
fn twisters(st: &mut State, k: usize) {
    let m = st.monsters[k].clone();
    let (ax, ay) = m.anchor();
    let taken: Vec<(i32, i32)> = st.monsters.iter().map(|o| (tile_of(o.x), tile_of(o.y))).collect();
    let mut ring = Vec::new();
    for y in ay - 1..=ay + 2 {
        for x in ax - 1..=ax + 2 {
            let inside = (ax..=ax + 1).contains(&x) && (ay..=ay + 1).contains(&y);
            if !inside && st.tile(x, y) == Tile::Floor && st.bomb_at(x, y).is_none() && !taken.contains(&(x, y)) {
                ring.push((x, y));
            }
        }
    }
    for _ in 0..TWISTERS {
        if ring.is_empty() || st.monsters.len() >= MAX_MONSTERS {
            break;
        }
        let (x, y) = ring.swap_remove(st.rand() as usize % ring.len());
        spawn(st, Kind::Twister, x, y);
    }
}

/// When (in `Act::Frost` ticks) the spikes of ring `r`, from 1, come out.
pub fn spike_at(r: u16) -> u16 {
    FROST_CHARGE + (r - 1) * FROST_STEP
}

/// How far a wave started now runs.
fn frost_range(m: &Monster) -> u8 {
    FROST_RANGE + m.angry() as u8
}

/// Cells the crab's wave runs through, each with its ring: two lanes leaving
/// each side and one off each corner, up to the first wall. Crates do not
/// stop it, so the cells stay the same through the whole wave.
pub fn frost_cells(st: &State, m: &Monster) -> Vec<(usize, u16)> {
    let (ax, ay) = m.anchor();
    let range = match m.act {
        Act::Frost { range, .. } => range,
        _ => frost_range(m),
    } as i32;
    // (first cell, direction)
    let rays = [
        ((ax, ay - 1), (0, -1)),
        ((ax + 1, ay - 1), (0, -1)),
        ((ax, ay + 2), (0, 1)),
        ((ax + 1, ay + 2), (0, 1)),
        ((ax - 1, ay), (-1, 0)),
        ((ax - 1, ay + 1), (-1, 0)),
        ((ax + 2, ay), (1, 0)),
        ((ax + 2, ay + 1), (1, 0)),
        ((ax - 1, ay - 1), (-1, -1)),
        ((ax + 2, ay - 1), (1, -1)),
        ((ax - 1, ay + 2), (-1, 1)),
        ((ax + 2, ay + 2), (1, 1)),
    ];
    let mut out = Vec::new();
    for ((sx, sy), (dx, dy)) in rays {
        for r in 0..range {
            let (x, y) = (sx + dx * r, sy + dy * r);
            if st.tile(x, y) == Tile::Wall {
                break;
            }
            out.push((idx(x, y), r as u16 + 1));
        }
    }
    out
}

/// Tick `t` of the ice wave: spikes break the crates they come out under
/// and catch the players standing on them.
fn frost(st: &mut State, k: usize, t: u16, range: u8) {
    let m = st.monsters[k].clone();
    if t >= spike_at(range as u16) + SPIKE_TICKS {
        calm(&mut st.monsters[k]);
        return;
    }
    for (c, r) in frost_cells(st, &m) {
        let at = spike_at(r);
        if t < at || t >= at + SPIKE_TICKS {
            continue;
        }
        let (x, y) = (c as i32 % W, c as i32 / W);
        if t == at {
            crush(st, &[(x, y)]);
        }
        for p in st.players.iter_mut().filter(|p| p.alive && p.trapped == 0 && p.invuln == 0 && p.layer == Layer::Ground) {
            if (tile_of(p.x), tile_of(p.y)) == (x, y) {
                p.chill();
            }
        }
    }
}

/// Cells a stomp of the boss at rest sets on fire, with their flame shape:
/// the two lanes leaving each side of it, stopping at walls and at the
/// first crate.
pub fn stomp_cells(st: &State, m: &Monster) -> Vec<(usize, u8)> {
    let (ax, ay) = m.anchor();
    let range = STOMP_RANGE + m.angry() as i32;
    let mut out = Vec::new();
    for d in Dir::ALL {
        let (dx, dy) = d.delta();
        let (lanes, shape) = match d {
            Dir::Left => ([(ax - 1, ay), (ax - 1, ay + 1)], FLAME_H),
            Dir::Right => ([(ax + 2, ay), (ax + 2, ay + 1)], FLAME_H),
            Dir::Up => ([(ax, ay - 1), (ax + 1, ay - 1)], FLAME_V),
            Dir::Down => ([(ax, ay + 2), (ax + 1, ay + 2)], FLAME_V),
        };
        for (sx, sy) in lanes {
            for r in 0..range {
                let (x, y) = (sx + dx * r, sy + dy * r);
                match st.tile(x, y) {
                    Tile::Wall | Tile::Void => break,
                    Tile::Crate => {
                        out.push((idx(x, y), shape));
                        break;
                    }
                    Tile::Floor | Tile::Stairs | Tile::Hole => out.push((idx(x, y), shape)),
                }
            }
        }
    }
    out
}

/// The stomp lands: fire on the stomp cells, crates broken, and bombs
/// there set off.
fn stomp(st: &mut State, k: usize) {
    let m = st.monsters[k].clone();
    let revealed = vec![false; CELLS];
    for (c, shape) in stomp_cells(st, &m) {
        ignite(st, c, shape, true, &revealed);
        if st.tiles[c] == Tile::Crate {
            st.tiles[c] = Tile::Floor;
            st.items[c] = roll_item(st);
        }
        let (x, y) = (c as i32 % W, c as i32 / W);
        if let Some(b) = st.bomb_at(x, y) {
            st.bombs[b].fuse = st.bombs[b].fuse.min(1);
        }
    }
}

/// Bombs fall near the players: one per player standing, and one or two
/// more.
fn rain(st: &mut State, k: usize, targets: &[(i32, i32)]) {
    let m = st.monsters[k].clone();
    let foot = m.cells();
    let mut spots: Vec<(i32, i32)> = if targets.is_empty() {
        st.players.iter().filter(|p| p.alive).map(|p| (tile_of(p.x), tile_of(p.y))).collect()
    } else {
        targets.to_vec()
    };
    if spots.is_empty() {
        return;
    }
    for _ in 0..1 + m.angry() as usize {
        let s = spots[st.rand() as usize % spots.len()];
        spots.push(s);
    }
    for (px, py) in spots {
        if st.bombs.iter().filter(|b| b.owner == BOSS_OWNER).count() >= MAX_RAIN {
            break;
        }
        for _ in 0..8 {
            let (dx, dy) = ((st.rand() % 5) as i32 - 2, (st.rand() % 5) as i32 - 2);
            let (x, y) = (px + dx, py + dy);
            if dx.abs() + dy.abs() > 2 || st.tile(x, y) != Tile::Floor || st.bomb_at(x, y).is_some() || foot.contains(&(x, y)) {
                continue;
            }
            let mut pass = 0u8;
            for (j, q) in st.players.iter().enumerate() {
                if q.alive && overlaps(q, x, y) {
                    pass |= 1 << j;
                }
            }
            st.bombs.push(Bomb { id: st.next_bomb, owner: BOSS_OWNER, tx: x as u8, ty: y as u8, fuse: RAIN_FUSE, range: RAIN_RANGE, pass, slide: None, off: 0, fly: 0, from: (x as u8, y as u8), remote: false, layer: Layer::Ground });
            st.next_bomb = st.next_bomb.wrapping_add(1);
            break;
        }
    }
}

/// Monsters appear on free cells around the boss.
fn summon(st: &mut State, k: usize) {
    let m = st.monsters[k].clone();
    st.monsters[k].calls += 1;
    let (ax, ay) = m.anchor();
    let taken: Vec<(i32, i32)> = st.monsters.iter().map(|o| (tile_of(o.x), tile_of(o.y))).collect();
    let mut ring = Vec::new();
    for y in ay - 1..=ay + 2 {
        for x in ax - 1..=ax + 2 {
            let inside = (ax..=ax + 1).contains(&x) && (ay..=ay + 1).contains(&y);
            if !inside && st.tile(x, y) == Tile::Floor && st.bomb_at(x, y).is_none() && !taken.contains(&(x, y)) {
                ring.push((x, y));
            }
        }
    }
    for _ in 0..2 + m.calls as usize {
        if ring.is_empty() || st.monsters.len() >= MAX_MONSTERS {
            break;
        }
        let (x, y) = ring.swap_remove(st.rand() as usize % ring.len());
        let kind = HELPERS[st.rand() as usize % HELPERS.len()];
        spawn(st, kind, x, y);
    }
}

/// Fire from the players' bombs hurts monsters; dying ones count down and
/// go. When the boss falls, the other monsters go with it.
pub(crate) fn take_hits(st: &mut State) {
    if st.monsters.is_empty() {
        return;
    }
    let hits: Vec<bool> = st
        .monsters
        .iter()
        .map(|m| m.solid() && m.hurtable() && m.hurt == 0 && m.cells().iter().any(|&(x, y)| st.burns_monsters(idx(x, y))))
        .collect();
    let mut boss_down = false;
    let mut drops = Vec::new();
    for (m, hit) in st.monsters.iter_mut().zip(hits) {
        if let Act::Dying(t) = m.act {
            m.act = Act::Dying(t.saturating_sub(1));
            continue;
        }
        m.hurt = m.hurt.saturating_sub(1);
        if !hit {
            continue;
        }
        m.hp = m.hp.saturating_sub(1);
        if m.hp > 0 {
            m.hurt = if m.big() { BOSS_HURT_TICKS } else { HURT_TICKS };
            continue;
        }
        m.moving = false;
        if m.big() {
            m.act = Act::Dying(BOSS_DYING_TICKS);
            boss_down = true;
        } else {
            m.act = Act::Dying(DYING_TICKS);
            drops.push((tile_of(m.x), tile_of(m.y)));
        }
    }
    if boss_down {
        for m in st.monsters.iter_mut().filter(|m| m.alive()) {
            m.act = Act::Dying(DYING_TICKS);
            m.moving = false;
        }
    }
    for (x, y) in drops {
        let c = idx(x, y);
        if st.tiles[c] == Tile::Floor && st.items[c].is_none() {
            st.items[c] = roll_item_with(st, DROP_CHANCE);
        }
    }
    st.monsters.retain(|m| m.act != Act::Dying(0));
}

/// A monster touching a free player traps it; one still touching the
/// bubble after POP_AFTER ticks pops it. Bosses that land on people and stay there
/// (`Boss::sits`) leave them that much longer to get out.
pub(crate) fn touch_players(st: &mut State) {
    let sits = Boss::of(st.theme).sits();
    for m in st.monsters.iter().filter(|m| m.solid()) {
        let pop = if sits && m.big() { DAZED_TICKS + POP_AFTER } else { POP_AFTER };
        for p in st.players.iter_mut().filter(|p| p.alive && m.touches(p)) {
            if p.trapped == 0 {
                if p.invuln == 0 {
                    p.hit();
                }
            } else if p.trapped <= TRAP_TICKS - pop {
                p.alive = false;
                p.trapped = 0;
            }
        }
    }
}
