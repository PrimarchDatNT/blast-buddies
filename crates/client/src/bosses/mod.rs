//! Bosses that are bodies in motion, as Mun is, and not pictures that take turns.
//!
//! What they share is here and in `rig` (springs, feet, ropes) and `solid` (how a body is
//! drawn): the game's `Act` is read as a beat, how far through what it is, so that a body
//! strikes on the very tick the rules do; each frame a body is told its `Drive` and moves
//! towards how it holds itself in that beat, every number of it on a spring. A new boss
//! is a file like `sandfin`: its shape, its colours and its holds, and a line in `body`.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bb_sim::monsters::{BOSS_DYING_TICKS, DAZED_TICKS, DIG_TICKS, ERUPT_TICKS, LAND_TICKS, RISE_TICKS, ROAR_TICKS, SPIN_TICKS, STOMP_TICKS, STORM_TICKS, WEAVE_TICKS, ZAP_CHARGE, ZAP_SHOW};
use bb_sim::{Act, Boss, Dir, Monster, TICK_HZ, TILE};
use web_sys::CanvasRenderingContext2d;

use crate::rig::{Point, V3, dot, mul, sub, unit, wrap};

mod fortress;
mod sandfin;
mod spider;
mod stiff;

type Ctx = CanvasRenderingContext2d;

/// How many ticks before the end of an eruption each of the tortoise's mortars fires.
pub const SHOT_TICKS: [u16; 3] = [29, 17, 5];

/// What a boss is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Roam,
    /// On its way into the round.
    Land,
    Stomp,
    Roar,
    Dig,
    Under,
    Rise,
    Storm,
    /// The lightning on its way, and there.
    Charge,
    Bolt,
    /// Spinning the webs it throws at the end of it.
    Weave,
    /// Firing its mortars.
    Erupt,
    /// Drawn into its shell, and off in it.
    Spin,
    Slide,
    Dazed,
    Dying,
    /// A move that only some other boss has.
    Other,
}

/// What it is doing, how far (0..1) through it, and the seconds until it is over.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub what: What,
    pub k: f64,
    pub left: f64,
}

pub fn beat(act: Act) -> Beat {
    let of = |what: What, left: u16, all: u16| {
        let (left, all) = (left as f64, all as f64);
        Beat { what, k: (1.0 - left / all).clamp(0.0, 1.0), left: left / TICK_HZ as f64 }
    };
    match act {
        Act::Roam => of(What::Roam, 0, 1),
        Act::Land(t) => of(What::Land, t, LAND_TICKS),
        Act::Stomp(t) => of(What::Stomp, t, STOMP_TICKS),
        Act::Roar(t) => of(What::Roar, t, ROAR_TICKS),
        Act::Dig(t) => of(What::Dig, t, DIG_TICKS),
        Act::Tunnel(_) => of(What::Under, 1, 2),
        Act::Rise { t, .. } => of(What::Rise, t, RISE_TICKS),
        Act::Storm(t) => of(What::Storm, t, STORM_TICKS),
        Act::Zap { t, .. } if t < ZAP_CHARGE => of(What::Charge, ZAP_CHARGE - t, ZAP_CHARGE),
        Act::Zap { t, .. } => of(What::Bolt, (ZAP_CHARGE + ZAP_SHOW).saturating_sub(t), ZAP_SHOW),
        Act::Weave(t) => of(What::Weave, t, WEAVE_TICKS),
        Act::Erupt(t) => of(What::Erupt, t, ERUPT_TICKS),
        Act::Spin(t) => of(What::Spin, t, SPIN_TICKS),
        Act::Slide => of(What::Slide, 1, 2),
        Act::Dazed(t) => of(What::Dazed, t, DAZED_TICKS),
        Act::Dying(t) => of(What::Dying, t, BOSS_DYING_TICKS),
        _ => of(What::Other, 1, 2),
    }
}

/// What a boss is told each frame.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    /// Where it is on the board, in cells, and how fast it goes, in cells a second.
    pub at: (f64, f64),
    pub v: (f64, f64),
    pub dir: Dir,
    pub beat: Beat,
    /// Down to a third of its health.
    pub angry: bool,
    /// Hit since the last frame.
    pub hit: bool,
    /// What it looks at, in cells from it.
    pub look: Option<(f64, f64)>,
}

impl Drive {
    /// Of a boss that stands where it is.
    pub fn still(m: &Monster) -> Drive {
        let cells = |u: i32| u as f64 / TILE as f64;
        Drive { at: (cells(m.x), cells(m.y)), v: (0.0, 0.0), dir: m.facing, beat: beat(m.act), angry: m.angry(), hit: false, look: None }
    }
}

pub trait Body {
    /// Moves it on by `dt` seconds.
    fn step(&mut self, dt: f64, d: &Drive);
    /// Draws it round the spot on the floor it is over, which is the origin; a cell is one
    /// long. `white` (0..1) while it flashes.
    fn draw(&self, c: &Ctx, white: f64);
    /// What its shadow is made of: lines of spots on the floor that run on from one to the
    /// next, in cells from the one it is over, and how large each is: 0 under the ground.
    fn cast(&self) -> Vec<Vec<((f64, f64), f64)>>;
    /// Where feet have come down hard since the last frame, the same way.
    fn landed(&self) -> &[(f64, f64)] {
        &[]
    }
    /// If it digs in the ground, and stirs that up.
    fn digs(&self) -> bool {
        false
    }
    /// How deep in the ground it is, in lengths of its body; under 0 over it.
    fn deep(&self) -> f64;
    /// The top of its head, in cells from the spot it is over.
    fn head(&self) -> V3;
    /// How far (0..1) it is up to whirling speed.
    fn whirl(&self) -> f64 {
        0.0
    }
    /// Where its sharp ends are, in cells from the spot it is over, as `solid::flat`
    /// takes them.
    fn tips(&self) -> Vec<V3> {
        Vec::new()
    }
    /// The points it is drawn from, in cells from the spot it is over, with a name.
    #[cfg(test)]
    fn points(&self) -> Vec<(&'static str, V3)>;
}

/// The body of `boss`, standing as `d` says, if it has one: the others are pictures yet.
pub fn body(boss: Boss, d: &Drive) -> Option<Box<dyn Body>> {
    match boss {
        Boss::Sandfin => Some(Box::new(sandfin::Sandfin::new(d))),
        Boss::Spider => Some(Box::new(spider::Spider::new(d))),
        Boss::Turtle => Some(Box::new(fortress::Fortress::new(d))),
        _ => None,
    }
}

/// The body of `boss` as it is by now in what `m` does: for pictures.
pub fn posed(boss: Boss, m: &Monster) -> Option<Box<dyn Body>> {
    let d = Drive::still(m);
    let mut b = body(boss, &d)?;
    for _ in 0..90 {
        b.step(1.0 / 60.0, &d);
    }
    Some(b)
}

/// Where the body points going `d`, as an angle from +x to +y.
fn bearing(d: Dir) -> f64 {
    match d {
        Dir::Right => 0.0,
        Dir::Left => PI,
        Dir::Down => FRAC_PI_2,
        Dir::Up => -FRAC_PI_2,
    }
}

/// How far to turn from `goal` to go `d`. Right about, it shows its face on the way from
/// one side to the other, and the side (1 right, -1 left) it last went between up and down.
fn turning(goal: f64, d: Dir, side: f64) -> f64 {
    let by = wrap(bearing(d) - goal);
    let (y, x) = (goal + by / 2.0).sin_cos();
    let wrong = if matches!(d, Dir::Left | Dir::Right) { y < 0.0 } else { x * side < 0.0 };
    if by.abs() > PI - 0.01 && wrong { by - by.signum() * TAU } else { by }
}

/// `(f, s)` turned by `yaw`.
fn round(yaw: f64, f: f64, s: f64) -> (f64, f64) {
    let (n, c) = yaw.sin_cos();
    (c * f - n * s, n * f + c * s)
}

/// What of `q` is square to `d`, one long.
fn askew(q: V3, d: V3) -> V3 {
    unit(sub(q, mul(d, dot(q, d))))
}

fn still(p: V3) -> Point {
    Point { p, v: [0.0; 3] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::{dice, len};
    use bb_sim::Kind;

    const FRAME: f64 = 1.0 / 60.0;
    const WITH_BODIES: [Boss; 3] = [Boss::Sandfin, Boss::Spider, Boss::Turtle];

    /// A boss that does one thing after another, tick by tick, as the rules have it.
    struct Show {
        body: Box<dyn Body>,
        d: Drive,
        deep: f64,
    }

    /// An act `ticks` before its end, how long it takes, and how fast the boss goes.
    type Move = (fn(u16) -> Act, u16, f64);

    impl Show {
        fn new(boss: Boss) -> Show {
            let d = Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir: Dir::Down, beat: beat(Act::Roam), angry: false, hit: false, look: None };
            Show { body: body(boss, &d).unwrap(), d, deep: 0.0 }
        }

        /// One tick of `act`, going `v` cells a second.
        fn tick(&mut self, act: Act, dir: Dir, v: f64) {
            let (dx, dy) = dir.delta();
            self.d.v = (dx as f64 * v, dy as f64 * v);
            self.d.at = (self.d.at.0 + self.d.v.0 * FRAME, self.d.at.1 + self.d.v.1 * FRAME);
            (self.d.dir, self.d.beat) = (dir, beat(act));
            self.body.step(FRAME, &self.d);
            self.deep = self.body.deep();
        }

        /// All of an act that takes `ticks`.
        fn act(&mut self, of: impl Fn(u16) -> Act, ticks: u16, dir: Dir, v: f64) {
            for t in (0..ticks).rev() {
                self.tick(of(t), dir, v);
            }
        }

        fn highest(&self, name: &str) -> f64 {
            self.body.points().iter().filter(|p| p.0 == name).map(|p| p.1[2]).fold(f64::MIN, f64::max)
        }
    }

    /// Every act of `boss`, the way they follow one another in a round.
    fn moves(boss: Boss) -> &'static [Move] {
        match boss {
            Boss::Spider => &SPIDERS,
            Boss::Turtle => &FORTRESSES,
            _ => &SANDFINS,
        }
    }

    const SANDFINS: [Move; 8] = [
        (|_| Act::Roam, 70, 1.6),
        (Act::Stomp, STOMP_TICKS, 0.0),
        (Act::Roar, ROAR_TICKS, 0.0),
        (Act::Dig, DIG_TICKS, 0.0),
        (|_| Act::Tunnel(1), 80, 3.0),
        (|t| Act::Rise { t, to: (0, 0) }, RISE_TICKS, 0.0),
        (Act::Storm, STORM_TICKS, 2.6),
        (Act::Dazed, DAZED_TICKS, 0.0),
    ];
    const SPIDERS: [Move; 6] = [
        (|_| Act::Roam, 70, 1.6),
        (Act::Stomp, STOMP_TICKS, 0.0),
        (Act::Roar, ROAR_TICKS, 0.0),
        (|t| Act::Zap { t: ZAP_CHARGE + ZAP_SHOW - 1 - t, at: [None; 4] }, ZAP_CHARGE + ZAP_SHOW, 0.0),
        (Act::Weave, WEAVE_TICKS, 0.0),
        (Act::Dazed, DAZED_TICKS, 0.0),
    ];

    const FORTRESSES: [Move; 7] = [
        (|_| Act::Roam, 70, 1.6),
        (Act::Stomp, STOMP_TICKS, 0.0),
        (Act::Roar, ROAR_TICKS, 0.0),
        (Act::Erupt, ERUPT_TICKS, 0.0),
        (Act::Spin, SPIN_TICKS, 0.0),
        (|_| Act::Slide, 50, 8.8),
        (Act::Dazed, DAZED_TICKS, 0.0),
    ];

    /// Puts `boss` through its acts, as `next` gives them, turning about and being hit: no point of
    /// it goes further in a frame than `most` cells, or than `out` as it shoots out of
    /// the ground, and none ends up far from it.
    fn put_through(boss: Boss, next: impl Fn(usize) -> (usize, bool), most: f64, out: f64) {
        let (mut s, moves) = (Show::new(boss), moves(boss));
        let mut last = s.body.points();
        for n in 0..240 {
            let (which, whole) = next(n);
            let ((act, ticks, v), dir) = (moves[which % moves.len()], [Dir::Up, Dir::Down, Dir::Left, Dir::Right][(dice(n as f64 * 1.37) * 4.0) as usize % 4]);
            for t in (if whole { 0 } else { ticks / 2 }..ticks).rev() {
                s.d.hit = t == ticks / 2 + 5 && n % 3 == 0;
                s.d.angry = n > 120;
                s.tick(act(t), dir, if n % 4 == 0 { 0.0 } else { v });
                let now = s.body.points();
                let most = if s.d.beat.what == What::Rise { out } else { most };
                for (a, b) in last.iter().zip(&now) {
                    let (far, off) = (len(sub(a.1, b.1)), b.1[0].hypot(b.1[1]));
                    assert!(far < most, "{boss:?}, {:?}: its {} leaps {far:.2} cells", s.d.beat, b.0);
                    assert!(off < 2.6, "{boss:?}, {:?}: its {} is {off:.2} cells off", s.d.beat, b.0);
                }
                last = now;
            }
        }
    }

    #[test]
    fn nothing_of_a_boss_ever_jumps() {
        // the fastest there is are its tips as it whirls
        for boss in WITH_BODIES {
            put_through(boss, |n| (n, true), 0.6, 0.8);
        }
    }

    /// Nor when the server's word cuts its acts short, in an order of no sense at all.
    #[test]
    fn a_boss_takes_being_cut_short() {
        for boss in WITH_BODIES {
            put_through(boss, |n| ((dice(n as f64 * 1.37 + 0.1) * 8.0) as usize % 8, n % 2 == 0), 0.8, 0.9);
        }
    }

    /// It strides: as long down the board as across it, a hand high up on each step; and from
    /// behind, where what is held up seems to fly, its tail lies on the floor.
    #[test]
    fn it_walks_the_same_every_way() {
        for v in [1.29, 1.76] {
            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let mut s = Show::new(Boss::Sandfin);
                s.act(|_| Act::Roam, 90, dir, 0.0);
                assert!(s.body.landed().is_empty(), "it stamps where it stands");
                let (mut steps, mut high) = (0, 0.0f64);
                for _ in 0..240 {
                    s.tick(Act::Roam, dir, v);
                    steps += s.body.landed().len();
                    high = high.max(s.highest("claw"));
                }
                let long = 4.0 * v / steps as f64;
                assert!((0.45..0.65).contains(&long) && high > 0.35, "{dir:?} at {v}: {steps} steps of {long:.2} cells, {high:.2} high");
                if dir == Dir::Up {
                    assert!(s.highest("tail") < 0.35, "its tail is {:.2} up", s.highest("tail"));
                }
            }
        }
    }

    /// The spider goes on eight feet, as far with each down the board as across it, four of
    /// them on the floor at the least; and what stands there stands still.
    #[test]
    fn eight_feet_take_turns() {
        for v in [1.29, 1.76] {
            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let mut s = Show::new(Boss::Spider);
                s.act(|_| Act::Roam, 90, dir, 0.0);
                assert!(s.body.landed().is_empty(), "it stamps where it stands");
                let feet = |s: &Show| -> Vec<V3> { s.body.points().iter().filter(|p| ["foot", "scythe"].contains(&p.0)).map(|p| [p.1[0] + s.d.at.0, p.1[1] + s.d.at.1 / crate::solid::SP, p.1[2]]).collect() };
                let (mut steps, mut high, mut last) = (0, 0.0f64, feet(&s));
                for t in 0..300 {
                    s.tick(Act::Roam, dir, v);
                    steps += s.body.landed().len();
                    let now = feet(&s);
                    let (down, slid) = now.iter().zip(&last).filter(|(a, _)| a[2] < 0.02).fold((0, 0.0f64), |k, (a, b)| (k.0 + 1, k.1 + len(sub(*a, *b))));
                    assert!(t < 60 || down >= 3, "{dir:?} at {v}: {down} feet on the floor");
                    assert!(t < 60 || slid < 0.15 * f64::from(down), "{dir:?} at {v}: what stands slides by {slid:.2}");
                    high = now.iter().fold(high, |h, p| h.max(p[2]));
                    last = now;
                }
                let long = 8.0 * 5.0 * v / steps as f64;
                assert!((0.88..1.10).contains(&long) && (0.2..0.45).contains(&high), "{dir:?} at {v}: {steps} steps of {long:.2} cells, {high:.2} high");
            }
        }
    }

    /// The tortoise goes on four feet, two and two and crosswise, as far down the board as
    /// across it: a step is long and slow, and what stands there stands still.
    #[test]
    fn four_heavy_feet() {
        for v in [1.29, 1.76] {
            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let mut s = Show::new(Boss::Turtle);
                s.act(|_| Act::Roam, 90, dir, 0.0);
                assert!(s.body.landed().is_empty(), "it stamps where it stands");
                let feet = |s: &Show| -> Vec<V3> { s.body.points().iter().filter(|p| ["foot", "paw"].contains(&p.0)).map(|p| [p.1[0] + s.d.at.0, p.1[1] + s.d.at.1 / crate::solid::SP, p.1[2]]).collect() };
                let (mut steps, mut high, mut last) = (0, 0.0f64, feet(&s));
                for t in 0..360 {
                    s.tick(Act::Roam, dir, v);
                    steps += if t < 60 { 0 } else { s.body.landed().len() };
                    let now = feet(&s);
                    let (down, slid) = now.iter().zip(&last).filter(|(a, _)| a[2] < 0.02).fold((0, 0.0f64), |k, (a, b)| (k.0 + 1, k.1 + len(sub(*a, *b))));
                    assert!(t < 60 || down >= 1, "{dir:?} at {v}: {down} feet on the floor");
                    assert!(t < 60 || slid < 0.15 * f64::from(down), "{dir:?} at {v}: what stands slides by {slid:.2}");
                    high = now.iter().fold(high, |h, p| h.max(p[2]));
                    last = now;
                }
                let long = 4.0 * 5.0 * v / steps as f64;
                assert!((0.92..1.16).contains(&long) && (0.14..0.36).contains(&high), "{dir:?} at {v}: {steps} steps of {long:.2} cells, {high:.2} high");
            }
        }
    }

    /// Drawn into its shell it spins, all of it inside, and it faces its way again when it has
    /// come out.
    #[test]
    fn a_shell_spins_shut_and_opens_again() {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let mut s = Show::new(Boss::Turtle);
            s.act(|_| Act::Roam, 60, dir, 0.0);
            let beak = |s: &Show| s.body.points()[0].1;
            let before = beak(&s);
            s.act(Act::Spin, SPIN_TICKS, dir, 0.0);
            let rim = |s: &Show| s.body.points().iter().find(|p| p.0 == "rim").unwrap().1;
            let mut round = 0.0;
            for _ in 0..30 {
                let was = rim(&s);
                s.tick(Act::Slide, dir, 8.8);
                let now = rim(&s);
                round += wrap(now[1].atan2(now[0]) - was[1].atan2(was[0]));
                // it is to be seen where it hits
                let rims = s.body.points().iter().filter(|p| p.0 == "rim").fold((0.0, 0.0), |m, (_, p)| (m.0 + p[0] / 4.0, m.1 + p[1] / 4.0));
                assert!(rims.0.hypot(rims.1) < 0.14, "{dir:?}: the shell is {rims:?} from where it is");
                for (name, p) in s.body.points().iter().filter(|p| ["beak", "horn", "tail", "knee", "paw", "foot"].contains(&p.0)) {
                    assert!(p[0].hypot(p[1]) < 0.92 && p[2] > -0.05, "{dir:?}: its {name} is out at {p:?}");
                }
            }
            assert!(round > TAU, "{dir:?}: half a second turns it by {round:.1}");
            s.act(Act::Dazed, DAZED_TICKS, dir, 0.0);
            s.act(|_| Act::Roam, 90, dir, 0.0);
            assert!(len(sub(before, beak(&s))) < 0.08, "{dir:?}: from {before:?} to {:?}", beak(&s));
        }
    }

    /// A storm is over when the rules say so: it comes round to where it goes, and stops.
    #[test]
    fn a_whirl_comes_to_rest() {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let mut s = Show::new(Boss::Sandfin);
            s.act(|_| Act::Roam, 60, dir, 0.0);
            let nose = |s: &Show| s.body.points()[0].1;
            let before = nose(&s);
            s.act(Act::Storm, STORM_TICKS, dir, 0.0);
            assert!(s.body.whirl() > 0.95);
            s.act(Act::Dazed, DAZED_TICKS, dir, 0.0);
            s.act(|_| Act::Roam, 60, dir, 0.0);
            assert!(s.body.whirl() < 0.01 && len(sub(before, nose(&s))) < 0.05, "{dir:?}: from {before:?} to {:?}", nose(&s));
            let was = nose(&s);
            s.tick(Act::Roam, dir, 0.0);
            assert!(len(sub(was, nose(&s))) < 0.01, "at rest");
        }
    }

    /// The claws, the scythes or the front feet are high while the floor warns, and on it when it
    /// burns.
    #[test]
    fn a_stomp_strikes_when_the_rules_do() {
        for (boss, name, high) in [(Boss::Sandfin, "claw", 1.2), (Boss::Spider, "scythe", 1.2), (Boss::Turtle, "paw", 0.9)] {
            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let mut s = Show::new(boss);
                s.act(|_| Act::Roam, 30, dir, 0.0);
                s.act(|t| Act::Stomp(t + 12), STOMP_TICKS - 12, dir, 0.0);
                assert!(s.highest(name) > high, "{boss:?}, {dir:?}: up {:.2}", s.highest(name));
                s.act(Act::Stomp, 12, dir, 0.0);
                assert!(s.highest(name) < 0.25, "{boss:?}, {dir:?}: down {:.2}", s.highest(name));
            }
        }
    }

    /// Diving it is gone when the rules have it under the sand, where only its fin
    /// shows; it is out of it on the tick it can hit.
    #[test]
    fn only_the_fin_shows_under_the_sand() {
        let mut s = Show::new(Boss::Sandfin);
        s.act(Act::Dig, DIG_TICKS, Dir::Right, 0.0);
        assert!(s.deep > 1.0, "in: {:.2}", s.deep);
        s.act(|_| Act::Tunnel(1), 60, Dir::Right, 3.0);
        for name in ["nose", "rump", "wrist", "claw", "tail"] {
            assert!(s.highest(name) < 0.0, "its {name} shows by {:.2}", s.highest(name));
        }
        assert!(s.highest("fin") > 0.6, "the fin: {:.2}", s.highest("fin"));
        s.act(|t| Act::Rise { t: t + 12, to: (0, 0) }, RISE_TICKS - 12, Dir::Right, 0.0);
        assert!(s.highest("fin") < 0.0, "down before it leaps out");
        s.act(|t| Act::Rise { t, to: (0, 0) }, 12, Dir::Right, 0.0);
        assert!(s.deep < 0.0, "out: {:.2}", s.deep);
    }

    /// Dying it sinks, all of it.
    #[test]
    fn the_sand_takes_it_in_the_end() {
        let mut s = Show::new(Boss::Sandfin);
        s.act(Act::Dying, BOSS_DYING_TICKS, Dir::Left, 0.0);
        assert!(s.body.points().iter().all(|p| p.1[2] < 0.0), "{:?}", s.body.points());
    }

    /// A picture of any boss that has a body shows it in every act.
    #[test]
    fn a_picture_is_of_what_it_does() {
        let mut m = Monster { id: 1, kind: Kind::Boss, x: 0, y: 0, facing: Dir::Down, moving: false, walk: 0, hp: 9, max_hp: 9, hurt: 0, act: Act::Storm(100), step_left: 0, timer: 0, calls: 0 };
        assert!(posed(Boss::Sandfin, &m).unwrap().whirl() > 0.9);
        m.act = Act::Tunnel(9);
        assert!(posed(Boss::Sandfin, &m).unwrap().deep() > 1.0);
        m.act = Act::Zap { t: ZAP_CHARGE - 1, at: [None; 4] };
        assert!(posed(Boss::Spider, &m).unwrap().deep() == 0.0);
        m.act = Act::Land(LAND_TICKS);
        assert!(posed(Boss::Spider, &m).unwrap().deep() < -5.0, "it hangs on its thread");
        assert!(posed(Boss::Turtle, &m).unwrap().deep() < -5.0, "it falls out of the sky");
        assert!(posed(Boss::Crab, &m).is_none(), "that one is a picture itself");
    }

    /// Up, down and sideways are straight, and right about it goes the short way, by its
    /// face or by the side it last showed.
    #[test]
    fn it_faces_the_four_ways_straight() {
        let ways = [Dir::Right, Dir::Down, Dir::Left, Dir::Up];
        for side in [1.0, -1.0] {
            for from in ways {
                for to in ways {
                    let goal = bearing(from) + 2.0 * TAU;
                    let by = turning(goal, to, side);
                    assert!(by.abs() < PI + 1e-9, "{from:?} to {to:?} turns by {by}");
                    assert!(wrap(goal + by - bearing(to)).abs() < 1e-9, "{from:?} to {to:?} ends elsewhere");
                }
            }
            let mid = |from: Dir, to: Dir| (bearing(from) + turning(bearing(from), to, side) / 2.0).sin_cos();
            assert!(mid(Dir::Left, Dir::Right).0 > 0.99 && mid(Dir::Right, Dir::Left).0 > 0.99, "turns its back on the viewer");
            assert!(mid(Dir::Up, Dir::Down).1 * side > 0.99 && mid(Dir::Down, Dir::Up).1 * side > 0.99, "turns by the other side");
        }
        let across = |d: Dir| bearing(d).sin_cos();
        assert!(across(Dir::Left).0.abs() < 1e-9 && across(Dir::Down).1.abs() < 1e-9);
    }
}
