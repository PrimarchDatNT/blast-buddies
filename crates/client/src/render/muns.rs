//! Mun on the board: what the game does to a hero, told to the body in motion that
//! is drawn for it (`crate::mun`), frame by frame.

use super::*;
use crate::mun::{Drive, MUN, Mood, Mun};
use bb_sim::{FROZEN_TICKS, speed_units};

/// How near what it looks at is, in cells.
const SEES: f64 = 4.5;
/// A bomb about to reach it frightens it this many ticks before it goes off, and for
/// this many seconds at the least.
const FRIGHT_TICKS: u16 = 51;
const FRIGHT: f64 = 0.45;
/// How near a trapped foe is for it to get ready to pounce, in cells.
const POUNCES: f64 = 3.0;
/// How long it starts at the cold before the ice holds it, in ticks.
const CHILL_TICKS: u16 = 14;

/// The body of one player's Mun, and where the player was when it last moved.
pub(super) struct Body {
    mun: Mun,
    at: (i32, i32),
    tick: u32,
    dir: Dir,
}

impl Fx {
    /// Moves every Mun and every fin on to `v.time`. To be called once a frame, after `update`.
    pub fn animate(&mut self, v: &View) {
        let dt = ((v.time - self.animated) / 1000.0).clamp(0.0, 0.1);
        self.animated = v.time;
        self.swim(v, dt);
        self.stir(v, dt);
        let st = v.st;
        let fresh = self.bodies.len() != st.players.len();
        if fresh {
            self.bodies = st.players.iter().map(|_| None).collect();
        }
        for (i, p) in st.players.iter().enumerate() {
            let dying = self.deaths.iter().any(|d| d.player == i);
            if p.hero as usize != MUN || !(p.alive || dying) {
                self.bodies[i] = None;
                continue;
            }
            let new = || Body { mun: Mun::new(i as f64 + 1.0, p.facing), at: (p.x, p.y), tick: st.tick, dir: p.facing };
            let missing = self.bodies[i].is_none();
            let b = self.bodies[i].get_or_insert_with(new);
            let jumped = self.blinks.iter().any(|j| j.player == i && j.start == v.time);
            if jumped || p.alive && ((missing && !fresh) || b.mun.mood() == Mood::Out) {
                b.mun.rise();
            }
            for (t, high) in [(self.placed[i], false), (self.kicked[i], false), (self.thrown[i], true)] {
                if t == v.time {
                    b.mun.paw(high);
                }
            }
            if p.frozen == 0 || p.frozen > FROZEN_TICKS - CHILL_TICKS {
                let d = drive(st, i, b);
                b.mun.step(dt, &d);
            }
            (b.at, b.tick) = ((p.x, p.y), st.tick);
        }
    }

    /// The body to draw for player `i`, if it plays Mun.
    pub(super) fn mun(&self, i: usize) -> Option<&Mun> {
        self.bodies.get(i)?.as_ref().map(|b| &b.mun)
    }
}

/// The way `p` faces. Sliding round a corner it keeps on the way it was going until it is in
/// the new lane; when it went too far and is drawn back, or slides from standing, it goes
/// straight round to where its keys point, or its head would whip round for a few frames.
fn way(p: &Player, b: &Body, tick: u32) -> Dir {
    let ticks = tick.wrapping_sub(b.tick);
    if ticks == 0 {
        // nothing new since the last frame
        return b.dir;
    }
    let (dx, dy) = (p.x - b.at.0, p.y - b.at.1);
    let (fx, _) = p.facing.delta();
    let (along, across) = if fx != 0 { (dx, dy) } else { (dy, dx) };
    // further than it can walk is the server's word on where it is
    if ticks > 4 || along != 0 || across == 0 || across.abs() > p.pace() * ticks as i32 {
        return p.facing;
    }
    let slide = match (fx != 0, across > 0) {
        (true, true) => Dir::Down,
        (true, false) => Dir::Up,
        (false, true) => Dir::Right,
        (false, false) => Dir::Left,
    };
    if slide == b.dir { slide } else { p.facing }
}

/// What moves the Mun of player `i` now.
fn drive(st: &State, i: usize, b: &mut Body) -> Drive {
    let p = &st.players[i];
    let free = p.alive && p.trapped == 0 && !p.held_fast() && st.phase == Phase::Playing;
    let going = free && (p.moving || p.input.dir.is_some());
    b.dir = if going { way(p, b, st.tick) } else { p.facing };
    let ((dx, dy), pace) = (b.dir.delta(), p.pace() as f64 / TILE as f64 * TICK_HZ as f64);
    let (slowest, quickest) = (speed_units(0) as f64, speed_units(bb_sim::MAX_SPEED) as f64);
    Drive {
        v: if going && p.moving { (dx as f64 * pace, dy as f64 * pace) } else { (0.0, 0.0) },
        dir: b.dir,
        going,
        blocked: going && !p.moving,
        fast: ((p.pace() as f64 - slowest) / (quickest - slowest)).clamp(0.0, 1.0),
        look: watched(st, i),
        mood: mood(st, i, going, &b.mun),
    }
}

/// From player `i` to (x, y), in cells.
fn from_it(st: &State, i: usize, x: i32, y: i32) -> (f64, f64) {
    let p = &st.players[i];
    (units_to_tiles(x - p.x), units_to_tiles(y - p.y))
}

fn near((x, y): (f64, f64)) -> f64 {
    x.hypot(y)
}

/// What its eyes are on: the nearest bomb, or else the nearest other hero.
fn watched(st: &State, i: usize) -> Option<(f64, f64)> {
    let p = &st.players[i];
    let nearest = |list: &mut dyn Iterator<Item = (f64, f64)>| list.filter(|&d| near(d) < SEES).min_by(|a, b| near(*a).total_cmp(&near(*b)));
    let mut bombs = st.bombs.iter().filter(|b| b.layer == p.layer).map(|b| from_it(st, i, bb_sim::center(b.tx as i32), bb_sim::center(b.ty as i32)));
    let mut others = st.players.iter().enumerate().filter(|(k, q)| *k != i && q.alive && q.layer == p.layer && !q.burrowing()).map(|(_, q)| from_it(st, i, q.x, q.y));
    nearest(&mut bombs).or_else(|| nearest(&mut others))
}

/// Whether a bomb about to go off lies in line with player `i` and within its reach.
fn in_danger(st: &State, i: usize) -> bool {
    let p = &st.players[i];
    let (tx, ty) = st.player_tile(i);
    st.bombs.iter().any(|b| {
        let (dx, dy, r) = ((b.tx as i32 - tx).abs(), (b.ty as i32 - ty).abs(), b.range as i32);
        b.layer == p.layer && b.fly == 0 && b.fuse < FRIGHT_TICKS && (dx == 0 && dy <= r || dy == 0 && dx <= r)
    })
}

fn mood(st: &State, i: usize, going: bool, m: &Mun) -> Mood {
    let p = &st.players[i];
    if !p.alive {
        return Mood::Out;
    }
    if p.trapped > 0 {
        return Mood::Bubble;
    }
    if let Phase::Over { winner, .. } = st.phase {
        return match winner {
            Some(w) if w == p.team => Mood::Win,
            Some(_) => Mood::Lose,
            // a boss round ends without a winner when it is lost
            None if st.mode.rules().co_op() => Mood::Lose,
            None => Mood::None,
        };
    }
    let prey = || st.players.iter().any(|q| q.alive && q.trapped > 0 && q.team != p.team && q.layer == p.layer && near(from_it(st, i, q.x, q.y)) < POUNCES);
    match () {
        _ if p.held_fast() || in_danger(st, i) => Mood::Scared,
        _ if m.mood() == Mood::Scared && m.mood_for() < FRIGHT => Mood::Scared,
        _ if p.flying() => Mood::Fly,
        _ if !going && prey() => Mood::Pounce,
        _ => Mood::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Input, Mode, PlayerSpec, maps, new_game, step};

    const PLAYERS: [PlayerSpec; 2] = [PlayerSpec { team: 0, hero: MUN as u8, skin: 0 }, PlayerSpec { team: 1, hero: 1, skin: 0 }];

    struct Round {
        st: State,
        fx: Fx,
        now: f64,
    }

    impl Round {
        /// A round under way, Mun against Lửa.
        fn new() -> Round {
            let mut st = new_game(maps::first(Mode::Battle), 3, &PLAYERS);
            while st.phase != Phase::Playing {
                step(&mut st, &[]);
            }
            let mut r = Round { st, fx: Fx::default(), now: 0.0 };
            r.show();
            r
        }

        /// A frame of the page, without a tick of the game.
        fn show(&mut self) {
            self.now += 1000.0 / 60.0;
            self.fx.update(&self.st, self.now);
            let v = View { st: &self.st, me: None, names: &[], offsets: &[], time: self.now, ping: None, hint: None };
            self.fx.animate(&v);
        }

        fn play(&mut self, ticks: u32, input: Input) {
            for _ in 0..ticks {
                step(&mut self.st, &[input]);
                self.show();
            }
        }

        fn mood(&self) -> Mood {
            self.fx.mun(0).expect("a Mun").mood()
        }
    }

    #[test]
    fn only_mun_has_a_body() {
        let r = Round::new();
        assert!(r.fx.mun(0).is_some() && r.fx.mun(1).is_none());
    }

    #[test]
    fn it_feels_what_happens_to_its_hero() {
        let mut r = Round::new();
        r.play(5, Input::default());
        assert_eq!(r.mood(), Mood::None);
        r.st.players[0].trapped = 100;
        r.play(1, Input::default());
        assert_eq!(r.mood(), Mood::Bubble);
        r.st.players[0].trapped = 0;
        r.st.phase = Phase::Over { winner: Some(0), left: 200 };
        r.play(1, Input::default());
        assert_eq!(r.mood(), Mood::Win);
        r.st.phase = Phase::Over { winner: Some(1), left: 200 };
        r.play(1, Input::default());
        assert_eq!(r.mood(), Mood::Lose);
    }

    /// Its own bomb frightens it only shortly before it goes off, and only within reach.
    #[test]
    fn a_bomb_about_to_go_off_frightens_it() {
        let mut r = Round::new();
        r.play(1, Input { bomb: true, ..Input::default() });
        assert_eq!(r.st.bombs.len(), 1);
        r.play(10, Input::default());
        assert_eq!(r.mood(), Mood::None);
        r.st.bombs[0].fuse = 40;
        r.play(1, Input::default());
        assert_eq!(r.mood(), Mood::Scared);
        r.st.bombs[0].fuse = 40;
        let (x, y) = (r.st.bombs[0].tx, r.st.bombs[0].ty);
        (r.st.bombs[0].tx, r.st.bombs[0].ty) = (x + 1, y + 1);
        assert!(!in_danger(&r.st, 0), "it does not reach round the corner");
        r.play(1, Input::default());
        assert_eq!(r.mood(), Mood::Scared, "the fright does not go at once");
    }

    /// Out of the round it goes down where it was, is gone, and comes back up.
    #[test]
    fn it_goes_down_and_comes_back() {
        let mut r = Round::new();
        r.st.players[0].alive = false;
        r.st.tick += 1;
        r.show();
        assert_eq!(r.mood(), Mood::Out);
        r.now += DEATH_MS;
        r.show();
        assert!(r.fx.mun(0).is_none());
        r.st.players[0].alive = true;
        r.st.tick += 1;
        r.show();
        let flat = r.fx.mun(0).unwrap().top();
        for _ in 0..60 {
            r.show();
        }
        let up = r.fx.mun(0).unwrap().top();
        assert!(flat < 0.5 * up, "it comes up from the ground: {flat:.2} to {up:.2}");
    }

    /// Turning off a little past the middle of a cell, a hero is first drawn back into the
    /// lane. The head does not follow that: it goes straight round to the new way.
    #[test]
    fn its_head_does_not_whip_round_when_it_turns_off_late() {
        for from in Dir::ALL {
            for to in Dir::ALL.into_iter().filter(|t| (t.delta().0 == 0) != (from.delta().0 == 0)) {
                for past in [-400, -250, -100, 0, 100, 250, 400] {
                    let mut r = Round::new();
                    r.st.tiles.fill(bb_sim::Tile::Floor);
                    let (dx, dy) = from.delta();
                    let p = &mut r.st.players[0];
                    (p.x, p.y, p.facing) = (bb_sim::center(11) + dx * past, bb_sim::center(7) + dy * past, from);
                    r.play(60, Input::default());
                    let settled = {
                        let mut m = Mun::new(1.0, to);
                        m.step(0.5, &Drive { v: (0.0, 0.0), dir: to, going: true, blocked: false, fast: 0.0, look: None, mood: Mood::None });
                        m.heading()
                    };
                    let left = |r: &Round| (r.fx.mun(0).unwrap().heading() - settled).sin().atan2((r.fx.mun(0).unwrap().heading() - settled).cos()).abs();
                    let mut least = left(&r);
                    for frame in 0..40 {
                        r.play(1, Input { dir: Some(to), ..Input::default() });
                        let now = left(&r);
                        assert!(now < least + 0.25, "{from:?} then {to:?}, {past} past the middle: turned away in frame {frame}, {now:.2} after {least:.2}");
                        least = least.min(now);
                    }
                    assert!(least < 0.1, "{from:?} then {to:?}: it never got round, {least:.2}");
                }
            }
        }
    }

    /// On its slide round a corner it goes on the way it went, but does not turn back for
    /// it; the server's corrections do not turn it.
    #[test]
    fn it_faces_where_it_goes() {
        let r = Round::new();
        let mut p = r.st.players[0].clone();
        p.facing = Dir::Right;
        p.moving = true;
        let at = (p.x, p.y);
        let mut turned = |was: Dir, dx: i32, dy: i32, tick: u32| {
            (p.x, p.y) = (at.0 + dx, at.1 + dy);
            way(&p, &Body { mun: Mun::new(1.0, was), at, tick: 10, dir: was }, tick)
        };
        assert_eq!(turned(Dir::Right, 56, 0, 11), Dir::Right);
        assert_eq!(turned(Dir::Down, 0, 40, 11), Dir::Down, "still on its way down into the lane");
        assert_eq!(turned(Dir::Up, 0, -40, 11), Dir::Up);
        assert_eq!(turned(Dir::Down, 0, -40, 11), Dir::Right, "drawn back up into the lane");
        assert_eq!(turned(Dir::Right, 0, 40, 11), Dir::Right, "it has turned already");
        assert_eq!(turned(Dir::Down, 0, 900, 11), Dir::Right, "a correction");
        assert_eq!(turned(Dir::Down, 0, 0, 10), Dir::Down, "no new tick");
    }
}
