//! The effects the page keeps between frames: deaths, broken crates, sparkles.

use super::*;

// ---------------------------------------------------------------- effects

pub(super) struct Death {
    pub(super) player: usize,
    pub(super) hero: usize,
    pub(super) gx: f64,
    pub(super) gy: f64,
    pub(super) start: f64,
    pub(super) layer: Level,
}

/// A jump: from where, to where, when, and on which layer.
pub(super) type Jump = ((f64, f64), (f64, f64), f64, Level);

/// Animations the simulation has no state for (a crate breaking, a hero
/// fading out), started by comparing each frame's state with the last.
#[derive(Default)]
pub struct Fx {
    pub(super) tick: u32,
    pub(super) tiles: Vec<Tile>,
    pub(super) items: Vec<Option<Item>>,
    pub(super) alive: Vec<bool>,
    pub(super) bombs: Vec<u32>,
    /// Crates breaking: their cell (`lidx`) and when.
    pub(super) breaks: Vec<(usize, f64)>,
    pub(super) deaths: Vec<Death>,
    pub(super) placed: Vec<f64>,
    /// When each player last kicked a bomb, and last threw one.
    pub(super) kicked: Vec<f64>,
    pub(super) thrown: Vec<f64>,
    /// Where each player stood and how many jumps it had, last frame.
    pub(super) stood: Vec<(f64, f64, u8)>,
    /// Jumps lately made: from where, to where, when, and on which layer.
    pub(super) blinks: Vec<Jump>,
    /// Bombs last frame: id, rolling, in the air.
    pub(super) moves: Vec<(u32, bool, bool)>,
    /// Items picked up: where, when, and on which layer.
    pub(super) sparkles: Vec<(f64, f64, f64, Level)>,
    /// Bombs the boss threw and when they appeared.
    pub(super) drops: Vec<(u32, f64)>,
}

impl Fx {
    pub fn update(&mut self, st: &State, now: f64) {
        let fresh = self.tiles.len() != st.tiles.len() || st.tick < self.tick || self.alive.len() != st.players.len();
        if fresh {
            self.breaks.clear();
            self.deaths.clear();
            self.sparkles.clear();
            self.drops.clear();
            self.blinks.clear();
            self.placed = vec![f64::MIN; st.players.len()];
            self.kicked = vec![f64::MIN; st.players.len()];
            self.thrown = vec![f64::MIN; st.players.len()];
        } else {
            for c in 0..st.tiles.len() {
                if self.tiles[c] == Tile::Crate && st.tiles[c] == Tile::Floor {
                    self.breaks.push((c, now));
                }
                if self.items[c].is_some() && st.items[c].is_none() && st.flames[c] == 0 {
                    let (gx, gy) = cell_center(c % CELLS);
                    self.sparkles.push((gx, gy, now, Level::of(c)));
                }
            }
            for (p, &(gx, gy, had)) in st.players.iter().zip(&self.stood) {
                let to = (units_to_tiles(p.x), units_to_tiles(p.y));
                if p.alive && p.blinks < had && (to.0 - gx).abs() + (to.1 - gy).abs() > 1.0 {
                    self.blinks.push(((gx, gy), to, now, p.layer));
                }
            }
            for (i, p) in st.players.iter().enumerate() {
                if self.alive[i] && !p.alive {
                    let (gx, gy) = (units_to_tiles(p.x), units_to_tiles(p.y));
                    self.deaths.push(Death { player: i, hero: p.hero as usize, gx, gy, start: now, layer: p.layer });
                }
            }
            for b in &st.bombs {
                if self.bombs.contains(&b.id) {
                    continue;
                }
                if b.owner == BOSS_OWNER {
                    self.drops.push((b.id, now));
                } else if let Some(t) = self.placed.get_mut(b.owner as usize) {
                    *t = now;
                }
            }
            for b in &st.bombs {
                let (rolled, flew) = self.moves.iter().find(|m| m.0 == b.id).map_or((false, false), |m| (m.1, m.2));
                if let Some(d) = b.slide.filter(|_| !rolled) {
                    // whoever stands behind it facing that way
                    let (dx, dy) = d.delta();
                    let from = (b.tx as i32 - dx, b.ty as i32 - dy);
                    if let Some(i) = nearest_facing(st, from, d) {
                        self.kicked[i] = now;
                    }
                }
                if b.fly > 0 && !flew && b.owner != BOSS_OWNER {
                    let (fx, fy) = (b.from.0 as i32, b.from.1 as i32);
                    let (dx, dy) = ((b.tx as i32 - fx).signum(), (b.ty as i32 - fy).signum());
                    let d = Dir::ALL.into_iter().find(|d| d.delta() == (dx, dy)).unwrap_or(Dir::Down);
                    if let Some(i) = nearest_facing(st, (fx, fy), d) {
                        self.thrown[i] = now;
                    }
                }
            }
        }
        self.tick = st.tick;
        self.tiles.clone_from(&st.tiles);
        self.items.clone_from(&st.items);
        self.alive = st.players.iter().map(|p| p.alive).collect();
        self.stood = st.players.iter().map(|p| (units_to_tiles(p.x), units_to_tiles(p.y), p.blinks)).collect();
        self.blinks.retain(|b| now - b.2 < BLINK_MS);
        self.bombs = st.bombs.iter().map(|b| b.id).collect();
        self.moves = st.bombs.iter().map(|b| (b.id, b.slide.is_some(), b.fly > 0)).collect();
        self.breaks.retain(|b| now - b.1 < BREAK_MS);
        self.deaths.retain(|d| now - d.start < DEATH_MS && !st.players.get(d.player).is_some_and(|p| p.alive));
        self.sparkles.retain(|s| now - s.2 < SPARKLE_MS);
        self.drops.retain(|d| now - d.1 < DROP_MS);
    }

    /// How far (1 → 0) bomb `id` still has to fall.
    pub(super) fn falling(&self, id: u32, now: f64) -> f64 {
        self.drops.iter().find(|d| d.0 == id).map_or(0.0, |d| (1.0 - (now - d.1) / DROP_MS).clamp(0.0, 1.0))
    }
}

