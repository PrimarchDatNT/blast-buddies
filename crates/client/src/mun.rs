//! Mun, a black cat soft as jelly, drawn in code alone: a few balls in 3D (rump,
//! belly, chest, head), feet, ears and a tail, seen as one black shape with a face
//! that lies on the ball of the head and slides round it as it turns.
//!
//! The other heroes are pictures that take turns. Mun is a small body in motion: every
//! number of it goes through a spring, so nothing ever jumps from one pose to another.
//! `Mun::step` moves it by what the game says happened, `Mun::draw` shows it, and
//! `Mun::still` makes one that only holds a pose (menus, ghosts, mirrors).
//!
//! Lengths are in cells of the board. Local axes: x right, y towards the viewer, z up.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bb_sim::Dir;
use web_sys::CanvasRenderingContext2d;

use crate::heroes::{Arms, Eyes, Moment, Pose};
use crate::style::{GOLD, INK, star};

type Ctx = CanvasRenderingContext2d;

/// Its place among `bb_sim::HEROES`.
pub const MUN: usize = 17;

const COAT: &str = "#060507";
const EYE: &str = "#fffed0";
const NOSE: &str = "#ff9e6b";
const TONGUE: &str = "#ff7f73";

/// How far the camera looks down on it: sine and cosine of 24°.
const SP: f64 = 0.406_736_643_075_8;
const CP: f64 = 0.913_545_457_642_6;

/// Seconds of motion worked out at a time: small, or the springs would burst.
const STEP: f64 = 1.0 / 240.0;

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `a` as an angle in -π..π.
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// How high (up) a point of the body shows on screen, y down.
fn flat_y(y: f64, z: f64) -> f64 {
    y * SP - z * CP
}

/// A number that follows `to`: `w` is how fast, `z` how little it swings past.
#[derive(Clone, Copy)]
struct Spring {
    x: f64,
    v: f64,
    to: f64,
    w: f64,
    z: f64,
}

impl Spring {
    fn new(x: f64, w: f64, z: f64) -> Spring {
        Spring { x, v: 0.0, to: x, w, z }
    }

    fn step(&mut self, dt: f64) {
        self.v += (self.w * self.w * (self.to - self.x) - 2.0 * self.z * self.w * self.v) * dt;
        self.x += self.v * dt;
    }

    /// Puts it at `x`, at rest.
    fn set(&mut self, x: f64) {
        (self.x, self.to, self.v) = (x, x, 0.0);
    }
}

// ---------------------------------------------------------------- how it holds itself

/// How the body is held, as numbers by the names below: where the balls are along the
/// back (`_F`, forward) and over the ground (`_Z`), and what the face, the ears and the
/// tail do.
type Hold = [f64; 24];
const RUMP_F: usize = 0;
const RUMP_Z: usize = 1;
const BELLY_Z: usize = 2;
const CHEST_F: usize = 3;
const CHEST_Z: usize = 4;
const HEAD_F: usize = 5;
const HEAD_Z: usize = 6;
const WIDE: usize = 7;
const THICK: usize = 8;
/// Legs flung out to the sides, and legs tucked under.
const SPLAY: usize = 9;
const TUCK: usize = 10;
/// How far the face is lifted towards the viewer.
const TILT: usize = 11;
const OPEN: usize = 12;
/// Shut eyes curve up (1, joy) or down (-1, sleep).
const JOY: usize = 13;
const SAD: usize = 14;
const CROSS: usize = 15;
const PUPIL: usize = 16;
const EAR_BACK: usize = 17;
const EAR_DOWN: usize = 18;
const TAIL_UP: usize = 19;
const TAIL_WRAP: usize = 20;
/// Fur on end.
const FUR: usize = 21;
/// Run out into a puddle with two eyes.
const MELT: usize = 22;
const MOUTH: usize = 23;

const STAND: Hold = [
    -0.155, 0.40, 0.395, 0.11, 0.395, 0.085, 0.685, 1.0, 1.0, 0.0, 0.0, 0.40, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
];

/// `STAND` with some of it changed.
const fn held<const N: usize>(changes: [(usize, f64); N]) -> Hold {
    let mut h = STAND;
    let mut i = 0;
    while i < N {
        h[changes[i].0] = changes[i].1;
        i += 1;
    }
    h
}

const SIT: Hold = held([(RUMP_F, -0.12), (RUMP_Z, 0.305), (BELLY_Z, 0.345), (CHEST_F, 0.05), (CHEST_Z, 0.43), (HEAD_F, 0.07), (HEAD_Z, 0.76), (TUCK, 0.6), (TAIL_UP, 0.8)]);
const SLEEP: Hold = held([
    (RUMP_F, -0.15), (RUMP_Z, 0.285), (BELLY_Z, 0.30), (CHEST_F, 0.10), (CHEST_Z, 0.285), (HEAD_F, 0.155), (HEAD_Z, 0.40), (WIDE, 1.12), (THICK, 0.90),
    (TUCK, 1.0), (TILT, 0.30), (OPEN, 0.0), (JOY, -1.0), (EAR_BACK, 0.25), (EAR_DOWN, 0.15), (TAIL_UP, 0.0), (TAIL_WRAP, 1.0),
]);
const SCARED: Hold = held([
    (RUMP_F, -0.16), (RUMP_Z, 0.47), (BELLY_Z, 0.66), (CHEST_F, 0.12), (CHEST_Z, 0.48), (HEAD_F, 0.17), (HEAD_Z, 0.73), (WIDE, 0.84), (THICK, 0.84),
    (OPEN, 1.16), (PUPIL, 0.4), (EAR_BACK, 0.8), (EAR_DOWN, 0.3), (TAIL_UP, 1.1), (FUR, 1.0),
]);
const WIN: Hold = held([(OPEN, 0.0), (JOY, 1.0), (MOUTH, 1.0), (TAIL_UP, 1.1)]);
const LOSE: Hold = held([
    (RUMP_F, -0.24), (RUMP_Z, 0.20), (BELLY_Z, 0.215), (CHEST_F, 0.16), (CHEST_Z, 0.19), (HEAD_F, 0.33), (HEAD_Z, 0.285), (WIDE, 1.16), (THICK, 0.58),
    (SPLAY, 1.0), (TILT, 0.30), (OPEN, 0.62), (PUPIL, 0.62), (SAD, 1.0), (EAR_DOWN, 1.0), (TAIL_UP, 0.0),
]);
const PUDDLE: Hold = held([
    (RUMP_F, -0.05), (RUMP_Z, 0.06), (BELLY_Z, 0.06), (CHEST_F, 0.04), (CHEST_Z, 0.06), (HEAD_F, 0.0), (HEAD_Z, 0.09), (WIDE, 1.12), (THICK, 0.26),
    (TUCK, 1.0), (TILT, 0.42), (MELT, 1.0), (PUPIL, 1.15), (TAIL_UP, 0.0),
]);
/// A liquid ball that takes the shape of the bubble it is in.
const BUBBLE: Hold = held([
    (RUMP_F, -0.09), (RUMP_Z, 0.40), (BELLY_Z, 0.40), (CHEST_F, 0.07), (CHEST_Z, 0.41), (HEAD_F, 0.03), (HEAD_Z, 0.60), (WIDE, 1.20), (THICK, 1.10),
    (TUCK, 1.0), (PUPIL, 0.68), (CROSS, 0.85), (EAR_DOWN, 0.35), (TAIL_UP, 0.0), (TAIL_WRAP, 1.0),
]);
/// Low in front, the rump up and wiggling: about to throw.
const POUNCE: Hold = held([
    (RUMP_F, -0.20), (RUMP_Z, 0.52), (BELLY_Z, 0.42), (CHEST_F, 0.15), (CHEST_Z, 0.32), (HEAD_F, 0.21), (HEAD_Z, 0.48), (PUPIL, 1.2), (OPEN, 1.08), (EAR_BACK, 0.35), (TAIL_UP, 1.1),
]);
/// In the air on wings or rockets, legs hanging.
const FLY: Hold = held([(CHEST_F, 0.14), (HEAD_F, 0.15), (HEAD_Z, 0.66), (TUCK, 0.4), (EAR_BACK, 0.5), (TAIL_UP, 0.2)]);

/// Knocked out: flat on the ground with its eyes shut.
const OUT: Hold = held([
    (RUMP_F, -0.24), (RUMP_Z, 0.20), (BELLY_Z, 0.215), (CHEST_F, 0.16), (CHEST_Z, 0.19), (HEAD_F, 0.33), (HEAD_Z, 0.285), (WIDE, 1.16), (THICK, 0.58),
    (SPLAY, 1.0), (TILT, 0.30), (OPEN, 0.0), (JOY, -1.0), (EAR_DOWN, 1.0), (TAIL_UP, 0.0),
]);

/// What it goes through; `None` stands, sits and sleeps by itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    #[default]
    None,
    Scared,
    Win,
    Lose,
    Bubble,
    Pounce,
    Fly,
    Out,
}

impl Mood {
    fn hold(self) -> &'static Hold {
        match self {
            Mood::None => &STAND,
            Mood::Scared => &SCARED,
            Mood::Win => &WIN,
            Mood::Lose => &LOSE,
            Mood::Bubble => &BUBBLE,
            Mood::Pounce => &POUNCE,
            Mood::Fly => &FLY,
            Mood::Out => &OUT,
        }
    }
}

/// Seconds it stands before it sits down, and before it falls asleep.
const SITS: f64 = 1.7;
const SLEEPS: f64 = 7.0;
/// How long it jumps for joy before it rolls onto its back.
const JOY_JUMPS: f64 = 1.5;
/// How long it lies as a puddle where it has come to.
const PUDDLED: f64 = 0.10;

// ---------------------------------------------------------------- the gait

/// The share of a hop on the ground, and how deep it goes down for each unit it goes up
/// after that: the slopes of the two halves meet, so the hop has no kink.
const ON_GROUND: f64 = 0.4;
const IN_AIR: f64 = 1.0 - ON_GROUND;
const DIP: f64 = 4.0 * ON_GROUND / (PI * IN_AIR);
/// Cells a hop covers, walking and running flat out.
const HOP: (f64, f64) = (1.0, 1.42);

/// The height over a hop, -DIP..1: the push on the ground, then the flight.
fn hop(p: f64) -> f64 {
    let p = p.rem_euclid(1.0);
    if p < ON_GROUND {
        return -DIP * (PI * p / ON_GROUND).sin();
    }
    let t = (p - ON_GROUND) / IN_AIR;
    4.0 * t * (1.0 - t)
}

/// Where a foot is over a hop, 1 in front to -1 behind: on the ground it goes back as
/// fast as the body goes on, so it stands still; then it swings to the front.
fn stride(p: f64) -> f64 {
    let p = p.rem_euclid(1.0);
    if p < ON_GROUND {
        return 1.0 - 2.0 * p / ON_GROUND;
    }
    let (t, m) = ((p - ON_GROUND) / IN_AIR, -2.0 * IN_AIR / ON_GROUND);
    let (t2, t3) = (t * t, t * t * t);
    -(2.0 * t3 - 3.0 * t2 + 1.0) + m * (t3 - 2.0 * t2 + t) + (3.0 * t2 - 2.0 * t3) + m * (t3 - t2)
}

fn airborne(p: f64) -> f64 {
    let p = p.rem_euclid(1.0);
    if p < ON_GROUND { 0.0 } else { (PI * (p - ON_GROUND) / IN_AIR).sin().powi(2) }
}

/// The feet: forward, sideways, and how much later than the first each comes down.
const FEET: [(f64, f64, f64); 4] = [(0.235, -0.165, 0.0), (0.235, 0.165, 0.05), (-0.235, -0.17, 0.14), (-0.235, 0.17, 0.19)];

const TAIL: usize = 9;
const TAIL_LEN: f64 = 0.36;

/// Where the body points going `d`, as an angle from +x to +y, and how much further the
/// face turns: going sideways it stays towards the viewer.
fn bearing(d: Dir) -> (f64, f64) {
    match d {
        Dir::Right => (0.30, 0.82),
        Dir::Down => (FRAC_PI_2, 0.0),
        Dir::Left => (PI - 0.30, -0.82),
        Dir::Up => (-FRAC_PI_2, 0.0),
    }
}

/// What moved it since the last step.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    /// Its speed in cells a second.
    pub v: (f64, f64),
    pub dir: Dir,
    /// It wants to go: `blocked` when it does not get anywhere.
    pub going: bool,
    pub blocked: bool,
    /// 0 at a hero's first speed, 1 at the highest.
    pub fast: f64,
    /// What it looks at, in cells from it.
    pub look: Option<(f64, f64)>,
    pub mood: Mood,
}

/// A ball of the body: its middle, and how wide and how high it is.
#[derive(Clone, Copy, Default)]
struct Ball {
    x: f64,
    y: f64,
    z: f64,
    rx: f64,
    ry: f64,
}

impl Ball {
    /// Its middle on screen.
    fn at(&self) -> (f64, f64) {
        (self.x, flat_y(self.y, self.z))
    }
}

#[derive(Clone, Copy, Default)]
struct Foot {
    at: [f64; 3],
    hip: [f64; 3],
    r: f64,
    /// The way the toes point.
    toes: f64,
}

/// A point on a spring in space: the tips of the ears, the tail.
#[derive(Clone, Copy, Default)]
struct Point {
    p: [f64; 3],
    v: [f64; 3],
}

impl Point {
    /// Follows `to` like a `Spring`; `drag` pulls it back.
    fn step(&mut self, to: [f64; 3], w: f64, z: f64, drag: [f64; 3], dt: f64) {
        for k in 0..3 {
            self.v[k] += (w * w * (to[k] - self.p[k]) - 2.0 * z * w * self.v[k] - drag[k]) * dt;
            self.p[k] += self.v[k] * dt;
        }
    }
}

#[derive(Clone)]
pub struct Mun {
    /// Seconds it has lived, for idle motion.
    t: f64,
    hold: [Spring; 24],
    /// The way the whole body is to turn, not wrapped, so its parts all turn the same way.
    goal: f64,
    head: Spring,
    chest: Spring,
    rump: Spring,
    /// Which side it last went: 1 left, -1 right. The tail shows on the other.
    side: Spring,
    phase: f64,
    gait: Spring,
    dash: Spring,
    push: Spring,
    /// How long its steps are: short when it hops on the spot.
    reach: Spring,
    /// How far the top of the body trails the feet, in x and y.
    lag: [Spring; 2],
    jelly: Spring,
    head_lift: Spring,
    /// Height of a jump of its own, over the hop, and its speed.
    air: f64,
    air_v: f64,
    /// Turned over in the plane of the screen.
    roll: Spring,
    scale: Spring,
    /// A forepaw out, up to where, and since when.
    arm: Spring,
    arm_z: f64,
    arm_t: f64,
    paw: usize,
    gaze: [Spring; 2],
    blink: f64,
    flick: f64,
    idle: f64,
    mood: Mood,
    mood_t: f64,
    /// Seconds left as a puddle.
    puddle: f64,
    v: (f64, f64),
    // the body, worked out from the above
    balls: [Ball; 3],
    skull: Ball,
    feet: [Foot; 4],
    ears: [Point; 2],
    tail: [Point; TAIL],
}

/// A number 0..1 that is the same for the same `x`.
fn dice(x: f64) -> f64 {
    ((x * 91.7).sin() * 4375.5).rem_euclid(1.0)
}

impl Mun {
    /// One standing at rest, facing `dir`; `seed` sets it apart from another.
    pub fn new(seed: f64, dir: Dir) -> Mun {
        let s = Spring::new;
        let (goal, face) = bearing(dir);
        let mut m = Mun {
            t: seed * 3.1,
            hold: STAND.map(|x| s(x, 13.0, 0.72)),
            goal,
            head: s(goal + face, 21.0, 0.72),
            chest: s(goal, 16.0, 0.68),
            rump: s(goal, 11.5, 0.62),
            side: s(if dir == Dir::Right { -1.0 } else { 1.0 }, 7.0, 0.8),
            phase: 0.0,
            gait: s(0.0, 15.0, 1.0),
            dash: s(0.0, 9.0, 0.8),
            push: s(0.0, 14.0, 0.7),
            reach: s(1.0, 14.0, 1.0),
            lag: [s(0.0, 15.0, 0.34); 2],
            jelly: s(0.0, 23.0, 0.17),
            head_lift: s(0.0, 30.0, 0.5),
            air: 0.0,
            air_v: 0.0,
            roll: s(0.0, 9.5, 0.62),
            scale: s(1.0, 26.0, 0.75),
            arm: s(0.0, 34.0, 0.7),
            arm_z: 0.46,
            arm_t: 9.0,
            paw: 1,
            gaze: [s(0.0, 14.0, 0.8); 2],
            blink: 2.0 + seed % 3.0,
            flick: 3.0,
            idle: 0.0,
            mood: Mood::None,
            mood_t: 0.0,
            puddle: 0.0,
            v: (0.0, 0.0),
            balls: [Ball::default(); 3],
            skull: Ball::default(),
            feet: [Foot::default(); 4],
            ears: [Point::default(); 2],
            tail: [Point::default(); TAIL],
        };
        m.settle();
        m
    }

    /// One that holds what `pose` shows, with nothing left swinging.
    pub fn still(pose: &Pose) -> Mun {
        let dir = match () {
            _ if pose.back => Dir::Up,
            _ if pose.side && pose.flip => Dir::Right,
            _ if pose.side => Dir::Left,
            _ => Dir::Down,
        };
        let mut m = Mun::new(1.0, dir);
        m.t = pose.time / 1000.0;
        let mut hold = match (pose.moment, pose.eyes, pose.arms) {
            (Moment::Sad, ..) => LOSE,
            (Moment::Frozen, ..) => SCARED,
            (_, Eyes::Wide, Arms::Up) => BUBBLE,
            (_, Eyes::Happy, _) => WIN,
            _ => STAND,
        };
        if pose.moment == Moment::Frozen {
            hold[FUR] = 0.0;
        }
        if pose.eyes == Eyes::Dizzy || pose.eyes == Eyes::Shut {
            // knocked out: it sinks flat as `squash` goes down
            let k = smooth((1.0 - pose.squash) / 0.68);
            hold = std::array::from_fn(|i| mix(STAND[i], OUT[i], k));
            (hold[OPEN], hold[JOY]) = (OUT[OPEN], OUT[JOY]);
        }
        if pose.moment == Moment::Kick || pose.moment == Moment::Throw || pose.arms == Arms::Forward {
            m.arm.set(1.0);
            m.arm_z = if pose.moment == Moment::Throw { 0.95 } else { 0.46 };
        }
        for (s, x) in m.hold.iter_mut().zip(hold) {
            s.set(x);
        }
        if let Some(p) = pose.walk {
            m.gait.set(1.0);
            m.phase = p;
        }
        if pose.blink && dice((m.t / 0.14).floor()) < 0.03 {
            m.blink = -0.075;
        }
        m.settle();
        m
    }

    /// Works out the body and puts the ears and the tail where they come to rest.
    fn settle(&mut self) {
        self.body();
        self.head_lift.set(self.head_lift.to);
        self.body();
        self.ears = [-1.0, 1.0].map(|side| Point { p: self.ear_aim(side), v: [0.0; 3] });
        self.tail = self.tail_aim().map(|p| Point { p, v: [0.0; 3] });
        self.leash();
    }

    /// Jumps on its own, `v` cells a second up.
    pub fn jump(&mut self, v: f64) {
        if self.air <= 0.001 {
            self.air_v = v;
            self.jelly.v += v * 1.1;
        }
    }

    /// Shoots out a forepaw: down in front of it, or (`high`) up over its head.
    pub fn paw(&mut self, high: bool) {
        if self.arm.x < 0.02 {
            self.paw = usize::from(self.side.to > 0.0);
            self.arm_z = if high { 0.95 } else { 0.46 };
        }
        self.arm_t = 0.0;
        self.idle = 0.0;
        self.jelly.v += if high { 2.4 } else { -1.6 };
    }

    /// Comes up out of a puddle where it is now: after a jump through space, or a life
    /// lost.
    pub fn rise(&mut self) {
        for (s, x) in self.hold.iter_mut().zip(PUDDLE) {
            s.set(x);
        }
        for s in [&mut self.gait, &mut self.dash, &mut self.push, &mut self.jelly, &mut self.arm].into_iter().chain(&mut self.lag) {
            s.set(0.0);
        }
        (self.air, self.air_v) = (0.0, 0.0);
        self.roll.set(0.0);
        self.scale.set(0.25);
        self.scale.to = 1.0;
        self.puddle = PUDDLED;
        self.settle();
    }

    /// Whether the fur stands on end.
    fn bristling(&self) -> bool {
        self.mood == Mood::Scared && self.hold[FUR].x > 0.2
    }

    /// Moves it on by `dt` seconds.
    pub fn step(&mut self, dt: f64, d: &Drive) {
        if dt <= 0.0 {
            return;
        }
        self.feel(d);
        let n = (dt / STEP).ceil().max(1.0);
        for _ in 0..n as u32 {
            self.sub(dt / n, d);
        }
    }

    /// What starts all at once: a change of speed or of mood.
    fn feel(&mut self, d: &Drive) {
        if d.mood != self.mood {
            if d.mood == Mood::Scared {
                self.jump(1.7);
            }
            if self.mood == Mood::Win {
                // on over, whichever way is shorter
                self.roll.to = (self.roll.x / TAU).round() * TAU;
            }
            (self.mood, self.mood_t, self.idle) = (d.mood, 0.0, 0.0);
        }
        let v = if d.going && !d.blocked { d.v } else { (0.0, 0.0) };
        if v != self.v {
            let (was, now) = (self.v.0.hypot(self.v.1), v.0.hypot(v.1));
            self.lag[0].v -= (v.0 - self.v.0) * 0.32;
            self.lag[1].v -= (v.1 - self.v.1) * 0.32;
            if was < 0.1 {
                self.jelly.v += 1.7;
                if self.gait.x < 0.04 {
                    self.phase = 0.02;
                }
            } else if now < 0.1 {
                self.jelly.v -= 2.4;
            } else if (v.0 * self.v.0 + v.1 * self.v.1) < 0.5 * was * now {
                self.jelly.v -= 0.9;
            }
            self.v = v;
        }
        if d.going {
            if self.idle > SLEEPS {
                self.jump(1.9);
                self.jelly.v += 2.0;
            }
            self.idle = 0.0;
        }
    }

    fn sub(&mut self, dt: f64, d: &Drive) {
        self.t += dt;
        self.mood_t += dt;
        self.arm_t += dt;
        let moving = d.going && !d.blocked;
        let pace = self.v.0.hypot(self.v.1);
        if !d.going && self.mood == Mood::None && self.puddle <= 0.0 {
            self.idle += dt;
        }
        match d.dir {
            Dir::Left => self.side.to = 1.0,
            Dir::Right => self.side.to = -1.0,
            _ => {}
        }

        // which hold, and how fast it is taken
        let flying = self.mood == Mood::Fly;
        self.dash.to = match () {
            _ if !moving => 0.0,
            _ if flying => 0.75,
            _ => smooth((d.fast - 0.35) / 0.5),
        };
        let (hold, quick) = match () {
            _ if self.puddle > 0.0 => (&PUDDLE, 21.0),
            _ if self.mood != Mood::None => (self.mood.hold(), if d.going || self.mood == Mood::Scared { 21.0 } else { 11.0 }),
            _ if self.idle > SLEEPS => (&SLEEP, 5.5),
            _ if self.idle > SITS => (&SIT, 11.0),
            _ => (&STAND, if d.going { 21.0 } else { 11.0 }),
        };
        for (s, &to) in self.hold.iter_mut().zip(hold) {
            s.to = to;
            s.w += (quick - s.w) * (dt * 14.0).min(1.0);
            s.step(dt);
        }
        if self.puddle > 0.0 {
            self.puddle -= dt;
            if self.puddle <= 0.0 {
                self.jump(2.6);
            }
        }

        self.turn(dt, d);

        // the gait: a bound, the front lands first and the rump follows
        let joy = self.mood == Mood::Win && self.mood_t < JOY_JUMPS;
        self.gait.to = match () {
            _ if flying => 0.0,
            _ if moving || joy => 1.0,
            _ if d.going => 0.42,
            _ => 0.0,
        };
        self.push.to = if d.going && d.blocked { 1.0 } else { 0.0 };
        self.reach.to = if self.mood == Mood::Win { 0.25 } else { 1.0 };
        self.phase += dt * match () {
            _ if moving => pace / mix(HOP.0, HOP.1, self.dash.x),
            _ if joy => 2.6,
            _ if d.going => 4.2,
            _ => 1.6 * self.gait.x,
        };
        if self.air > 0.0 || self.air_v > 0.0 {
            self.air_v -= 15.0 * dt;
            self.air += self.air_v * dt;
            if self.air <= 0.0 {
                self.jelly.v += self.air_v * 0.9;
                (self.air, self.air_v) = (0.0, 0.0);
            }
        }
        if self.mood == Mood::Win && !joy {
            self.roll.to = -PI * self.side.to + (self.mood_t * 9.0).sin() * 0.13;
        }
        self.arm.to = if self.arm_t < 0.16 { 1.0 } else { 0.0 };

        // where it looks, and blinking
        let look = match d.look {
            _ if moving => {
                let a = bearing(d.dir).0;
                (a.cos() * 0.6, a.sin() * 0.5)
            }
            Some((x, y)) => {
                let far = x.hypot(y).max(0.01);
                let k = (far / 1.6).min(1.0) / far;
                (x * k, y * k)
            }
            None => (0.0, 0.0),
        };
        (self.gaze[0].to, self.gaze[1].to) = (look.0, -look.1);
        self.blink -= dt;
        if self.blink < -0.15 {
            self.blink = 1.6 + dice(self.t) * 3.6;
        }
        self.flick -= dt;
        if self.flick < 0.0 {
            self.flick = 2.0 + dice(self.t + 0.5) * 4.0;
            let left = self.flick > 4.0;
            self.ears[usize::from(!left)].v[0] += if left { -2.2 } else { 2.2 };
        }
        let own = [&mut self.gait, &mut self.dash, &mut self.push, &mut self.reach, &mut self.jelly, &mut self.roll, &mut self.scale, &mut self.arm, &mut self.side];
        for s in own.into_iter().chain(&mut self.lag).chain(&mut self.gaze) {
            s.step(dt);
        }
        self.body();
        self.head_lift.step(dt);

        let aims = [self.ear_aim(-1.0), self.ear_aim(1.0)];
        let drag = [self.v.0 * 42.0, self.v.1 * 42.0, 0.0];
        for (e, to) in self.ears.iter_mut().zip(aims) {
            e.step(to, 46.0, 0.36, drag, dt);
        }
        self.wag(dt);
    }

    /// Turning: one goal for the whole body, the head gets there first, the rump last.
    fn turn(&mut self, dt: f64, d: &Drive) {
        let (mut base, mut face) = bearing(d.dir);
        if face != 0.0 {
            face += face.signum() * 0.20 * smooth((self.idle - 0.5) / 0.6);
        }
        let shown = matches!(self.mood, Mood::Win | Mood::Lose | Mood::Out);
        if d.dir == Dir::Up && (self.idle > SITS || shown) {
            // it shows its face when it has nowhere to go
            (base, face) = if self.side.to > 0.0 { (PI - 0.30, -0.90) } else { (0.30, 0.90) };
        }
        if self.puddle > 0.0 || self.mood == Mood::Bubble {
            (base, face) = (FRAC_PI_2, 0.0);
        }
        self.goal += wrap(base - self.goal);
        let sway = if self.idle > SITS && self.idle < SLEEPS { (self.t * 0.55).sin() * 0.16 } else { 0.0 };
        let wiggle = if self.mood == Mood::Pounce { (self.t * 17.0).sin() * 0.20 } else { 0.0 };
        self.head.to = self.goal + face + sway;
        self.chest.to = self.goal;
        self.rump.to = self.goal + wiggle;
        for s in [&mut self.head, &mut self.chest, &mut self.rump] {
            s.step(dt);
        }
    }

    /// Works out the balls and the feet from the springs.
    fn body(&mut self) {
        let h = |i: usize| self.hold[i].x;
        let (dash, gait, press, melt) = (self.dash.x, self.gait.x, self.push.x, h(MELT));
        let high = mix(0.125, 0.115, dash) * gait;
        // a hop's height, never under the ground, and how much it is pressed down instead
        let rise = |p: f64| {
            let z = hop(p) * high;
            let up = (z + (z * z + 0.0004).sqrt()) / 2.0 - 0.01 * (1.0 - gait.clamp(0.0, 1.0));
            (up, up - z)
        };
        let ((lc, qc), (lb, qb), (lr, qr)) = (rise(self.phase), rise(self.phase - 0.07), rise(self.phase - 0.15));
        self.head_lift.to = lc - qc * 0.75;
        let jelly = self.jelly.x;
        let breath = (self.t * if h(OPEN) < 0.3 { 1.9 } else { 2.6 }).sin() * 0.012 * (1.0 - gait);
        let long = 1.0 + 0.75 * dash - 0.22 * press + 0.25 * (lr - lc) / 0.15 * gait - jelly * 0.35;
        let ball = |yaw: f64, f: f64, z: f64, r: f64, lift: f64, squash: f64, lag: f64| {
            let q = jelly * 0.9 + breath - squash * 2.1;
            Ball {
                x: yaw.cos() * f + self.lag[0].x * lag,
                y: yaw.sin() * f + self.lag[1].x * lag,
                z: z * (1.0 + q * 0.85) - 0.03 * dash + lift + self.air,
                rx: r * h(WIDE) * (1.0 - q * 0.55) * (1.0 - 0.05 * dash) * 1.075,
                ry: r * h(THICK) * (1.0 + q) * (1.0 - 0.16 * dash),
            }
        };
        let (chest_f, rump_f) = (h(CHEST_F) * long, h(RUMP_F) * long);
        self.balls = [
            ball(self.rump.x, rump_f, h(RUMP_Z), 0.325, lr, qr, 0.35),
            ball(self.chest.x, 0.0, h(BELLY_Z), 0.352, lb, qb, 0.6),
            ball(self.chest.x, chest_f, h(CHEST_Z), 0.325, lc, qc, 0.85),
        ];
        // the head sits on the chest and nods behind it
        let mut head = ball(self.head.x, 0.0, h(HEAD_Z), 0.362, 0.0, 0.0, 1.45);
        let on = h(HEAD_F) + 0.20 * dash + 0.06 * press;
        head.x += self.chest.x.cos() * on;
        head.y += self.chest.x.sin() * on;
        head.z += self.head_lift.x - 0.13 * dash - 0.03 * press;
        let q = (jelly * 0.55 - qc * 0.7).clamp(-0.3, 0.3);
        head.rx = 0.362 * (1.0 - q * 0.5);
        head.ry = 0.362 * (1.0 + q * 0.7) * mix(1.0, h(THICK), melt);
        self.skull = head;

        // the feet: on the ground while they push, with the body in the air
        let step = mix(HOP.0, HOP.1, dash) * ON_GROUND / 2.0 * gait * self.reach.x;
        let (splay, tuck) = (h(SPLAY), h(TUCK));
        let thin = smooth(melt * 1.4);
        self.feet = std::array::from_fn(|i| {
            let (f, side, late) = FEET[i];
            let front = i < 2;
            let (yaw, lift, own, at) = if front { (self.chest.x, lc, self.balls[2], chest_f) } else { (self.rump.x, lr, self.balls[0], rump_f) };
            let (c, n) = (yaw.cos(), yaw.sin());
            let p = self.phase - late;
            let mut ff = mix(f * (1.0 + 0.25 * dash - 0.12 * press) + stride(p) * step, f.signum() * 0.44, splay);
            let mut ss = mix(side * mix(1.0, 1.25, splay), side.signum() * 0.30, splay);
            let mut z = 0.085 + lift + airborne(p) * 0.05 * gait + self.air;
            if !front {
                ff = mix(ff, -0.03, tuck * 0.7);
                ss *= 1.0 + tuck * 0.3;
            }
            let out = if i == self.paw { self.arm.x } else { 0.0 };
            ff = mix(ff, 0.56, out);
            ss = mix(ss, side * 0.8, out);
            z = mix(z, self.arm_z, out);
            let r = 0.086 * mix(1.0, 0.35, thin) * mix(1.0, 0.92, tuck);
            Foot {
                at: [c * ff - n * ss, n * ff + c * ss, z.max(r * 0.9)],
                hip: [c * f * 0.8 - n * side * 0.8 + (own.x - c * at) * 0.7, n * f * 0.8 + c * side * 0.8, (own.z - 0.20).max(0.09)],
                r,
                toes: yaw,
            }
        });
    }

    /// The axes of the face: forward, sideways, up.
    fn face(&self) -> [[f64; 3]; 3] {
        let tilt = self.hold[TILT].x + (-self.head_lift.v * 0.02).clamp(-0.12, 0.12);
        let ((n, c), (st, ct)) = (self.head.x.sin_cos(), tilt.sin_cos());
        [[ct * c, ct * n, st], [-n, c, 0.0], [-st * c, -st * n, ct]]
    }

    /// Where the tip of the ear on `side` (-1, 1) wants to be.
    fn ear_aim(&self, side: f64) -> [f64; 3] {
        let (h, n) = (&self.skull, self.head.x.sin());
        let c = self.head.x.cos();
        let back = self.hold[EAR_BACK].x + self.dash.x * 0.75;
        let down = self.hold[EAR_DOWN].x;
        let long = mix(1.56, 1.02, (self.hold[MELT].x * 1.3).clamp(0.0, 1.0)) * mix(1.0, 0.93, down);
        let a = mix(0.56, 1.28, down);
        let (s, u, f) = (a.sin() * side, a.cos(), -0.6 * back);
        let k = long / (s * s + u * u + f * f).sqrt();
        [h.x + (c * f - n * s) * k * h.rx, h.y + (n * f + c * s) * k * h.rx, h.z + u * k * h.ry]
    }

    /// Where the tail wants to be: out from the hip and curling up, streaming out when it
    /// runs, or against its side on the ground.
    fn tail_aim(&self) -> [[f64; 3]; TAIL] {
        let h = |i: usize| self.hold[i].x;
        let (dash, gait, yaw, root) = (self.dash.x, self.gait.x, self.rump.x, self.balls[0]);
        let (c, n) = (-yaw.cos(), -yaw.sin());
        let up = (h(TAIL_UP).clamp(0.0, 1.3) * (1.0 - 0.8 * dash) * (1.0 - 0.30 * gait)).clamp(0.0, 1.0);
        let (round, melt) = (h(TAIL_WRAP).clamp(0.0, 1.0), h(MELT).clamp(0.0, 1.0));
        // seen from the front or the back it is short enough to hide behind the body, so
        // there it grows from the hip and points to one side
        let (behind, aside) = (yaw.sin().abs(), yaw.sin().abs() * self.side.x);
        let (bx, by, bz) = (root.x + c * root.rx * 0.72 + aside * 0.31, root.y + n * root.rx * 0.72, (root.z - 0.02 * h(THICK) - 0.27 * yaw.sin().max(0.0)).max(0.08));
        let seg = TAIL_LEN / (TAIL - 1) as f64;
        let (mut along, mut rise) = (0.0, 0.0);
        std::array::from_fn(|i| {
            let u = i as f64 / (TAIL - 1) as f64;
            let sway = (self.t * mix(2.1, 12.0, dash.max(gait * 0.5)) - u * 2.6).sin() * u * mix(0.075, 0.06, dash) * (1.0 - round);
            if i > 0 {
                // out, then up in one bend
                let v = u - 0.5 / (TAIL - 1) as f64;
                let tall = 1.36 * smooth(v * 1.25) + (self.t * 2.1 - v * 2.4).sin() * 0.12;
                let low = 0.10 + (self.t * 12.0 - v * 5.5).sin() * 0.21 * (gait + dash);
                let a = mix(low, tall, up);
                along += a.cos() * seg;
                rise += a.sin() * seg;
            }
            let free = [bx + c * along + aside * along - n * sway, by + n * along * mix(0.8, 0.3, behind) + c * sway, bz + rise - h(SPLAY) * u * (bz - 0.06).max(0.0)];
            let w = yaw + PI + self.side.x * (0.25 + 1.0 * u);
            let k = round * smooth(u * 2.5);
            let p = [mix(free[0], w.cos() * 0.49, k), mix(free[1], w.sin() * 0.45 + 0.03, k), mix(free[2], mix(bz, 0.09, smooth(u * 2.0)), round)];
            [mix(p[0], root.x, melt), mix(p[1], root.y, melt), mix(p[2], 0.05, melt)]
        })
    }

    /// The tail follows, the tip the latest.
    fn wag(&mut self, dt: f64) {
        let to = self.tail_aim();
        self.tail[0].p = to[0];
        for i in 1..TAIL {
            let u = i as f64 / (TAIL - 1) as f64;
            self.tail[i].step(to[i], mix(60.0, 15.0, u.sqrt()), mix(0.9, 0.42, u), [0.0; 3], dt);
        }
        self.leash();
    }

    /// Keeps the tail in one piece and off the ground.
    fn leash(&mut self) {
        let longest = TAIL_LEN / (TAIL - 1) as f64 * 1.5;
        for i in 1..TAIL {
            let base = self.tail[i - 1].p;
            let q = &mut self.tail[i];
            let d: [f64; 3] = std::array::from_fn(|k| q.p[k] - base[k]);
            let len = d.iter().map(|v| v * v).sum::<f64>().sqrt();
            if len > longest {
                q.p = std::array::from_fn(|k| base[k] + d[k] * longest / len);
            }
            q.p[2] = q.p[2].max(0.055);
        }
    }
}

// ---------------------------------------------------------------- drawing

/// Adds an ellipse to the path. Everything black goes into one path, all of it wound the
/// same way, so that it stays one shape when it is drawn see-through.
fn dot(c: &Ctx, x: f64, y: f64, rx: f64, ry: f64) {
    let (rx, ry) = (rx.max(0.001), ry.max(0.001));
    c.move_to(x + rx, y);
    let _ = c.ellipse(x, y, rx, ry, 0.0, 0.0, TAU);
}

/// Adds the band between two circles of radius `r`, without its round ends.
fn band(c: &Ctx, (x0, y0): (f64, f64), (x1, y1): (f64, f64), r: f64) {
    let len = (x1 - x0).hypot(y1 - y0);
    if len < 1e-6 {
        return;
    }
    let (nx, ny) = (-(y1 - y0) / len * r, (x1 - x0) / len * r);
    c.move_to(x0 - nx, y0 - ny);
    c.line_to(x1 - nx, y1 - ny);
    c.line_to(x1 + nx, y1 + ny);
    c.line_to(x0 + nx, y0 + ny);
    c.close_path();
}

impl Mun {
    /// Draws it with its feet at (x, y), a cell `cell` px wide.
    pub fn draw(&self, ctx: &Ctx, x: f64, y: f64, cell: f64) {
        let size = cell * self.scale.x.max(0.0);
        if size < 0.5 {
            return;
        }
        ctx.save();
        let _ = ctx.translate(x, y);
        let _ = ctx.scale(size, size);
        if self.bristling() {
            let _ = ctx.translate((self.t * 71.0).sin() * 0.008, 0.0);
        }
        self.turn_over(ctx);
        ctx.set_fill_style_str(COAT);
        ctx.set_stroke_style_str(COAT);
        ctx.set_line_cap("round");
        self.whiskers(ctx);
        ctx.begin_path();
        self.trunk(ctx);
        self.limbs(ctx);
        self.fur(ctx);
        ctx.fill();
        self.features(ctx);
        ctx.restore();
        if self.idle > SLEEPS + 1.0 {
            self.snore(ctx, x, y, cell);
        }
    }

    /// Rolls it over its own middle, kept on the ground.
    fn turn_over(&self, ctx: &Ctx) {
        let r = self.roll.x;
        if r.abs() < 0.002 {
            return;
        }
        let mid = -0.42;
        let (sn, cs) = r.sin_cos();
        let low = self.balls.iter().chain([&self.skull]).map(|b| {
            let (x, y) = b.at();
            x * sn + (y - mid) * cs + mid + b.ry
        });
        let _ = ctx.translate(0.0, mid - (low.fold(f64::MIN, f64::max) + 0.02) * (r.abs() / 0.5).min(1.0));
        let _ = ctx.rotate(r);
        let _ = ctx.translate(0.0, -mid);
    }

    /// The balls from the rump to the head.
    fn trunk(&self, c: &Ctx) {
        for w in self.balls.windows(2) {
            let ((ax, ay), (bx, by)) = (w[0].at(), w[1].at());
            for k in 0..=6 {
                let t = k as f64 / 6.0;
                dot(c, mix(ax, bx, t), mix(ay, by, t), mix(w[0].rx, w[1].rx, t), mix(w[0].ry, w[1].ry, t));
            }
        }
        // the neck, thinner as the head leaves the chest
        let (a, b) = (self.balls[2], self.skull);
        let ((ax, ay), (bx, by)) = (a.at(), b.at());
        let waist = (0.10 + ((ax - bx).hypot(ay - by) - 0.3) * 1.1).clamp(0.06, 0.55);
        for k in 1..7 {
            let t = k as f64 / 7.0;
            let thin = 1.0 - (PI * t).sin() * waist;
            dot(c, mix(ax, bx, t), mix(ay, by, t), mix(a.rx, b.rx, t) * thin, mix(a.ry, b.ry, t) * thin);
        }
        dot(c, bx, by, b.rx, b.ry);
        let melt = self.hold[MELT].x.clamp(0.0, 1.0);
        if melt > 0.02 {
            // the edge of the puddle comes and goes
            let (x, y) = self.balls[1].at();
            dot(c, x, y, 0.44 * melt, 0.17 * melt);
            for i in 0..9 {
                let k = i as f64;
                let a = k / 9.0 * TAU + self.t * 0.35;
                let r = (0.30 + 0.05 * (self.t * 3.1 + k * 2.4).sin()) * melt;
                dot(c, x + a.cos() * r * 1.35, y + a.sin() * r * 0.52, (0.17 + 0.03 * (k * 1.9).sin()) * melt, 0.095 * melt);
            }
        }
    }

    /// The tail on screen.
    fn tail_line(&self) -> [(f64, f64); TAIL] {
        self.tail.map(|q| (q.p[0], flat_y(q.p[1], q.p[2])))
    }

    fn limbs(&self, c: &Ctx) {
        for f in &self.feet {
            let (hip, foot) = ((f.hip[0], flat_y(f.hip[1], f.hip[2])), (f.at[0], flat_y(f.at[1], f.at[2])));
            dot(c, hip.0, hip.1, f.r, f.r);
            dot(c, foot.0, foot.1, f.r, f.r);
            band(c, hip, foot, f.r);
            dot(c, foot.0 + f.toes.cos() * 0.032, foot.1 + 0.004, f.r * 1.12, f.r * 0.93);
        }
        // ears: soft triangles from inside the head, their edges running into a round tip
        const TIP: f64 = 0.042;
        let (h, melt) = (&self.skull, self.hold[MELT].x);
        let (hx, hy) = h.at();
        let wide = 0.41 * h.rx * mix(1.0, 0.25, (melt * 1.3).clamp(0.0, 1.0));
        for e in &self.ears {
            let (dx, dy) = (e.p[0] - hx, flat_y(e.p[1], e.p[2]) - hy);
            let len = dx.hypot(dy).max(0.01);
            let (ux, uy) = (dx / len, dy / len);
            // across the ear, and along it from the head
            let at = |side: f64, along: f64| (hx + ux * along - uy * side, hy + uy * along + ux * side);
            let (base, tip) = (len * 0.5, (len - TIP).max(len * 0.5 + 0.01));
            let high = tip - base;
            // an edge from the base over the belly to the tip, moved out by the tip's radius
            let out = |x: f64, y: f64| (x / x.hypot(y) * TIP, y / x.hypot(y) * TIP);
            let (low, top) = (out(0.55 * high, 0.28 * wide), out(0.45 * high, 0.72 * wide));
            let a = (wide + low.0, base + low.1);
            let b = (0.72 * wide + (low.0 + top.0) / 2.0, base + 0.55 * high + (low.1 + top.1) / 2.0);
            let d = (top.0, tip + top.1);
            let p = |side: f64, q: (f64, f64)| at(side * q.0, q.1);
            // round the same way as the ellipses
            c.move_to(p(-1.0, a).0, p(-1.0, a).1);
            c.quadratic_curve_to(p(-1.0, b).0, p(-1.0, b).1, p(-1.0, d).0, p(-1.0, d).1);
            c.line_to(p(1.0, d).0, p(1.0, d).1);
            c.quadratic_curve_to(p(1.0, b).0, p(1.0, b).1, p(1.0, a).0, p(1.0, a).1);
            c.close_path();
            let (tx, ty) = at(0.0, tip);
            dot(c, tx, ty, TIP, TIP);
        }
        // the tail: a rope of circles, thicker at the tip
        let line = self.tail_line();
        let k = mix(1.0, 0.3, melt.clamp(0.0, 1.0)) * (1.0 + 0.75 * self.hold[FUR].x.max(0.0));
        for i in 0..TAIL - 1 {
            // through the points in a curve (Catmull-Rom)
            let p = |j: isize| line[(i as isize + j).clamp(0, TAIL as isize - 1) as usize];
            let (a, b, d, e) = (p(-1), p(0), p(1), p(2));
            let n = (((d.0 - b.0).hypot(d.1 - b.1) / (0.03 * k)).ceil() as usize).clamp(1, 8);
            for j in 0..n {
                let t = j as f64 / n as f64;
                let curve = |a: f64, b: f64, d: f64, e: f64| 0.5 * (2.0 * b + (d - a) * t + (2.0 * a - 5.0 * b + 4.0 * d - e) * t * t + (3.0 * b - a - 3.0 * d + e) * t * t * t);
                let r = mix(0.052, 0.063, smooth((i as f64 + t - 6.5) / 1.5)) * k;
                dot(c, curve(a.0, b.0, d.0, e.0), curve(a.1, b.1, d.1, e.1), r, r);
            }
        }
        dot(c, line[TAIL - 1].0, line[TAIL - 1].1, 0.063 * k, 0.063 * k);
    }

    /// Fur on end along the back and the tail.
    fn fur(&self, c: &Ctx) {
        let fur = self.hold[FUR].x.clamp(0.0, 1.2);
        if fur < 0.03 {
            return;
        }
        let spike = |x: f64, y: f64, a: f64, long: f64, w: f64| {
            let (dy, dx) = a.sin_cos();
            c.move_to(x + dy * w, y - dx * w);
            c.line_to(x + dx * long, y + dy * long);
            c.line_to(x - dy * w, y + dx * w);
            c.close_path();
        };
        for (b, from, to, n) in [(0, 2.3, 5.2, 9), (1, 3.5, 5.9, 8), (2, 4.1, 6.9, 8)] {
            let (b, (x, y)) = (&self.balls[b], self.balls[b].at());
            for i in 0..n {
                let k = i as f64;
                let a = mix(from, to, k / (n - 1) as f64) + (self.t * 40.0 + k * 2.0).sin() * 0.02;
                spike(x + a.cos() * b.rx * 0.93, y + a.sin() * b.ry * 0.93, a, (0.12 + 0.035 * (k * 2.7).sin()) * fur + 0.02, 0.05);
            }
        }
        let line = self.tail_line();
        for i in 1..TAIL - 1 {
            let a = (line[i + 1].1 - line[i - 1].1).atan2(line[i + 1].0 - line[i - 1].0);
            for side in [-1.1, 1.1] {
                spike(line[i].0, line[i].1, a + side, (0.155 + 0.02 * (i as f64 * 3.0).sin()) * fur, 0.04);
            }
        }
    }

    /// The point of the head at `a` to the side and `e` up from the middle of the face:
    /// where it is on screen from the head's middle, and how much it faces the viewer.
    fn on_face(&self, face: &[[f64; 3]; 3], a: f64, e: f64) -> ((f64, f64), f64) {
        let ((sa, ca), (se, ce)) = (a.sin_cos(), e.sin_cos());
        let v: [f64; 3] = std::array::from_fn(|i| face[0][i] * ce * ca + face[1][i] * ce * sa + face[2][i] * se);
        let ry = mix(self.skull.ry, self.skull.rx, self.hold[MELT].x * 0.8);
        let (x, y) = (v[0] * self.skull.rx, flat_y(v[1], v[2]) * ry);
        // the head leans into a turn
        let (sn, cs) = ((-self.head.v * 0.012).clamp(-0.35, 0.35) + self.lag[0].x * 0.8).sin_cos();
        ((x * cs - y * sn, x * sn + y * cs), v[1] * CP + v[2] * SP)
    }

    /// Whiskers, three a side: they show where they stick out past the cheeks.
    fn whiskers(&self, c: &Ctx) {
        let melt = self.hold[MELT].x;
        if melt > 0.6 {
            return;
        }
        let (face, (hx, hy)) = (self.face(), self.skull.at());
        c.set_line_width(0.017);
        c.begin_path();
        for side in [-1.22, 1.22] {
            for (i, e) in [0.10, -0.06, -0.22].into_iter().enumerate() {
                let ((x, y), _) = self.on_face(&face, side, e);
                let len = x.hypot(y).max(0.01);
                let (ux, uy) = (x / len, y / len + (i as f64 - 1.0) * 0.16);
                let bend = -self.head.v * 0.006 + self.head_lift.v * 0.03 * x.signum();
                let far = len + 0.115 * (1.0 - melt);
                c.move_to(hx + x * 0.97, hy + y * 0.97);
                c.quadratic_curve_to(hx + ux * len * 1.1, hy + uy * len * 1.1, hx + ux * far - uy * bend, hy + uy * far + bend * 0.6);
            }
        }
        c.stroke();
    }

    /// Eyes, nose and mouth, flat on the ball of the head.
    fn features(&self, c: &Ctx) {
        let h = |i: usize| self.hold[i].x;
        let (face, (hx, hy), melt) = (self.face(), self.skull.at(), h(MELT).clamp(0.0, 1.0));
        c.save();
        // seen through, the face fades less than the coat, or it would go grey
        let alpha = c.global_alpha();
        c.set_global_alpha(1.0 - (1.0 - alpha).powi(2));
        c.begin_path();
        dot(c, hx, hy, self.skull.rx * 1.02, mix(self.skull.ry, self.skull.rx, melt) * 1.02);
        c.clip();
        // draws in the plane that touches the head at (a, e), a head's radius to 1, y up
        let on = |a: f64, e: f64, paint: &dyn Fn()| {
            let ((x, y), facing) = self.on_face(&face, a, e);
            if facing < 0.02 {
                return;
            }
            let d = 0.01;
            let (((ax, ay), _), ((ex, ey), _)) = (self.on_face(&face, a + d, e), self.on_face(&face, a, e + d));
            c.save();
            let _ = c.transform((ax - x) / d, (ay - y) / d, (ex - x) / d, (ey - y) / d, hx + x * 0.985, hy + y * 0.985);
            paint();
            c.restore();
        };
        let blink = if self.blink < 0.0 { 1.0 - ((-self.blink / 0.15).clamp(0.0, 1.0) * PI).sin() } else { 1.0 };
        let open = h(OPEN).clamp(0.0, 1.25) * if h(OPEN) > 0.3 { blink } else { 1.0 } * (1.0 + 0.10 * self.dash.x);
        for side in [-1.0, 1.0] {
            on(side * mix(0.375, 0.42, melt), mix(0.27, 0.02, melt), &|| self.eye(c, side, open, face[1][0]));
        }
        let small = 1.0 - melt;
        if small > 0.12 {
            on(0.0, -0.03, &|| {
                let (w, t) = (0.088 * small, 0.055 * small);
                c.begin_path();
                c.move_to(-w * 0.7, t * 0.6);
                c.line_to(w * 0.7, t * 0.6);
                c.line_to(0.0, -t * 0.75);
                c.close_path();
                c.set_fill_style_str(NOSE);
                c.set_stroke_style_str(NOSE);
                c.set_line_width(0.05 * small);
                c.set_line_join("round");
                c.fill();
                c.stroke();
            });
        }
        let mouth = h(MOUTH).clamp(0.0, 1.2);
        if mouth > 0.05 {
            on(0.0, -0.24, &|| {
                c.begin_path();
                c.move_to(-0.12 * mouth, 0.06);
                c.quadratic_curve_to(0.0, 0.02, 0.12 * mouth, 0.06);
                c.quadratic_curve_to(0.10 * mouth, -0.13 * mouth, 0.0, -0.13 * mouth);
                c.quadratic_curve_to(-0.10 * mouth, -0.13 * mouth, -0.12 * mouth, 0.06);
                c.set_fill_style_str(TONGUE);
                c.fill();
            });
        }
        c.restore();
    }

    /// The eye on `side`, `open` 0..1.25; `across` is how the face's side axis runs on
    /// screen.
    fn eye(&self, c: &Ctx, side: f64, open: f64, across: f64) {
        const R: f64 = 0.244;
        let h = |i: usize| self.hold[i].x;
        if open > 0.1 {
            c.save();
            let (sad, cross) = (h(SAD), self.push.x * 0.8 + h(CROSS));
            let lid = (sad + cross).clamp(0.0, 1.0);
            if lid > 0.02 {
                // the lid cuts the eye off slanting
                let (sn, cs) = (side * 0.42 * (cross - sad)).sin_cos();
                let top = -1.0 + 1.0 + R * mix(1.05, 0.30, lid);
                c.begin_path();
                for (i, (x, y)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, top), (-1.0, top)].into_iter().enumerate() {
                    let (x, y) = (x * cs - y * sn, x * sn + y * cs);
                    if i == 0 { c.move_to(x, y) } else { c.line_to(x, y) }
                }
                c.close_path();
                c.clip();
            }
            c.begin_path();
            dot(c, 0.0, 0.0, R * (1.0 + (open - 1.0).max(0.0) * 0.6), R * open);
            c.set_fill_style_str(EYE);
            c.fill();
            c.clip();
            let big = h(PUPIL) * (1.0 + 0.05 * (self.t * 1.7).sin());
            let x = self.gaze[0].x * 0.072 * across.signum() * (across.abs() * 1.4).min(1.0);
            c.begin_path();
            dot(c, x, self.gaze[1].x * 0.045, 0.148 * big, 0.180 * big);
            c.set_fill_style_str(COAT);
            c.fill();
            c.restore();
        }
        if open < 0.34 {
            let bow = h(JOY).clamp(-1.0, 1.0) * 0.13 * (1.0 - open / 0.34);
            c.begin_path();
            c.move_to(-R * 0.8, -bow * 0.55);
            c.quadratic_curve_to(0.0, bow * 1.5, R * 0.8, -bow * 0.55);
            c.set_stroke_style_str(EYE);
            c.set_line_width(0.052);
            c.stroke();
        }
    }

    /// z z z over one asleep.
    fn snore(&self, c: &Ctx, x: f64, y: f64, cell: f64) {
        let (hx, hy) = self.skull.at();
        let alpha = c.global_alpha();
        c.save();
        c.set_line_join("round");
        for i in 0..3 {
            let t = (self.t * 0.32 + i as f64 / 3.0).fract();
            let z = (0.045 + 0.05 * t) * cell;
            let zx = x + (hx - self.side.x * (0.30 + 0.22 * t) + (t * 6.0).sin() * 0.02) * cell;
            let zy = y + (hy - 0.30 - 0.42 * t) * cell;
            c.set_global_alpha(alpha * (t * PI).sin());
            c.begin_path();
            c.move_to(zx - z, zy - z);
            c.line_to(zx + z, zy - z);
            c.line_to(zx - z, zy + z);
            c.line_to(zx + z, zy + z);
            for (color, w) in [(COAT, 0.036), (EYE, 0.018)] {
                c.set_stroke_style_str(color);
                c.set_line_width(w * cell);
                c.stroke();
            }
        }
        c.restore();
    }

    /// How high the top of its head is over its feet, in cells.
    pub fn top(&self) -> f64 {
        -(self.skull.at().1 - self.skull.ry)
    }

    /// Which way its head points, as an angle on the ground.
    #[cfg(test)]
    pub fn heading(&self) -> f64 {
        self.head.x
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// Seconds it has been in this mood.
    pub fn mood_for(&self) -> f64 {
        self.mood_t
    }

    /// Stars going round over its head, drawn for one whose feet are at (x, y).
    pub fn dizzy(&self, ctx: &Ctx, x: f64, y: f64, cell: f64, time: f64) {
        for i in 0..3 {
            let a = time / 170.0 + i as f64 * TAU / 3.0;
            star(ctx, x + (self.skull.x + a.cos() * 0.36) * cell, y - (self.top() + 0.10 - a.sin() * 0.1) * cell, cell * 0.105, 5, GOLD, 1.4);
        }
    }
}

/// `pose` as Mun holds it, its feet at (x, y), a cell `cell` px wide.
pub fn draw_still(ctx: &Ctx, x: f64, y: f64, cell: f64, pose: &Pose) {
    let m = Mun::still(pose);
    ctx.save();
    let _ = ctx.translate(x, y - pose.lift * cell / 48.0);
    if pose.tilt != 0.0 {
        let _ = ctx.rotate(pose.tilt);
    }
    m.draw(ctx, 0.0, 0.0, cell);
    if pose.eyes == Eyes::Dizzy {
        m.dizzy(ctx, 0.0, 0.0, cell, pose.time);
    }
    ctx.restore();
}

/// Its head and shoulders filling a `size` square centred on (cx, cy).
pub fn portrait(ctx: &Ctx, cx: f64, cy: f64, size: f64) {
    let half = size / 2.0;
    ctx.save();
    ctx.begin_path();
    ctx.rect(cx - half, cy - half, size, size);
    ctx.clip();
    let m = Mun::still(&Pose { blink: false, ..Pose::default() });
    // the ears just under the top edge
    let cell = size / 0.92;
    m.draw(ctx, cx, cy - half + 1.17 * cell, cell);
    ctx.restore();
}

/// A jump through space, `t` 0..1: at `from` it has run out into a puddle that sinks
/// away, and drops of it run on to `to`, where it comes up again (`Mun::rise`).
pub fn draw_melt(ctx: &Ctx, from: (f64, f64), to: (f64, f64), cell: f64, t: f64) {
    let left = (1.0 - t).clamp(0.0, 1.0);
    let mut m = Mun::new(1.0, Dir::Down);
    m.t = 1.0 + t;
    for (s, x) in m.hold.iter_mut().zip(PUDDLE) {
        s.set(x);
    }
    // the eyes close as it goes
    m.hold[OPEN].set(1.0 - smooth(t * 1.6));
    m.scale.set(1.0 - smooth(t * 1.25));
    m.settle();
    m.draw(ctx, from.0, from.1, cell);
    ctx.set_fill_style_str(INK);
    ctx.begin_path();
    for k in 1..7 {
        let f = k as f64 / 7.0;
        // each swells as the wave passes it
        let r = cell * 0.13 * (1.0 - ((f - t * 1.15) / 0.32).abs()).clamp(0.0, 1.0) * left.sqrt();
        if r > 0.4 {
            dot(ctx, mix(from.0, to.0, f), mix(from.1, to.1, f), r * 1.35, r * 0.7);
        }
    }
    ctx.fill();
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: Drive = Drive { v: (3.69, 0.0), dir: Dir::Right, going: true, blocked: false, fast: 0.17, look: None, mood: Mood::None };

    /// Standing, facing `dir`.
    fn rest(dir: Dir) -> Drive {
        Drive { v: (0.0, 0.0), dir, going: false, blocked: false, fast: 0.0, look: None, mood: Mood::None }
    }

    /// Everything that is drawn, as points with a name.
    fn points(m: &Mun) -> Vec<(&'static str, [f64; 3])> {
        let mut out = Vec::new();
        for b in m.balls.iter().chain([&m.skull]) {
            out.push(("ball", [b.x, b.y, b.z]));
            out.push(("size", [b.rx, b.ry, 0.0]));
        }
        out.extend(m.feet.iter().map(|f| ("foot", f.at)));
        out.extend(m.ears.iter().map(|e| ("ear", e.p)));
        out.extend(m.tail.iter().map(|q| ("tail", q.p)));
        out.push(("face", m.face()[0].map(|v| v * 0.36)));
        out
    }

    fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
        a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt()
    }

    /// Whatever it is put through, nothing of it moves far in one frame and hardly at
    /// all in those before and after: that is what a jump from pose to pose looks like.
    #[test]
    fn nothing_ever_jumps() {
        let mut seed = 7u64;
        let mut roll = || {
            seed = seed * 48271 % 2147483647;
            seed as f64 / 2147483647.0
        };
        let moods = [Mood::None, Mood::None, Mood::Scared, Mood::Win, Mood::Lose, Mood::Bubble, Mood::Pounce, Mood::Fly, Mood::Out];
        let mut m = Mun::new(1.0, Dir::Down);
        let mut was = points(&m);
        let mut before = vec![(0.0, 0.0); was.len()];
        let mut dir = Dir::Down;
        let mut frames = 0;
        for _ in 0..500 {
            let kind = roll();
            let (still, push) = (kind < 0.3, kind > 0.92);
            if !still {
                dir = Dir::ALL[(roll() * 4.0) as usize % 4];
            }
            let fast = if roll() < 0.35 { 1.0 } else { 0.0 };
            let (dx, dy) = dir.delta();
            let v = if still || push { 0.0 } else { mix(3.28, 5.74, fast) };
            let mood = if roll() < 0.5 { moods[(roll() * moods.len() as f64) as usize % moods.len()] } else { Mood::None };
            let d = Drive { v: (dx as f64 * v, dy as f64 * v), dir, going: !still, blocked: push, fast, look: Some((roll() - 0.5, 1.0)), mood };
            if roll() < 0.2 {
                m.paw(roll() < 0.5);
            }
            let secs = if still && roll() < 0.2 { 10.0 } else { 0.08 + roll() * 1.4 };
            for _ in 0..(secs * 60.0) as u32 {
                m.step(1.0 / 60.0, &d);
                frames += 1;
                let now = points(&m);
                for (k, ((name, p), (_, q))) in now.iter().zip(&was).enumerate() {
                    let moved = far(*p, *q);
                    assert!(moved.is_finite(), "{name} is nowhere in frame {frames}");
                    let (last, earlier) = before[k];
                    let alone = last - 1.7 * moved.max(earlier);
                    assert!(alone < 0.03, "a {name} jumped {last:.3} in frame {frames} ({mood:?})");
                    before[k] = (moved, last);
                }
                was = now;
            }
        }
        assert!(frames > 20_000, "only {frames} frames");
    }

    /// Walking, a foot that is down stays where it is on the board.
    #[test]
    fn a_foot_on_the_ground_does_not_slide() {
        let mut m = Mun::new(1.0, Dir::Right);
        for _ in 0..120 {
            m.step(1.0 / 60.0, &RIGHT);
        }
        let (mut x, mut down) = (0.0, 0);
        let mut stood: [Option<f64>; 4] = [None; 4];
        for _ in 0..120 {
            m.step(1.0 / 60.0, &RIGHT);
            x += RIGHT.v.0 / 60.0;
            for (i, at) in stood.iter_mut().enumerate() {
                let on = (m.phase - FEET[i].2).rem_euclid(1.0);
                if !(0.02..ON_GROUND - 0.02).contains(&on) {
                    *at = None;
                    continue;
                }
                let foot = x + m.feet[i].at[0];
                let first = *at.get_or_insert(foot);
                assert!((foot - first).abs() < 0.05, "foot {i} slid {:.3}", foot - first);
                down += 1;
            }
        }
        assert!(down > 100, "it hardly touches the ground: {down}");
    }

    /// It turns by its head: that is round before the rump is half way.
    #[test]
    fn the_head_turns_before_the_rump() {
        let mut m = Mun::new(1.0, Dir::Right);
        let left = Drive { v: (-3.69, 0.0), dir: Dir::Left, ..RIGHT };
        for _ in 0..120 {
            m.step(1.0 / 60.0, &RIGHT);
        }
        let (h0, r0) = (m.head.x, m.rump.x);
        for _ in 0..9 {
            m.step(1.0 / 60.0, &left);
        }
        let (head, rump) = ((m.head.x - h0) / (m.head.to - h0), (m.rump.x - r0) / (m.rump.to - r0));
        assert!(head > 0.8 && rump < 0.7 * head, "head {head:.2}, rump {rump:.2}");
        // through the front: its face is towards the viewer on the way
        assert!(m.face()[0][1] > 0.0);
    }

    #[test]
    fn it_sits_sleeps_and_wakes() {
        let mut m = Mun::new(1.0, Dir::Left);
        let still = rest(Dir::Left);
        let run = |m: &mut Mun, secs: f64, d: &Drive| (0..(secs * 60.0) as u32).for_each(|_| m.step(1.0 / 60.0, d));
        run(&mut m, 3.0, &still);
        assert!(m.hold[RUMP_Z].x < 0.32 && m.hold[OPEN].x > 0.9, "sitting, awake");
        run(&mut m, 6.0, &still);
        assert!(m.hold[OPEN].x < 0.05 && m.skull.z < 0.5, "asleep, head down");
        run(&mut m, 0.17, &Drive { v: (-3.69, 0.0), dir: Dir::Left, ..RIGHT });
        assert!(m.hold[OPEN].x > 0.6, "eyes open {:.2} at once when it has to go", m.hold[OPEN].x);
    }

    /// The tail is short, but whichever way it stands it shows beside the body, in one piece.
    #[test]
    fn the_short_tail_shows_from_every_side() {
        for dir in Dir::ALL {
            let mut m = Mun::new(1.0, dir);
            for _ in 0..90 {
                m.step(1.0 / 60.0, &rest(dir));
            }
            let line = m.tail_line();
            let long: f64 = m.tail.windows(2).map(|w| far(w[0].p, w[1].p)).sum();
            assert!(long < 1.3 * TAIL_LEN, "{dir:?}: stretched to {long:.2}");
            let (x, y) = line[TAIL - 1];
            for b in m.balls.iter().chain([&m.skull]) {
                let (bx, by) = b.at();
                let out = ((x - bx) / b.rx).hypot((y - by) / b.ry);
                assert!(out > 1.1, "{dir:?}: its tip is behind the body ({out:.2})");
            }
        }
    }

    /// It comes out of a puddle and stands again.
    #[test]
    fn it_rises_from_a_puddle() {
        let mut m = Mun::new(1.0, Dir::Down);
        let tall = m.top();
        m.rise();
        assert!(m.top() < 0.5 * tall, "flat: {:.2} of {tall:.2}", m.top());
        for _ in 0..60 {
            m.step(1.0 / 60.0, &rest(Dir::Down));
        }
        assert!((m.top() - tall).abs() < 0.12 && (m.scale.x - 1.0).abs() < 0.05, "up again: {:.2} of {tall:.2}", m.top());
    }

    /// The body, the feet and the tail are over the ground in every still pose.
    #[test]
    fn a_still_pose_stands_on_the_ground() {
        let base = Pose::default();
        for pose in [base, Pose { side: true, ..base }, Pose { back: true, walk: Some(0.5), ..base }, Pose { eyes: Eyes::Shut, squash: 0.32, ..base }, Pose { moment: Moment::Sad, ..base }] {
            let m = Mun::still(&pose);
            assert!(points(&m).iter().filter(|(n, _)| *n != "face" && *n != "size").all(|(_, p)| p[2] > 0.0));
            let low = m.feet.iter().map(|f| f.at[2] - f.r).fold(f64::MAX, f64::min);
            assert!(low.abs() < 0.03, "its feet are {low:.3} off the ground");
        }
    }
}
