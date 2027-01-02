//! Blast Buddies game rules.
//!
//! The simulation is deterministic and integer-only, so the server (native)
//! and the browser client (wasm32) compute identical states from identical
//! inputs. The client uses that to predict its own player between server
//! snapshots.

use serde::{Deserialize, Serialize};

pub mod ai;
pub mod airdrop;
mod burrow;
mod heroes;
mod layers;
pub mod maps;
mod modes;
mod mounts;
pub mod monsters;
pub mod raid;
mod webs;

pub use airdrop::Airdrop;
pub use burrow::{BURROW_TICKS, MAX_DIGS};
pub use heroes::HEROES;
pub use layers::{LAYERS, Layer, lidx};
pub use modes::{RESTOCK, Rules, Waves};
pub use mounts::{Mount, MountKind, MountSpec};
pub use monsters::{Act, Boss, Kind, Monster};
pub use raid::Raid;
pub use webs::{WEB_FLY, WEB_LIFE, WEBBED_TICKS, Web};

pub const W: i32 = 23;
pub const H: i32 = 15;
pub const CELLS: usize = (W * H) as usize;
/// World units per tile. Positions are player centres in these units.
pub const TILE: i32 = 1024;
pub const HALF: i32 = TILE / 2;
pub const TICK_HZ: u32 = 60;
pub const FUSE_TICKS: u16 = 150;
pub const FLAME_TICKS: u8 = 30;
pub const TRAP_TICKS: u16 = 330;
pub const INVULN_TICKS: u16 = 90;
/// Ticks an ice spike holds a player, and then cannot freeze them again.
pub const FROZEN_TICKS: u16 = 90;
pub const THAW_TICKS: u16 = 60;
pub const COUNTDOWN_TICKS: u16 = 180;
pub const ROUND_TICKS: u32 = 240 * TICK_HZ;
pub const BOSS_ROUND_TICKS: u32 = 300 * TICK_HZ;
pub const OVER_TICKS: u16 = 240;
/// Boss mode: lives each player starts with, and ticks before a player
/// who lost one comes back.
pub const BOSS_LIVES: u8 = 3;
pub const RESPAWN_TICKS: u16 = 180;
const RESPAWN_INVULN: u16 = 150;
pub const MAX_PLAYERS: usize = 8;
pub const MAX_BOMBS: u8 = 8;
pub const MAX_RANGE: u8 = 8;
pub const MAX_SPEED: u8 = 6;
pub const MAX_NEEDLES: u8 = 3;
pub const START_RANGE: u8 = 2;
/// Units a kicked bomb rolls per tick (about 8 cells a second).
pub const KICK_SPEED: i32 = 140;
/// Fuse of a bomb placed with the remote: it goes off when its owner says,
/// or after this long anyway.
pub const REMOTE_FUSE: u16 = 600;
/// Ticks a thrown bomb is in the air, and the cells it flies at least.
pub const THROW_TICKS: u8 = 30;
pub const THROW_CELLS: i32 = 3;
/// Shields a player can have on at once.
pub const MAX_SHIELDS: u8 = 2;
/// Ticks a full-range flask lasts.
pub const BOOST_TICKS: u16 = 15 * TICK_HZ as u16;
/// Ticks a skull's curse lasts, and the units per tick a slowed player walks.
pub const CURSE_TICKS: u16 = 6 * TICK_HZ as u16;
const SLOW_SPEED: i32 = 30;
/// Jumps a player can carry, and the cells one goes at most and at least.
pub const MAX_BLINKS: u8 = 2;
pub const BLINK_CELLS: i32 = 4;
const BLINK_MIN: i32 = 2;
/// Power-ups that fall from a player who is out for good, at most, and how
/// many cells away.
pub const DEATH_DROPS: usize = 4;
const DEATH_REACH: i32 = 3;
/// `Bomb::owner` of the bombs the boss rains down.
pub const BOSS_OWNER: u8 = u8::MAX;

/// Bomb skins, indexed by `Player::skin`. Only the look differs.
pub const BOMB_SKINS: [&str; 6] = ["Cổ điển", "Cầu năng lượng", "Cầu sét", "Bom C4", "Cầu lục bảo", "Huyết nhãn"];
pub const TEAMS: u8 = 4;

/// Perpendicular offset from a lane centre beyond which a blocked move
/// slides the player toward the neighbouring lane instead.
const CORNER_MIN: i32 = TILE / 6;
/// A player keeps walking over a bomb it stood on until it is this far away.
const OVERLAP: i32 = TILE - 96;
/// Centre distance at which a free player touches a trapped one.
const TOUCH: i32 = 640;
const TRAPPED_SPEED: i32 = 12;
/// Units a dead player's ghost flies per tick, whatever speed it had.
pub const GHOST_SPEED: i32 = 88;

pub const FLAME_H: u8 = 1;
pub const FLAME_V: u8 = 2;
pub const FLAME_CENTER: u8 = 4;
/// The lava behind a tortoise in its shell.
pub const FLAME_LAVA: u8 = 8;

pub fn speed_units(level: u8) -> i32 {
    56 + 7 * level as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Dir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    pub fn opposite(self) -> Dir {
        match self {
            Dir::Down => Dir::Up,
            Dir::Up => Dir::Down,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
}

/// One tick of player intent. `bomb`, `needle`, `blink` and `dig` act on the
/// press, not while held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Input {
    pub dir: Option<Dir>,
    pub bomb: bool,
    pub needle: bool,
    pub blink: bool,
    pub dig: bool,
}

const BTN_BOMB: u8 = 1;
const BTN_NEEDLE: u8 = 2;
const BTN_BLINK: u8 = 4;
const BTN_DIG: u8 = 8;

impl Input {
    pub fn to_byte(self) -> u8 {
        let d = match self.dir {
            None => 0,
            Some(Dir::Down) => 1,
            Some(Dir::Up) => 2,
            Some(Dir::Left) => 3,
            Some(Dir::Right) => 4,
        };
        d | ((self.bomb as u8) << 3) | ((self.needle as u8) << 4) | ((self.blink as u8) << 5) | ((self.dig as u8) << 6)
    }

    pub fn from_byte(b: u8) -> Self {
        let dir = match b & 7 {
            1 => Some(Dir::Down),
            2 => Some(Dir::Up),
            3 => Some(Dir::Left),
            4 => Some(Dir::Right),
            _ => None,
        };
        Input { dir, bomb: b & 8 != 0, needle: b & 16 != 0, blink: b & 32 != 0, dig: b & 64 != 0 }
    }

    fn buttons(self) -> u8 {
        ((self.bomb as u8) * BTN_BOMB) | ((self.needle as u8) * BTN_NEEDLE) | ((self.blink as u8) * BTN_BLINK) | ((self.dig as u8) * BTN_DIG)
    }
}

/// What a round is about, set by its map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Mode {
    /// Everyone against everyone, or team against team.
    #[default]
    Battle,
    /// All players together against waves of monsters, then a boss.
    Boss,
    /// One player alone with every power-up, to try things out.
    Sandbox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Floor,
    Wall,
    Crate,
    /// No floor: the upper floor's gaps. Nothing steps or burns there.
    Void,
    /// Walked into, it takes one from the ground to the upper floor or back.
    Stairs,
    /// Walked into, it takes one from the ground down to the tunnels or back.
    Hole,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Item {
    BombUp,
    RangeUp,
    SpeedUp,
    Needle,
    RangeMax,
    /// Walking into a bomb kicks it.
    Kick,
    /// Takes one hit instead of the bubble.
    Shield,
    /// Pressing bomb again on a bomb throws it.
    Glove,
    /// Bombs go off when their owner presses the needle key.
    Remote,
    /// Jumps some cells ahead, over anything, on its own key.
    Blink,
    /// A trap: for a while its taker walks slowly, or the wrong way.
    Skull,
    /// Brings a plane to ride (`MountKind::Plane`).
    Plane,
    /// Digs its taker down to the layer under the ground, on its own key
    /// (`burrow`).
    Burrow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bomb {
    pub id: u32,
    pub owner: u8,
    pub tx: u8,
    pub ty: u8,
    pub fuse: u16,
    pub range: u8,
    /// Players allowed to stand on this bomb: those on it when it was placed,
    /// until they step off.
    pub pass: u8,
    /// Where a kicked bomb is rolling; None at rest.
    pub slide: Option<Dir>,
    /// How far a rolling bomb is past its cell centre along `slide`, in
    /// units, -HALF..=HALF; 0 at rest.
    pub off: i32,
    /// Ticks a thrown bomb is still in the air, flying from `from` to
    /// (tx, ty). An airborne bomb blocks nothing and its fuse waits.
    pub fly: u8,
    pub from: (u8, u8),
    /// Placed with the remote.
    pub remote: bool,
    /// The layer it lies on, and burns.
    pub layer: Layer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub team: u8,
    pub hero: u8,
    pub skin: u8,
    pub x: i32,
    pub y: i32,
    pub facing: Dir,
    pub moving: bool,
    pub walk: u16,
    /// When false the player is a ghost: it flies over everything on the board
    /// (`haunt`) and nothing else in the round takes notice of it.
    pub alive: bool,
    /// Ticks left inside the bubble; 0 when free.
    pub trapped: u16,
    pub invuln: u16,
    /// Ticks left frozen: it cannot move or act. Fire and monsters still
    /// trap it.
    pub frozen: u16,
    /// Ticks left in which it cannot freeze again.
    pub thaw: u16,
    /// Ticks left tied up in a spider's web (`webs`): the same as in ice.
    pub webbed: u16,
    pub bombs: u8,
    pub range: u8,
    pub speed: u8,
    pub needles: u8,
    /// Picked up the kick: walking into a bomb sends it rolling.
    pub kick: bool,
    /// Shields picked up and not used yet.
    pub shield: u8,
    /// Picked up the glove: can throw bombs.
    pub glove: bool,
    /// Picked up the remote: sets off its bombs with the needle key.
    pub remote: bool,
    /// Jumps left.
    pub blinks: u8,
    /// Times it can still dig itself in, and the ticks left of the one it is
    /// down for; 0 when not digging (`burrow`).
    pub digs: u8,
    pub dug: u16,
    /// What it rides, if anything: it flies over walls, crates and bombs
    /// (`State::solid_for`), and comes down when the fuel runs out or the
    /// mount has taken its hits (`land`).
    pub mount: Option<Mount>,
    /// Ticks left in which its bombs have the full range (`reach`).
    pub boost: u16,
    /// Ticks left of a skull's curse: walking slowly, or the wrong way.
    pub slow: u16,
    pub dizzy: u16,
    /// Lives left, counting the current one; a player who loses one with
    /// more left comes back at `home` after RESPAWN_TICKS.
    pub lives: u8,
    /// Ticks until a player who lost a life comes back.
    pub respawn: u16,
    pub home: (u8, u8),
    /// The layer the hero is on.
    pub layer: Layer,
    /// The input applied on the last tick. Prediction repeats it for players
    /// whose newer input is not known yet.
    pub input: Input,
    held: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Countdown(u16),
    Playing,
    Over { winner: Option<u8>, left: u16 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub tick: u32,
    pub rng: u64,
    pub map: u8,
    pub mode: Mode,
    pub theme: u8,
    /// `Layer::bit`s of the layers the map has; the ground always.
    pub levels: u8,
    /// The cells of every layer (`lidx`), the ground's first, and likewise
    /// `items` and the flames.
    pub tiles: Vec<Tile>,
    pub items: Vec<Option<Item>>,
    /// Ticks left of the flame on each cell.
    pub flames: Vec<u8>,
    /// FLAME_H | FLAME_V | FLAME_CENTER | FLAME_LAVA bits of each burning cell.
    pub flame_shape: Vec<u8>,
    /// Cells burning only with the boss's fire, which spares monsters.
    pub flame_foe: Vec<bool>,
    pub bombs: Vec<Bomb>,
    pub next_bomb: u32,
    pub players: Vec<Player>,
    pub monsters: Vec<Monster>,
    pub next_monster: u32,
    /// The spider's webs, on the floor or on their way there.
    pub webs: Vec<Web>,
    /// The boss mode's waves; None in the other modes.
    pub waves: Option<Waves>,
    pub phase: Phase,
    pub time_left: u32,
    /// The air raid under way, if any.
    pub raid: Option<Raid>,
    /// Ticks until the next air raid.
    pub raid_in: u32,
    /// The plane dropping gifts, if any.
    pub airdrop: Option<Airdrop>,
    /// Ticks until the next one.
    pub airdrop_in: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerSpec {
    pub team: u8,
    pub hero: u8,
    /// Look of its bombs, an index into `BOMB_SKINS`.
    pub skin: u8,
}

/// Hero and name for one more bot, next to players playing the heroes
/// `taken` and called `names`: a hero picked by `roll`, one nobody plays yet
/// while there is one, and named after it ("Bot Hổ", "Bot Hổ 2" if taken).
pub fn cast_bot(taken: &[u8], names: &[String], roll: u32) -> (u8, String) {
    let free: Vec<u8> = (0..HEROES.len() as u8).filter(|h| !taken.contains(h)).collect();
    let hero = if free.is_empty() { (roll as usize % HEROES.len()) as u8 } else { free[roll as usize % free.len()] };
    let base = format!("Bot {}", HEROES[hero as usize]);
    let mut name = base.clone();
    let mut k = 2;
    while names.contains(&name) {
        name = format!("{base} {k}");
        k += 1;
    }
    (hero, name)
}

#[inline]
pub fn in_bounds(tx: i32, ty: i32) -> bool {
    (0..W).contains(&tx) && (0..H).contains(&ty)
}

#[inline]
pub fn idx(tx: i32, ty: i32) -> usize {
    (ty * W + tx) as usize
}

#[inline]
pub fn tile_of(v: i32) -> i32 {
    v.div_euclid(TILE)
}

#[inline]
pub fn center(t: i32) -> i32 {
    t * TILE + HALF
}

pub fn splitmix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

pub fn rand_next(state: &mut u64) -> u32 {
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
}

/// Starts a round on map `map` with one player per spec, in spawn order.
/// Whether feet and rolling bombs go onto a cell: floor, or a way to
/// another layer.
pub fn walkable(t: Tile) -> bool {
    matches!(t, Tile::Floor | Tile::Stairs | Tile::Hole)
}

/// The cells of every layer: the ground's, then the tunnels' and the upper
/// floor's if the map has them; empty floor for the rest, which nobody enters
/// but a hero digging its way through the one under the ground (`burrow`).
fn layered(mut ground: Vec<Tile>, under: Option<Vec<Tile>>, upper: Option<Vec<Tile>>) -> Vec<Tile> {
    ground.resize(LAYERS * CELLS, Tile::Floor);
    for (layer, cells) in [(Layer::Under, under), (Layer::Upper, upper)] {
        if let Some(cells) = cells {
            let at = layer.slot() * CELLS;
            ground[at..at + CELLS].copy_from_slice(&cells);
        }
    }
    ground
}

/// Map `map` with nobody on it, but its boss in its lair: what a picture of the
/// map shows.
pub fn scene(map: u8, seed: u64) -> State {
    let mut st = new_game(map, seed, &[]);
    st.phase = Phase::Playing;
    st.monsters.clear();
    if let Some(w) = st.waves {
        monsters::spawn(&mut st, Kind::Boss, w.lair.0 as i32, w.lair.1 as i32);
        st.monsters[0].act = Act::Roam;
    }
    st
}

pub fn new_game(map: u8, seed: u64, specs: &[PlayerSpec]) -> State {
    let def = maps::get(map);
    let mut rng = splitmix(seed);
    let mut built = def.build(&mut rng);
    let spawns = built.spawns;
    let rules = def.mode.rules();
    let players: Vec<Player> = specs
        .iter()
        .take(MAX_PLAYERS)
        .enumerate()
        .map(|(i, s)| {
            let (tx, ty) = spawns[maps::SPAWN_ORDER[i]];
            Player {
                team: if rules.co_op() { 0 } else { s.team },
                hero: s.hero,
                skin: s.skin,
                x: center(tx),
                y: center(ty),
                facing: Dir::Down,
                moving: false,
                walk: 0,
                alive: true,
                trapped: 0,
                invuln: 0,
                frozen: 0,
                webbed: 0,
                thaw: 0,
                bombs: 1,
                range: START_RANGE,
                speed: 0,
                needles: 0,
                kick: false,
                shield: 0,
                glove: false,
                remote: false,
                blinks: 0,
                digs: 0,
                dug: 0,
                mount: None,
                boost: 0,
                slow: 0,
                dizzy: 0,
                lives: rules.lives(),
                respawn: 0,
                home: (tx as u8, ty as u8),
                layer: Layer::Ground,
                input: Input::default(),
                held: 0,
            }
        })
        .collect();
    let mut st = State {
        tick: 0,
        rng,
        map,
        mode: def.mode,
        theme: def.theme,
        levels: def.levels,
        tiles: layered(std::mem::take(&mut built.tiles), built.under.take(), built.upper.take()),
        items: vec![None; LAYERS * CELLS],
        flames: vec![0; LAYERS * CELLS],
        flame_shape: vec![0; LAYERS * CELLS],
        flame_foe: vec![false; LAYERS * CELLS],
        bombs: Vec::new(),
        next_bomb: 1,
        players,
        monsters: Vec::new(),
        next_monster: 1,
        webs: Vec::new(),
        waves: None,
        phase: Phase::Countdown(COUNTDOWN_TICKS),
        time_left: rules.round_ticks(),
        raid: None,
        raid_in: raid::RAID_FIRST,
        airdrop: None,
        airdrop_in: airdrop::GIFT_FIRST,
    };
    rules.setup(&mut st, &built);
    st
}

impl State {
    /// The boss mode's waves, in a boss round.
    pub fn waves(&self) -> Option<&Waves> {
        self.waves.as_ref()
    }

    pub fn tile(&self, tx: i32, ty: i32) -> Tile {
        if in_bounds(tx, ty) { self.tiles[idx(tx, ty)] } else { Tile::Wall }
    }

    /// The cell (tx, ty) of `layer`; outside the board, a wall.
    pub fn tile_at(&self, layer: Layer, tx: i32, ty: i32) -> Tile {
        if in_bounds(tx, ty) { self.tiles[lidx(layer, tx, ty)] } else { Tile::Wall }
    }

    /// The bomb on the ground at (tx, ty).
    pub fn bomb_at(&self, tx: i32, ty: i32) -> Option<usize> {
        self.bomb_on(Layer::Ground, tx, ty)
    }

    /// The bomb on `layer` at (tx, ty).
    pub fn bomb_on(&self, layer: Layer, tx: i32, ty: i32) -> Option<usize> {
        self.bombs.iter().position(|b| b.layer == layer && b.tx as i32 == tx && b.ty as i32 == ty)
    }

    /// Whether player `pid` cannot enter cell (tx, ty). Off stairs or a
    /// hole a step may go onto either layer they join. Flying, or digging its
    /// own way under the ground, only the edge of the board stops it.
    pub fn solid_for(&self, tx: i32, ty: i32, pid: usize) -> bool {
        if self.players[pid].flying() || self.players[pid].burrowing() {
            return !in_bounds(tx, ty);
        }
        let layer = self.players[pid].layer;
        let (hx, hy) = self.player_tile(pid);
        let here = self.tile_at(layer, hx, hy);
        if (tx, ty) != (hx, hy) && matches!(here, Tile::Stairs | Tile::Hole) {
            return self.solid_on(layer, tx, ty, pid) && self.solid_on(led_to(here, layer), tx, ty, pid);
        }
        self.solid_on(layer, tx, ty, pid)
    }

    /// The layer a hero on `layer` is on after stepping from cell `from` to
    /// the next cell `to`. Off stairs or a hole it goes onto whichever of
    /// the two layers they join is open there (its own if both are), so
    /// that stepping back off the way it came takes it back; onto stairs or
    /// into a hole, to the layer they lead to.
    pub fn step_layer(&self, layer: Layer, from: (i32, i32), to: (i32, i32)) -> Layer {
        let here = self.tile_at(layer, from.0, from.1);
        let mut layer = layer;
        if matches!(here, Tile::Stairs | Tile::Hole) {
            let other = led_to(here, layer);
            if !walkable(self.tile_at(layer, to.0, to.1)) && walkable(self.tile_at(other, to.0, to.1)) {
                layer = other;
            }
        }
        led_to(self.tile_at(layer, to.0, to.1), layer)
    }

    /// Whether player `pid`, were it on `layer`, could not enter cell (tx, ty).
    pub fn solid_on(&self, layer: Layer, tx: i32, ty: i32, pid: usize) -> bool {
        if !walkable(self.tile_at(layer, tx, ty)) {
            return true;
        }
        match self.bomb_on(layer, tx, ty) {
            Some(b) => self.bombs[b].fly == 0 && self.bombs[b].pass & (1 << pid) == 0,
            None => false,
        }
    }

    /// The cell of `layer` hero `i` would come down in now, or up in out of
    /// the ground.
    pub fn landing(&self, i: usize, layer: Layer) -> Option<(i32, i32)> {
        landing(self, i, layer)
    }

    pub fn player_tile(&self, i: usize) -> (i32, i32) {
        let p = &self.players[i];
        (tile_of(p.x), tile_of(p.y))
    }

    pub fn active_bombs(&self, owner: usize) -> usize {
        self.bombs.iter().filter(|b| b.owner as usize == owner).count()
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Over { left: 0, .. })
    }

    fn rand(&mut self) -> u32 {
        rand_next(&mut self.rng)
    }

    /// Whether a monster can be hit on cell `c` by the fire there.
    fn burns_monsters(&self, c: usize) -> bool {
        self.flames[c] > 0 && !self.flame_foe[c]
    }
}

impl Player {
    /// Whether it is up on a mount.
    pub fn flying(&self) -> bool {
        self.mount.is_some()
    }

    /// Ticks of flight its mount has left; 0 on foot.
    pub fn fuel(&self) -> u16 {
        self.mount.map_or(0, |m| m.fuel)
    }

    /// The range of a bomb it places now.
    pub fn reach(&self) -> u8 {
        if self.boost > 0 { MAX_RANGE } else { self.range }
    }

    /// Units it walks per tick when free.
    pub fn pace(&self) -> i32 {
        let lift = self.mount.map_or(0, |m| m.kind.spec().speed);
        if self.slow > 0 { SLOW_SPEED } else { speed_units(self.speed + lift) }
    }

    /// Where its keys take it. `input` itself stays as pressed: prediction
    /// repeats it, and would turn it round again each time.
    fn heading(&self) -> Option<Dir> {
        if self.dizzy > 0 { self.input.dir.map(Dir::opposite) } else { self.input.dir }
    }

    /// Takes a power-up. One of a kind it has already, or cannot carry more
    /// of, is one more bomb instead, or a needle when it has all the bombs.
    fn gain(&mut self, item: Item, luck: u32) {
        let spare = match item {
            Item::BombUp => {
                self.bombs = (self.bombs + 1).min(MAX_BOMBS);
                false
            }
            Item::RangeUp => {
                self.range = (self.range + 1).min(MAX_RANGE);
                false
            }
            Item::SpeedUp => {
                self.speed = (self.speed + 1).min(MAX_SPEED);
                false
            }
            Item::Needle => {
                self.needles = (self.needles + 1).min(MAX_NEEDLES);
                false
            }
            Item::RangeMax => {
                self.boost = BOOST_TICKS;
                false
            }
            Item::Kick => std::mem::replace(&mut self.kick, true),
            Item::Glove => std::mem::replace(&mut self.glove, true),
            Item::Remote => std::mem::replace(&mut self.remote, true),
            Item::Shield if self.shield < MAX_SHIELDS => {
                self.shield += 1;
                false
            }
            Item::Blink if self.blinks < MAX_BLINKS => {
                self.blinks += 1;
                false
            }
            Item::Burrow if self.digs < MAX_DIGS => {
                self.digs += 1;
                false
            }
            Item::Shield | Item::Blink | Item::Burrow => true,
            Item::Skull => {
                (self.slow, self.dizzy) = if luck % 2 == 0 { (CURSE_TICKS, 0) } else { (0, CURSE_TICKS) };
                false
            }
            Item::Plane => {
                if let Some(kind) = item.mount() {
                    self.ride(kind);
                }
                false
            }
        };
        if spare && self.bombs < MAX_BOMBS {
            self.bombs += 1;
        } else if spare {
            self.needles = (self.needles + 1).min(MAX_NEEDLES);
        }
    }

    /// Gets on a fresh mount of `kind`: another of the kind it rides fills
    /// the tank and its hits up again, one of another kind takes its place.
    fn ride(&mut self, kind: MountKind) {
        self.dug = 0;
        self.mount = Some(Mount::new(kind));
    }

    /// Everything it has picked up and still has.
    fn belongings(&self) -> Vec<Item> {
        let many = [
            (Item::BombUp, self.bombs.saturating_sub(1)),
            (Item::RangeUp, self.range.saturating_sub(START_RANGE)),
            (Item::SpeedUp, self.speed),
            (Item::Needle, self.needles),
            (Item::Shield, self.shield),
            (Item::Blink, self.blinks),
            (Item::Burrow, self.digs),
            (Item::Kick, self.kick as u8),
            (Item::Glove, self.glove as u8),
            (Item::Remote, self.remote as u8),
        ];
        many.into_iter().flat_map(|(item, n)| std::iter::repeat_n(item, n as usize)).collect()
    }

    /// Fire or a monster got the player: it is trapped, unless its mount or
    /// else its shield takes the hit and gives it a moment to get away. A
    /// mount that has taken all its hits comes down on the next tick (`land`).
    pub(crate) fn hit(&mut self) {
        // the hit breaks the ice
        if self.frozen > 0 {
            self.frozen = 0;
            self.thaw = THAW_TICKS;
        }
        // and tears the web
        self.webbed = 0;
        if let Some(m) = &mut self.mount {
            m.hits = m.hits.saturating_sub(1);
            if m.hits == 0 {
                m.fuel = 1;
            }
            self.invuln = INVULN_TICKS;
        } else if self.shield > 0 {
            self.shield -= 1;
            self.invuln = INVULN_TICKS;
        } else {
            self.trapped = TRAP_TICKS;
            // caught in a tunnel's fire: the bubble stays in the tunnel
            self.dug = 0;
        }
    }

    /// An ice spike got the free player: it freezes, unless its mount or its
    /// shield takes the hit.
    pub(crate) fn chill(&mut self) {
        if self.frozen > 0 || self.thaw > 0 {
            return;
        }
        if self.shield > 0 || self.mount.is_some() {
            self.hit();
        } else {
            self.frozen = FROZEN_TICKS;
        }
    }
}

fn overlaps(p: &Player, tx: i32, ty: i32) -> bool {
    (p.x - center(tx)).abs() < OVERLAP && (p.y - center(ty)).abs() < OVERLAP
}

/// Advances the round by one tick. `inputs[i]` is player i's input; missing
/// entries mean no input.
pub fn step(st: &mut State, inputs: &[Input]) {
    st.tick = st.tick.wrapping_add(1);
    for (i, p) in st.players.iter_mut().enumerate() {
        p.input = inputs.get(i).copied().unwrap_or_default();
    }
    for c in 0..st.flames.len() {
        if st.flames[c] > 0 {
            st.flames[c] -= 1;
            if st.flames[c] == 0 {
                st.flame_shape[c] = 0;
                st.flame_foe[c] = false;
            }
        }
    }
    match st.phase {
        Phase::Countdown(t) => {
            st.phase = if t <= 1 { Phase::Playing } else { Phase::Countdown(t - 1) };
            remember_buttons(st);
            return;
        }
        Phase::Over { winner, left } => {
            st.phase = Phase::Over { winner, left: left.saturating_sub(1) };
            remember_buttons(st);
            return;
        }
        Phase::Playing => {}
    }
    st.time_left = st.time_left.saturating_sub(1);

    revive(st);
    for i in 0..st.players.len() {
        update_player(st, i);
    }
    roll_bombs(st);
    fly_bombs(st);
    release_bomb_passes(st);
    let rules = st.mode.rules();
    rules.tick(st);
    monsters::act(st);
    webs::update(st);
    if rules.raids() {
        raid::update(st);
    }
    if rules.airdrops() {
        airdrop::update(st);
    }
    explode_bombs(st);
    monsters::take_hits(st);
    resolve_players(st);
    monsters::touch_players(st);
    count_lives(st);
    check_round_end(st);
    remember_buttons(st);
}

fn remember_buttons(st: &mut State) {
    for p in &mut st.players {
        p.held = p.input.buttons();
    }
}

fn update_player(st: &mut State, i: usize) {
    let p = &mut st.players[i];
    if !p.alive {
        haunt(p);
        return;
    }
    if let Some(m) = &mut p.mount {
        m.fuel = m.fuel.saturating_sub(1);
        if m.fuel == 0 {
            p.mount = None;
            land(st, i);
        }
    }
    burrow::wear(st, i);
    let p = &mut st.players[i];
    if p.held_fast() {
        p.moving = false;
        return;
    }
    let p = &st.players[i];
    let input = p.input;
    let pressed = input.buttons() & !p.held;

    if p.trapped > 0 && pressed & BTN_NEEDLE != 0 && p.needles > 0 {
        let p = &mut st.players[i];
        p.needles -= 1;
        p.trapped = 0;
        p.invuln = INVULN_TICKS;
    } else if p.trapped == 0 && pressed & BTN_NEEDLE != 0 && p.remote {
        for b in st.bombs.iter_mut().filter(|b| b.owner as usize == i && b.remote && b.fly == 0) {
            b.fuse = b.fuse.min(1);
        }
    }

    // The bomb goes on the cell the player is in before this tick's move.
    // With the glove, pressing on a bomb throws it; out of bombs, the one
    // right ahead.
    let hands = st.players[i].trapped == 0 && !st.players[i].burrowing();
    if hands && pressed & BTN_BOMB != 0 {
        let (tx, ty) = st.player_tile(i);
        let glove = st.players[i].glove;
        let (dx, dy) = st.players[i].facing.delta();
        if !(glove && throw_bomb(st, i, tx, ty)) && !place_bomb(st, i) && glove {
            throw_bomb(st, i, tx + dx, ty + dy);
        }
    }

    if hands && pressed & BTN_BLINK != 0 {
        blink(st, i);
    }
    if pressed & BTN_DIG != 0 {
        burrow::dig(st, i);
    }

    let dir = st.players[i].heading();
    // flying, it goes over bombs
    if let Some(d) = dir
        && st.players[i].kick
        && st.players[i].trapped == 0
        && !st.players[i].flying()
        && !st.players[i].burrowing()
    {
        kick(st, i, d);
    }

    let p = &st.players[i];
    let was = st.player_tile(i);
    let speed = if p.trapped > 0 { TRAPPED_SPEED } else { p.pace() };
    let (mut nx, mut ny) = (p.x, p.y);
    if let Some(d) = dir {
        (nx, ny) = compute_move(st, i, d, speed);
    }
    let p = &mut st.players[i];
    if let Some(d) = dir {
        p.facing = d;
    }
    p.moving = (nx, ny) != (p.x, p.y);
    if p.moving {
        p.walk = p.walk.wrapping_add(1);
    }
    p.x = nx;
    p.y = ny;
    climb(st, i, was);
}

/// A hero that walked onto stairs or into a hole this tick, from cell `was`,
/// is on the layer they lead to; one that walked off them, on the layer it
/// stepped onto (`State::step_layer`). Standing on them changes nothing.
fn climb(st: &mut State, i: usize, was: (i32, i32)) {
    let (tx, ty) = st.player_tile(i);
    // flying it goes over them, digging it goes past them
    if (tx, ty) == was || st.players[i].flying() || st.players[i].burrowing() {
        return;
    }
    let layer = st.players[i].layer;
    st.players[i].layer = st.step_layer(layer, was, (tx, ty));
}

/// The layer one is on after walking onto a cell of `tile` from `layer`:
/// stairs and holes lead to the layer at their other end.
pub fn led_to(tile: Tile, layer: Layer) -> Layer {
    match (tile, layer) {
        (Tile::Stairs, Layer::Ground) => Layer::Upper,
        (Tile::Stairs, Layer::Upper) => Layer::Ground,
        (Tile::Hole, Layer::Ground) => Layer::Under,
        (Tile::Hole, Layer::Under) => Layer::Ground,
        _ => layer,
    }
}

/// A hero whose flight is over, or that comes up out of the ground, is set in
/// the middle of a cell of its layer it can stand in, the one whose middle is
/// nearest to where it is:
/// one with no monster, no fire and no skull if there is one, else one with
/// no monster, else any.
fn land(st: &mut State, i: usize) {
    if let Some((x, y)) = st.landing(i, st.players[i].layer) {
        let p = &mut st.players[i];
        (p.x, p.y) = (center(x), center(y));
    }
}

fn landing(st: &State, i: usize, layer: Layer) -> Option<(i32, i32)> {
    let p = &st.players[i];
    let (px, py) = (p.x as i64, p.y as i64);
    let stand = |x: i32, y: i32| {
        walkable(st.tile_at(layer, x, y)) && st.bomb_on(layer, x, y).is_none_or(|k| st.bombs[k].pass & (1 << i) != 0)
    };
    let monster = |x: i32, y: i32| layer == Layer::Ground && st.monsters.iter().any(|m| m.solid() && m.cells().contains(&(x, y)));
    (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| stand(x, y))
        .min_by_key(|&(x, y)| {
            let c = lidx(layer, x, y);
            let calm = st.flames[c] == 0 && st.items[c] != Some(Item::Skull);
            let rank = if monster(x, y) { 2 } else if calm { 0 } else { 1 };
            let (dx, dy) = (center(x) as i64 - px, center(y) as i64 - py);
            (rank, dx * dx + dy * dy)
        })
}

/// Moves a dead player's ghost: through walls, crates and bombs, up to the
/// middle of the board's outermost cells.
fn haunt(p: &mut Player) {
    let from = (p.x, p.y);
    if let Some(d) = p.input.dir {
        let (dx, dy) = d.delta();
        p.facing = d;
        p.x = (p.x + dx * GHOST_SPEED).clamp(center(0), center(W - 1));
        p.y = (p.y + dy * GHOST_SPEED).clamp(center(0), center(H - 1));
    }
    p.moving = (p.x, p.y) != from;
}

/// Player `i` jumps the way it faces, over anything, to the furthest cell
/// within BLINK_CELLS it can stand on. With none it keeps the jump.
fn blink(st: &mut State, i: usize) -> bool {
    if st.players[i].blinks == 0 {
        return false;
    }
    let Some((x, y)) = blink_cell(st, i, st.players[i].facing) else { return false };
    let p = &mut st.players[i];
    p.blinks -= 1;
    p.x = center(x);
    p.y = center(y);
    true
}

/// Where a jump of player `i` in direction `d` would end.
pub(crate) fn blink_cell(st: &State, i: usize, d: Dir) -> Option<(i32, i32)> {
    let (tx, ty) = st.player_tile(i);
    let (dx, dy) = d.delta();
    let layer = st.players[i].layer;
    (BLINK_MIN..=BLINK_CELLS).rev().map(|n| (tx + dx * n, ty + dy * n)).find(|&(x, y)| {
        in_bounds(x, y)
            && st.tile_at(layer, x, y) == Tile::Floor
            && st.bomb_on(layer, x, y).is_none()
            && st.flames[lidx(layer, x, y)] == 0
            && (layer != Layer::Ground || !st.monsters.iter().any(|m| m.solid() && m.cells().contains(&(x, y))))
    })
}

/// Places a bomb where player `i` stands, if it can.
fn place_bomb(st: &mut State, i: usize) -> bool {
    let (tx, ty) = st.player_tile(i);
    let p = &st.players[i];
    let layer = p.layer;
    // plain floor only: a bomb on stairs or a hole would be walked into from the other layer
    if st.tile_at(layer, tx, ty) != Tile::Floor || st.bomb_on(layer, tx, ty).is_some() || st.active_bombs(i) >= p.bombs as usize {
        return false;
    }
    let mut pass = 0u8;
    for (j, q) in st.players.iter().enumerate() {
        if q.alive && q.layer == layer && overlaps(q, tx, ty) {
            pass |= 1 << j;
        }
    }
    let bomb = Bomb {
        id: st.next_bomb,
        owner: i as u8,
        tx: tx as u8,
        ty: ty as u8,
        fuse: if p.remote { REMOTE_FUSE } else { FUSE_TICKS },
        range: p.reach(),
        pass,
        slide: None,
        off: 0,
        fly: 0,
        from: (tx as u8, ty as u8),
        remote: p.remote,
        layer: p.layer,
    };
    st.next_bomb = st.next_bomb.wrapping_add(1);
    st.bombs.push(bomb);
    true
}

/// Player `i` throws the bomb on cell (tx, ty) the way it faces: over
/// anything, to the first free cell THROW_CELLS or more away.
fn throw_bomb(st: &mut State, i: usize, tx: i32, ty: i32) -> bool {
    let Some(k) = st.bomb_on(st.players[i].layer, tx, ty) else { return false };
    let b = &st.bombs[k];
    if b.fly > 0 || b.slide.is_some() {
        return false;
    }
    let (dx, dy) = st.players[i].facing.delta();
    let Some((x, y)) = (THROW_CELLS..)
        .map(|d| (tx + dx * d, ty + dy * d))
        .take_while(|&(x, y)| in_bounds(x, y))
        .find(|&(x, y)| !roll_blocked(st, k, x, y))
    else {
        return false;
    };
    let b = &mut st.bombs[k];
    b.from = (b.tx, b.ty);
    b.tx = x as u8;
    b.ty = y as u8;
    b.fly = THROW_TICKS;
    b.pass = 0;
    true
}

/// Thrown bombs come down. Players they land on may walk off them; one
/// that lands in fire goes off.
fn fly_bombs(st: &mut State) {
    for k in 0..st.bombs.len() {
        if st.bombs[k].fly == 0 {
            continue;
        }
        st.bombs[k].fly -= 1;
        if st.bombs[k].fly > 0 {
            continue;
        }
        let (tx, ty, layer) = (st.bombs[k].tx as i32, st.bombs[k].ty as i32, st.bombs[k].layer);
        let mut pass = 0u8;
        for (j, q) in st.players.iter().enumerate() {
            if q.alive && q.layer == layer && overlaps(q, tx, ty) {
                pass |= 1 << j;
            }
        }
        let burning = st.flames[lidx(layer, tx, ty)] > 0;
        let b = &mut st.bombs[k];
        b.pass = pass;
        if burning {
            b.fuse = b.fuse.min(1);
        }
    }
}

/// A player with the kick, lined up with a bomb right ahead and up against
/// it, sends it rolling away if the cell beyond is free.
fn kick(st: &mut State, i: usize, d: Dir) {
    let p = &st.players[i];
    let (tx, ty) = st.player_tile(i);
    let (dx, dy) = d.delta();
    let (along, across) = if dx != 0 { (p.x - center(tx), p.y - center(ty)) } else { (p.y - center(ty), p.x - center(tx)) };
    if across.abs() >= CORNER_MIN || along * (dx + dy) < 0 {
        return;
    }
    let (bx, by) = (tx + dx, ty + dy);
    let Some(k) = st.bomb_on(st.players[i].layer, bx, by) else { return };
    let b = &st.bombs[k];
    if b.slide.is_some() || b.fly > 0 || b.pass & (1 << i) != 0 || roll_blocked(st, k, bx + dx, by + dy) {
        return;
    }
    st.bombs[k].slide = Some(d);
}

/// Whether bomb `k` cannot roll into cell (tx, ty).
fn roll_blocked(st: &State, k: usize, tx: i32, ty: i32) -> bool {
    let layer = st.bombs[k].layer;
    // nor onto stairs or into a hole
    st.tile_at(layer, tx, ty) != Tile::Floor
        || st.bombs.iter().enumerate().any(|(j, b)| j != k && b.layer == layer && (b.tx as i32, b.ty as i32) == (tx, ty))
        || st.players.iter().any(|q| q.alive && q.layer == layer && overlaps(q, tx, ty))
        || (layer == Layer::Ground && st.monsters.iter().any(|m| m.solid() && m.cells().contains(&(tx, ty))))
}

/// Kicked bombs roll on, cell by cell, until something is in the way. One
/// that rolls into fire goes off.
fn roll_bombs(st: &mut State) {
    for k in 0..st.bombs.len() {
        let Some(d) = st.bombs[k].slide else { continue };
        let (dx, dy) = d.delta();
        let (tx, ty, was) = (st.bombs[k].tx as i32, st.bombs[k].ty as i32, st.bombs[k].off);
        let off = was + KICK_SPEED;
        // past the centre only toward a free cell; on into it only if still free
        if (was <= 0 && off > 0 || off > HALF) && roll_blocked(st, k, tx + dx, ty + dy) {
            let b = &mut st.bombs[k];
            b.slide = None;
            b.off = 0;
            continue;
        }
        let b = &mut st.bombs[k];
        if off > HALF {
            b.tx = (tx + dx) as u8;
            b.ty = (ty + dy) as u8;
            b.off = off - TILE;
            if st.flames[lidx(b.layer, tx + dx, ty + dy)] > 0 {
                b.fuse = b.fuse.min(1);
            }
        } else {
            b.off = off;
        }
    }
}

/// Moves player `pid` one tick in direction `d` along the grid lanes and
/// returns its new centre. A player turning between lanes first slides to
/// the lane centre; one blocked near a corner slides toward the open lane.
fn compute_move(st: &State, pid: usize, d: Dir, speed: i32) -> (i32, i32) {
    let p = &st.players[pid];
    let (dx, dy) = d.delta();
    if dx != 0 {
        move_axis(st, pid, p.x, p.y, dx, speed, true)
    } else {
        let (b, a) = move_axis(st, pid, p.y, p.x, dy, speed, false);
        (a, b)
    }
}

/// `a` is the coordinate along the move, `b` the perpendicular one.
/// Returns (a, b).
fn move_axis(st: &State, pid: usize, a: i32, b: i32, da: i32, speed: i32, along_x: bool) -> (i32, i32) {
    let solid = |ta: i32, tb: i32| {
        if along_x { st.solid_for(ta, tb, pid) } else { st.solid_for(tb, ta, pid) }
    };
    let approach = |a: i32, ca: i32, s: i32| {
        if da > 0 && a < ca {
            (a + s).min(ca)
        } else if da < 0 && a > ca {
            (a - s).max(ca)
        } else {
            a
        }
    };
    let (mut a, mut b, mut s) = (a, b, speed);
    let ta = tile_of(a);
    let tb = tile_of(b);
    let cb = center(tb);
    let off = b - cb;
    if off != 0 {
        if !solid(ta + da, tb) {
            let m = s.min(off.abs());
            b -= off.signum() * m;
            s -= m;
            if b != cb {
                return (a, b);
            }
        } else {
            let side = off.signum();
            if off.abs() >= CORNER_MIN && !solid(ta, tb + side) && !solid(ta + da, tb + side) {
                return (a, b + side * s);
            }
            return (approach(a, center(ta), s), b);
        }
    }
    if s == 0 {
        return (a, b);
    }
    if solid(ta + da, tb) {
        return (approach(a, center(ta), s), b);
    }
    a += da * s;
    let nta = tile_of(a);
    if nta != ta && solid(nta + da, tb) {
        let nca = center(nta);
        a = if da > 0 { a.min(nca) } else { a.max(nca) };
    }
    (a, b)
}

fn release_bomb_passes(st: &mut State) {
    for b in &mut st.bombs {
        for (j, p) in st.players.iter().enumerate() {
            if b.pass & (1 << j) != 0 && (!p.alive || !overlaps(p, b.tx as i32, b.ty as i32)) {
                b.pass &= !(1 << j);
            }
        }
    }
}

/// What a power-up is, out of 100, in a battle.
pub const BATTLE_ODDS: [(Item, u32); 13] = [
    (Item::BombUp, 21),
    (Item::RangeUp, 19),
    (Item::SpeedUp, 12),
    (Item::Needle, 7),
    (Item::Kick, 7),
    (Item::Shield, 5),
    (Item::Glove, 5),
    (Item::RangeMax, 6),
    (Item::Remote, 5),
    (Item::Blink, 3),
    (Item::Skull, 5),
    (Item::Plane, 2),
    (Item::Burrow, 3),
];
/// Against a boss: firepower and shields, no traps, fewer tricks to play on
/// one another.
pub const BOSS_ODDS: [(Item, u32); 13] = [
    (Item::BombUp, 23),
    (Item::RangeUp, 19),
    (Item::SpeedUp, 13),
    (Item::Needle, 8),
    (Item::Kick, 4),
    (Item::Shield, 11),
    (Item::Glove, 3),
    (Item::RangeMax, 7),
    (Item::Remote, 4),
    (Item::Blink, 3),
    (Item::Skull, 0),
    (Item::Plane, 2),
    (Item::Burrow, 3),
];

fn roll_item(st: &mut State) -> Option<Item> {
    roll_item_with(st, 45)
}

/// A random item `chance` percent of the time.
fn roll_item_with(st: &mut State, chance: u32) -> Option<Item> {
    if st.rand() % 100 >= chance {
        return None;
    }
    let odds = st.mode.rules().item_odds();
    let mut roll = st.rand() % 100;
    for &(item, share) in odds {
        if roll < share {
            return Some(item);
        }
        roll -= share;
    }
    None
}

fn explode_bombs(st: &mut State) {
    for b in st.bombs.iter_mut().filter(|b| b.fly == 0) {
        b.fuse = b.fuse.saturating_sub(1);
    }
    if !st.bombs.iter().any(|b| b.fuse == 0) {
        return;
    }
    let n = st.bombs.len();
    let mut done = vec![false; n];
    let mut queue: std::collections::VecDeque<usize> = (0..n).filter(|&k| st.bombs[k].fuse == 0).collect();
    let mut revealed = vec![false; LAYERS * CELLS];
    while let Some(k) = queue.pop_front() {
        if done[k] {
            continue;
        }
        done[k] = true;
        let (bx, by, range) = (st.bombs[k].tx as i32, st.bombs[k].ty as i32, st.bombs[k].range as i32);
        let foe = st.bombs[k].owner == BOSS_OWNER;
        let layer = st.bombs[k].layer;
        ignite(st, lidx(layer, bx, by), FLAME_CENTER, foe, &revealed);
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let shape = if dx != 0 { FLAME_H } else { FLAME_V };
            for r in 1..=range {
                let (cx, cy) = (bx + dx * r, by + dy * r);
                if !in_bounds(cx, cy) {
                    break;
                }
                let c = lidx(layer, cx, cy);
                match st.tiles[c] {
                    Tile::Wall | Tile::Void => break,
                    // a crate takes the blast and goes with it: its cell does not
                    // burn on, which hurt whoever stepped in where it had been
                    Tile::Crate => {
                        st.tiles[c] = Tile::Floor;
                        revealed[c] = true;
                        st.items[c] = roll_item(st);
                        break;
                    }
                    // one broken this tick still stops the other blasts of the chain
                    Tile::Floor | Tile::Stairs | Tile::Hole if revealed[c] => break,
                    Tile::Floor | Tile::Stairs | Tile::Hole => {
                        if let Some(j) = (0..n).find(|&j| {
                            !done[j] && st.bombs[j].fly == 0 && st.bombs[j].layer == layer && st.bombs[j].tx as i32 == cx && st.bombs[j].ty as i32 == cy
                        }) {
                            st.bombs[j].fuse = 0;
                            queue.push_back(j);
                            ignite(st, c, shape, foe, &revealed);
                            break;
                        }
                        ignite(st, c, shape, foe, &revealed);
                    }
                }
            }
        }
    }
    let mut k = 0;
    st.bombs.retain(|_| {
        let keep = !done[k];
        k += 1;
        keep
    });
}

/// Sets cell `c` on fire. `foe` marks the boss's fire; a cell that any
/// player's bomb also burns hurts monsters. Lava there is blown away.
fn ignite(st: &mut State, c: usize, shape: u8, foe: bool, revealed: &[bool]) {
    st.flame_foe[c] = if st.flames[c] > 0 { st.flame_foe[c] && foe } else { foe };
    st.flames[c] = FLAME_TICKS;
    st.flame_shape[c] = st.flame_shape[c] & !FLAME_LAVA | shape;
    if !revealed[c] {
        st.items[c] = None;
    }
}

fn resolve_players(st: &mut State) {
    for p in st.players.iter_mut().filter(|p| p.alive) {
        p.invuln = p.invuln.saturating_sub(1);
        p.boost = p.boost.saturating_sub(1);
        p.slow = p.slow.saturating_sub(1);
        p.dizzy = p.dizzy.saturating_sub(1);
        if p.frozen > 0 {
            p.frozen -= 1;
            if p.frozen == 0 {
                p.thaw = THAW_TICKS;
            }
        } else {
            p.thaw = p.thaw.saturating_sub(1);
        }
        p.webbed = p.webbed.saturating_sub(1);
        let c = lidx(p.layer, tile_of(p.x), tile_of(p.y));
        if p.trapped > 0 {
            p.trapped -= 1;
            if p.trapped == 0 {
                p.alive = false;
            }
        } else if p.invuln == 0 && st.flames[c] > 0 {
            p.hit();
        }
    }
    for i in 0..st.players.len() {
        let p = &st.players[i];
        if !p.alive || p.trapped > 0 {
            continue;
        }
        let c = lidx(p.layer, tile_of(p.x), tile_of(p.y));
        if let Some(item) = st.items[c].take() {
            let luck = if item == Item::Skull { st.rand() } else { 0 };
            st.players[i].gain(item, luck);
        }
    }
    // A free enemy touching a bubble pops it; a free teammate frees the player.
    for i in 0..st.players.len() {
        let t = &st.players[i];
        if !t.alive || t.trapped == 0 {
            continue;
        }
        let mut popped = false;
        let mut rescued = false;
        for (j, q) in st.players.iter().enumerate() {
            if j == i || !q.alive || q.trapped > 0 || q.layer != t.layer {
                continue;
            }
            if (q.x - t.x).abs() < TOUCH && (q.y - t.y).abs() < TOUCH {
                if q.team == t.team { rescued = true } else { popped = true }
            }
        }
        let t = &mut st.players[i];
        if popped {
            t.alive = false;
            t.trapped = 0;
        } else if rescued {
            t.trapped = 0;
            t.invuln = INVULN_TICKS;
        }
    }
}

/// A player who just lost a life with more left waits to come back.
fn count_lives(st: &mut State) {
    for i in 0..st.players.len() {
        let p = &mut st.players[i];
        if !p.alive && p.respawn == 0 && p.lives > 0 {
            p.lives -= 1;
            (p.boost, p.slow, p.dizzy) = (0, 0, 0);
            if p.lives > 0 {
                p.respawn = RESPAWN_TICKS;
            } else {
                scatter(st, i);
            }
        }
    }
}

/// Some of what player `i`, now out for good, had picked up falls on the
/// free cells around it.
fn scatter(st: &mut State, i: usize) {
    let mut bag = st.players[i].belongings();
    let (tx, ty) = st.player_tile(i);
    let layer = st.players[i].layer;
    let mut cells: Vec<(i32, u32, usize)> = Vec::new();
    for (dy, dx) in (-DEATH_REACH..=DEATH_REACH).flat_map(|dy| (-DEATH_REACH..=DEATH_REACH).map(move |dx| (dy, dx))) {
        let (x, y) = (tx + dx, ty + dy);
        if in_bounds(x, y) && st.tile_at(layer, x, y) == Tile::Floor && st.bomb_on(layer, x, y).is_none() {
            let c = lidx(layer, x, y);
            if st.items[c].is_none() && st.flames[c] == 0 {
                cells.push((dx * dx + dy * dy, st.rand(), c));
            }
        }
    }
    cells.sort_unstable();
    for (_, _, c) in cells.into_iter().take(DEATH_DROPS) {
        if bag.is_empty() {
            break;
        }
        let k = st.rand() as usize % bag.len();
        st.items[c] = Some(bag.swap_remove(k));
    }
}

/// Players whose wait is over come back home, briefly safe.
fn revive(st: &mut State) {
    for p in st.players.iter_mut().filter(|p| !p.alive && p.respawn > 0) {
        p.respawn -= 1;
        if p.respawn == 0 {
            p.alive = true;
            p.trapped = 0;
            p.invuln = RESPAWN_INVULN;
            p.x = center(p.home.0 as i32);
            p.y = center(p.home.1 as i32);
            p.layer = Layer::Ground;
            p.facing = Dir::Down;
        }
    }
}

fn check_round_end(st: &mut State) {
    if let Some(winner) = st.mode.rules().outcome(st) {
        st.phase = Phase::Over { winner, left: OVER_TICKS };
    }
}

#[cfg(test)]
mod tests;
