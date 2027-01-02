//! The boss of the workshop: a machine spider out of a city of neon. Black armour with yellow
//! guards, eight eyes in a helmet, two front legs that end in scythes, and behind it a pod
//! with an hourglass of light on its two wing cases: under them is the coil that calls the
//! lightning. One of them is blown off as it gets angry.
//!
//! Its model is built by Sculta (art-direction/sculta) and is all of stiff parts: what gives
//! is its legs and its joints. Its own axes: forward, sideways (to its left, seen from above
//! with y down), up; "the model" is how it stands there.

use std::f64::consts::TAU;

use bb_sim::{Boss, Dir, H, W};

use super::{Beat, Body, Ctx, Drive, What, askew, bearing, round, still, turning};
use crate::mesh::{self, BONES, Bone, Frame, Light, NONE};
use crate::rig::{Foot, Gait, Point, Turn, STEP, Spring, V3, add, but, cross, dice, joint, len, mix, mix3, mul, smooth, sub, unit, wrap};
use crate::solid::{self, Loft, Look, Part, Rgb, Ring, SP, Skin, flat, rgb};

// ---------------------------------------------------------------- colours

const INK: Rgb = rgb(0x09130c);
/// Its light: in the legs, over the back, and in the hourglass and the burner; and in rage.
const NEON: [Rgb; 3] = [rgb(0x3dff4e), rgb(0xa6ff2e), rgb(0xf2ff38)];
const RAGE: Rgb = rgb(0xff3a1c);
/// What the floor of the workshop throws back.
const FLOOR: Rgb = rgb(0xc9a06a);
/// An arc of its coil: round it, and in it.
const ARC: (&str, &str) = ("rgba(96,255,64,0.55)", "#f6ffe8");

// ---------------------------------------------------------------- how it holds itself

type Hold = [f64; 18];
/// The body over where it stands, and its nose up.
const RISE: usize = 0;
const PITCH: usize = 1;
const HEAD_UP: usize = 2;
/// The fangs apart.
const FANGS: usize = 3;
/// The end of the pod up.
const POD_UP: usize = 4;
/// The wing cases open, and the coil out of them.
const CASES: usize = 5;
const COIL: usize = 6;
/// How brightly its light burns.
const GLOW: usize = 7;
/// How far out its feet stand, as a part of where they belong.
const SPLAY: usize = 8;
/// 0 walking on its scythes, 1 holding them as the next six say: the ankles and the points,
/// forward, out and up.
const REACH: usize = 9;
const ANKLE: usize = 10;
const TIP: usize = 13;
/// The head down between the shoulders.
const DUCK: usize = 16;
/// How fast its light flickers.
const SPARK: usize = 17;

const STAND: Hold = [0.0, 0.0, 0.0, 0.10, 0.0, 0.0, 0.0, 0.85, 1.0, 0.0, 0.95, 0.62, 0.75, 1.30, 0.55, 0.20, 0.0, 0.0];
/// Hanging on its thread, all legs under it.
const HANG: Hold = but(STAND, [(PITCH, -0.10), (FANGS, 0.5), (POD_UP, 0.15), (GLOW, 1.1)]);
/// Down on its legs as it has landed.
const CROUCH: Hold = but(STAND, [(RISE, -0.20), (PITCH, -0.05), (HEAD_UP, -0.12), (POD_UP, 0.20), (SPLAY, 1.10), (GLOW, 1.0)]);
/// Reared up, both scythes high.
const REAR: Hold = but(STAND, [
    (RISE, 0.10), (PITCH, 0.46), (HEAD_UP, -0.20), (FANGS, 0.9), (POD_UP, -0.30), (GLOW, 1.15), (REACH, 1.0), (ANKLE, 0.60), (ANKLE + 1, 0.80), (ANKLE + 2, 1.56),
    (TIP, 1.00), (TIP + 1, 0.92), (TIP + 2, 2.20), (SPARK, 0.4),
]);
/// The scythes driven into the floor.
const SLAM: Hold = but(STAND, [
    (RISE, -0.18), (PITCH, -0.16), (HEAD_UP, 0.12), (FANGS, 0.4), (POD_UP, 0.34), (SPLAY, 1.06), (GLOW, 1.2), (REACH, 1.0), (ANKLE, 1.16), (ANKLE + 1, 0.52),
    (ANKLE + 2, 0.94), (TIP, 1.34), (TIP + 1, 0.44), (TIP + 2, 0.36),
]);
/// Up on its legs, scythes and fangs wide.
const ROAR: Hold = but(STAND, [
    (RISE, 0.16), (PITCH, 0.20), (HEAD_UP, 0.22), (FANGS, 1.0), (POD_UP, 0.12), (CASES, 0.35), (GLOW, 1.25), (REACH, 1.0), (ANKLE, 0.55), (ANKLE + 1, 1.10),
    (ANKLE + 2, 1.30), (TIP, 0.74), (TIP + 1, 1.46), (TIP + 2, 2.00), (SPARK, 1.0),
]);
/// Low, the pod up and open, the coil out.
const CHARGE: Hold = but(STAND, [
    (RISE, -0.12), (PITCH, -0.05), (HEAD_UP, -0.06), (FANGS, 0.7), (POD_UP, 0.30), (CASES, 1.0), (COIL, 1.0), (GLOW, 1.15), (SPLAY, 1.12), (SPARK, 1.0),
]);
/// The lightning is off: it is thrown down by it.
const BOLT: Hold = but(CHARGE, [(RISE, -0.28), (POD_UP, 0.44), (COIL, 1.25), (GLOW, 1.5), (SPLAY, 1.16), (SPARK, 0.0)]);
/// Up on its toes with the pod swung high over its back, the silk in it.
const SPIN: Hold = but(STAND, [
    (RISE, 0.10), (PITCH, -0.20), (HEAD_UP, 0.16), (FANGS, 0.6), (POD_UP, 0.74), (GLOW, 1.2), (SPLAY, 0.92), (SPARK, 0.5),
]);
/// The pod flung down and out as the webs fly.
const FLING: Hold = but(STAND, [(RISE, -0.14), (PITCH, 0.16), (HEAD_UP, -0.10), (FANGS, 1.0), (POD_UP, -0.20), (GLOW, 1.4), (SPLAY, 1.12)]);
const DAZED: Hold = but(STAND, [(RISE, -0.30), (PITCH, -0.04), (HEAD_UP, -0.18), (FANGS, 0.6), (POD_UP, -0.10), (GLOW, 0.3), (SPLAY, 1.14), (DUCK, 0.04), (SPARK, 1.0)]);
/// Dead: on its belly, its legs drawn in under it as a spider's are, and its light out.
const DEAD: Hold = but(STAND, [(RISE, -0.38), (PITCH, -0.05), (HEAD_UP, -0.30), (FANGS, 0.8), (POD_UP, -0.22), (CASES, 0.25), (GLOW, 0.0), (SPLAY, 0.64), (DUCK, 0.05), (SPARK, 1.0)]);

// ---------------------------------------------------------------- its measures

/// Cells of the board that are one of its own lengths.
const SIZE: f64 = 0.84;
/// How far before the middle of its chest the middle of the model is over the spot it stands
/// on: the pod is the heavier end.
const AHEAD: f64 = 0.24;
/// What the body tilts about, the head turns on, the pod hangs from and a wing case opens
/// about: forward and up in the model, and the last out to its side too.
const PIVOT: (f64, f64) = (-0.15, 0.60);
const NECK: (f64, f64) = (0.40, 0.62);
const WAIST: (f64, f64) = (-0.42, 0.70);
const HINGE: V3 = [-0.46, 0.14, 1.06];
/// The way up out of the pod, which lies aslant.
const OUT_OF_POD: V3 = [0.242, 0.0, 0.970];
const COIL_TOP: V3 = [-0.87, 0.0, 1.23];
/// The fangs are hung here.
const FANG: V3 = [0.78, 0.16, 0.50];

const SIDES: [f64; 2] = [-1.0, 1.0];
const LEGS: usize = 8;
/// A pair of legs, the front one first: where it comes out of the chest (forward, out), its
/// way from there in degrees, how far on it stands, and how long its blade is.
struct Pair {
    hip: (f64, f64),
    yaw: f64,
    far: f64,
    blade: f64,
}
const PAIRS: [Pair; 4] = [
    Pair { hip: (0.30, 0.33), yaw: 36.0, far: 0.98, blade: 0.62 },
    Pair { hip: (0.10, 0.40), yaw: 70.0, far: 0.92, blade: 0.45 },
    Pair { hip: (-0.13, 0.40), yaw: 104.0, far: 0.92, blade: 0.45 },
    Pair { hip: (-0.33, 0.31), yaw: 136.0, far: 0.92, blade: 0.45 },
];
const HIP_Z: f64 = 0.60;
const THIGH: f64 = 0.66;
const SHIN: f64 = 0.74;
/// How its feet go: four and four, each a little after the one before it on its side.
const WALK: Gait = Gait { long: 0.98, down: 0.56, high: 0.36, most: 0.95, secs: 0.15 };
const RIPPLE: f64 = 0.045;
/// How quickly its head, its chest and its pod turn: the pace of their springs.
const TURNS: [f64; 3] = [14.0, 10.0, 7.5];
/// How far the head and the pod turn on the chest.
const NECK_TURNS: f64 = 0.42;
const WAIST_TURNS: f64 = 0.50;

/// How long the scythes take to come down, and the pod to fling its webs, in seconds.
const STRIKE: f64 = 0.15;
const FLUNG: f64 = 0.10;
/// The wing case that is blown off, and for how long it flies, lies there and sinks, in seconds.
const LOST: usize = 1;
const FLIES: f64 = 0.75;
const LIES: f64 = 2.0;
const SINKS: f64 = 0.6;
/// The middle of it in the model, and how high that is as it lies on the floor.
const CASE: V3 = [-0.97, 0.30, 1.18];
const LYING: f64 = 0.10;

// which bone is which, as in spider.py
const CHEST: usize = 0;
const HEAD: usize = 1;
const FANG_BONES: usize = 2;
const POD: usize = 4;
const COIL_BONE: usize = 5;
const CASE_BONES: usize = 6;
const LEG_BONES: usize = 8;

/// How high it still hangs, `left` seconds before it is down.
fn height(left: f64) -> f64 {
    11.0 * left.max(0.0).powf(1.25)
}

/// Where on the board it is, as the feet see it.
fn on_board(d: &Drive) -> V3 {
    [d.at.0 / SIZE, d.at.1 / SP / SIZE, 0.0]
}

/// `p` of the model turned about `at` (forward, up): its front up by `up` and round by `yaw`.
fn joined(p: V3, at: (f64, f64), up: f64, yaw: f64) -> V3 {
    let ((n, c), f, z) = (up.sin_cos(), p[0] - at.0, p[2] - at.1);
    let (f, s) = round(yaw, f * c - z * n, p[1]);
    let z = (p[0] - at.0) * n + z * c;
    [at.0 + f, s, at.1 + z]
}

/// What a bone does that takes the model where `of` takes its points.
fn bone(of: impl Fn(V3) -> V3) -> Bone {
    let o = of([0.0; 3]);
    let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| sub(of(e), o));
    [0, 1, 2].map(|k| [x[k], y[k], z[k], o[k]])
}

/// The bone of a part drawn along x from its joint at `at`: `x` its way and how much longer
/// it is drawn than it is, `y` across it.
fn along(Frame { at, axes: [x, y, z] }: Frame) -> Bone {
    [0, 1, 2].map(|k| [x[k], y[k], z[k], at[k]])
}

/// A leg as it stands, round the spot the spider is over.
struct Leg {
    hip: V3,
    knee: V3,
    ankle: V3,
    tip: V3,
    /// Across it, level.
    across: V3,
}

/// A wing case on its way off.
struct Flying {
    /// The seconds since.
    t: f64,
    /// Where its middle was, on the board, and where it comes to lie.
    from: V3,
    to: V3,
    /// What it was when it broke, as it was held then.
    was: Bone,
    /// What it turns over about.
    about: V3,
}

impl Flying {
    /// Where its middle is on the board.
    fn at(&self) -> V3 {
        let k = (self.t / FLIES).min(1.0);
        let gone = ((self.t - FLIES - LIES) / SINKS).clamp(0.0, 1.0);
        // it bounces once
        let b = ((self.t - FLIES) / 0.24).clamp(0.0, 1.0);
        let [x, y, z] = mix3(self.from, self.to, k);
        [x, y, z + 1.5 * 4.0 * k * (1.0 - k) + 0.14 * 4.0 * b * (1.0 - b) - 0.7 * gone * gone]
    }

    fn done(&self) -> bool {
        self.t > FLIES + LIES + SINKS
    }

    /// The bone that holds it, `off` from the board to where it is drawn.
    fn bone(&self, off: V3) -> Bone {
        // twice over, and down level
        let (n, c) = (2.0 * TAU * smooth(self.t / FLIES)).sin_cos();
        let level = smooth(self.t / FLIES);
        let turn = |v: V3| {
            let a = self.about;
            add(add(mul(v, c), mul(cross(a, v), n)), mul(a, crate::rig::dot(a, v) * (1.0 - c)))
        };
        let here = add(self.at(), off);
        let flat = |v: V3| [v[0], v[1], v[2] * mix(1.0, 0.85, level)];
        bone(|p| add(here, flat(turn(sub(mesh::put(&self.was, p), self.from)))))
    }
}

pub struct Spider {
    t: f64,
    /// Where it is, as the feet see it: the floor drawn out so that a cell down the board
    /// looks a cell long; and how high over it.
    at: V3,
    high: f64,
    hold: [Spring; 18],
    /// The way it is to turn, not wrapped, and its parts on their way there.
    goal: f64,
    head: Spring,
    chest: Spring,
    pod: Spring,
    side: f64,
    gaze: Spring,
    /// The body thrown back by a hit, and leaning into its way; down on its legs by a blow.
    shove: [Spring; 2],
    roll: Spring,
    sink: Spring,
    /// The pod swinging up and down behind it.
    sway: Spring,
    /// Two to a pair, the right one first.
    feet: [Foot; LEGS],
    ankles: [Point; LEGS],
    tips: [Point; LEGS],
    /// How many rounds of its gait it has walked, how much (0..1) it is walking, and its way
    /// without the jolts of the board's cells.
    gone: f64,
    walk: Spring,
    way: [f64; 2],
    landed: Vec<(f64, f64)>,
    rage: Spring,
    /// One wing case is off, and is on its way for as long as it is to be seen.
    broken: bool,
    flying: Option<Flying>,
    /// How much (0..1) of its thread there still is.
    thread: f64,
    blink: f64,
    what: What,
    k: f64,
}

impl Spider {
    pub fn new(d: &Drive) -> Spider {
        let yaw = bearing(d.dir);
        let at = on_board(d);
        let slow = Spring::new;
        let high = if d.beat.what == What::Land { height(d.beat.left) } else { 0.0 };
        let mut b = Spider {
            t: dice(d.at.0 + d.at.1) * 9.0,
            at,
            high,
            hold: if high > 0.0 { HANG } else { STAND }.map(|x| slow(x, 13.0, 0.8)),
            goal: yaw,
            head: slow(yaw, TURNS[0], 0.75),
            chest: slow(yaw, TURNS[1], 0.82),
            pod: slow(yaw, TURNS[2], 0.62),
            side: if d.dir == Dir::Left { -1.0 } else { 1.0 },
            gaze: slow(0.0, 9.0, 0.9),
            shove: [slow(0.0, 13.0, 0.5); 2],
            roll: slow(0.0, 10.0, 0.5),
            sink: slow(0.0, 15.0, 0.34),
            sway: slow(0.0, 9.0, 0.28),
            feet: [Foot::new(at); LEGS],
            ankles: [Point::default(); LEGS],
            tips: [Point::default(); LEGS],
            gone: 0.0,
            walk: slow(0.0, 9.0, 1.0),
            way: [0.0; 2],
            landed: Vec::new(),
            rage: slow(f64::from(u8::from(d.angry)), 4.0, 1.0),
            broken: d.angry,
            flying: None,
            thread: f64::from(u8::from(high > 0.0)),
            blink: 2.0,
            what: d.beat.what,
            k: d.beat.k,
        };
        for n in 0..LEGS {
            b.feet[n].set(b.home(n));
            let (ankle, tip) = b.reaches(n);
            (b.ankles[n], b.tips[n]) = (still(ankle), still(tip));
        }
        b
    }

    fn h(&self, i: usize) -> f64 {
        self.hold[i].x
    }

    // ------------------------------------------------------------ where its parts are

    /// A swing of its gait, -1..1, as much as it walks: `n` to a round, highest `at` (0..1) of
    /// one.
    fn swing(&self, n: f64, at: f64) -> f64 {
        ((self.gone - at) * n * TAU).cos() * self.walk.x
    }

    /// The point of the model on the board: tilted, turned and moved as the body is.
    fn place(&self, [f, s, z]: V3) -> V3 {
        let ((sp, cp), (sr, cr)) = (self.h(PITCH).sin_cos(), self.roll.x.sin_cos());
        let (f, z) = (f - PIVOT.0, z - PIVOT.1);
        let (f1, z1) = (f * cp - z * sp, f * sp + z * cp);
        let (s1, z2) = (s * cr - z1 * sr, s * sr + z1 * cr);
        // four legs come down twice a round: it sinks on them and lunges on
        let yaw = self.chest.x + 0.05 * self.swing(1.0, 0.0);
        let (x, y) = round(yaw, f1 + PIVOT.0 + AHEAD + 0.05 * self.swing(2.0, 0.15), s1);
        let breath = (self.t * 2.0).sin() * 0.012;
        let z = PIVOT.1 + z2 + self.h(RISE) + breath - 0.045 * self.swing(2.0, 0.02) - 0.20 * self.sink.x.clamp(-0.8, 0.9);
        [self.at[0] + x + self.shove[0].x, self.at[1] + y + self.shove[1].x, z + self.high]
    }

    fn on_head(&self, p: V3) -> V3 {
        let yaw = (self.head.x - self.chest.x + self.gaze.x).clamp(-NECK_TURNS, NECK_TURNS);
        let p = joined(p, NECK, self.h(HEAD_UP), yaw);
        self.place([p[0], p[1], p[2] - self.h(DUCK)])
    }

    /// Fang `i`, `open` or as it is.
    fn on_fang(&self, i: usize, p: V3) -> V3 {
        let open = self.h(FANGS).clamp(-0.2, 1.2);
        let hung = [FANG[0], SIDES[i] * FANG[1], FANG[2]];
        let d = sub(p, hung);
        // apart, and up a little
        let (f, s) = round(SIDES[i] * 0.52 * open, d[0], d[1]);
        let (n, c) = (0.42 * open).sin_cos();
        self.on_head(add(hung, [f * c - d[2] * n, s, f * n + d[2] * c]))
    }

    /// How far (0..1) it is seen from behind.
    fn away(&self) -> f64 {
        smooth(-self.pod.x.sin())
    }

    fn on_pod(&self, p: V3) -> V3 {
        let yaw = (self.pod.x - self.chest.x).clamp(-WAIST_TURNS, WAIST_TURNS) + 0.07 * self.swing(1.0, 0.30);
        let idle = (self.t * 1.7).sin() * 0.018;
        // seen from behind, where what is held up seems to fly, it hangs down to the floor
        let up = self.h(POD_UP) - 0.24 * self.away() + self.sway.x.clamp(-0.5, 0.5) + idle;
        self.place(joined(p, WAIST, -up, yaw))
    }

    fn on_coil(&self, p: V3) -> V3 {
        self.on_pod(add(p, mul(OUT_OF_POD, 0.36 * self.h(COIL).clamp(0.0, 1.4))))
    }

    /// Wing case `i`: it opens out and up like a beetle's.
    fn on_case(&self, i: usize, p: V3) -> V3 {
        // in rage they rattle
        let shakes = 0.05 * self.rage.x * (self.t * 31.0).sin() * (self.t * 3.1).sin().max(0.0);
        let open = (self.h(CASES) + 0.10 * self.rage.x + shakes).clamp(-0.05, 1.3);
        let side = SIDES[i];
        let d = sub(p, [HINGE[0], side * HINGE[1], HINGE[2]]);
        let ((nr, cr), (np, cp)) = ((0.62 * open).sin_cos(), (0.50 * open).sin_cos());
        let (s, z) = (d[1] * cr + side * d[2] * nr, d[2] * cr - side * d[1] * nr);
        let (f, z) = (d[0] * cp + z * np, z * cp - d[0] * np);
        let (f, s) = round(-side * 0.50 * open, f, s);
        self.on_pod([HINGE[0] + f, side * HINGE[1] + s, HINGE[2] + z])
    }

    /// Which pair leg `n` is of, and on which side.
    fn leg(n: usize) -> (&'static Pair, f64) {
        (&PAIRS[n / 2], SIDES[n % 2])
    }

    /// The way leg `n` goes out from its hip, level, on the board.
    fn outward(&self, n: usize) -> V3 {
        let (pair, side) = Spider::leg(n);
        let (s, c) = pair.yaw.to_radians().sin_cos();
        let (x, y) = round(self.chest.x, c, side * s);
        [x, y, 0.0]
    }

    /// Where foot `n` belongs on the floor.
    fn home(&self, n: usize) -> V3 {
        let (pair, side) = Spider::leg(n);
        let (x, y) = round(self.chest.x, pair.hip.0 + AHEAD, side * pair.hip.1);
        let out = mul(self.outward(n), pair.far * self.h(SPLAY));
        [self.at[0] + x + out[0], self.at[1] + y + out[1], 0.0]
    }

    fn hip(&self, n: usize) -> V3 {
        let (pair, side) = Spider::leg(n);
        self.place([pair.hip.0, side * pair.hip.1, HIP_Z])
    }

    /// Where the ankle and the point of leg `n` want to be.
    fn reaches(&self, n: usize) -> (V3, V3) {
        let (pair, side) = Spider::leg(n);
        let (hip, out) = (self.hip(n), self.outward(n));
        let blade = |ankle: V3, tip: V3| (ankle, add(ankle, mul(unit(sub(tip, ankle)), pair.blade)));
        // on the floor: the blade leans in to the hip, the more the further off that is
        let foot = self.feet[n].at;
        let off = [hip[0] - foot[0], hip[1] - foot[1], 0.0];
        let far = len(off).max(0.25);
        let lean = (0.25 + 0.30 * (far - 0.95)).clamp(0.0, 0.7);
        let mut ankle = add(foot, mul(unit(add(mul(off, lean / far), [0.0, 0.0, 1.0])), pair.blade));
        let mut tip = foot;
        // over it they hang, a little drawn in, and reach for the floor as it comes
        let air = smooth(self.high / 1.2);
        if air > 0.0 {
            let drop = add(hip, add(mul(out, 0.70), [0.0, 0.0, 0.18]));
            let (a, t) = blade(drop, add(drop, add(mul(out, 0.05), [0.0, 0.0, -1.0])));
            (ankle, tip) = (mix3(add(ankle, [0.0, 0.0, self.high]), a, air), mix3(add(tip, [0.0, 0.0, self.high]), t, air));
        }
        let held = self.h(REACH).clamp(0.0, 1.0);
        if n < 2 && held > 0.0 {
            let of = |k: usize| self.place([self.h(k), side * self.h(k + 1), self.h(k + 2)]);
            let (a, t) = blade(of(ANKLE), of(TIP));
            (ankle, tip) = (mix3(ankle, a, held), mix3(tip, t, held));
        }
        (ankle, tip)
    }

    /// Leg `n` as it is, round the spot it is over.
    fn stands(&self, n: usize) -> Leg {
        let here = |p: V3| sub(p, self.at);
        let (hip, ankle, tip) = (here(self.hip(n)), here(self.ankles[n].p), here(self.tips[n].p));
        // the knee up, and never over to the other side as the leg is raised
        let up = add([0.0, 0.0, 1.0], mul(self.outward(n), -0.30));
        let way = unit(sub(ankle, hip));
        Leg { hip, knee: joint(hip, ankle, THIGH, SHIN, up), ankle, tip, across: unit(cross(up, way)) }
    }

    // ------------------------------------------------------------ moving

    /// What starts all at once.
    fn feel(&mut self, d: &Drive) {
        let what = d.beat.what;
        if d.hit {
            let (x, y) = round(self.chest.x, -1.0, 0.0);
            self.shove[0].v += x * 2.8;
            self.shove[1].v += y * 2.8;
            self.sink.v += 5.0;
            self.hold[HEAD_UP].v += 5.0;
            self.hold[FANGS].v += 9.0;
            self.hold[CASES].v += 4.0;
            self.sway.v += 2.4;
        }
        // only a new round makes it whole: online, the server's word on a hit may come and go
        if d.angry && !self.broken {
            self.lose();
        } else if !d.angry && what == What::Land {
            (self.broken, self.flying) = (false, None);
        }
        if what != self.what {
            match (self.what, what) {
                (What::Land, _) => {
                    self.sink.v += 13.0;
                    self.sway.v -= 4.5;
                    for n in 0..LEGS {
                        self.feet[n].set(self.home(n));
                    }
                    self.stamp(0..LEGS);
                }
                (What::Stomp, What::Roam) => {
                    self.sink.v += 6.0;
                    self.sway.v += 3.0;
                    self.stamp(0..2);
                }
                (What::Charge, What::Bolt) => {
                    self.sink.v += 9.0;
                    self.sway.v += 4.0;
                }
                (What::Weave, What::Roam) => {
                    self.sink.v += 6.0;
                    self.sway.v -= 4.0;
                }
                (_, What::Dazed | What::Dying) => self.sink.v += 5.0,
                _ => {}
            }
            self.what = what;
        }
    }

    /// The points of `legs` have come down hard.
    fn stamp(&mut self, legs: std::ops::Range<usize>) {
        for n in legs {
            let p = sub(self.tips[n].p, self.at);
            self.landed.push((p[0] * SIZE, p[1] * SP * SIZE));
        }
    }

    /// A wing case is blown off.
    fn lose(&mut self) {
        let case = [CASE[0], SIDES[LOST] * CASE[1], CASE[2]];
        let from = self.on_case(LOST, case);
        let was = bone(|p| self.on_case(LOST, p));
        let (x, y) = round(self.pod.x, -0.75, SIDES[LOST] * 1.0);
        // not over the edge of the board
        let to = [(from[0] + x).clamp(0.6 / SIZE, (W as f64 - 0.6) / SIZE), (from[1] + y).clamp(0.4 / SP / SIZE, (H as f64 - 0.8) / SP / SIZE), LYING];
        let (fx, fy) = round(self.pod.x, 1.0, 0.0);
        self.flying = Some(Flying { t: 0.0, from, to, was, about: [fx, fy, 0.0] });
        self.broken = true;
        self.roll.v -= SIDES[LOST] * 3.0;
        self.sway.v += 4.0;
        self.sink.v += 4.0;
    }

    /// The hold for a beat, and how fast it is taken.
    fn hold_for(&self, b: &Beat) -> (Hold, f64) {
        match b.what {
            What::Land => (HANG, 14.0),
            // the scythes come down on the tick the floor burns
            What::Stomp => if b.left > STRIKE { (REAR, 9.5) } else { (SLAM, 45.0) },
            What::Roar => if b.k < 0.20 { (CROUCH, 15.0) } else { (ROAR, 17.0) },
            What::Charge => (CHARGE, 10.0),
            What::Bolt => (BOLT, 42.0),
            What::Weave => if b.left > FLUNG { (SPIN, 9.0) } else { (FLING, 30.0) },
            What::Dazed => if b.left > 0.28 { (DAZED, 10.0) } else { (STAND, 11.0) },
            What::Dying => if b.k < 0.30 { (ROAR, 15.0) } else { (DEAD, 6.5) },
            _ => (STAND, 12.0),
        }
    }

    fn sub(&mut self, dt: f64, d: &Drive, left: f64) {
        self.t += dt * mix(1.0, 1.4, self.rage.x);
        let b = &d.beat;
        let v = (d.v.0 / SIZE, d.v.1 / SP / SIZE);
        let (hold, quick) = self.hold_for(b);
        for (k, (s, &to)) in self.hold.iter_mut().zip(&hold).enumerate() {
            s.to = to;
            s.w += (quick - s.w) * (dt * 18.0).min(1.0);
            s.z = if k >= REACH { 0.88 } else { 0.74 };
            s.step(dt);
        }
        match b.what {
            What::Stomp if b.left > STRIKE => self.hold[ANKLE + 2].v += (self.t * 44.0).sin() * 22.0 * b.k * dt,
            What::Roar => self.hold[HEAD_UP].v += (self.t * 40.0).sin() * 44.0 * dt,
            What::Charge => {
                self.hold[COIL].v += (self.t * 47.0).sin() * 30.0 * b.k * dt;
                self.hold[CASES].v += (self.t * 39.0).sin() * 24.0 * b.k * dt;
            }
            What::Weave if b.left > FLUNG => self.hold[POD_UP].v += (self.t * 31.0).sin() * 16.0 * b.k * dt,
            What::Dying => self.hold[PITCH].v += (self.t * 23.0).sin() * 26.0 * (1.0 - b.k).powi(2) * dt,
            _ => {}
        }
        self.high = if b.what == What::Land { height(left) } else { 0.0 };
        self.thread = if self.high > 0.0 { 1.0 } else { (self.thread - dt * 3.0).max(0.0) };
        self.rage.to = f64::from(u8::from(d.angry));
        self.rage.step(dt);

        match d.dir {
            Dir::Left => self.side = -1.0,
            Dir::Right => self.side = 1.0,
            _ => {}
        }
        self.goal += turning(self.goal, d.dir, self.side);
        for (s, w) in [&mut self.head, &mut self.chest, &mut self.pod].into_iter().zip(TURNS) {
            (s.to, s.w) = (self.goal, w);
            s.step(dt);
        }
        let eyes = d.look.filter(|_| matches!(self.what, What::Roam | What::Stomp | What::Charge)).map_or(0.0, |(x, y)| wrap((y / SP).atan2(x) - self.chest.x));
        self.gaze.to = if eyes.abs() < 1.9 { eyes.clamp(-0.34, 0.34) } else { 0.0 };

        (self.shove[0].to, self.shove[1].to) = (v.0 * 0.04, v.1 * 0.04);
        self.roll.to = if self.what == What::Roam { 0.045 * self.swing(1.0, 0.25) } else { 0.0 };
        self.sway.to = 0.05 * self.swing(2.0, 0.22);
        for s in [&mut self.roll, &mut self.sink, &mut self.sway, &mut self.gaze].into_iter().chain(&mut self.shove) {
            s.step(dt);
        }
        self.tread(dt, d, v);

        if let Some(f) = &mut self.flying {
            let flew = f.t < FLIES;
            f.t += dt;
            if flew && f.t >= FLIES {
                self.landed.push(((f.to[0] - self.at[0]) * SIZE, (f.to[1] - self.at[1]) * SP * SIZE));
            }
        }
        self.flying.take_if(|f| f.done());

        self.blink -= dt;
        if self.blink < -0.12 {
            self.blink = 2.0 + dice(self.t) * 3.5;
        }
    }

    /// Its eight feet, by the way it goes on the screen.
    fn tread(&mut self, dt: f64, d: &Drive, v: (f64, f64)) {
        let on = d.v.0.hypot(d.v.1);
        let walks = on > 0.05 && self.h(REACH) < 0.5 && self.high == 0.0;
        self.walk.to = f64::from(u8::from(walks));
        self.walk.step(dt);
        for (way, v) in self.way.iter_mut().zip([v.0, v.1]) {
            *way += (v - *way) * (dt * 14.0).min(1.0);
        }
        self.gone += on / WALK.long * dt;
        let round = WALK.long / on.max(0.05);
        let stood = self.feet.map(|f| f.stands());
        let mut came = 0;
        for n in 0..LEGS {
            let home = self.home(n);
            // in the air they go with it
            if self.high > 0.0 || n < 2 && self.h(REACH) > 0.9 {
                self.feet[n].set(home);
                continue;
            }
            let (pair, side) = (n / 2, n % 2);
            let off = (self.feet[n].at[0] - home[0]).hypot(self.feet[n].at[1] - home[1]);
            // it comes down as far ahead as it will be left behind
            let ahead = if walks { round * WALK.down / 2.0 } else { 0.0 };
            let goal = [home[0] + self.way[0] * ahead, home[1] + self.way[1] * ahead, 0.0];
            let (go, step) = if walks {
                let after = ((pair + side) % 2) as f64 / 2.0 + RIPPLE * (3 - pair) as f64;
                (WALK.turn(self.gone, after) == Turn::Step || off > WALK.most, (WALK.high, (round * (1.0 - WALK.down)).clamp(0.14, 0.40)))
            } else {
                // standing it shifts one only while those next to it stand
                let next = [n ^ 1, n.wrapping_sub(2), n + 2];
                let held = next.iter().all(|&k| stood.get(k).is_none_or(|s| *s));
                (held && off > 0.12 || off > WALK.most, (WALK.high * 0.45, WALK.secs))
            };
            if self.feet[n].step(goal, self.at, step, go, dt) && walks {
                came += 1;
                self.landed.push(((goal[0] - self.at[0]) * SIZE, (goal[1] - self.at[1]) * SP * SIZE));
            }
        }
        self.sink.v += 0.55 * f64::from(came);
        for n in 0..LEGS {
            let (ankle, tip) = self.reaches(n);
            if self.high > 0.0 {
                // all of it falls as one
                (self.ankles[n], self.tips[n]) = (still(ankle), still(tip));
                continue;
            }
            let air = if n < 2 { self.h(REACH).clamp(0.0, 1.0) } else { 0.0 };
            let k = mix(74.0, if self.what == What::Stomp { 70.0 } else { 40.0 }, air);
            self.ankles[n].step(ankle, k, 0.85, [0.0; 3], dt);
            self.tips[n].step(tip, k, 0.85, [0.0; 3], dt);
        }
    }

    // ------------------------------------------------------------ drawing

    /// Its bones as they lie, round the spot it is over.
    fn bones(&self) -> [Bone; BONES] {
        let here = |p: V3| sub(p, self.at);
        let mut out = [NONE; BONES];
        out[CHEST] = bone(|p| here(self.place(p)));
        out[HEAD] = bone(|p| here(self.on_head(p)));
        out[POD] = bone(|p| here(self.on_pod(p)));
        out[COIL_BONE] = bone(|p| here(self.on_coil(p)));
        for i in 0..2 {
            out[FANG_BONES + i] = bone(|p| here(self.on_fang(i, p)));
            if !(self.broken && i == LOST) {
                out[CASE_BONES + i] = bone(|p| here(self.on_case(i, p)));
            }
        }
        if let Some(f) = &self.flying {
            out[CASE_BONES + LOST] = f.bone(mul(self.at, -1.0));
        }
        for n in 0..LEGS {
            let l = self.stands(n);
            for (k, (from, to, long)) in [(l.hip, l.knee, THIGH), (l.knee, l.ankle, SHIN), (l.ankle, l.tip, Spider::leg(n).0.blade)].into_iter().enumerate() {
                let way = sub(to, from);
                let x = unit(way);
                let y = askew(l.across, x);
                // what a spring has pulled apart is drawn as much longer
                out[LEG_BONES + 3 * n + k] = along(Frame { at: from, axes: [mul(x, len(way) / long), y, cross(x, y)] });
            }
        }
        out
    }

    /// How brightly its light burns now: it goes out in the end, flickering.
    fn power(&self) -> f64 {
        let flicker = self.h(SPARK).clamp(0.0, 1.0);
        let wave = 0.5 + 0.5 * (self.t * 34.0).sin() * (self.t * 13.7).sin();
        let lit = self.h(GLOW).max(0.0) * mix(1.0, 0.72 + 0.28 * wave, flicker);
        if self.what == What::Dying && self.k > 0.3 && self.k < 0.72 && wave < 0.42 { lit * 0.3 } else { lit }
    }

    /// What its light throws on the floor under it.
    fn draw_glow(&self, c: &Ctx, power: f64) {
        let much = 0.50 * power.min(1.2) * (1.0 - self.high / 3.0).clamp(0.0, 1.0);
        if much < 0.01 {
            return;
        }
        let (x, y) = flat(sub(self.place([-0.10, 0.0, 0.0]), self.at));
        let Ok(light) = c.create_radial_gradient(0.0, 0.0, 0.15, 0.0, 0.0, 1.5) else { return };
        let color = NEON[0].mix(RAGE, self.rage.x);
        for (at, a) in [(0.0, much), (0.55, much * 0.45), (1.0, 0.0)] {
            let _ = light.add_color_stop(at, &color.css(a));
        }
        c.save();
        let _ = c.translate(x, y.min(0.15));
        let _ = c.scale(1.0, SP);
        c.set_fill_style_canvas_gradient(&light);
        c.fill_rect(-1.5, -1.5, 3.0, 3.0);
        c.restore();
    }

    /// The thread it came down on, from its back out over the top of the screen.
    fn draw_thread(&self, c: &Ctx) {
        if self.thread <= 0.0 {
            return;
        }
        let (x, y) = flat(sub(self.on_pod([-0.55, 0.0, 1.10]), self.at));
        // let go, it is drawn up
        let (from, to) = (y - 26.0 * (1.0 - self.thread), y - 30.0);
        for (wide, color) in [(0.13, "rgba(80,255,70,0.28)"), (0.045, "#e9ffd6")] {
            c.begin_path();
            c.move_to(x, from);
            c.line_to(x, to);
            c.set_line_width(wide);
            c.set_stroke_style_str(color);
            c.stroke();
        }
    }

    /// The arcs that jump between its coil, its wing cases and its horns as it charges, more
    /// and more of them.
    fn draw_arcs(&self, c: &Ctx) {
        let much = match self.what {
            What::Charge => self.k,
            What::Bolt => 1.0 - self.k,
            _ => return,
        };
        let spot = |p: V3| flat(sub(p, self.at));
        let top = spot(self.on_coil(COIL_TOP));
        let mut ends = vec![spot(self.on_head([0.06, -0.33, 1.36])), spot(self.on_head([0.06, 0.33, 1.36]))];
        ends.extend((0..2).filter(|&i| !(self.broken && i == LOST)).map(|i| spot(self.on_case(i, [-1.20, SIDES[i] * 0.34, 1.16]))));
        // a new one every 70 ms
        let beat = (self.t / 0.07).floor();
        c.begin_path();
        for (n, &(x, y)) in ends.iter().enumerate() {
            if dice(beat * 1.7 + n as f64 * 5.3) > 0.25 + 0.75 * much {
                continue;
            }
            c.move_to(top.0, top.1);
            for k in 1..6 {
                let (t, off) = (f64::from(k) / 6.0, (dice(beat * 3.1 + n as f64 * 7.7 + f64::from(k)) - 0.5) * 0.26);
                // up in a bow, as a hot arc goes
                let bow = -0.30 * 4.0 * t * (1.0 - t);
                c.line_to(mix(top.0, x, t) + off, mix(top.1, y, t) + bow + off * 0.6);
            }
            c.line_to(x, y);
        }
        c.set_line_join("round");
        for (wide, color) in [(0.11, ARC.0), (0.035, ARC.1)] {
            c.set_line_width(wide);
            c.set_stroke_style_str(color);
            c.stroke();
        }
    }

    /// The parts it is drawn from where there is no model, each a tube in space.
    fn parts(&self) -> Vec<Part> {
        const PLATE: Skin = Skin::plain([rgb(0x103a1e), rgb(0x1d5a30), rgb(0x3b8a50)]);
        const DARK: Skin = Skin::plain([rgb(0x08120d), rgb(0x12241a), rgb(0x264534)]);
        const PAINT: Skin = Skin::plain([rgb(0xa86a00), rgb(0xf2b705), rgb(0xffe25a)]);
        const METAL: Skin = Skin::plain([rgb(0x66746a), rgb(0xa5b4a6), rgb(0xe8f2e6)]);
        let light = |c: Rgb| {
            let c = c.mix(RAGE, self.rage.x).mix(DARK.root[1], 1.0 - self.power().min(1.0));
            Skin::plain([c, c, c])
        };
        let here = |p: V3| sub(p, self.at);
        let tube = |of: &dyn Fn(V3) -> V3, rings: &[(f64, f64, f64, f64)]| {
            let ring = |&(f, z, w, h): &(f64, f64, f64, f64)| {
                let m = here(of([f, 0.0, z]));
                Ring { at: m, a: sub(here(of([f, w, z])), m), b: sub(here(of([f, 0.0, z + h])), m) }
            };
            Loft::new(&rings.iter().map(ring).collect::<Vec<_>>())
        };
        let ball = |p: V3, r: f64| Loft::small(&[(-1.0, 0.05), (-0.7, 0.7), (0.0, 1.0), (0.7, 0.7), (1.0, 0.05)].map(|(z, k)| Ring { at: add(p, [0.0, 0.0, z * r]), a: [k * r, 0.0, 0.0], b: [0.0, k * r, 0.0] }));
        let mut out = vec![
            Part::new(tube(&|p| self.place(p), &[(-0.46, 0.60, 0.16, 0.14), (-0.25, 0.64, 0.38, 0.22), (0.20, 0.64, 0.36, 0.22), (0.44, 0.60, 0.18, 0.14)]), DARK),
            Part::new(tube(&|p| self.on_pod(p), &[(-1.56, 1.06, 0.08, 0.08), (-1.40, 1.03, 0.34, 0.28), (-0.97, 0.93, 0.52, 0.45), (-0.58, 0.84, 0.36, 0.30), (-0.42, 0.80, 0.10, 0.10)]), PLATE),
            Part::new(Loft::limb(&[(here(self.on_pod([-1.20, 0.0, 1.40])), 0.09), (here(self.on_pod([-0.76, 0.0, 1.30])), 0.09)], 0.5), light(NEON[2])).lifted(0.2),
            Part::new(tube(&|p| self.on_head(p), &[(0.34, 0.62, 0.24, 0.17), (0.56, 0.67, 0.35, 0.21), (0.80, 0.56, 0.24, 0.13), (0.91, 0.52, 0.10, 0.07)]), PLATE).lifted(0.10),
        ];
        for side in SIDES {
            out.extend([(0.60, 0.112, 0.098), (0.42, 0.252, 0.060), (0.20, 0.068, 0.046), (0.13, 0.190, 0.040)].map(|(t, s, r)| {
                Part::new(ball(here(self.on_head([0.56 + 0.34 * t, side * s, 0.885 - 0.31 * t])), r), light(rgb(0xff2e38))).lifted(0.25)
            }));
            let horn = |f: f64, s: f64, z: f64| here(self.on_head([f, side * s, z]));
            out.push(Part::new(Loft::limb(&[(horn(0.52, 0.18, 0.84), 0.08), (horn(0.32, 0.26, 1.08), 0.07), (horn(0.04, 0.34, 1.38), 0.01)], 1.0), PAINT));
        }
        for (i, side) in SIDES.into_iter().enumerate() {
            let fang = |f: f64, s: f64, z: f64| here(self.on_fang(i, [f, side * s, z]));
            out.push(Part::new(Loft::limb(&[(fang(0.78, 0.15, 0.50), 0.075), (fang(1.0, 0.21, 0.42), 0.07), (fang(0.99, 0.06, 0.10), 0.008)], 1.0), METAL).lifted(0.15));
        }
        for n in 0..LEGS {
            let l = self.stands(n);
            out.push(Part::new(Loft::limb(&[(l.hip, 0.11), (mix3(l.hip, l.knee, 0.5), 0.12), (l.knee, 0.10)], 1.0), PLATE));
            out.push(Part::new(ball(l.knee, 0.12), light(NEON[0])).lifted(0.02));
            out.push(Part::new(Loft::limb(&[(l.knee, 0.09), (mix3(l.knee, l.ankle, 0.35), 0.11), (l.ankle, 0.06)], 1.0), PAINT).lifted(0.03));
            out.push(Part::new(Loft::limb(&[(l.ankle, 0.07), (mix3(l.ankle, l.tip, 0.3), 0.08), (l.tip, 0.008)], 1.0), METAL).lifted(0.03));
        }
        out
    }
}

impl Body for Spider {
    fn step(&mut self, dt: f64, d: &Drive) {
        if dt <= 0.0 {
            return;
        }
        let at = on_board(d);
        // put elsewhere all at once: all of it is there
        let by = sub(at, self.at);
        if len(by) > 1.5 {
            self.at = at;
            for f in &mut self.feet {
                f.set(add(f.at, by));
            }
            for p in self.ankles.iter_mut().chain(&mut self.tips) {
                p.p = add(p.p, by);
            }
        }
        self.landed.clear();
        self.feel(d);
        self.k = d.beat.k;
        let n = (dt / STEP).ceil().max(1.0);
        let from = self.at;
        for i in 0..n as u32 {
            let on = (i + 1) as f64 / n;
            self.at = mix3(from, at, on);
            self.sub(dt / n, d, d.beat.left);
        }
    }

    fn draw(&self, c: &Ctx, white: f64) {
        let _ = c.scale(SIZE, SIZE);
        let power = self.power();
        // dead it goes up in smoke
        let left = if self.what == What::Dying { 1.0 - smooth((self.k - 0.88) / 0.12) } else { 1.0 };
        c.set_global_alpha(left);
        self.draw_glow(c, power);
        self.draw_thread(c);
        let lit = |c: Rgb| Rgb(c.0 * power, c.1 * power, c.2 * power);
        let lids = if self.blink < 0.0 || self.what == What::Dazed || power < 0.15 { 0.16 } else { 1.2 };
        let light = Light { veins: NEON.map(lit), fury: lit(RAGE), floor: FLOOR, glow: power.min(1.0), rage: self.rage.x.clamp(0.0, 1.0), lids, line: 0.021, time: self.t };
        if !mesh::draw(c, Boss::Spider, &self.bones(), &light, &[(0, white)]) {
            solid::draw(c, self.parts(), &Look { ink: INK, line: 0.036, glow: power.min(1.0), white });
        }
        self.draw_arcs(c);
        c.set_global_alpha(1.0);
    }

    fn cast(&self) -> Vec<Vec<((f64, f64), f64)>> {
        let here = |p: V3| sub(p, self.at);
        // the higher it hangs the smaller
        let k = 1.0 - 0.6 * (self.high / 11.0).clamp(0.0, 1.0);
        let spot = |(p, r): (V3, f64)| ((p[0] * SIZE, p[1] * SP * SIZE), r * SIZE * k);
        let chest = vec![(here(self.place([0.15, 0.0, 0.5])), 0.34), (here(self.place([-0.25, 0.0, 0.5])), 0.34)];
        let pod = vec![(here(self.on_pod([-0.72, 0.0, 0.8])), 0.38), (here(self.on_pod([-1.15, 0.0, 0.9])), 0.42)];
        let head = vec![(here(self.on_head([0.50, 0.0, 0.6])), 0.28), (here(self.on_head([0.80, 0.0, 0.5])), 0.18)];
        let legs = (0..LEGS).map(|n| {
            let l = self.stands(n);
            vec![(l.hip, 0.10), (l.knee, 0.11), (l.ankle, 0.08), (l.tip, 0.05)]
        });
        let case = self.flying.iter().filter(|f| f.t < FLIES + LIES).map(|f| (here(f.at()), 0.30)).collect();
        [chest, pod, head, case].into_iter().chain(legs).map(|line| line.into_iter().map(spot).collect()).collect()
    }

    fn landed(&self) -> &[(f64, f64)] {
        &self.landed
    }

    fn deep(&self) -> f64 {
        -self.high
    }

    fn head(&self) -> V3 {
        mul(sub(self.on_head([0.62, 0.0, 0.84]), self.at), SIZE)
    }

    #[cfg(test)]
    fn points(&self) -> Vec<(&'static str, V3)> {
        let at = |p: V3| mul(sub(p, self.at), SIZE);
        let mut out = vec![
            ("nose", at(self.on_head([0.90, 0.0, 0.55]))),
            ("pod", at(self.on_pod([-1.58, 0.0, 1.06]))),
            ("coil", at(self.on_coil(COIL_TOP))),
            ("horn", at(self.on_head([0.04, 0.34, 1.38]))),
        ];
        out.extend((0..2).map(|i| ("fang", at(self.on_fang(i, [0.98, SIDES[i] * 0.05, 0.10])))));
        out.push(("case", at(self.on_case(1 - LOST, [-1.50, SIDES[1 - LOST] * 0.2, 1.1]))));
        for n in 0..LEGS {
            let l = self.stands(n);
            let names = if n < 2 { ["knee", "scythe's ankle", "scythe"] } else { ["knee", "ankle", "foot"] };
            out.extend(names.into_iter().zip([l.knee, l.ankle, l.tip]).map(|(name, p)| (name, mul(p, SIZE))));
            // and how each part of it is turned
            for b in &self.bones()[LEG_BONES + 3 * n..][..3] {
                out.push(("back of a leg", mul([b[0][2] * 0.3, b[1][2] * 0.3, b[2][2] * 0.3], SIZE)));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beat(what: What) -> Beat {
        Beat { what, k: 0.5, left: 0.5 }
    }

    fn standing(dir: Dir) -> (Spider, Drive) {
        let d = Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir, beat: beat(What::Roam), angry: false, hit: false, look: None };
        let mut s = Spider::new(&d);
        (0..90).for_each(|_| s.step(1.0 / 60.0, &d));
        (s, d)
    }

    /// Standing, it is the model Sculta built: a leg of it as long as it was drawn, its feet
    /// on the floor.
    #[test]
    fn its_legs_are_as_long_as_they_were_built() {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let (s, _) = standing(dir);
            for n in 0..LEGS {
                let l = s.stands(n);
                let long = [len(sub(l.knee, l.hip)), len(sub(l.ankle, l.knee)), len(sub(l.tip, l.ankle))];
                for (long, built) in long.into_iter().zip([THIGH, SHIN, Spider::leg(n).0.blade]) {
                    assert!((long - built).abs() < 0.01, "{dir:?}, leg {n}: {long:.3} for {built}");
                }
                assert!(l.tip[2].abs() < 0.01 && l.knee[2] > 0.9, "{dir:?}, leg {n}: its foot {:.2} up, its knee {:.2}", l.tip[2], l.knee[2]);
            }
        }
    }

    /// As it gets angry one wing case is blown off, once; it flies without a jump, comes to
    /// lie on the floor and is gone; and a boss of a new round is whole.
    #[test]
    fn a_wing_case_is_blown_off_as_it_gets_angry() {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let (mut s, mut d) = standing(dir);
            let case = [CASE[0], SIDES[LOST] * CASE[1], CASE[2]];
            let mid = |s: &Spider| mesh::put(&s.bones()[CASE_BONES + LOST], case);
            let mut last = mid(&s);
            (d.angry, d.hit) = (true, true);
            let (mut frames, mut struck, mut highest) = (0, 0, 0.0f64);
            loop {
                s.step(1.0 / 60.0, &d);
                d.hit = false;
                if s.flying.is_none() {
                    break;
                }
                let now = mid(&s);
                assert!(len(sub(now, last)) < 0.35, "{dir:?}, frame {frames}: it leaps {:.2}", len(sub(now, last)));
                (last, highest, frames, struck) = (now, highest.max(now[2]), frames + 1, struck + s.landed.len());
            }
            let secs = f64::from(frames) / 60.0;
            assert!((secs - FLIES - LIES - SINKS).abs() < 0.1 && struck == 1 && highest > 1.8, "{dir:?}: {secs:.2} s, struck {struck} times, {highest:.2} high");
            assert!(last[2] < -0.4 && s.bones()[CASE_BONES + LOST] == NONE, "{dir:?}: it is gone from {:.2} up", last[2]);
            for angry in [false, true, true] {
                d.angry = angry;
                s.step(1.0 / 60.0, &d);
                assert!(s.broken && s.flying.is_none(), "taken back and said again it breaks once");
            }
            (d.angry, d.beat) = (false, beat(What::Land));
            s.step(1.0 / 60.0, &d);
            assert!(!s.broken);
        }
    }

    /// It comes down on its thread as the rules have it: high up at first, its legs under it,
    /// on all its feet as it lands, and the thread is let go.
    #[test]
    fn it_comes_down_on_a_thread() {
        let land = |left: f64| Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir: Dir::Down, beat: Beat { what: What::Land, k: 1.0 - left, left }, angry: false, hit: false, look: None };
        let mut s = Spider::new(&land(1.0));
        assert!(s.high > 8.0 && s.thread == 1.0);
        let lowest = |s: &Spider| (0..LEGS).map(|n| s.stands(n).tip[2]).fold(f64::MAX, f64::min);
        for t in (1..60).rev() {
            s.step(1.0 / 60.0, &land(f64::from(t) / 60.0));
            assert!(lowest(&s) > -0.05, "{t} ticks before it lands a foot is {:.2} under the floor", -lowest(&s));
        }
        assert!(lowest(&s) < 0.3, "just before: {:.2}", lowest(&s));
        let on = Drive { beat: beat(What::Roam), ..land(0.0) };
        s.step(1.0 / 60.0, &on);
        assert!(s.landed.len() == LEGS && s.high == 0.0);
        (0..60).for_each(|_| s.step(1.0 / 60.0, &on));
        assert!(s.thread == 0.0 && (0..LEGS).all(|n| s.stands(n).tip[2].abs() < 0.01));
    }

    /// It charges with its coil out between its open wing cases, and dead it lies on its belly,
    /// its legs drawn in and its light out.
    #[test]
    fn its_back_opens_and_its_light_goes_out() {
        let (mut s, mut d) = standing(Dir::Down);
        let z = |s: &Spider| sub(s.on_coil(COIL_TOP), s.at)[2];
        let apart = |s: &Spider| len(sub(s.on_case(0, [-1.2, -0.3, 1.2]), s.on_case(1, [-1.2, 0.3, 1.2])));
        let (low, shut, wide) = (z(&s), apart(&s), len(sub(s.stands(4).tip, s.stands(5).tip)));
        d.beat = beat(What::Charge);
        (0..50).for_each(|_| s.step(1.0 / 60.0, &d));
        assert!(z(&s) > low + 0.25 && apart(&s) > shut + 0.5, "the coil {:.2} up from {low:.2}, the cases {:.2} apart from {shut:.2}", z(&s), apart(&s));
        d.beat = Beat { what: What::Dying, k: 0.9, left: 0.2 };
        (0..90).for_each(|_| s.step(1.0 / 60.0, &d));
        let belly = sub(s.place([0.0, 0.0, 0.40]), s.at)[2];
        let now = len(sub(s.stands(4).tip, s.stands(5).tip));
        assert!(s.power() < 0.05 && belly < 0.12 && now < wide * 0.8, "power {:.2}, belly {belly:.2} up, feet {now:.2} apart from {wide:.2}", s.power());
    }

    /// Every vertex of its model is on a bone it has, and as it stands no part of it is under
    /// the floor or far from it.
    #[test]
    fn its_model_is_on_its_bones() {
        let m = crate::mesh::tests::model("spider");
        let (s, _) = standing(Dir::Down);
        let bones = s.bones();
        for k in 0..m.len() {
            assert!(m.held(k, 0..LEG_BONES + 3 * LEGS), "vertex {k}");
            let p = m.moved(k, &bones);
            assert!(p[2] > -0.06 && p[2] < 1.7 && p[0].hypot(p[1]) < 2.2, "vertex {k} at {p:?}");
        }
        // its eyes before, its pod behind
        assert!(s.head()[1] > 0.4);
    }
}
