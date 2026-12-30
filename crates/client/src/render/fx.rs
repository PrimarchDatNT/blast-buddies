//! The effects the page keeps between frames: deaths, broken crates, sparkles.

use super::*;

// ---------------------------------------------------------------- effects

/// A state at most this many ticks older than the last one drawn belongs to
/// the same round; further back is a new one.
const BEHIND: u32 = 12;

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

/// A hero going into the ground (or, not `down`, coming out of it), and when.
pub(super) struct Dive {
    player: usize,
    down: bool,
    start: f64,
}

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
    /// Who was digging under the ground last frame, who lately went in or came
    /// out, and where those down there have been: who, where, when.
    pub(super) dug: Vec<bool>,
    pub(super) dives: Vec<Dive>,
    pub(super) trails: Vec<(usize, f64, f64, f64)>,
}

impl Fx {
    pub fn update(&mut self, st: &State, now: f64) {
        self.expire(now);
        let other = self.tiles.len() != st.tiles.len() || self.alive.len() != st.players.len();
        // A snapshot can put the page a few ticks back. That is still the same
        // round: what it brings is picked up once the ticks have caught up.
        if !other && (1..=BEHIND).contains(&self.tick.saturating_sub(st.tick)) {
            return;
        }
        let fresh = other || st.tick < self.tick;
        if fresh {
            self.breaks.clear();
            self.deaths.clear();
            self.sparkles.clear();
            self.drops.clear();
            self.blinks.clear();
            self.dives.clear();
            self.trails.clear();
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
                if p.alive && p.trapped == 0 && p.burrowing() != self.dug[i] {
                    self.dives.retain(|d| d.player != i);
                    self.dives.push(Dive { player: i, down: p.burrowing(), start: now });
                }
                if p.burrowing() {
                    let (gx, gy) = (units_to_tiles(p.x), units_to_tiles(p.y));
                    let last = self.trails.iter().rev().find(|t| t.0 == i);
                    if last.is_none_or(|t| (t.1 - gx).abs() + (t.2 - gy).abs() >= TRAIL_STEP) {
                        self.trails.push((i, gx, gy, now));
                    }
                }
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
        self.dug = st.players.iter().map(|p| p.burrowing()).collect();
        self.stood = st.players.iter().map(|p| (units_to_tiles(p.x), units_to_tiles(p.y), p.blinks)).collect();
        self.bombs = st.bombs.iter().map(|b| b.id).collect();
        self.moves = st.bombs.iter().map(|b| (b.id, b.slide.is_some(), b.fly > 0)).collect();
        self.deaths.retain(|d| !st.players.get(d.player).is_some_and(|p| p.alive));
    }

    /// Drops the effects that have run their time.
    fn expire(&mut self, now: f64) {
        self.blinks.retain(|b| now - b.2 < BLINK_MS);
        self.breaks.retain(|b| now - b.1 < BREAK_MS);
        self.deaths.retain(|d| now - d.start < DEATH_MS);
        self.sparkles.retain(|s| now - s.2 < SPARKLE_MS);
        self.drops.retain(|d| now - d.1 < DROP_MS);
        self.dives.retain(|d| now - d.start < DIVE_MS);
        self.trails.retain(|t| now - t.3 < TRAIL_MS);
    }

    /// How far (0..1) hero `i` is on its way into the ground, or out of it, if
    /// it is on it.
    pub(super) fn dive(&self, i: usize, down: bool, now: f64) -> Option<f64> {
        let d = self.dives.iter().find(|d| d.player == i && d.down == down)?;
        Some(((now - d.start) / DIVE_MS).clamp(0.0, 1.0)).filter(|&k| k < 1.0)
    }

    /// Where hero `i` has lately dug, and how long ago (0..1).
    pub(super) fn trail(&self, i: usize, now: f64) -> Vec<(f64, f64, f64)> {
        self.trails.iter().filter(|t| t.0 == i).map(|t| (t.1, t.2, ((now - t.3) / TRAIL_MS).clamp(0.0, 1.0))).collect()
    }

    /// How far (1 → 0) bomb `id` still has to fall.
    pub(super) fn falling(&self, id: u32, now: f64) -> f64 {
        self.drops.iter().find(|d| d.0 == id).map_or(0.0, |d| (1.0 - (now - d.1) / DROP_MS).clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Mode, PlayerSpec, maps, new_game, step};

    const PLAYERS: [PlayerSpec; 2] = [PlayerSpec { team: 0, hero: 0, skin: 0 }, PlayerSpec { team: 1, hero: 1, skin: 0 }];

    /// Two states of one round, the second a tick further, as the page last
    /// drew it and as it would have been a tick before.
    fn round() -> (State, State) {
        let mut st = new_game(maps::first(Mode::Battle), 3, &PLAYERS);
        for _ in 0..300 {
            step(&mut st, &[]);
        }
        let mut ahead = st.clone();
        step(&mut ahead, &[]);
        (st, ahead)
    }

    #[test]
    fn a_snapshot_a_tick_behind_keeps_the_effects() {
        let (mut st, ahead) = round();
        let mut fx = Fx::default();
        fx.update(&ahead, 0.0);
        // the server's word on the tick before: a player is out, a crate broken
        st.players[1].alive = false;
        let c = st.tiles.iter().position(|t| *t == Tile::Crate).unwrap();
        st.tiles[c] = Tile::Floor;
        fx.update(&st, 16.0);
        st.tick = ahead.tick;
        fx.update(&st, 32.0);
        assert_eq!((fx.deaths.len(), fx.breaks.len()), (1, 1));
    }

    /// A hero digging in is seen going down, then leaves a trail where it
    /// digs, and is seen coming up; the old trail closes.
    #[test]
    fn a_digger_is_seen_going_in_and_out() {
        let (mut st, _) = round();
        let mut fx = Fx::default();
        fx.update(&st, 0.0);
        let next = |st: &mut State, fx: &mut Fx, now: f64| {
            st.tick += 1;
            fx.update(st, now);
        };
        (st.players[1].dug, st.players[1].layer) = (100, Level::Under);
        next(&mut st, &mut fx, 10.0);
        assert_eq!((fx.dive(1, true, 10.0 + DIVE_MS / 2.0), fx.dive(1, false, 10.0), fx.dive(0, true, 10.0)), (Some(0.5), None, None));
        next(&mut st, &mut fx, 20.0);
        assert_eq!(fx.trail(1, 20.0).len(), 1, "it has not moved");
        for k in 1..=4 {
            st.players[1].x += TILE / 4;
            next(&mut st, &mut fx, 20.0 + k as f64);
        }
        assert_eq!(fx.trail(1, 30.0).len(), 5);
        (st.players[1].dug, st.players[1].layer) = (0, Level::Ground);
        next(&mut st, &mut fx, 300.0);
        assert!(fx.dive(1, false, 301.0).is_some() && fx.dive(1, true, 301.0).is_none());
        next(&mut st, &mut fx, 24.0 + TRAIL_MS);
        assert!(fx.trail(1, 24.0 + TRAIL_MS).is_empty() && fx.dive(1, false, 24.0 + TRAIL_MS).is_none());
    }

    #[test]
    fn effects_run_out_while_the_page_is_behind() {
        let (st, mut ahead) = round();
        let mut fx = Fx::default();
        fx.update(&ahead, 0.0);
        ahead.tick += 1;
        ahead.players[1].alive = false;
        fx.update(&ahead, 16.0);
        fx.update(&st, 32.0);
        assert_eq!(fx.deaths.len(), 1);
        fx.update(&st, 16.0 + DEATH_MS);
        assert!(fx.deaths.is_empty());
    }

    #[test]
    fn a_new_round_starts_without_the_last_ones_effects() {
        let (_, mut st) = round();
        let mut fx = Fx::default();
        fx.update(&st, 0.0);
        st.players[1].alive = false;
        fx.update(&st, 16.0);
        assert_eq!(fx.deaths.len(), 1);
        fx.update(&new_game(maps::first(Mode::Battle), 4, &PLAYERS), 32.0);
        assert!(fx.deaths.is_empty());
    }
}
