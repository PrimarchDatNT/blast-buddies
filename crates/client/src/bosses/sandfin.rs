//! The boss of the desert: a beast from another world that swims under the sand. A mask of
//! pale bone, plates of dark indigo with light in the joints, a tall green fin, two arms
//! with four claws each, on which it walks, two tusks like sickles at its cheeks, one of
//! which breaks as it gets angry, and a shark's tail it drags behind it.
//!
//! Its own axes: forward, sideways (to its left, seen from above with y down), up.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bb_sim::{Boss, Dir, H, W};

use super::{Beat, Body, Ctx, Drive, What};
use crate::mesh::{self, Bone, Light};
use crate::rig::{Foot, Gait, Point, Turn, STEP, Spring, V3, add, but, cross, dice, dot, joint, leash, len, mix, mix3, mul, smooth, sub, unit, wrap};
use crate::solid::{self, Bead, Loft, Look, Mark, Part, Rgb, Ring, Run, SP, Skin, rgb};

mod bones;

// ---------------------------------------------------------------- colours

const INK: Rgb = rgb(0x17122a);
const PLATE: Skin = Skin::plain([rgb(0x150f2e), rgb(0x251e50), rgb(0x43398a)]);
/// Where the arms are jointed, and the tusks held.
const JOINT: Skin = Skin::plain([rgb(0x0f0c20), rgb(0x1a1634), rgb(0x2e2a58)]);
/// Its head is as dark as its body, a little lighter where the light falls.
const BONE: Skin = Skin::plain([rgb(0x1b143c), rgb(0x30276a), rgb(0x594cb0)]);
const JAW_BONE: Skin = Skin::plain([rgb(0x150f2e), rgb(0x251e50), rgb(0x43398a)]);
const GULLET: Skin = Skin::plain([rgb(0x4a1040), rgb(0x7c1f63), rgb(0xa93a84)]);
/// Dark at the root, glowing towards the tip.
const FIN: Skin = Skin { root: [rgb(0x11854a), rgb(0x27bd57), rgb(0x66e077)], tip: [rgb(0x67dc42), rgb(0xaefa58), rgb(0xe8ffa6)], half: 0.5 };
/// Steel, violet at the cheek and running into cyan towards the point.
const TUSK: Skin = Skin { root: [rgb(0x1d0d52), rgb(0x5d30d4), rgb(0xb89aff)], tip: [rgb(0x054763), rgb(0x12b2d2), rgb(0x94f4ff)], half: 0.34 };
const VEIN: Rgb = rgb(0x12924a);
/// The light in its veins: at the claws, over the shoulders, and at the end of the tail.
const LIGHTS: [Rgb; 3] = [rgb(0xb43cff), rgb(0x35c98e), rgb(0x1fff5e)];
const RAGE: Rgb = rgb(0xff3d9a);
const EYE: Rgb = rgb(0xa32bff);
const GLINT: Rgb = rgb(0xf6dcff);
/// What the sand throws back at it.
const SAND: Rgb = rgb(0xcc8c47);

// ---------------------------------------------------------------- how it holds itself

/// How the body is held, by the names below.
type Hold = [f64; 17];
/// The body over (or under) where it stands, and its nose up.
const RISE: usize = 0;
const PITCH: usize = 1;
/// The head against the body: up, and nose up; and the mouth open.
const HEAD_Z: usize = 2;
const HEAD_UP: usize = 3;
const JAW: usize = 4;
const TAIL_UP: usize = 5;
/// How far the tail swings.
const SWISH: usize = 6;
/// The cheek fins spread.
const FLARE: usize = 7;
const GLOW: usize = 8;
/// 0 walking on its claws, 1 holding them as the next six say: the wrists and the tips,
/// forward, out and up.
const REACH: usize = 9;
const WRIST: usize = 10;
const TIP: usize = 13;
/// How tall the fin stands.
const FIN_UP: usize = 16;

const STAND: Hold = [0.0, 0.0, 0.05, 0.32, 0.72, 0.52, 1.0, 0.0, 0.55, 0.0, 0.62, 0.92, 0.66, 1.0, 0.78, 0.0, 1.0];
/// Low, claws drawn in, before it dives.
const COIL: Hold = but(STAND, [(RISE, -0.16), (PITCH, 0.16), (HEAD_Z, -0.02), (HEAD_UP, 0.05), (JAW, 0.15), (TAIL_UP, 1.15), (FLARE, 0.5), (GLOW, 0.9)]);
/// Nose first into the sand, the claws together ahead of it.
const DIVE: Hold = but(STAND, [
    (RISE, 0.10), (PITCH, -1.05), (HEAD_UP, 0.15), (TAIL_UP, 0.2), (REACH, 1.0), (WRIST, 1.05), (WRIST + 1, 0.42), (WRIST + 2, 0.75),
    (TIP, 1.75), (TIP + 1, 0.16), (TIP + 2, 0.72), (GLOW, 0.9),
]);
/// Under the sand: long and level, only the fin over it.
const SWIM: Hold = but(STAND, [
    (TAIL_UP, -0.10), (HEAD_Z, -0.25), (HEAD_UP, 0.0), (JAW, 0.0), (FIN_UP, 1.42), (SWISH, 2.2), (REACH, 1.0), (WRIST, 0.35), (WRIST + 1, 0.70), (WRIST + 2, 0.45), (TIP, -0.35), (TIP + 1, 0.82), (TIP + 2, 0.40),
    (GLOW, 0.8),
]);
/// Down under it, about to come up.
const LURK: Hold = but(SWIM, [(FIN_UP, 0.75), (PITCH, 0.55), (TAIL_UP, 0.2)]);
/// Out of the sand with its mouth and its claws open.
const BURST: Hold = but(STAND, [
    (PITCH, 0.62), (HEAD_UP, 0.25), (JAW, 1.0), (TAIL_UP, 0.2), (FLARE, 1.0), (GLOW, 1.0), (REACH, 1.0), (WRIST, 0.62), (WRIST + 1, 1.02), (WRIST + 2, 1.30),
    (TIP, 0.95), (TIP + 1, 1.10), (TIP + 2, 2.05),
]);
/// Whirling: claws and tail flung out level.
const WHIRL: Hold = but(STAND, [
    (RISE, 0.10), (HEAD_Z, -0.08), (JAW, 0.35), (TAIL_UP, 0.30), (SWISH, 0.0), (FLARE, 1.0), (GLOW, 1.0), (REACH, 1.0), (WRIST, 0.35), (WRIST + 1, 1.12),
    (WRIST + 2, 0.86), (TIP, 0.45), (TIP + 1, 1.92), (TIP + 2, 0.98),
]);
/// Reared up, both claws high.
const REAR: Hold = but(STAND, [
    (RISE, 0.20), (PITCH, 0.62), (HEAD_UP, -0.18), (JAW, 0.55), (TAIL_UP, 0.35), (FLARE, 0.8), (GLOW, 1.0), (REACH, 1.0), (WRIST, 0.55), (WRIST + 1, 0.80),
    (WRIST + 2, 1.55), (TIP, 0.95), (TIP + 1, 0.70), (TIP + 2, 2.35),
]);
/// The claws driven into the floor.
const SLAM: Hold = but(STAND, [
    (RISE, -0.14), (PITCH, -0.22), (HEAD_Z, 0.06), (HEAD_UP, 0.30), (JAW, 0.8), (TAIL_UP, 1.2), (FLARE, 1.0), (GLOW, 1.0), (REACH, 1.0), (WRIST, 0.72),
    (WRIST + 1, 1.02), (WRIST + 2, 0.80), (TIP, 1.12), (TIP + 1, 1.26), (TIP + 2, 0.10),
]);
/// Head up and all fins spread.
const ROAR: Hold = but(STAND, [
    (RISE, 0.06), (PITCH, 0.30), (HEAD_Z, 0.10), (HEAD_UP, 0.30), (JAW, 1.0), (TAIL_UP, 1.1), (FLARE, 1.0), (GLOW, 1.0), (REACH, 1.0), (WRIST, 0.35),
    (WRIST + 1, 1.18), (WRIST + 2, 0.95), (TIP, 0.75), (TIP + 1, 1.72), (TIP + 2, 1.35),
]);
/// Flat on the floor, claws anyhow.
const DAZED: Hold = but(STAND, [
    (RISE, -0.26), (PITCH, -0.02), (HEAD_Z, 0.0), (HEAD_UP, 0.16), (JAW, 0.62), (TAIL_UP, 0.10), (SWISH, 0.3), (GLOW, 0.15), (REACH, 1.0), (WRIST, 0.62),
    (WRIST + 1, 1.02), (WRIST + 2, 0.50), (TIP, 1.15), (TIP + 1, 1.35), (TIP + 2, 0.36),
]);

/// Cells of the board that are one of its own lengths.
const SIZE: f64 = 0.84;
/// How deep it swims: its back is under, its fin stands out. And how deep nothing shows.
const SWIMS: f64 = 1.24;
const GONE: f64 = 2.35;
/// How fast it whirls at the most, in radians a second.
const FASTEST: f64 = 17.0;
/// How hard it comes to a stop: the pace of a spring.
const STOPS: f64 = 9.0;
/// How quickly its head, its chest and its rump turn: the pace of their springs.
const TURNS: [f64; 3] = [13.0, 9.5, 7.0];

/// Where the tips of the claws belong on the floor, forward and out.
const HOME: (f64, f64) = (1.02, 1.04);
/// How far forward when it is seen from behind: beside it, for ahead of it they would hang
/// in the air to the eye, like wings.
const HOME_AWAY: f64 = 0.42;
const SIDES: [f64; 2] = [-1.0, 1.0];
const WALK: Gait = Gait { long: 1.05, down: 0.55, high: 0.52, most: 1.0, secs: 0.20 };
/// The two bones of an arm.
const ARM: (f64, f64) = (0.58, 0.58);
/// The way a tusk takes along the head, as the four points of a curve (forward, out, up):
/// a sickle at the cheek, from a spur behind the eye round to a point before the mouth.
const TUSK_WAY: [V3; 4] = [[-0.32, 0.56, 0.30], [0.02, 0.92, -0.42], [0.88, 0.88, -0.56], [1.38, 0.26, -0.34]];
/// Where on the cheek it is held, and how far along it.
const TUSK_ROOT: V3 = [0.10, 0.34, -0.02];
const TUSK_HELD: f64 = 0.27;
/// How thick an arm is on its way from the shoulder (0) by the elbow (0.5) to the wrist (1):
/// muscle over both bones, thin at the joints.
const FLESH: [(f64, f64); 10] = [
    (-0.14, 0.10), (-0.06, 0.25), (0.06, 0.300), (0.18, 0.270), (0.32, 0.205), (0.45, 0.172), (0.55, 0.180), (0.66, 0.228), (0.78, 0.225), (0.90, 0.165),
];
/// And on from there: how far from the wrist to the palm, how far beyond, and how thick.
const HAND: [(f64, f64, f64); 4] = [(0.45, 0.0, 0.150), (1.0, -0.02, 0.180), (1.0, 0.07, 0.165), (1.0, 0.13, 0.070)];
const NONE: (f64, f64) = (1.0, 0.0);
/// From where to where on that way it goes round the elbow.
const BENDS: (f64, f64) = (0.32, 0.68);
/// How wide it is on that way: forged square, a collar where it is held, then straight and
/// down to the point.
const BLADE: [(f64, f64); 6] = [(0.0, 0.10), (0.10, 0.17), (0.33, 0.21), (0.37, 0.165), (0.74, 0.155), (1.0, 0.004)];
/// The tusk that breaks, the same for all who play, and where: between which rings of it.
const SNAPS: f64 = 1.0;
const SNAP: f64 = 3.42;
/// How long what has broken off flies, stands in the sand, and takes to go under, in seconds.
const FLIES: f64 = 0.70;
const STANDS: f64 = 2.2;
const SINKS: f64 = 0.7;
/// How far the claws reach on from the hand.
const CLAW: f64 = 0.50;
/// A vein on one side of it.
#[derive(Clone, Copy)]
struct Stream {
    /// How far from the top of the back, as a part of the way round.
    turn: f64,
    /// From which ring of the tail to which of the trunk.
    from: f64,
    to: f64,
    /// Where it runs down the arm: how far before the back of the elbow, as a part of the way
    /// round, when the arm is held so that it comes over the shoulder this way (forward, out,
    /// up).
    on: f64,
    over: V3,
}
const STREAMS: [Stream; 3] = [
    Stream { turn: 0.075, from: 3.8, to: 2.2, on: 0.17, over: [0.05, 0.10, 0.99] },
    Stream { turn: 0.150, from: 5.0, to: 1.8, on: 0.02, over: [-0.70, 0.30, 0.65] },
    Stream { turn: 0.215, from: 4.2, to: 1.3, on: -0.10, over: [-0.62, 0.74, 0.22] },
];
/// Where on an arm the veins come over the shoulder.
const OVER: f64 = 2.1;
const TAIL: usize = 8;
const TAIL_LEN: f64 = 1.18;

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

pub struct Sandfin {
    t: f64,
    /// Where it is, as the feet see it: the floor drawn out so that a cell down the board
    /// looks a cell long.
    at: V3,
    hold: [Spring; 17],
    /// The way it is to turn, not wrapped, and its parts on their way there.
    goal: f64,
    head: Spring,
    chest: Spring,
    rump: Spring,
    side: f64,
    /// How far it has whirled round, how fast it does, and where it is to stop.
    spin: f64,
    spin_v: f64,
    spin_end: f64,
    whirl: Spring,
    deep: Spring,
    /// The body thrown back by a hit, and leaning into its way; squeezed down by a blow.
    shove: [Spring; 2],
    roll: Spring,
    jelly: Spring,
    /// The fin bent over by the wind of its own way.
    bend: Spring,
    gaze: Spring,
    feet: [Foot; 2],
    /// How many rounds of its gait it has walked, how much (0..1) it is walking, and its way
    /// without the jolts of the board's cells.
    gone: f64,
    walk: Spring,
    way: [f64; 2],
    /// Where its hands have come down in this frame.
    landed: Vec<(f64, f64)>,
    /// The wrists and the tips of the claws, on the board.
    wrists: [Point; 2],
    tips: [Point; 2],
    /// Which way each elbow points, square to the arm and on the axes of the chest. It tips
    /// over with the arm and only slowly comes back to where it wants to point: an arm swung
    /// through that would throw it over to the other side.
    crook: [V3; 2],
    /// How far round an arm its veins lie from where `Stream::on` has them.
    lay: [f64; 2],
    tail: [Point; TAIL],
    rage: Spring,
    /// A tusk of it is broken, and what has come off, for as long as it is to be seen.
    broken: bool,
    shard: Option<Shard>,
    blink: f64,
    what: What,
    k: f64,
}

/// The end of a tusk, broken off.
struct Shard {
    /// The rings of the whole tusk as it broke, from the middle of what comes off.
    rings: [Ring; BLADE.len()],
    /// The seconds since.
    t: f64,
    /// Where its middle was, on the board, where it is to stand, and how long it is.
    from: V3,
    to: V3,
    long: f64,
    /// Along it, and square to its broad side: as it broke, and as it stands in the sand.
    was: [V3; 2],
    stands: [V3; 2],
    /// The bone of the head it was on, on the board.
    head: Bone,
}

impl Shard {
    /// Off a tusk of `rings` on `head`, to fly `off` over the floor.
    fn new(rings: [Ring; BLADE.len()], head: Bone, off: V3) -> Shard {
        let (whole, last) = (Loft::hard(&rings), BLADE.len() - 1);
        let (cut, tip) = (whole.core(SNAP), rings[last].at);
        let (from, long) = (mix3(cut, tip, 0.5), len(sub(tip, cut)));
        let along = unit(sub(tip, cut));
        let broad = askew(rings[last - 1].b, along);
        // point down and leaning, its broad side to the viewer; the one that is nearer to it
        let down = unit([0.30 * off[0].signum(), 0.10, -1.0]);
        let to_eye = askew([0.0, if along[1] < -0.3 { -1.0 } else { 1.0 }, 0.0], down);
        // not over the edge of the board: a boss is drawn a little under where it is
        let to = [(from[0] + off[0]).clamp(0.4 / SIZE, (W as f64 - 0.4) / SIZE), (from[1] + off[1]).clamp(0.2 / SP / SIZE, (H as f64 - 0.7) / SP / SIZE), long * 0.20];
        Shard { rings: rings.map(|r| Ring { at: sub(r.at, from), ..r }), t: 0.0, from, to, long, was: [along, broad], stands: [down, to_eye], head }
    }

    /// Where its middle is, on the board.
    fn at(&self) -> V3 {
        let k = (self.t / FLIES).min(1.0);
        let gone = ((self.t - FLIES - STANDS) / SINKS).clamp(0.0, 1.0);
        let [x, y, z] = mix3(self.from, self.to, k);
        [x, y, z + 1.35 * 4.0 * k * (1.0 - k) - self.long * gone * gone]
    }

    fn done(&self) -> bool {
        self.t > FLIES + STANDS + SINKS
    }

    /// How it has turned since it broke: once round in its flight, and quivering as it has
    /// struck.
    fn turn(&self) -> impl Fn(V3) -> V3 {
        let k = self.t / FLIES;
        let turn = if k < 1.0 { TAU * (1.0 - k) } else { 0.30 * (-5.5 * (self.t - FLIES)).exp() * (30.0 * (self.t - FLIES)).sin() };
        let e = smooth(k);
        let along = unit(mix3(self.was[0], self.stands[0], e));
        let broad = askew(mix3(self.was[1], self.stands[1], e), along);
        let (n, c) = turn.sin_cos();
        let to = [add(mul(along, c), mul(cross(broad, along), n)), broad];
        let of = |[u, b]: [V3; 2]| [u, b, cross(u, b)];
        let (was, to) = (of(self.was), of(to));
        move |v: V3| (0..3).fold([0.0; 3], |sum, i| add(sum, mul(to[i], dot(v, was[i]))))
    }

    /// It with its middle where `here` has it.
    fn loft(&self, here: V3) -> Loft {
        let turn = self.turn();
        let rings = self.rings.map(|r| Ring { at: add(here, turn(r.at)), a: turn(r.a), b: turn(r.b) });
        Loft::hard(&rings).snapped(SNAP).1
    }

    /// The splinters that fly with it, as long as they are over the floor: the middle of
    /// each, and the ways along and across it. `off` is from the board to where they are drawn.
    fn chips(&self, off: V3) -> [Option<(V3, V3, V3)>; 5] {
        let cut = add(self.from, mul(self.was[0], -self.long / 2.0));
        std::array::from_fn(|n| {
            let (a, up) = (n as f64 * TAU / 5.0 + 0.4, 3.4 + 2.2 * dice(n as f64 * 1.7));
            let (s, c) = a.sin_cos();
            let z = cut[2] + up * self.t - 7.0 * self.t * self.t;
            let at = add(off, [cut[0] + c * 1.5 * self.t, cut[1] + s * 1.5 * self.t, z]);
            let (s, c) = (a + self.t * 17.0).sin_cos();
            (z > 0.0).then_some((at, [c, 0.0, s], [-s, 0.0, c]))
        })
    }

    fn splinters(&self, off: V3) -> impl Iterator<Item = Loft> {
        self.chips(off).into_iter().flatten().map(|(at, along, across)| {
            let ring = |on: f64, wide: f64| Ring { at: add(at, mul(along, on)), a: mul(across, wide), b: [0.0, wide * 0.6, 0.0] };
            Loft::hard(&[ring(-0.13, 0.004), ring(-0.02, 0.07), ring(0.13, 0.004)])
        })
    }
}

/// The place `t` (0..1) along the tusk on `side` of a head.
fn tusk_way(head: &Axes, side: f64, t: f64) -> V3 {
    let u = 1.0 - t;
    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    let [f, s, z] = [0, 1, 2].map(|i| (0..4).map(|n| k[n] * TUSK_WAY[n][i]).sum::<f64>());
    head(f, side * s, z)
}

/// The rings of the whole of it.
fn tusk(head: &Axes, side: f64) -> [Ring; BLADE.len()] {
    let top = unit(sub(head(0.0, 0.0, 1.0), head(0.0, 0.0, 0.0)));
    BLADE.map(|(t, wide)| {
        let along = unit(sub(tusk_way(head, side, (t + 0.05).min(1.0)), tusk_way(head, side, (t - 0.05).max(0.0))));
        let across = unit(cross(along, top));
        Ring { at: tusk_way(head, side, t), a: mul(across, wide), b: mul(cross(across, along), wide * 0.66) }
    })
}

/// Where on the board it is, as the feet see it.
fn on_board(d: &Drive) -> V3 {
    [d.at.0 / SIZE, d.at.1 / SP / SIZE, 0.0]
}

/// The place (forward, sideways, up) on a part of the body has on the board.
type Axes<'a> = dyn Fn(f64, f64, f64) -> V3 + 'a;

/// A ring across the body, or the head, `w` to each side and `h` up.
fn ring(at: &Axes, f: f64, z: f64, w: f64, h: f64) -> Ring {
    let m = at(f, 0.0, z);
    Ring { at: m, a: sub(at(f, w, z), m), b: sub(at(f, 0.0, z + h), m) }
}

/// `(f, s)` turned by `yaw`.
fn round(yaw: f64, f: f64, s: f64) -> (f64, f64) {
    let (n, c) = yaw.sin_cos();
    (c * f - n * s, n * f + c * s)
}

impl Sandfin {
    pub fn new(d: &Drive) -> Sandfin {
        let side = if d.dir == Dir::Left { -1.0 } else { 1.0 };
        let yaw = bearing(d.dir);
        let at = on_board(d);
        let slow = |x: f64, w: f64, z: f64| Spring::new(x, w, z);
        let mut b = Sandfin {
            t: dice(d.at.0 + d.at.1) * 9.0,
            at,
            hold: STAND.map(|x| slow(x, 13.0, 0.78)),
            goal: yaw,
            head: slow(yaw, TURNS[0], 0.72),
            chest: slow(yaw, TURNS[1], 0.78),
            rump: slow(yaw, TURNS[2], 0.74),
            side,
            spin: 0.0,
            spin_v: 0.0,
            spin_end: 0.0,
            whirl: slow(0.0, 9.0, 1.0),
            deep: slow(depth(&d.beat), 30.0, 1.0),
            shove: [slow(0.0, 12.0, 0.5); 2],
            roll: slow(0.0, 9.0, 0.5),
            jelly: slow(0.0, 17.0, 0.32),
            bend: slow(0.0, 10.0, 0.3),
            gaze: slow(0.0, 9.0, 0.9),
            feet: [Foot::new(at); 2],
            gone: 0.0,
            walk: slow(0.0, 9.0, 1.0),
            way: [0.0; 2],
            landed: Vec::new(),
            wrists: [Point::default(); 2],
            tips: [Point::default(); 2],
            crook: [[0.0; 3]; 2],
            lay: [0.0; 2],
            tail: [Point::default(); TAIL],
            rage: slow(f64::from(u8::from(d.angry)), 4.0, 1.0),
            broken: d.angry,
            shard: None,
            blink: 2.0,
            what: d.beat.what,
            k: d.beat.k,
        };
        b.settle();
        b
    }

    /// Puts all that trails where it belongs.
    fn settle(&mut self) {
        for i in 0..2 {
            let home = self.home(i);
            self.feet[i].set(home);
            let (w, t) = self.reaches(i);
            (self.wrists[i], self.tips[i]) = (still(w), still(t));
            self.crook[i] = askew(self.elbows_to(i), self.arm_way(i));
            self.lay[i] = self.lies(i).0;
        }
        self.tail = self.tail_aim().map(still);
    }

    fn h(&self, i: usize) -> f64 {
        self.hold[i].x
    }

    // ------------------------------------------------------------ how it walks

    /// How far (0..1) it is seen from behind.
    fn away(&self) -> f64 {
        smooth(-(self.chest.x + self.spin).sin())
    }

    /// A swing of its gait, -1..1, as much as it walks: `n` to a round, highest `at` (0..1) of
    /// one. The left hand comes down at 0, the right one at 0.5.
    fn swing(&self, n: f64, at: f64) -> f64 {
        ((self.gone - at) * n * TAU).cos() * self.walk.x
    }

    // ------------------------------------------------------------ where its parts are

    /// The point (f, s, z) of the body, on the board: tilted, turned and moved as it is.
    fn place(&self, f: f64, s: f64, z: f64) -> V3 {
        const MID: f64 = 0.55;
        let squeeze = self.jelly.x.clamp(-0.4, 0.4);
        let z = z * (1.0 - squeeze * 0.6);
        let s = s * (1.0 + squeeze * 0.35);
        let ((sp, cp), (sr, cr)) = (self.h(PITCH).sin_cos(), self.roll.x.sin_cos());
        let (f1, z1) = (f * cp - (z - MID) * sp, f * sp + (z - MID) * cp);
        let (s1, z2) = (s * cr - z1 * sr, s * sr + z1 * cr);
        // the back is still turning while the front is round
        // walking, the shoulder over the hand that reaches goes with it, and the rump against
        // it; it sinks on every hand that comes down and lunges on over it
        let twist = self.swing(1.0, 0.94);
        let yaw = mix(self.rump.x - 0.17 * twist, self.chest.x + 0.15 * twist, smooth((f + 0.55) / 0.9)) + self.spin;
        let (x, y) = round(yaw, f1 + 0.09 * self.swing(2.0, 0.17), s1);
        let breath = (self.t * 2.1).sin() * 0.012;
        [self.at[0] + x + self.shove[0].x, self.at[1] + y + self.shove[1].x, MID + z2 + self.h(RISE) + breath - 0.06 * self.swing(2.0, 0.03) - self.deep.x]
    }

    /// The same with the head's axes, from where it sits on the neck.
    fn on_head(&self, f: f64, s: f64, z: f64) -> V3 {
        let base = self.place(0.62, 0.0, 0.72 + self.h(HEAD_Z));
        let (sp, cp) = (self.h(PITCH) * 0.55 + self.h(HEAD_UP) - 0.10 * self.swing(2.0, 0.08)).sin_cos();
        let (f1, z1) = (f * cp - z * sp, f * sp + z * cp);
        let (x, y) = round(self.head.x + self.gaze.x + self.spin, f1, s);
        add(base, [x, y, z1])
    }

    /// Where the tips of the claws of hand `i` belongs on the floor.
    fn home(&self, i: usize) -> V3 {
        let (x, y) = round(self.chest.x + self.spin, mix(HOME.0, HOME_AWAY, self.away()), HOME.1 * SIDES[i]);
        [self.at[0] + x, self.at[1] + y, 0.0]
    }

    /// Where the wrist and the tips of the claws on side `i` want to be.
    fn reaches(&self, i: usize) -> (V3, V3) {
        let side = SIDES[i];
        let h = |k: usize| self.h(k);
        let on = h(REACH).clamp(0.0, 1.0);
        // what stands on the floor goes under it with the rest
        let down = [0.0, 0.0, -self.deep.x.max(0.0)];
        let tip = add(self.feet[i].at, down);
        let (x, y) = round(self.chest.x + self.spin, -0.26, side * 0.16);
        let wrist = add(tip, [x, y, 0.78 + h(RISE) * 0.5 - self.jelly.x * 0.2]);
        let (free_w, free_t) = (self.place(h(WRIST), side * h(WRIST + 1), h(WRIST + 2)), self.place(h(TIP), side * h(TIP + 1), h(TIP + 2)));
        (mix3(wrist, free_w, on), mix3(tip, free_t, on))
    }

    /// Where the tail wants to be: out behind it and curling up.
    fn tail_aim(&self) -> [V3; TAIL] {
        let seg = TAIL_LEN / (TAIL - 1) as f64;
        // seen from behind it lies on the sand: held up it would hang over it to the eye
        let lies = self.away() * (1.0 - self.h(REACH).clamp(0.0, 1.0));
        let (up, swish) = (self.h(TAIL_UP) * mix(1.0, 0.10, lies), self.h(SWISH));
        let (mut back, mut rise) = (-0.74, 0.27);
        std::array::from_fn(|i| {
            let u = i as f64 / (TAIL - 1) as f64;
            if i > 0 {
                let a = up * 1.6 * smooth((u - 0.15) * 1.2) - mix(0.18, 0.34, lies) * (1.0 - u) + (self.t * 1.9 - u * 2.0).sin() * 0.07;
                back -= a.cos() * seg;
                rise += a.sin() * seg;
            }
            let sway = (self.t * mix(2.0, 7.5, (swish - 1.0).clamp(0.0, 1.0)) - u * 2.6).sin() * u * 0.17 * swish * (1.0 - 0.7 * self.walk.x)
                + self.swing(1.0, 0.10 + u * 0.45) * u * 0.36;
            self.place(back, sway, rise)
        })
    }

    // ------------------------------------------------------------ moving

    /// What starts all at once.
    fn feel(&mut self, d: &Drive) {
        let what = d.beat.what;
        if d.hit {
            // thrown back, flat, fins up
            let (x, y) = round(self.chest.x, -1.0, 0.0);
            self.shove[0].v += x * 2.6;
            self.shove[1].v += y * 2.6;
            self.jelly.v += 5.0;
            self.hold[HEAD_UP].v += 7.0;
            self.hold[JAW].v += 9.0;
            self.bend.v += 4.0;
        }
        // only a new round makes it whole: online, the server's word on a hit may come and go
        if d.angry && !self.broken {
            self.snap();
        } else if !d.angry && what == What::Land {
            (self.broken, self.shard) = (false, None);
        }
        if what != self.what {
            match (self.what, what) {
                // the claws have struck
                (What::Stomp, What::Roam) => self.jelly.v += 4.0,
                // down on the floor, and off
                (What::Rise, What::Storm) => self.jelly.v += 3.2,
                (_, What::Dazed) => self.jelly.v += 5.5,
                (What::Dazed, _) => self.jelly.v -= 3.0,
                _ => {}
            }
            self.what = what;
        }
    }

    /// Its tusk breaks, and its head is thrown to the other side.
    fn snap(&mut self) {
        let head = |f: f64, s: f64, z: f64| self.on_head(f, s, z);
        let level = |v: V3| unit([v[0], v[1], 0.0]);
        let mid = head(0.0, 0.0, 0.0);
        let (ahead, out) = (level(sub(head(1.0, 0.0, 0.0), mid)), level(sub(head(0.0, SNAPS, 0.0), mid)));
        self.shard = Some(Shard::new(tusk(&head, SNAPS), self.head_bone(), add(mul(out, 0.60), mul(ahead, 0.40))));
        self.broken = true;
        self.gaze.v -= SNAPS * 5.0;
        self.roll.v -= SNAPS * 1.5;
        self.hold[HEAD_UP].v += 3.0;
    }

    /// The hold for a beat, and how fast it is taken.
    fn hold_for(&self, b: &Beat) -> (Hold, f64) {
        match b.what {
            What::Roam | What::Other => (STAND, 13.0),
            What::Land | What::Rise => match b.left {
                l if l > OUT => (LURK, 14.0),
                _ => (BURST, 24.0),
            },
            // the claws come down on the tick the floor burns
            What::Stomp => if b.left > STRIKE { (REAR, 9.0) } else { (SLAM, 48.0) },
            What::Roar => if b.k < 0.22 { (COIL, 14.0) } else { (ROAR, 17.0) },
            What::Dig => if b.k < 0.36 { (COIL, 17.0) } else { (DIVE, 17.0) },
            What::Under => (SWIM, 14.0),
            What::Storm => (WHIRL, 13.0),
            What::Dazed => if b.left > 0.28 { (DAZED, 10.0) } else { (STAND, 11.0) },
            What::Dying => if b.k < 0.34 { (ROAR, 15.0) } else { (DAZED, 6.0) },
        }
    }

    fn sub(&mut self, dt: f64, d: &Drive) {
        self.t += dt * mix(1.0, 1.5, self.rage.x);
        let b = &d.beat;
        let v = (d.v.0 / SIZE, d.v.1 / SP / SIZE);
        let (hold, quick) = self.hold_for(b);
        for (k, (s, &to)) in self.hold.iter_mut().zip(&hold).enumerate() {
            s.to = to;
            s.w += (quick - s.w) * (dt * 18.0).min(1.0);
            // it lands on its claws, and the arms swing less than the rest
            s.z = if k >= REACH { 0.86 } else { 0.72 };
            s.step(dt);
        }
        // a head too heavy for it, and one that shakes with rage
        match b.what {
            What::Dazed => self.hold[HEAD_UP].v += (self.t * 4.2).sin() * 6.0 * dt,
            What::Stomp if b.left > STRIKE => self.hold[WRIST + 2].v += (self.t * 46.0).sin() * 26.0 * b.k * dt,
            What::Roar => self.hold[HEAD_UP].v += (self.t * 38.0).sin() * 40.0 * dt,
            What::Dying => self.hold[PITCH].v += (self.t * 21.0).sin() * 24.0 * (1.0 - b.k) * dt,
            _ => {}
        }
        self.deep.to = depth(b);
        self.deep.w = if matches!(b.what, What::Rise | What::Land) && b.left <= OUT { 34.0 } else { 16.0 };
        self.deep.step(dt);
        self.rage.to = f64::from(u8::from(d.angry));
        self.rage.step(dt);

        self.turn(dt, d);

        // it leans into its way and trails its top
        let ahead = if self.what == What::Under { 0.0 } else { 0.05 };
        (self.shove[0].to, self.shove[1].to) = (v.0 * ahead, v.1 * ahead);
        self.roll.to = if self.what == What::Roam { 0.13 * self.swing(1.0, 0.20) } else if self.what == What::Dazed { (self.t * 2.1).sin() * 0.06 } else { 0.0 };
        self.bend.to = -(self.chest.v * 0.05).clamp(-0.3, 0.3) + (self.t * 2.6).sin() * 0.03 - 0.30 * self.whirl.x;
        for s in [&mut self.roll, &mut self.jelly, &mut self.bend, &mut self.gaze].into_iter().chain(&mut self.shove) {
            s.step(dt);
        }

        // one hand after the other, by the way it goes on the screen
        let on = d.v.0.hypot(d.v.1);
        let walks = on > 0.05 && self.h(REACH) < 0.5;
        self.walk.to = f64::from(u8::from(walks));
        self.walk.step(dt);
        for (way, v) in self.way.iter_mut().zip([v.0, v.1]) {
            *way += (v - *way) * (dt * 14.0).min(1.0);
        }
        self.gone += on / WALK.long * dt;
        let round = WALK.long / on.max(0.05);
        for i in 0..2 {
            let home = self.home(i);
            let off = (self.feet[i].at[0] - home[0]).hypot(self.feet[i].at[1] - home[1]);
            // in the air they go with it, and as long as it whirls: it would wring its arms
            if self.h(REACH) > 0.9 || self.spin != 0.0 {
                self.feet[i].set(home);
                continue;
            }
            let other = self.feet[1 - i].stands();
            // it comes down as far ahead as it will be left behind
            let ahead = if walks { round * WALK.down / 2.0 } else { 0.0 };
            let goal = [home[0] + self.way[0] * ahead, home[1] + self.way[1] * ahead, 0.0];
            let (go, step) = if walks {
                (WALK.turn(self.gone, i as f64 / 2.0) == Turn::Step || off > WALK.most, (WALK.high, (round * (1.0 - WALK.down)).clamp(0.14, 0.40)))
            } else {
                (other && off > 0.13 || off > WALK.most, (WALK.high * 0.4, WALK.secs))
            };
            if self.feet[i].step(goal, self.at, step, go, dt) && walks {
                self.jelly.v += 1.5;
                self.landed.push(((goal[0] - self.at[0]) * SIZE, (goal[1] - self.at[1]) * SP * SIZE));
            }
        }
        for i in 0..2 {
            let (w, t) = self.reaches(i);
            // tight on what stands on the floor, looser in the air
            let air = if self.what == What::Stomp { 74.0 } else { 38.0 };
            let k = mix(64.0, air, self.h(REACH).clamp(0.0, 1.0));
            self.wrists[i].step(w, k, 0.85, [0.0; 3], dt);
            self.tips[i].step(t, k * 0.92, 0.80, [0.0; 3], dt);
            self.crook[i] = askew(add(self.crook[i], mul(self.elbows_to(i), dt * 10.0)), self.arm_way(i));
            // slower than a step, or they would crawl about the arm on each
            let (to, sure) = self.lies(i);
            self.lay[i] += wrap((to - self.lay[i]) * TAU) / TAU * sure * (dt * 3.0).min(1.0);
        }
        let aim = self.tail_aim();
        self.tail[0].p = aim[0];
        for i in 1..TAIL {
            let u = i as f64 / (TAIL - 1) as f64;
            self.tail[i].step(aim[i], mix(52.0, 15.0, u.sqrt()), mix(0.9, 0.5, u), [0.0; 3], dt);
        }
        leash(&mut self.tail, TAIL_LEN / (TAIL - 1) as f64 * 1.35, 0.07 - 1.3 * self.deep.x.max(0.0));

        if let Some(s) = &mut self.shard {
            let flew = s.t < FLIES;
            s.t += dt;
            if flew && s.t >= FLIES {
                self.landed.push(((s.to[0] - self.at[0]) * SIZE, (s.to[1] - self.at[1]) * SP * SIZE));
            }
        }
        self.shard.take_if(|s| s.done());

        self.blink -= dt;
        if self.blink < -0.13 {
            self.blink = 1.8 + dice(self.t) * 3.5;
        }
    }

    /// Turning: the head gets there first, the rump last. Whirling, all of it goes round
    /// together and comes out of it facing its way.
    fn turn(&mut self, dt: f64, d: &Drive) {
        match d.dir {
            Dir::Left => self.side = -1.0,
            Dir::Right => self.side = 1.0,
            _ => {}
        }
        self.goal += turning(self.goal, d.dir, self.side);
        // it has no haste to turn while it goes round anyway
        let haste = if self.spin == 0.0 { 1.0 } else { 0.5 };
        for (s, w) in [&mut self.head, &mut self.chest, &mut self.rump].into_iter().zip(TURNS) {
            (s.to, s.w) = (self.goal, w * haste);
            s.step(dt);
        }
        let eyes = d.look.filter(|_| matches!(self.what, What::Roam | What::Stomp)).map_or(0.0, |(x, y)| wrap((y / SP).atan2(x) - self.head.x));
        self.gaze.to = if eyes.abs() < 1.9 { eyes.clamp(-0.30, 0.30) } else { 0.0 };

        let whirling = self.what == What::Storm;
        self.whirl.to = f64::from(u8::from(whirling));
        self.whirl.w = if whirling { 6.5 } else { 9.0 };
        self.whirl.step(dt);
        if whirling {
            self.spin_v += (FASTEST * self.whirl.x - self.spin_v) * (dt * 14.0).min(1.0);
            // where it faces its way again and no sooner than it can stop
            self.spin_end = ((self.spin + self.spin_v / STOPS * 1.1) / TAU).ceil() * TAU;
        } else if self.spin != 0.0 {
            self.spin_v += (STOPS * STOPS * (self.spin_end - self.spin) - 2.0 * STOPS * self.spin_v) * dt;
            if (self.spin_end - self.spin).abs() < 1e-3 && self.spin_v.abs() < 1e-2 {
                (self.spin, self.spin_v) = (0.0, 0.0);
            }
        }
        self.spin += self.spin_v * dt;
    }

    // ------------------------------------------------------------ drawing

    /// The parts, each a tube in space round the spot it is over.
    fn parts(&self) -> Vec<Part> {
        let here = |p: V3| sub(p, self.at);
        let body = |f: f64, s: f64, z: f64| here(self.place(f, s, z));
        let head = |f: f64, s: f64, z: f64| here(self.on_head(f, s, z));
        let mut out = Vec::with_capacity(40);

        // the trunk and the tail are one tube, from the end of the tail to the neck
        let hull = [(-0.66, 0.31, 0.29, 0.26), (-0.38, 0.45, 0.41, 0.37), (-0.08, 0.60, 0.51, 0.45), (0.20, 0.68, 0.55, 0.48), (0.42, 0.68, 0.50, 0.44), (0.58, 0.67, 0.38, 0.34), (0.70, 0.66, 0.24, 0.22)];
        let trunk = hull.map(|(f, z, w, h)| ring(&body, f, z, w, h));
        let mut rings = self.tail_rings(unit(trunk[0].a));
        let first = rings.len() as f64;
        rings.extend(trunk);
        let skin = Loft::new(&rings);
        // veins from the end of the tail up to the shoulders, where those of the arms take over
        let place = |i: usize, s: Stream, on: f64| skin.on(first + s.to - on, 0.25 - SIDES[i] * s.turn);
        let lines = (0..2).flat_map(|i| STREAMS.map(|s| (i, s))).map(|(i, s)| {
            let long = first + s.to - s.from;
            (0..=24).map(|k| f64::from(k) / 24.0).map(|t| {
                let (at, face) = place(i, s, long * (1.0 - t));
                Bead { at, face, wide: solid::point(t) }
            }).collect()
        });
        let lights = LIGHTS.map(|l| l.mix(RAGE, self.rage.x));
        let run = Run { from: (body(-0.20, 0.0, 0.6), lights[1]), to: (sub(self.tail[TAIL - 1].p, self.at), lights[2]) };
        let veins = Mark::Veins { lines: lines.collect(), run };
        let from = [0, 1].map(|i| STREAMS.map(|s| [0.7, 0.0].map(|on| place(i, s, on))));
        let mut whole = Part::new(skin, PLATE).with(vec![veins]);
        whole.near = Loft::new(&trunk).above().map(|l| solid::near(l.mid()));
        whole.joined = Some(solid::ALL);
        out.push(whole);

        self.fin(&mut out, &body);
        self.skull(&mut out, &head);
        for (i, from) in from.into_iter().enumerate() {
            self.arm(&mut out, i, from);
        }
        self.stern(&mut out);
        self.flank_fins(&mut out);
        if let Some(s) = &self.shard {
            out.push(Part::new(s.loft(here(s.at())), TUSK).steel().loose());
            out.extend(s.splinters(mul(self.at, -1.0)).map(|l| Part::new(l, TUSK).steel().loose()));
        }
        out
    }

    /// The tall fin on its back.
    fn fin(&self, out: &mut Vec<Part>, body: &Axes) {
        let tall = self.h(FIN_UP);
        // aslant on its back, level where the sand cuts it as it swims
        let slant = ((1.42 - tall) / 0.42).clamp(0.0, 1.0);
        let rings: [Ring; 9] = std::array::from_fn(|k| {
            let t = k as f64 / 8.0;
            let lean = self.bend.x * t * t;
            let (f, z) = (0.04 - 0.58 * tall * t.powf(1.5), 0.98 + 1.22 * tall * t);
            let long = 0.50 * (0.4 + 0.6 * tall) * (1.0 - t).powf(0.80) + 0.014;
            // under the sand it is all there is to see, so from the front too it is a fin
            let thick = mix(0.12, 0.27, (tall - 1.0) / 0.42) * (1.0 - t).powf(0.85) + 0.016;
            let m = body(f, lean, z);
            Ring { at: m, a: sub(body(f + long, lean, z + slant * (0.12 - 0.17 * t) * (1.0 - t)), m), b: sub(body(f, lean + thick, z), m) }
        });
        // rays from its root to its back edge, on both sides
        let ray = |t0: f64, t1: f64, side: f64| Mark::Line {
            via: [0.15, 2.0, 4.0, 5.8].iter().enumerate().map(|(k, &row)| (row, side * mix(t0, t1, k as f64 / 3.0))).collect(),
            wide: 0.030,
            color: VEIN,
        };
        let rays = [1.0, -1.0].iter().flat_map(|&s| [ray(0.20, 0.27, s), ray(0.29, 0.35, s)]).collect();
        out.push(Part::new(Loft::new(&rings), FIN).with(rays).lifted(0.12));
    }

    /// The mask, the jaw under it and the cheek fins.
    fn skull(&self, out: &mut Vec<Part>, head: &Axes) {
        let mask = [(-0.26, 0.08, 0.18, 0.13), (-0.10, 0.10, 0.37, 0.25), (0.14, 0.10, 0.45, 0.30), (0.40, 0.07, 0.39, 0.25), (0.64, 0.01, 0.27, 0.18), (0.86, -0.05, 0.15, 0.11), (1.00, -0.08, 0.06, 0.05), (1.03, -0.085, 0.015, 0.012)];
        let rings: Vec<Ring> = mask.iter().map(|&(f, z, w, h)| ring(head, f, z, w, h)).collect();
        let shut = if self.blink < 0.0 || self.what == What::Dazed { 0.25 } else { 1.0 };
        let mut marks = Vec::new();
        for side in [1.0, -1.0] {
            // turn 0 is its left, a quarter its top
            let at = |row: f64, turn: f64| (row, 0.25 - side * (0.25 - turn));
            let almond = |from: f64, to: f64, mid: f64, tall: f64| -> Vec<(f64, f64)> {
                (0..24).map(|k| {
                    let (s, c) = (k as f64 / 24.0 * TAU).sin_cos();
                    let row = mix(from, to, 0.5 - 0.5 * c);
                    at(row, mid + 0.016 * c + s * s.abs().sqrt() * tall)
                }).collect()
            };
            marks.push(Mark::Patch { edge: almond(2.30, 3.75, 0.100, 0.040 * shut), color: EYE.mix(RAGE, self.rage.x * 0.6), inked: true });
            if shut > 0.5 {
                marks.push(Mark::Patch { edge: almond(2.75, 3.40, 0.103, 0.016), color: GLINT, inked: false });
                marks.push(Mark::Patch { edge: almond(1.55, 2.05, 0.125, 0.018), color: EYE.mix(RAGE, self.rage.x * 0.6), inked: true });
            }
            // the edges of the plates of the mask
            marks.push(Mark::Line { via: vec![at(1.2, 0.20), at(2.4, 0.185), at(3.9, 0.19), at(4.9, 0.23)], wide: 0.022, color: rgb(0x86bfae) });
        }
        out.push(Part::new(Loft::new(&rings), BONE).with(marks).lifted(0.16));

        let open = self.h(JAW).clamp(0.0, 1.15) * 0.62;
        let (s, c) = open.sin_cos();
        // hung from under the cheeks
        let hung = |f: f64, side: f64, z: f64| head(0.02 + (f - 0.02) * c + z * s, side, -0.09 - (f - 0.02) * s + z * c);
        let jaw = [(0.00, -0.04, 0.28, 0.09), (0.18, -0.05, 0.34, 0.11), (0.42, -0.04, 0.29, 0.09), (0.66, -0.01, 0.18, 0.07), (0.86, 0.01, 0.06, 0.04), (0.89, 0.012, 0.015, 0.010)];
        let rings: Vec<Ring> = jaw.iter().map(|&(f, z, w, h)| ring(&hung, f, z, w, h)).collect();
        out.push(Part::new(Loft::new(&rings), JAW_BONE).lifted(-0.02));
        if open > 0.06 {
            // the inside of the mouth, between the two
            let gap = |f: f64, side: f64, z: f64| mix3(head(f, side, -0.07 + z), hung(f, side, 0.04 + z), 0.5);
            let maw: Vec<Ring> = [(0.02, 0.24), (0.20, 0.31), (0.44, 0.26), (0.68, 0.14)].iter().map(|&(f, w)| ring(&gap, f, 0.0, w, 0.10 * open + 0.02 + f * s * 0.42)).collect();
            out.push(Part::new(Loft::new(&maw), GULLET).lifted(0.09));
        }
        for side in [1.0, -1.0] {
            let held = tusk_way(head, side, TUSK_HELD);
            let root = head(TUSK_ROOT[0], side * TUSK_ROOT[1], TUSK_ROOT[2]);
            out.push(Part::new(Loft::limb(&[(root, 0.15), (mix3(root, held, 0.45), 0.095), (held, 0.12)], 1.0), JOINT).lifted(0.08));
            let whole = Loft::hard(&tusk(head, side));
            let left = if self.broken && side == SNAPS { whole.snapped(SNAP).0 } else { whole };
            out.push(Part::new(left, TUSK).steel().lifted(0.16));
        }

        let flare = self.h(FLARE);
        for side in [1.0, -1.0] {
            let rings: [Ring; 5] = std::array::from_fn(|k| {
                let t = k as f64 / 4.0;
                let (f, s, z) = (0.02 - (0.50 - 0.18 * flare) * t, 0.38 + (0.18 + 0.34 * flare) * t, 0.14 + (0.16 + 0.24 * flare) * t);
                let m = head(f, side * s, z);
                let long = 0.16 * (1.0 - t).powf(0.8) + 0.010;
                Ring { at: m, a: sub(head(f + long * 0.6, side * s, z + long), m), b: sub(head(f, side * (s + 0.030 * (1.0 - t) + 0.006), z), m) }
            });
            out.push(Part::new(Loft::small(&rings), FIN).lifted(-0.10));
        }
    }

    /// The shoulder and the wrist of arm `i`.
    fn ends(&self, i: usize) -> (V3, V3) {
        (sub(self.place(0.26, SIDES[i] * 0.56, 0.78), self.at), sub(self.wrists[i].p, self.at))
    }

    /// The way from the one to the other, on the axes of the chest.
    fn arm_way(&self, i: usize) -> V3 {
        let (shoulder, wrist) = self.ends(i);
        self.on_chest(unit(sub(wrist, shoulder)), -1.0)
    }

    /// Its elbow.
    fn elbow(&self, i: usize) -> V3 {
        let (shoulder, wrist) = self.ends(i);
        joint(shoulder, wrist, ARM.0, ARM.1, self.on_chest(self.crook[i], 1.0))
    }

    /// Which way its elbow wants to point, on the axes of the chest: out, and up as it walks,
    /// for a hand that reaches past it on that side would throw it over.
    fn elbows_to(&self, i: usize) -> V3 {
        let [f, s, z] = mix3([-0.20, 0.78, 0.59], [-0.45, 0.15, 0.88], self.walk.x);
        [f, SIDES[i] * s, z]
    }

    /// How far round arm `i` its veins should lie to come over the shoulder the way they
    /// want to, and how sure (0..1) that is: not at all if it points the same way.
    fn lies(&self, i: usize) -> (f64, f64) {
        let along = unit(sub(self.elbow(i), self.ends(i).0));
        let a = askew(self.square(i), along);
        let b = cross(along, a);
        let (y, x) = STREAMS.iter().fold((0.0, 0.0), |sum, s| {
            let d = self.on_chest([s.over[0], SIDES[i] * s.over[1], s.over[2]], 1.0);
            let ((n, c), x, y) = (((-0.25 + SIDES[i] * s.on) * TAU).sin_cos(), dot(d, a), dot(d, b));
            (sum.0 + y * c - x * n, sum.1 + x * c + y * n)
        });
        (y.atan2(x) / TAU * SIDES[i], x.hypot(y) / STREAMS.len() as f64)
    }

    /// The turns of its skin the veins run along down arm `i`: about its elbow, that moves
    /// smoothly whichever way the arm is held.
    fn veins_at(&self, i: usize) -> [f64; 3] {
        STREAMS.map(|s| -0.25 + SIDES[i] * (s.on + self.lay[i]))
    }

    /// What is square to both bones of arm `i`, on the board: the veins go by it.
    fn square(&self, i: usize) -> V3 {
        self.on_chest(cross(self.arm_way(i), self.crook[i]), 1.0)
    }

    /// A direction on the axes of the chest as it is on the board, or the other way for -1.
    fn on_chest(&self, d: V3, way: f64) -> V3 {
        let (x, y) = round((self.chest.x + self.spin) * way, d[0], d[1]);
        [x, y, d[2]]
    }

    /// The skin of arm `i`, one from the shoulder to the hand.
    fn arm_skin(&self, i: usize) -> Loft {
        let (wrist, tip) = (sub(self.wrists[i].p, self.at), sub(self.tips[i].p, self.at));
        let (shoulder, elbow) = (self.ends(i).0, self.elbow(i));
        let square = self.square(i);
        // round the elbow, not straight up to it and straight on
        let way = |u: f64| {
            let (a, b) = (mix3(shoulder, elbow, (u / 0.5).min(1.0)), mix3(elbow, wrist, ((u - 0.5) / 0.5).max(0.0)));
            match u {
                u if u < BENDS.0 => a,
                u if u > BENDS.1 => b,
                u => {
                    let t = (u - BENDS.0) / (BENDS.1 - BENDS.0);
                    let (a, b) = (mix3(shoulder, elbow, BENDS.0 / 0.5), mix3(elbow, wrist, (BENDS.1 - 0.5) / 0.5));
                    mix3(mix3(a, elbow, t), mix3(elbow, b, t), t)
                }
            }
        };
        let along = unit(sub(tip, wrist));
        let palm = sub(tip, mul(along, CLAW));
        let mut rings = Vec::with_capacity(FLESH.len() + HAND.len());
        let mut across = square;
        let mut ring = |at: V3, d: V3, thick: f64| {
            across = askew(across, d);
            rings.push(Ring { at, a: mul(across, thick), b: mul(cross(d, across), thick) });
        };
        for (u, thick) in FLESH {
            ring(way(u), unit(sub(way(u + 0.02), way(u - 0.02))), thick);
        }
        // the wrist bends half way to the hand
        let fore = unit(sub(wrist, elbow));
        ring(wrist, unit(add(fore, along)), 0.134);
        for (t, on, thick) in HAND {
            ring(add(mix3(wrist, palm, t), mul(along, on)), along, thick);
        }
        Loft::new(&rings)
    }

    /// The arm on side `i` and its four claws. `from` is where the veins of the trunk come up
    /// to it: two points of each and the way it faces there.
    fn arm(&self, out: &mut Vec<Part>, i: usize, from: [[(V3, V3); 2]; 3]) {
        let side = SIDES[i];
        let (wrist, tip) = (sub(self.wrists[i].p, self.at), sub(self.tips[i].p, self.at));
        let along = unit(sub(tip, wrist));
        let palm = sub(tip, mul(along, CLAW));
        let whole = self.arm_skin(i);
        let turns = self.veins_at(i);
        let lights = LIGHTS.map(|l| l.mix(RAGE, self.rage.x));
        let shoulder = self.ends(i).0;
        // the joints darker, and the veins all the way down over them
        const LONG: usize = 26;
        let down = |k: usize, n: usize| {
            let t = n as f64 / LONG as f64;
            let row = mix(OVER, 9.9, t);
            let (at, face) = whole.on(row, turns[k]);
            // where the skin is crushed in the bend of the arm it has no room for them
            let far = sub(whole.core(row + 0.3), whole.core(row - 0.3));
            let room = dot(sub(whole.on(row + 0.3, turns[k]).0, whole.on(row - 0.3, turns[k]).0), far) / dot(far, far).max(1e-6);
            Bead { at, face, wide: solid::point(1.0 - t) * smooth(room / 0.6) }
        };
        let run = Run { from: (shoulder, lights[1]), to: (palm, lights[0]) };
        // what of them is on a piece of the arm, and a little on at both ends, to leave no gap
        let marks = |from: f64, to: f64| {
            let dark = |at: f64, far: f64| Mark::Shade { at, far, color: JOINT.root[1], deep: 0.80 };
            let row = |n: &usize| mix(OVER, 9.9, *n as f64 / LONG as f64);
            let lines = (0..3).map(|k| (0..=LONG).filter(|n| (from - 0.35..=to + 0.35).contains(&row(n))).map(|n| down(k, n)).collect());
            vec![dark(0.2, 2.2), dark(5.0, 2.6), dark(16.0, 8.4), Mark::Veins { lines: lines.collect(), run }]
        };
        // from the trunk over the shoulder, on in the way each of the two goes
        let over = (0..3).map(|k| {
            let ([a, b], [c, d]) = (from[k], [0.0, 0.5].map(|on| whole.on(OVER + on, turns[k])));
            let far = len(sub(c.0, b.0)) * 0.5;
            let (out, into) = (add(b.0, mul(unit(sub(b.0, a.0)), far)), sub(c.0, mul(unit(sub(d.0, c.0)), far)));
            // it begins and ends a little way back on the two, to leave no gap
            let lap = |(p, face): (V3, V3), (q, _): (V3, V3)| Bead { at: mix3(p, q, 0.12), face, wide: 1.0 };
            let bend = (0..=10).map(|n| f64::from(n) / 10.0).map(|t| {
                let (p, q, r) = (mix3(b.0, out, t), mix3(out, into, t), mix3(into, c.0, t));
                Bead { at: mix3(mix3(p, q, t), mix3(q, r, t), t), face: unit(mix3(b.1, c.1, t)), wide: 1.0 }
            });
            std::iter::once(lap(b, a)).chain(bend).chain([lap(c, d)]).collect()
        });
        let mut over = Some(Mark::Veins { lines: over.collect(), run });
        // in pieces, for which of them is nearer changes as it bends; no ink where they meet
        for (from, to, inked, lift) in [(0.0, 3.25, (2.0, 3.0), 0.0), (3.0, 4.75, NONE, 0.0), (4.5, 5.5, NONE, 0.02), (5.25, 7.0, NONE, 0.04), (6.75, 14.0, (7.25, 14.0), 0.04)] {
            let mut part = Part::new(whole.piece(from, to), PLATE).with(marks(from, to)).lifted(lift);
            part.marks.extend(over.take());
            part.joined = Some(inked);
            out.push(part);
        }

        // four claws that spread from its knuckles and hook down to the tip
        let (bx, by) = round(self.chest.x + self.spin, 0.78, side * 0.50);
        let back = askew([bx, by, 0.45], along);
        let flank = cross(along, back);
        for spread in [-1.20, -0.40, 0.40, 1.20_f64] {
            let (n, c) = spread.sin_cos();
            let way = add(mul(back, c), mul(flank, n));
            let at = |far: f64, down: f64| add(palm, add(mul(way, far), mul(along, down)));
            let (from, over, to) = (at(0.03, 0.03), at(0.50, 0.00), at(0.36, CLAW));
            let curve = |t: f64| mix3(mix3(from, over, t), mix3(over, to, t), t);
            let rings = [0.0, 0.06, 0.18, 0.36, 0.56, 0.78, 1.0].map(|t: f64| {
                let d = unit(sub(curve((t + 0.08).min(1.0)), curve((t - 0.08).max(0.0))));
                let across = unit(cross(d, cross(way, along)));
                let r = 0.098 * (1.0 - t).powf(0.75) * (0.35 + t * 7.0).min(1.0) + 0.006;
                Ring { at: curve(t), a: mul(across, r), b: mul(cross(across, d), r) }
            });
            out.push(Part::new(Loft::small(&rings), FIN).lifted(0.09));
        }
    }

    /// The rings of the tail, its round end first. `across` is sideways where the trunk takes
    /// it on; bone after bone tips it over with it, so that the stripes run straight.
    fn tail_rings(&self, mut across: V3) -> Vec<Ring> {
        let line = self.tail.map(|q| sub(q.p, self.at));
        let mut rings = Vec::with_capacity(TAIL + 10);
        let last = TAIL - 1;
        for i in 1..=last {
            let d = unit(sub(line[(i + 1).min(last)], line[i - 1]));
            across = askew(across, d);
            let up = cross(across, d);
            let r = mix(0.27, 0.075, (i as f64 / last as f64).powf(0.9));
            let ends = [(0.0, 1.0), (0.68, 0.73), (0.97, 0.24)];
            for &(on, k) in &ends[..if i == last { 3 } else { 1 }] {
                rings.push(Ring { at: add(line[i], mul(d, r * on)), a: mul(across, r * k), b: mul(up, r * k) });
            }
        }
        rings.reverse();
        rings
    }

    /// The fin at the end of the tail.
    fn stern(&self, out: &mut Vec<Part>) {
        let line = self.tail.map(|q| sub(q.p, self.at));
        let end = line[TAIL - 1];
        let d = unit(sub(end, line[TAIL - 3]));
        // it stands upright, as a shark's does
        let (sx, sy) = round(self.rump.x + self.spin, 0.0, 1.0);
        let up = unit(cross(d, [sx, sy, 0.0]));
        let up = if up[2] < 0.0 { mul(up, -1.0) } else { up };
        let flank = cross(d, up);
        let rings: [Ring; 11] = std::array::from_fn(|k| {
            let u = -1.0 + 0.2 * k as f64;
            let m = add(end, add(mul(up, u * 0.48), mul(d, 0.02 + 0.36 * u.abs().powf(1.6))));
            let wide = 0.165 * (1.0 - u.abs().powf(1.4)) + 0.012;
            Ring { at: m, a: mul(unit(add(d, mul(up, u * 0.8))), wide), b: mul(flank, 0.028 * (1.0 - u.abs()) + 0.008) }
        });
        let tips = Skin::plain(FIN.tip);
        out.push(Part::new(Loft::small(&rings), tips).lifted(0.03));
    }

    /// Two pairs of small fins on its flanks, where the tail begins and half way down it.
    fn flank_fins(&self, out: &mut Vec<Part>) {
        let line = self.tail.map(|q| sub(q.p, self.at));
        for (k, high, wide) in [(0, 0.60, 0.17), (3, 0.45, 0.09)] {
            let back = unit(sub(line[k + 1], line[k]));
            let (sx, sy) = round(self.rump.x + self.spin, 0.0, 1.0);
            let across = askew([sx, sy, 0.0], back);
            let up = cross(across, back);
            let up = if up[2] < 0.0 { mul(up, -1.0) } else { up };
            for side in [1.0, -1.0] {
                let over = mul(across, side);
                let way = unit(add(add(mul(back, 0.55), mul(over, 0.56)), mul(up, 0.84)));
                let root = add(line[k], add(mul(over, wide), mul(up, 0.10)));
                let thin = unit(cross(way, back));
                let rings: [Ring; 6] = std::array::from_fn(|i| {
                    let t = i as f64 / 5.0;
                    let long = high * 0.46 * (1.0 - t).powf(0.8) + 0.012;
                    Ring { at: add(root, mul(way, high * 1.12 * t)), a: mul(back, long), b: mul(thin, 0.045 * (1.0 - t) + 0.008) }
                });
                out.push(Part::new(Loft::small(&rings), FIN).lifted(0.03));
            }
        }
    }
}

/// How long the claws take to come down, in seconds.
const STRIKE: f64 = 0.16;
/// How long before it is up it breaks through the sand, in seconds.
const OUT: f64 = 0.16;

/// How deep in the ground it is to be in a beat.
fn depth(b: &Beat) -> f64 {
    match b.what {
        What::Dig if b.k < 0.42 => 0.0,
        What::Dig => mix(0.0, 1.9, ((b.k - 0.42) / 0.58).powf(1.3)),
        What::Under => SWIMS,
        What::Land | What::Rise => match b.left {
            l if l > OUT => GONE,
            // up over the floor, to come down on it
            _ => -0.42,
        },
        What::Dying if b.k > 0.45 => GONE * smooth((b.k - 0.45) / 0.55),
        _ => 0.0,
    }
}

/// What of `q` is square to `d`, one long.
fn askew(q: V3, d: V3) -> V3 {
    unit(sub(q, mul(d, dot(q, d))))
}

fn still(p: V3) -> Point {
    Point { p, v: [0.0; 3] }
}

impl Body for Sandfin {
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
            for p in self.wrists.iter_mut().chain(&mut self.tips).chain(&mut self.tail) {
                p.p = add(p.p, by);
            }
        }
        self.feel(d);
        self.k = d.beat.k;
        self.landed.clear();
        let n = (dt / STEP).ceil().max(1.0);
        let from = self.at;
        for i in 0..n as u32 {
            self.at = mix3(from, at, (i + 1) as f64 / n);
            self.sub(dt / n, d);
        }
    }

    fn draw(&self, c: &Ctx, white: f64) {
        let glow = self.h(GLOW).clamp(0.0, 1.0) * (0.82 + 0.18 * (self.t * 3.0).sin());
        let _ = c.scale(SIZE, SIZE);
        let lids = if self.blink < 0.0 || self.what == What::Dazed { 0.30 } else { 1.2 };
        let light = Light { veins: LIGHTS, fury: RAGE, floor: SAND, glow, rage: self.rage.x.clamp(0.0, 1.0), lids, line: 0.021, time: self.t };
        // the tusk whole or broken, and what has come off it: that flashes with it no more
        let mut show = vec![(0, white), (if self.broken { 2 } else { 1 }, white)];
        if self.shard.is_some() {
            show.push((3, 0.0));
        }
        if !mesh::draw(c, Boss::Sandfin, &self.bones(), &light, &show) {
            solid::draw(c, self.parts(), &Look { ink: INK, line: 0.036, glow, white });
        }
    }

    fn cast(&self) -> Vec<Vec<((f64, f64), f64)>> {
        let here = |p: V3| sub(p, self.at);
        // the trunk and the tail, the head, and each arm
        let mut trunk: Vec<(V3, f64)> = [(0.50, 0.44), (0.20, 0.52), (-0.10, 0.49), (-0.42, 0.40)].map(|(f, r)| (here(self.place(f, 0.0, 0.5)), r)).into();
        trunk.extend(self.tail.iter().enumerate().map(|(k, q)| (here(q.p), mix(0.29, 0.10, k as f64 / (TAIL - 1) as f64))));
        let head = [(0.10, 0.36), (0.42, 0.29), (0.80, 0.15)].map(|(f, r)| (here(self.on_head(f, 0.0, 0.0)), r)).into();
        let arm = |i: usize| {
            let (shoulder, wrist) = self.ends(i);
            vec![(shoulder, 0.26), (self.elbow(i), 0.20), (wrist, 0.17), (here(self.tips[i].p), 0.25)]
        };
        // what is half in the ground casts half of it
        let flat = |(p, r): (V3, f64)| ((p[0] * SIZE, p[1] * SP * SIZE), r * SIZE * ((p[2] + r) / r).clamp(0.0, 1.0));
        let shard = self.shard.iter().map(|s| (here(s.at()), 0.15)).collect();
        [trunk, head, arm(0), arm(1), shard].into_iter().map(|line| line.into_iter().map(flat).collect()).collect()
    }

    fn landed(&self) -> &[(f64, f64)] {
        &self.landed
    }

    fn deep(&self) -> f64 {
        self.deep.x
    }

    fn head(&self) -> V3 {
        mul(sub(self.on_head(0.15, 0.0, 0.30), self.at), SIZE)
    }

    fn whirl(&self) -> f64 {
        self.whirl.x.clamp(0.0, 1.0)
    }

    fn tips(&self) -> Vec<V3> {
        self.tips.iter().chain([&self.tail[TAIL - 1]]).map(|q| mul(sub(q.p, self.at), SIZE)).collect()
    }

    #[cfg(test)]
    fn points(&self) -> Vec<(&'static str, V3)> {
        let at = |p: V3| mul(sub(p, self.at), SIZE);
        let mut out = vec![("nose", at(self.on_head(0.9, 0.0, 0.0))), ("rump", at(self.place(-0.6, 0.0, 0.5))), ("fin", at(self.place(-0.54 * self.h(FIN_UP), self.bend.x, 0.98 + 1.22 * self.h(FIN_UP))))];
        for (name, points) in [("wrist", &self.wrists[..]), ("claw", &self.tips), ("tail", &self.tail)] {
            out.extend(points.iter().map(|q| (name, at(q.p))));
        }
        // the veins of an arm where they are, and by the way they face how they turn about it:
        // that against the trunk, not against the ground, which it whirls over
        for i in 0..2 {
            out.push(("elbow", mul(self.elbow(i), SIZE)));
            let skin = self.arm_skin(i);
            for (row, turn) in [OVER, 5.0, 8.0].into_iter().flat_map(|row| self.veins_at(i).map(|turn| (row, turn))) {
                let p = skin.on(row, turn).0;
                let face = unit(sub(p, skin.core(row)));
                out.push(("vein", mul(p, SIZE)));
                out.push(("vein's turn", mul(sub(self.on_chest(face, -1.0), [0.0, 0.0, 2.0]), SIZE)));
            }
        }
        // and the skin of the model, on one side of each bone it turns about
        out.extend(self.skin_points().into_iter().map(|p| ("skin", mul(p, SIZE))));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// As it gets angry one tusk breaks, once: what comes off starts where it was, flies
    /// without a jump, stands in the sand and is gone; and a boss of a new round is whole.
    #[test]
    fn a_tusk_breaks_as_it_gets_angry() {
        let beat = |what| Beat { what, k: 0.5, left: 0.5 };
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let mut d = Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir, beat: beat(What::Roam), angry: false, hit: false, look: None };
            let mut b = Sandfin::new(&d);
            (0..60).for_each(|_| b.step(1.0 / 60.0, &d));
            assert!(!b.broken && b.shard.is_none());
            let parts = b.parts().len();
            let head = |f: f64, s: f64, z: f64| b.on_head(f, s, z);
            let mut last = Loft::hard(&tusk(&head, SNAPS)).snapped(SNAP).1.mid();
            (d.angry, d.hit) = (true, true);
            let (mut frames, mut struck, mut highest) = (0, 0, 0.0f64);
            loop {
                b.step(1.0 / 60.0, &d);
                d.hit = false;
                assert!(b.broken);
                let Some(s) = &b.shard else { break };
                let mid = s.loft(s.at()).mid();
                assert!(len(sub(mid, last)) < 0.35, "{dir:?}, frame {frames}: it leaps {:.2}", len(sub(mid, last)));
                (last, highest, frames) = (mid, highest.max(mid[2]), frames + 1);
                struck += b.landed.len();
                if (s.t - FLIES - STANDS / 2.0).abs() < 0.01 {
                    let l = s.loft(s.at());
                    let (tip, cut) = (l.core(BLADE.len() as f64 - 1.0), l.core(SNAP));
                    assert!(tip[2] < -0.1 && cut[2] > 0.35, "{dir:?}: its point is {:.2} up, its end {:.2}", tip[2], cut[2]);
                }
            }
            let secs = frames as f64 / 60.0;
            assert!((secs - FLIES - STANDS - SINKS).abs() < 0.1 && struck == 1 && highest > 1.0, "{dir:?}: {secs:.2} s, struck {struck} times, {highest:.2} high");
            assert!(last[2] < -0.2, "{dir:?}: it is gone from {:.2} up", last[2]);
            // taken back and said again it does not break twice
            for angry in [false, true, true] {
                d.angry = angry;
                b.step(1.0 / 60.0, &d);
                assert!(b.broken && b.shard.is_none() && b.parts().len() == parts);
            }
            (d.angry, d.beat) = (false, beat(What::Land));
            b.step(1.0 / 60.0, &d);
            assert!(!b.broken);
            d.angry = true;
            let late = Sandfin::new(&d);
            assert!(late.broken && late.shard.is_none(), "who comes later sees it break");
            // and in a corner of the board it stays on it
            for at in [(1.0, 1.0), (W as f64 - 1.0, H as f64 - 1.0)] {
                let mut b = Sandfin::new(&Drive { at, angry: false, ..d });
                b.step(1.0 / 60.0, &Drive { at, beat: beat(What::Roam), ..d });
                let [x, y, _] = b.shard.unwrap().to;
                let (x, y) = (x * SIZE, y * SP * SIZE);
                assert!((0.3..W as f64 - 0.3).contains(&x) && (0.1..H as f64 - 0.6).contains(&y), "{dir:?}: it lands at {x:.1}, {y:.1}");
            }
        }
    }
}
