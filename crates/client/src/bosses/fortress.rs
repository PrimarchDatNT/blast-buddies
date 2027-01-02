//! The boss of the volcano: a tortoise that is a fortress. Plates of black rock with lava in
//! their seams, a beak of steel, and three mortars on its back; it goes on four heavy feet,
//! rears up to stamp, and drawn into its shell it spins off and leaves lava behind. One of
//! its mortars breaks off as it gets angry, and the shell cracks open.
//!
//! Its model is made in Blender (art-direction/blender/fortress.py) and is all of stiff
//! parts but for its neck. Its own axes: forward, sideways (to its left, seen from above with
//! y down), up; "the model" is how it stands there.

use std::f64::consts::{PI, TAU};

use bb_sim::{Boss, Dir, H, TICK_HZ, W};

use super::stiff::{Flying, bone, joined, on_board, spun};
use super::{Beat, Body, Ctx, Drive, SHOT_TICKS, What, askew, bearing, round, still, turning};
use crate::mesh::{self, BONES, Bone, Frame, Light, NONE};
use crate::rig::{Foot, Gait, Point, STEP, Spring, Turn, V3, add, but, cross, dice, joint, len, mix, mix3, mul, smooth, sub, unit, wrap};
use crate::solid::{self, Loft, Look, Part, Rgb, Ring, SP, Skin, flat, rgb};

// ---------------------------------------------------------------- colours

const INK: Rgb = rgb(0x120a08);
/// Its lava, from where it is darkest to where it is hottest: calm, and in rage.
const LAVA: [Rgb; 3] = [rgb(0xff3d05), rgb(0xff8a14), rgb(0xffcf3a)];
const HOT: [Rgb; 3] = [rgb(0xff5206), rgb(0xffae1e), rgb(0xfff083)];
/// What its eyes turn to in rage.
const RAGE: Rgb = rgb(0xff2a10);
/// What the floor of the cave throws back.
const FLOOR: Rgb = rgb(0xc08a6a);

// ---------------------------------------------------------------- how it holds itself

const HOLDS: usize = 15;
type Hold = [f64; HOLDS];
/// The body over where it stands, and its front up.
const RISE: usize = 0;
const PITCH: usize = 1;
const HEAD_UP: usize = 2;
const JAWS: usize = 3;
/// The neck out.
const OUT: usize = 4;
/// How brightly its lava burns.
const GLOW: usize = 5;
/// How far out its feet stand, as a part of where they belong.
const SPLAY: usize = 6;
/// 0 standing on its front feet, 1 holding them as the next three say: forward, out and up.
const REACH: usize = 7;
const PAW: usize = 8;
/// 1 when all of it is in its shell.
const TUCK: usize = 11;
/// The plates of its shell apart.
const CRACK: usize = 12;
/// The mortars straight up.
const AIM: usize = 13;
/// All of it, its feet too, ahead of the spot it is over.
const FORTH: usize = 14;

const STAND: Hold = [0.0, 0.0, 0.0, 0.10, 0.0, 0.92, 1.0, 0.0, 0.98, 0.72, 0.62, 0.0, 0.0, 0.0, 0.0];
/// In its shell, which lies on the floor.
const SHUT: Hold = but(STAND, [(RISE, -0.18), (JAWS, 0.0), (GLOW, 1.15), (TUCK, 1.0)]);
const SPUN: Hold = but(SHUT, [(GLOW, 1.4), (CRACK, 0.05), (AIM, 0.35)]);
/// Down on its legs before it roars.
const CROUCH: Hold = but(STAND, [(RISE, -0.15), (PITCH, -0.06), (HEAD_UP, -0.14), (OUT, -0.14), (SPLAY, 1.08), (GLOW, 1.05)]);
/// Upright on its hind legs, both front feet high: seen from before they have to show under it,
/// or it seems to fly.
const REAR: Hold = but(STAND, [(RISE, 0.17), (PITCH, 1.26), (HEAD_UP, -0.86), (JAWS, 0.9), (OUT, 0.04), (GLOW, 1.25), (SPLAY, 1.05), (REACH, 1.0), (PAW, 1.08), (PAW + 1, 0.86), (PAW + 2, 0.22), (CRACK, 0.03), (FORTH, 0.46)]);
/// Its whole weight on them.
const SLAM: Hold = but(STAND, [(RISE, -0.17), (PITCH, -0.10), (HEAD_UP, 0.20), (JAWS, 0.5), (OUT, 0.06), (SPLAY, 1.10), (GLOW, 1.5), (CRACK, 0.14), (FORTH, 0.20)]);
const ROAR: Hold = but(STAND, [(RISE, 0.05), (PITCH, 0.13), (HEAD_UP, 0.40), (JAWS, 1.0), (OUT, 0.13), (GLOW, 1.4), (SPLAY, 1.06), (CRACK, 0.09), (AIM, 0.3)]);
/// Low and wide, the mortars up.
const BRACE: Hold = but(STAND, [(RISE, -0.15), (HEAD_UP, -0.16), (JAWS, 0.3), (OUT, -0.12), (GLOW, 1.35), (SPLAY, 1.14), (CRACK, 0.06), (AIM, 1.0)]);
const DAZED: Hold = but(STAND, [(RISE, -0.18), (HEAD_UP, -0.20), (JAWS, 0.7), (OUT, 0.10), (GLOW, 0.5), (SPLAY, 1.18)]);
/// Dead: on its belly, its legs out flat, its lava gone cold.
const DEAD: Hold = but(STAND, [(RISE, -0.20), (PITCH, -0.02), (HEAD_UP, -0.30), (JAWS, 0.8), (OUT, 0.14), (GLOW, 0.0), (SPLAY, 1.28), (CRACK, 0.05), (AIM, -0.45)]);

// ---------------------------------------------------------------- its measures

/// Cells of the board that are one of its own lengths.
const SIZE: f64 = 0.84;
/// What the body tilts about: over its hind feet.
const PIVOT: (f64, f64) = (-0.52, 0.48);
/// Where the neck comes out of the shell, bends, and holds the head; and how much of a turn
/// of the head is at each.
const SPINE: [V3; 3] = [[0.68, 0.0, 0.50], [0.86, 0.0, 0.58], [1.00, 0.0, 0.69]];
const SHARES: [f64; 3] = [0.25, 0.30, 0.45];
const CHIN: (f64, f64) = (1.045, 0.589);
const RUMP: [V3; 2] = [[-0.84, 0.0, 0.44], [-1.10, 0.0, 0.34]];
/// How far the head draws back into the shell.
const DRAWN: f64 = 0.80;

/// A mortar: where it stands on the shell, and its way up from there.
struct Mortar {
    at: V3,
    way: V3,
    size: f64,
}
const MORTARS: [Mortar; 3] = [
    Mortar { at: [0.2965, -0.5994, 1.1237], way: [0.2391, -0.5370, 0.8090], size: 1.0 },
    Mortar { at: [0.2965, 0.5994, 1.1237], way: [0.2391, 0.5370, 0.8090], size: 1.0 },
    Mortar { at: [-0.6129, 0.0, 1.1994], way: [-0.3420, 0.0, 0.9397], size: 1.14 },
];
/// How far its mouth is from where it stands, and its middle.
const BARREL: f64 = 0.45;
const MIDDLE: f64 = 0.20;
/// The one that breaks off, and how high its middle is as it lies on the floor.
const LOST: usize = 1;
const LYING: f64 = 0.18;
/// Which of them fires each shot of an eruption (`SHOT_TICKS`).
const SHOTS: [usize; 3] = [0, 2, LOST];
/// How long a shot is to be seen, in seconds, and how fast it goes, in lengths a second.
const SHOT: f64 = 0.55;
const FAST: f64 = 15.0;

const SIDES: [f64; 2] = [-1.0, 1.0];
const LEGS: usize = 4;
/// The front leg and the hind one on its left: hip, knee, ankle.
const LEG: [[V3; 3]; 2] = [
    [[0.55, 0.56, 0.52], [0.77, 0.79, 0.44], [0.80, 0.82, 0.15]],
    [[-0.55, 0.54, 0.52], [-0.75, 0.74, 0.43], [-0.77, 0.76, 0.15]],
];
/// How high the ankle is over the floor it stands on.
const ANKLE: f64 = 0.15;
/// How its feet go: crosswise, two and two, the hind one of them a little later.
const WALK: Gait = Gait { long: 1.04, down: 0.56, high: 0.27, most: 0.72, secs: 0.17 };
const LATER: f64 = 0.05;
/// How far its hips go along with its feet, under the shell.
const LOOSE: f64 = 0.55;
/// How quickly its head, its body and its tail turn: the pace of their springs.
const TURNS: [f64; 3] = [11.5, 8.5, 6.5];
const NECK_TURNS: f64 = 0.55;

/// How long its feet take to come down in a stamp, in seconds.
const STRIKE: f64 = 0.15;
/// How fast it spins at the most, in radians a second, and how hard it comes to a stop.
const FASTEST: f64 = 19.0;
const STOPS: f64 = 9.0;

// which bone is which, as in fortress.py
const BODY: usize = 0;
const NECK: usize = 1;
const HEAD: usize = 3;
const JAW: usize = 4;
const TAIL: usize = 5;
const CANNON: usize = 7;
const PLATE: usize = 10;
const PLATES: usize = 8;
const LEG_BONES: usize = 18;

/// How high it still is, `left` seconds before it is down.
fn height(left: f64) -> f64 {
    11.0 * left.max(0.0).powf(1.25)
}

/// The ways of a limb from `from` to `to`, `across` beside it.
fn limb(from: V3, to: V3, across: V3) -> Frame {
    let x = unit(sub(to, from));
    let y = askew(across, x);
    Frame { at: from, axes: [x, y, cross(x, y)] }
}

/// A leg as it stands, round the spot the tortoise is over.
#[derive(Clone, Copy)]
struct Leg {
    hip: V3,
    knee: V3,
    ankle: V3,
    /// Across it, level.
    across: V3,
}

/// A ball of lava on its way up.
struct Shot {
    t: f64,
    from: V3,
    way: V3,
}

pub struct Fortress {
    t: f64,
    /// Where it is, as the feet see it: the floor drawn out so that a cell down the board
    /// looks a cell long; and how high over it.
    at: V3,
    high: f64,
    hold: [Spring; HOLDS],
    /// The way it is to turn, not wrapped, and its parts on their way there.
    goal: f64,
    head: Spring,
    body: Spring,
    tail: Spring,
    side: f64,
    gaze: Spring,
    /// The body thrown back by a hit, and leaning into its way; down on its legs by a blow.
    shove: [Spring; 2],
    roll: Spring,
    sink: Spring,
    /// The plates jolted apart, and the head drawn back.
    jolt: Spring,
    flinch: Spring,
    /// Each mortar tipped forward and sideways, and thrown back by a shot.
    sways: [[Spring; 2]; 3],
    kicks: [Spring; 3],
    /// Two to a pair, the right one first.
    feet: [Foot; LEGS],
    ankles: [Point; LEGS],
    /// How many rounds of its gait it has walked, how much (0..1) it is walking, and its way
    /// without the jolts of the board's cells.
    gone: f64,
    walk: Spring,
    way: [f64; 2],
    /// How far it has spun round, how fast it does, and where it is to stop.
    spin: f64,
    spin_v: f64,
    spin_end: f64,
    whirl: Spring,
    landed: Vec<(f64, f64)>,
    rage: Spring,
    /// One mortar is off, and is on its way for as long as it is to be seen.
    broken: bool,
    flying: Option<Flying>,
    /// How many of an eruption's shots are out, and those to be seen.
    fired: usize,
    shots: Vec<Shot>,
    blink: f64,
    what: What,
    k: f64,
}

impl Fortress {
    pub fn new(d: &Drive) -> Fortress {
        let yaw = bearing(d.dir);
        let at = on_board(d, SIZE);
        let slow = Spring::new;
        let high = if d.beat.what == What::Land { height(d.beat.left) } else { 0.0 };
        let mut b = Fortress {
            t: dice(d.at.0 + d.at.1) * 9.0,
            at,
            high,
            hold: if high > 0.0 { SHUT } else { STAND }.map(|x| slow(x, 12.0, 0.8)),
            goal: yaw,
            head: slow(yaw, TURNS[0], 0.78),
            body: slow(yaw, TURNS[1], 0.86),
            tail: slow(yaw, TURNS[2], 0.55),
            side: if d.dir == Dir::Left { -1.0 } else { 1.0 },
            gaze: slow(0.0, 7.0, 0.9),
            shove: [slow(0.0, 12.0, 0.5); 2],
            roll: slow(0.0, 9.0, 0.5),
            sink: slow(0.0, 14.0, 0.34),
            jolt: slow(0.0, 19.0, 0.26),
            flinch: slow(0.0, 12.0, 0.6),
            sways: [[slow(0.0, 17.0, 0.20); 2]; 3],
            kicks: [slow(0.0, 21.0, 0.45); 3],
            feet: [Foot::new(at); LEGS],
            ankles: [Point::default(); LEGS],
            gone: 0.0,
            walk: slow(0.0, 8.0, 1.0),
            way: [0.0; 2],
            spin: 0.0,
            spin_v: 0.0,
            spin_end: 0.0,
            whirl: slow(0.0, 9.0, 1.0),
            landed: Vec::new(),
            rage: slow(f64::from(u8::from(d.angry)), 4.0, 1.0),
            broken: d.angry,
            flying: None,
            fired: 0,
            shots: Vec::new(),
            blink: 2.0,
            what: d.beat.what,
            k: d.beat.k,
        };
        for n in 0..LEGS {
            b.feet[n].set(b.home(n));
            b.ankles[n] = still(b.reaches(n));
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

    fn tuck(&self) -> f64 {
        self.h(TUCK).clamp(0.0, 1.0)
    }

    /// The point of the model on the board: tilted, turned and moved as the body is.
    fn place(&self, [f, s, z]: V3) -> V3 {
        let ((sp, cp), (sr, cr)) = (self.h(PITCH).sin_cos(), self.roll.x.sin_cos());
        let (f, z) = (f - PIVOT.0, z - PIVOT.1);
        let (f1, z1) = (f * cp - z * sp, f * sp + z * cp);
        let (s1, z2) = (s * cr - z1 * sr, s * sr + z1 * cr);
        // two feet come down twice a round: it sinks on them and heaves itself on
        let yaw = self.body.x + self.spin + 0.055 * self.swing(1.0, 0.05);
        let (x, y) = round(yaw, f1 + PIVOT.0 + self.h(FORTH) + 0.045 * self.swing(2.0, 0.18), s1);
        let breath = (self.t * 1.6).sin() * 0.012 * (1.0 - self.tuck());
        let z = PIVOT.1 + z2 + self.h(RISE) + breath - 0.05 * self.swing(2.0, 0.03) - 0.20 * self.sink.x.clamp(-0.8, 0.9);
        [self.at[0] + x + self.shove[0].x, self.at[1] + y + self.shove[1].x, z + self.high]
    }

    /// `p` on joint `k` of its neck; the last one holds the head.
    fn on_neck(&self, k: usize, p: V3) -> V3 {
        let yaw = (self.head.x - self.body.x + self.gaze.x).clamp(-NECK_TURNS, NECK_TURNS) - 0.05 * self.swing(1.0, 0.05);
        let up = self.h(HEAD_UP) + 0.05 * self.swing(2.0, 0.30);
        let out = self.h(OUT) + self.flinch.x.clamp(-0.3, 0.2) - DRAWN * self.tuck();
        // what has to go into the shell is made to fit
        let small = 1.0 - if k == 2 { 0.45 } else { 0.25 } * self.tuck();
        let mut p = add(SPINE[k], mul(sub(p, SPINE[k]), small));
        for j in (0..=k).rev() {
            p = joined(p, (SPINE[j][0], SPINE[j][2]), up * SHARES[j], yaw * SHARES[j]);
            p[0] += out / 3.0;
        }
        self.place(p)
    }

    fn on_head(&self, p: V3) -> V3 {
        self.on_neck(2, p)
    }

    fn on_jaw(&self, p: V3) -> V3 {
        self.on_head(joined(p, CHIN, -0.52 * self.h(JAWS).clamp(-0.05, 1.2), 0.0))
    }

    fn on_tail(&self, k: usize, p: V3) -> V3 {
        let yaw = (self.tail.x - self.body.x).clamp(-0.7, 0.7) + 0.10 * (self.t * 1.9).sin() + 0.14 * self.swing(1.0, 0.35);
        let small = 1.0 - 0.6 * self.tuck();
        let mut p = add(RUMP[k], mul(sub(p, RUMP[k]), small));
        for j in (0..=k).rev() {
            p = joined(p, (RUMP[j][0], RUMP[j][2]), 0.0, yaw * 0.5);
        }
        p[0] += 0.5 * self.tuck();
        self.place(p)
    }

    /// Mortar `i`: it tips on the ring it stands in, and is thrown back into it.
    fn on_cannon(&self, i: usize, p: V3) -> V3 {
        let Mortar { at, way, .. } = MORTARS[i];
        let lean = way[0].hypot(way[1]);
        let up = -0.85 * lean.asin() * self.h(AIM) / lean;
        let sway = self.sways[i].map(|s| s.x.clamp(-0.28, 0.28));
        let (f, s) = (way[0] * up + sway[0], way[1] * up + sway[1]);
        let by = f.hypot(s);
        let turn = |v: V3| if by < 1e-9 { v } else { spun(v, [-s / by, f / by, 0.0], by) };
        let back = self.kicks[i].x.clamp(-0.04, 0.17);
        self.place(add(at, turn(sub(p, add(at, mul(way, back))))))
    }

    /// Its mouth.
    fn muzzle(&self, i: usize) -> V3 {
        let m = &MORTARS[i];
        self.on_cannon(i, add(m.at, mul(m.way, BARREL * m.size)))
    }

    /// How far apart the plates are: in rage the shell has cracked.
    fn crack(&self) -> f64 {
        (self.h(CRACK) + 0.11 * self.rage.x + 0.5 * self.jolt.x).clamp(0.0, 0.30)
    }

    /// Plate `i`: the two halves of the one at the top first, then the six round it.
    fn on_plate(&self, i: usize, p: V3) -> V3 {
        let crack = self.crack();
        let (mid, way, tips) = if i < 2 {
            let side = [1.0, -1.0][i];
            ([0.0, side * 0.24, 1.30], [0.0, side * 0.55, 0.22], 1.1)
        } else {
            let (s, c) = ((i - 2) as f64 * PI / 3.0).sin_cos();
            // no two of them tip alike
            ([c * 0.78, s * 0.70, 1.02], [c * 0.62, s * 0.62, 0.42], 0.5 + 0.6 * dice(i as f64 * 3.7))
        };
        let out = unit([way[0], way[1], 0.0]);
        let d = spun(sub(p, mid), [-out[1], out[0], 0.0], tips * crack);
        self.place(add(add(mid, mul(way, crack)), d))
    }

    /// The model's leg `n`, mirrored to its side.
    fn built(n: usize) -> [V3; 3] {
        LEG[n / 2].map(|[x, y, z]| [x, SIDES[n % 2] * y, z])
    }

    /// Where foot `n` belongs on the floor.
    fn home(&self, n: usize) -> V3 {
        let [_, _, foot] = Fortress::built(n);
        let (x, y) = round(self.body.x, foot[0] * self.h(SPLAY) + self.h(FORTH), foot[1] * self.h(SPLAY));
        [self.at[0] + x, self.at[1] + y, 0.0]
    }

    /// Where the ankle of leg `n` wants to be.
    fn reaches(&self, n: usize) -> V3 {
        let side = SIDES[n % 2];
        let mut ankle = add(self.feet[n].at, [0.0, 0.0, ANKLE + self.high]);
        let held = self.h(REACH).clamp(0.0, 1.0);
        if n < 2 && held > 0.0 {
            ankle = mix3(ankle, self.place([self.h(PAW), side * self.h(PAW + 1), self.h(PAW + 2)]), held);
        }
        let [hip, ..] = Fortress::built(n);
        mix3(ankle, self.place([hip[0] * 0.55, hip[1] * 0.55, 0.50]), smooth(self.tuck()))
    }

    /// Leg `n` as it is, round the spot it is over.
    fn stands(&self, n: usize) -> Leg {
        let [hip, knee, ankle] = Fortress::built(n);
        let small = self.small();
        // under the shell the hip goes some of the way with the foot
        let off = sub(self.feet[n].at, self.home(n));
        let loose = LOOSE * (1.0 - self.tuck()) * if n < 2 { 1.0 - self.h(REACH).clamp(0.0, 1.0) } else { 1.0 };
        let (f, s) = round(-self.body.x, off[0], off[1]);
        let far = f.hypot(s).max(1e-6);
        let by = (loose * far).min(0.30) / far;
        let drawn = 1.0 - 0.4 * self.tuck();
        let root = self.place([hip[0] * drawn + f * by, hip[1] * drawn + s * by, hip[2]]);
        let (ox, oy) = (knee[0] - hip[0], knee[1] - hip[1]);
        let (x, y) = round(self.body.x + self.spin, ox, oy);
        let out = unit([x, y, 0.0]);
        let end = self.ankles[n].p;
        let bend = joint(root, end, len(sub(knee, hip)) * small, len(sub(ankle, knee)) * small, add(out, [0.0, 0.0, 0.6]));
        let here = |p: V3| sub(p, self.at);
        Leg { hip: here(root), knee: here(bend), ankle: here(end), across: [-out[1], out[0], 0.0] }
    }

    /// How large its legs are drawn: they have to go into the shell.
    fn small(&self) -> f64 {
        1.0 - 0.72 * self.tuck()
    }

    /// The bones of leg `n`: thigh, shin and foot.
    fn leg_bones(&self, n: usize) -> [Bone; 3] {
        let (l, [hip, knee, ankle], small) = (self.stands(n), Fortress::built(n), self.small());
        let out = unit([knee[0] - hip[0], knee[1] - hip[1], 0.0]);
        let across = [-out[1], out[0], 0.0];
        let part = |(a, b): (V3, V3), (from, to): (V3, V3)| {
            let (was, now) = (limb(a, b, across), limb(from, to, l.across));
            // what a spring has pulled apart is drawn as much longer
            let [x, y, z] = now.axes;
            let long = len(sub(to, from)) / len(sub(b, a));
            Frame { axes: [mul(x, long), mul(y, small), mul(z, small)], ..now }.from(&was)
        };
        // the foot is level on the floor; its toes hang as it steps, and are up as it rears
        let held = if n < 2 { self.h(REACH).clamp(0.0, 1.0) } else { 0.0 };
        let dip = mix(((l.ankle[2] - self.high - ANKLE) * 1.5).clamp(0.0, 0.6), -0.75 * self.h(PITCH), held);
        let ((ny, cy), (nd, cd)) = ((self.body.x + self.spin).sin_cos(), dip.sin_cos());
        let (x, y) = ([cy * cd, ny * cd, -nd], [-ny, cy, 0.0]);
        let sole = Frame { at: l.ankle, axes: [x, y, cross(x, y)].map(|a| mul(a, small)) };
        let was = Frame { at: ankle, axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
        [part((hip, knee), (l.hip, l.knee)), part((knee, ankle), (l.knee, l.ankle)), sole.from(&was)]
    }

    // ------------------------------------------------------------ moving

    /// All its mortars rattle: forward and sideways.
    fn rattle(&mut self, f: f64, s: f64) {
        for (i, sway) in self.sways.iter_mut().enumerate() {
            sway[0].v += f * (1.0 + 0.3 * i as f64);
            sway[1].v += s * if i == 1 { -1.0 } else { 1.0 };
        }
    }

    /// What starts all at once.
    fn feel(&mut self, d: &Drive) {
        let what = d.beat.what;
        if d.hit {
            let (x, y) = round(self.body.x, -1.0, 0.0);
            self.shove[0].v += x * 2.2;
            self.shove[1].v += y * 2.2;
            self.sink.v += 5.0;
            self.flinch.v -= 4.5;
            self.hold[JAWS].v += 8.0;
            self.jolt.v += 3.0;
            self.rattle(-2.6, 2.0);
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
                    self.jolt.v += 7.0;
                    self.rattle(-3.5, 3.0);
                    for n in 0..8 {
                        let (s, c) = (f64::from(n) * TAU / 8.0).sin_cos();
                        self.landed.push((c * 1.1 * SIZE, s * 1.1 * SP * SIZE));
                    }
                }
                (What::Stomp, What::Roam) => {
                    self.sink.v += 9.0;
                    self.jolt.v += 6.0;
                    self.rattle(4.0, 2.0);
                    self.stamp(0..2);
                }
                // against the wall
                (What::Slide, What::Dazed) => {
                    let (x, y) = d.dir.delta();
                    self.shove[0].v -= f64::from(x) * 5.0;
                    self.shove[1].v -= f64::from(y) * 5.0;
                    self.sink.v += 9.0;
                    self.jolt.v += 7.0;
                    self.rattle(4.5, 3.0);
                    let (x, y) = (f64::from(x), f64::from(y));
                    for s in [-0.6, 0.0, 0.6] {
                        self.landed.push((x * 1.0 + y * s, (y * 1.0 + x * s) * SP));
                    }
                }
                (_, What::Dazed | What::Dying) => self.sink.v += 5.0,
                _ => {}
            }
            self.fired = 0;
            self.what = what;
        }
        while what == What::Erupt && SHOT_TICKS.get(self.fired).is_some_and(|&t| d.beat.left * TICK_HZ as f64 <= t as f64 + 0.01) {
            self.fire();
        }
    }

    /// The next of an eruption's shots goes up.
    fn fire(&mut self) {
        let i = match SHOTS[self.fired] {
            LOST if self.broken => 0,
            i => i,
        };
        self.fired += 1;
        let from = self.muzzle(i);
        let way = unit(sub(from, self.on_cannon(i, MORTARS[i].at)));
        self.shots.push(Shot { t: 0.0, from, way });
        self.kicks[i].v += 5.2;
        self.sink.v += 5.5;
        self.jolt.v += 3.0;
        self.shove[0].v -= way[0] * 2.5;
        self.shove[1].v -= way[1] * 2.5;
        self.rattle(-1.2, 1.0);
    }

    /// `legs` have come down hard.
    fn stamp(&mut self, legs: std::ops::Range<usize>) {
        for n in legs {
            let p = sub(self.ankles[n].p, self.at);
            self.landed.push((p[0] * SIZE, p[1] * SP * SIZE));
        }
    }

    /// A mortar breaks off.
    fn lose(&mut self) {
        let (m, side) = (&MORTARS[LOST], SIDES[LOST]);
        let from = self.on_cannon(LOST, add(m.at, mul(m.way, MIDDLE)));
        let was = bone(|p| self.on_cannon(LOST, p));
        let yaw = self.body.x + self.spin;
        let (fx, fy) = round(yaw, 1.0, 0.0);
        // over its side, and down on its own
        let over = -side * (PI / 2.0 - m.way[1].abs().atan2(m.way[2]));
        let f = Flying::new(was, from, round(yaw, 0.25, side * 1.25), LYING, mul([fx, fy, 0.0], -side), SIZE);
        self.flying = Some(f.round(-side * over));
        self.broken = true;
        self.roll.v -= side * 2.6;
        self.sink.v += 5.0;
        self.jolt.v += 6.0;
    }

    /// The hold for a beat, and how fast it is taken.
    fn hold_for(&self, b: &Beat) -> (Hold, f64) {
        match b.what {
            What::Land => (SHUT, 14.0),
            // the feet come down on the tick the floor burns
            What::Stomp => if b.left > STRIKE { (REAR, 8.5) } else { (SLAM, 44.0) },
            What::Roar => if b.k < 0.22 { (CROUCH, 14.0) } else { (ROAR, 15.0) },
            What::Erupt => (BRACE, 11.0),
            What::Spin => (SPUN, 15.0),
            What::Slide => (SPUN, 15.0),
            What::Dazed => if b.left > 0.30 { (DAZED, 9.0) } else { (STAND, 10.0) },
            What::Dying => if b.k < 0.28 { (ROAR, 13.0) } else { (DEAD, 6.0) },
            _ => (STAND, 10.5),
        }
    }

    fn sub(&mut self, dt: f64, d: &Drive) {
        self.t += dt * mix(1.0, 1.35, self.rage.x);
        let b = &d.beat;
        let v = (d.v.0 / SIZE, d.v.1 / SP / SIZE);
        let (hold, quick) = self.hold_for(b);
        for (k, (s, &to)) in self.hold.iter_mut().zip(&hold).enumerate() {
            s.to = to;
            s.w += (quick - s.w) * (dt * 18.0).min(1.0);
            s.z = if k == TUCK { 1.0 } else if k >= REACH { 0.88 } else { 0.76 };
            s.step(dt);
        }
        match b.what {
            What::Stomp if b.left > STRIKE => self.hold[PAW + 2].v += (self.t * 40.0).sin() * 16.0 * b.k * dt,
            What::Roar => self.hold[HEAD_UP].v += (self.t * 40.0).sin() * 40.0 * dt,
            What::Erupt => self.hold[CRACK].v += (self.t * 46.0).sin() * 12.0 * b.k * dt,
            What::Dying => self.hold[PITCH].v += (self.t * 23.0).sin() * 20.0 * (1.0 - b.k).powi(2) * dt,
            _ => {}
        }
        self.high = if b.what == What::Land { height(b.left) } else { 0.0 };
        self.rage.to = f64::from(u8::from(d.angry));
        self.rage.step(dt);

        match d.dir {
            Dir::Left => self.side = -1.0,
            Dir::Right => self.side = 1.0,
            _ => {}
        }
        self.goal += turning(self.goal, d.dir, self.side);
        for (s, w) in [&mut self.head, &mut self.body, &mut self.tail].into_iter().zip(TURNS) {
            (s.to, s.w) = (self.goal, w);
            s.step(dt);
        }
        self.whirls(dt, b);
        let eyes = d.look.filter(|_| matches!(self.what, What::Roam | What::Stomp | What::Erupt)).map_or(0.0, |(x, y)| wrap((y / SP).atan2(x) - self.body.x));
        self.gaze.to = match self.what {
            // it does not know where it is
            What::Dazed => 0.36 * (self.t * 2.9).sin(),
            _ if eyes.abs() < 1.9 => eyes.clamp(-0.40, 0.40),
            _ => 0.0,
        };

        (self.shove[0].to, self.shove[1].to) = ((v.0 * 0.03).clamp(-0.08, 0.08), (v.1 * 0.03).clamp(-0.08, 0.08));
        self.roll.to = if self.what == What::Roam { 0.065 * self.swing(1.0, 0.28) } else { 0.0 };
        let springs = [&mut self.roll, &mut self.sink, &mut self.jolt, &mut self.flinch, &mut self.gaze];
        for s in springs.into_iter().chain(&mut self.shove).chain(self.sways.iter_mut().flatten()).chain(&mut self.kicks) {
            s.step(dt);
        }
        self.tread(dt, d, v);

        if let Some(f) = &mut self.flying && f.step(dt) {
            self.landed.push(((f.to[0] - self.at[0]) * SIZE, (f.to[1] - self.at[1]) * SP * SIZE));
        }
        self.flying.take_if(|f| f.done());
        self.shots.retain_mut(|s| {
            s.t += dt;
            s.t < SHOT
        });

        self.blink -= dt;
        if self.blink < -0.14 {
            self.blink = 2.2 + dice(self.t) * 3.5;
        }
    }

    /// Spinning in its shell: once it is in, until it hits a wall.
    fn whirls(&mut self, dt: f64, b: &Beat) {
        let whirling = b.what == What::Slide || b.what == What::Spin && b.k > 0.30;
        self.whirl.to = f64::from(u8::from(whirling));
        self.whirl.w = if b.what == What::Slide { 12.0 } else { 7.0 };
        self.whirl.step(dt);
        if b.what == What::Land {
            // it turns on its way down, and faces its way as it is there
            (self.spin, self.spin_v, self.spin_end) = (self.high * 0.55, 0.0, 0.0);
            return;
        }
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

    /// Its four feet, by the way it goes on the screen.
    fn tread(&mut self, dt: f64, d: &Drive, v: (f64, f64)) {
        let on = d.v.0.hypot(d.v.1);
        let inside = self.tuck() > 0.98 || self.high > 0.0;
        let walks = on > 0.05 && self.h(REACH) < 0.5 && self.tuck() < 0.5 && self.high == 0.0;
        self.walk.to = f64::from(u8::from(walks));
        self.walk.step(dt);
        for (way, v) in self.way.iter_mut().zip([v.0, v.1]) {
            *way += (v - *way) * (dt * 14.0).min(1.0);
        }
        self.gone += on / WALK.long * dt;
        let round = WALK.long / on.max(0.05);
        let stood = self.feet.map(|f| f.stands());
        for n in 0..LEGS {
            let home = self.home(n);
            if inside || n < 2 && self.h(REACH) > 0.9 {
                self.feet[n].set(home);
                continue;
            }
            let (pair, side) = (n / 2, n % 2);
            let off = (self.feet[n].at[0] - home[0]).hypot(self.feet[n].at[1] - home[1]);
            // it comes down as far ahead as it will be left behind
            let ahead = if walks { round * WALK.down / 2.0 } else { 0.0 };
            let goal = [home[0] + self.way[0] * ahead, home[1] + self.way[1] * ahead, 0.0];
            let (go, step) = if walks {
                let after = ((pair + side) % 2) as f64 / 2.0 + LATER * (1 - pair) as f64;
                (WALK.turn(self.gone, after) == Turn::Step || off > WALK.most, (WALK.high, (round * (1.0 - WALK.down)).clamp(0.16, 0.46)))
            } else {
                // standing it shifts one only while the others stand
                let held = (0..LEGS).all(|k| k == n || stood[k]);
                (held && off > 0.10 || off > WALK.most, (WALK.high * 0.5, WALK.secs))
            };
            if self.feet[n].step(goal, self.at, step, go, dt) && walks {
                self.landed.push(((goal[0] - self.at[0]) * SIZE, (goal[1] - self.at[1]) * SP * SIZE));
                // every step is felt, up to the mouths of its mortars
                self.sink.v += 1.5;
                self.jolt.v += 0.45;
                self.rattle(0.75, 0.9 * SIDES[side]);
            }
        }
        for n in 0..LEGS {
            let ankle = self.reaches(n);
            if inside {
                // all of it goes as one
                self.ankles[n] = still(ankle);
                continue;
            }
            let air = if n < 2 { self.h(REACH).clamp(0.0, 1.0) } else { 0.0 };
            let k = mix(74.0, if self.what == What::Stomp { 70.0 } else { 40.0 }, air);
            self.ankles[n].step(ankle, k, 0.88, [0.0; 3], dt);
        }
    }

    // ------------------------------------------------------------ drawing

    /// Its bones as they lie, round the spot it is over.
    fn bones(&self) -> [Bone; BONES] {
        let here = |p: V3| sub(p, self.at);
        let mut out = [NONE; BONES];
        out[BODY] = bone(|p| here(self.place(p)));
        for k in 0..2 {
            out[NECK + k] = bone(|p| here(self.on_neck(k, p)));
            out[TAIL + k] = bone(|p| here(self.on_tail(k, p)));
        }
        out[HEAD] = bone(|p| here(self.on_head(p)));
        out[JAW] = bone(|p| here(self.on_jaw(p)));
        for i in 0..MORTARS.len() {
            if !(self.broken && i == LOST) {
                out[CANNON + i] = bone(|p| here(self.on_cannon(i, p)));
            }
        }
        if let Some(f) = &self.flying {
            out[CANNON + LOST] = f.bone(mul(self.at, -1.0));
        }
        for i in 0..PLATES {
            out[PLATE + i] = bone(|p| here(self.on_plate(i, p)));
        }
        for n in 0..LEGS {
            out[LEG_BONES + 3 * n..][..3].copy_from_slice(&self.leg_bones(n));
        }
        out
    }

    /// How brightly its lava burns now: it goes cold in the end.
    fn power(&self) -> f64 {
        self.h(GLOW).max(0.0) * (0.95 + 0.05 * (self.t * 3.1).sin())
    }

    fn lava(&self) -> [Rgb; 3] {
        let (hot, power) = (self.rage.x.clamp(0.0, 1.0), self.power());
        [0, 1, 2].map(|k| {
            let c = LAVA[k].mix(HOT[k], hot);
            Rgb(c.0 * power, c.1 * power, c.2 * power)
        })
    }

    /// What its lava throws on the floor under it.
    fn draw_glow(&self, c: &Ctx, power: f64) {
        let much = 0.46 * power.min(1.4) * (1.0 - self.high / 3.0).clamp(0.0, 1.0);
        if much < 0.01 {
            return;
        }
        let (x, y) = flat(sub(self.place([0.0, 0.0, 0.5]), self.at));
        let y = y + 0.38;
        let Ok(light) = c.create_radial_gradient(0.0, 0.0, 0.2, 0.0, 0.0, 1.7) else { return };
        for (at, a) in [(0.0, much), (0.6, much * 0.5), (1.0, 0.0)] {
            let _ = light.add_color_stop(at, &LAVA[1].css(a));
        }
        c.save();
        // its light stays on the board; a picture of it is of none
        if self.at[0] > 0.0 {
            c.begin_path();
            c.rect(-self.at[0], -self.at[1] * SP, W as f64 / SIZE, H as f64 / SIZE);
            c.clip();
        }
        let _ = c.translate(x, y.min(0.15));
        let _ = c.scale(1.0, SP);
        c.set_fill_style_canvas_gradient(&light);
        c.fill_rect(-1.7, -1.7, 3.4, 3.4);
        c.restore();
    }

    /// The lava it throws round itself as it spins: what is behind it, or in front.
    fn draw_streaks(&self, c: &Ctx, front: bool) {
        let much = self.whirl.x.clamp(0.0, 1.0);
        if much < 0.05 {
            return;
        }
        let (x, y) = flat(sub(self.place([0.0, 0.0, 0.42]), self.at));
        c.save();
        c.set_line_cap("round");
        for (wide, color, long) in [(0.20, "rgba(255,70,10,0.75)", 1.50), (0.11, "#ffa51f", 1.25), (0.04, "#fff0a8", 0.90)] {
            c.begin_path();
            for n in 0..3 {
                let (from, r) = (self.body.x + self.spin + f64::from(n) * TAU / 3.0, 1.26 + 0.05 * f64::from(n));
                let mut on = false;
                for k in 0..=14 {
                    let (s, co) = (from - long * much * f64::from(k) / 14.0).sin_cos();
                    let here = (s >= 0.0) == front;
                    let (px, py) = (x + co * r, y + s * r * SP);
                    if here && on {
                        c.line_to(px, py);
                    } else if here {
                        c.move_to(px, py);
                    }
                    on = here;
                }
            }
            c.set_line_width(wide * much);
            c.set_stroke_style_str(color);
            c.stroke();
        }
        c.restore();
    }

    /// The balls of lava on their way up, the fire at the mouths they came out of, and the
    /// smoke after them.
    fn draw_shots(&self, c: &Ctx) {
        let spot = |p: V3| flat(sub(p, self.at));
        let disc = |(x, y): (f64, f64), r: f64| {
            c.move_to(x + r, y);
            let _ = c.arc(x, y, r, 0.0, TAU);
        };
        for s in &self.shots {
            let k = s.t / SHOT;
            // smoke, which stays
            c.begin_path();
            for n in 0..4 {
                let n = f64::from(n);
                let up = add(s.from, mul(s.way, 0.15 + (0.35 + 0.28 * n) * k.sqrt()));
                let (x, y) = spot(up);
                disc((x + 0.10 * (n * 2.3).sin(), y), (0.10 + 0.13 * k) * (1.0 - k).sqrt() * (1.0 - 0.12 * n));
            }
            c.set_fill_style_str("rgba(70,56,54,0.72)");
            c.fill();
            // the flash
            let lit = 1.0 - s.t / 0.15;
            if lit > 0.0 {
                let mouth = spot(add(s.from, mul(s.way, 0.06)));
                for (r, color) in [(0.52, "rgba(255,90,16,0.85)"), (0.36, "#ffb02a"), (0.20, "#fff3b8")] {
                    c.begin_path();
                    disc(mouth, r * lit.sqrt());
                    c.set_fill_style_str(color);
                    c.fill();
                }
            }
            let (ball, tail) = (spot(add(s.from, mul(s.way, FAST * s.t))), spot(add(s.from, mul(s.way, (FAST * s.t - 1.3).max(0.0)))));
            c.set_line_cap("round");
            for (wide, color) in [(0.30, "rgba(255,80,14,0.55)"), (0.15, "rgba(255,190,60,0.8)")] {
                c.begin_path();
                c.move_to(tail.0, tail.1);
                c.line_to(ball.0, ball.1);
                c.set_line_width(wide);
                c.set_stroke_style_str(color);
                c.stroke();
            }
            for (r, color) in [(0.29, "#2b100c"), (0.24, "#ff5a10"), (0.16, "#ffb52e"), (0.08, "#fff3b8")] {
                c.begin_path();
                disc(ball, r);
                c.set_fill_style_str(color);
                c.fill();
            }
        }
        c.set_line_cap("butt");
    }

    /// The hole the mortar left smokes, and spits.
    fn draw_wound(&self, c: &Ctx, power: f64) {
        if !self.broken || power < 0.2 || self.whirl.x > 0.3 {
            return;
        }
        let m = &MORTARS[LOST];
        let (x, y) = flat(sub(self.place(add(m.at, mul(m.way, 0.10))), self.at));
        for (r, color, dark) in [(0.085, "rgba(72,58,56,0.55)", true), (0.030, "#ffb02a", false)] {
            c.begin_path();
            for n in 0..3 {
                let k = (self.t * if dark { 0.55 } else { 1.25 } + f64::from(n) / 3.0).fract();
                let aside = (f64::from(n) * 2.4 + if dark { 0.0 } else { self.t.floor() }).sin();
                let (px, py) = if dark {
                    (x + 0.07 * aside + 0.10 * k, y - 0.72 * k)
                } else {
                    (x + 0.26 * aside * k, y - 1.5 * k * (1.0 - k))
                };
                let r = r * if dark { (0.5 + k) * (1.0 - k).sqrt() } else { 1.0 - k };
                c.move_to(px + r, py);
                let _ = c.arc(px, py, r, 0.0, TAU);
            }
            c.set_fill_style_str(color);
            c.fill();
        }
    }

    /// The parts it is drawn from where there is no model, each a tube in space.
    fn parts(&self) -> Vec<Part> {
        const ROCK: Skin = Skin::plain([rgb(0x1a1a1f), rgb(0x2f2f37), rgb(0x565660)]);
        const IRON: Skin = Skin::plain([rgb(0x16161a), rgb(0x28282e), rgb(0x4a4a53)]);
        const HIDE: Skin = Skin::plain([rgb(0x3a3022), rgb(0x655740), rgb(0x8a7a5c)]);
        const STEEL: Skin = Skin::plain([rgb(0x4b505c), rgb(0x8a909e), rgb(0xc6ccd8)]);
        let hot = self.lava();
        let light = |c: Rgb| {
            let c = c.mix(IRON.root[0], 1.0 - self.power().min(1.0));
            Skin::plain([c, c, c])
        };
        let here = |p: V3| sub(p, self.at);
        // standing rings, one over another
        let pile = |of: &dyn Fn(V3) -> V3, rings: &[(f64, f64, f64)]| {
            let ring = |&(z, l, w): &(f64, f64, f64)| {
                let m = here(of([0.0, 0.0, z]));
                Ring { at: m, a: sub(here(of([l, 0.0, z])), m), b: sub(here(of([0.0, w, z])), m) }
            };
            Loft::new(&rings.iter().map(ring).collect::<Vec<_>>())
        };
        let tube = |of: &dyn Fn(V3) -> V3, rings: &[(f64, f64, f64, f64)]| {
            let ring = |&(f, z, w, h): &(f64, f64, f64, f64)| {
                let m = here(of([f, 0.0, z]));
                Ring { at: m, a: sub(here(of([f, w, z])), m), b: sub(here(of([f, 0.0, z + h])), m) }
            };
            Loft::new(&rings.iter().map(ring).collect::<Vec<_>>())
        };
        let ball = |p: V3, r: f64| Loft::small(&[(-1.0, 0.05), (-0.7, 0.7), (0.0, 1.0), (0.7, 0.7), (1.0, 0.05)].map(|(z, k)| Ring { at: add(p, [0.0, 0.0, z * r]), a: [k * r, 0.0, 0.0], b: [0.0, k * r, 0.0] }));
        let body = |p: V3| self.place(p);
        let mut out = vec![
            Part::new(pile(&body, &[(0.20, 0.62, 0.56), (0.30, 0.90, 0.80), (0.50, 0.95, 0.86)]), HIDE),
            Part::new(pile(&body, &[(0.48, 1.05, 0.95), (0.58, 1.165, 1.05), (0.68, 1.15, 1.03), (0.74, 1.02, 0.92)]), IRON).lifted(0.05),
            Part::new(pile(&body, &[(0.70, 1.00, 0.90), (0.95, 0.90, 0.80), (0.98, 0.88, 0.78)]), light(hot[1])).lifted(0.08),
            Part::new(pile(&body, &[(0.80, 0.96, 0.87), (1.00, 0.86, 0.77), (1.20, 0.62, 0.55), (1.34, 0.25, 0.22), (1.36, 0.02, 0.02)]), ROCK).lifted(0.10),
            Part::new(tube(&|p| self.on_tail(0, p), &[(-0.72, 0.44, 0.17, 0.16), (-1.05, 0.36, 0.11, 0.11), (-1.36, 0.28, 0.02, 0.02)]), HIDE),
        ];
        if self.tuck() < 0.6 {
            out.push(Part::new(Loft::limb(&[(here(self.place([0.55, 0.0, 0.47])), 0.27), (here(self.on_neck(0, [0.84, 0.0, 0.57])), 0.25), (here(self.on_head([1.06, 0.0, 0.72])), 0.20)], 1.0), HIDE));
            out.push(Part::new(tube(&|p| self.on_jaw(p), &[(0.98, 0.50, 0.20, 0.07), (1.25, 0.50, 0.22, 0.07), (1.60, 0.50, 0.03, 0.03)]), IRON).lifted(0.05));
            out.push(Part::new(tube(&|p| self.on_head(p), &[(0.95, 0.74, 0.20, 0.14), (1.10, 0.79, 0.31, 0.21), (1.40, 0.73, 0.24, 0.15)]), ROCK).lifted(0.10));
            out.push(Part::new(tube(&|p| self.on_head(p), &[(1.38, 0.73, 0.25, 0.15), (1.58, 0.66, 0.13, 0.09), (1.72, 0.50, 0.01, 0.02)]), STEEL).lifted(0.14));
            for side in SIDES {
                let eye = ball(here(self.on_head([1.34, side * 0.18, 0.89])), 0.07);
                out.push(Part::new(eye, light(rgb(0xffd21a).mix(RAGE, self.rage.x))).lifted(0.2));
                let horn = |f: f64, s: f64, z: f64| here(self.on_head([f, side * s, z]));
                out.push(Part::new(Loft::limb(&[(horn(1.30, 0.20, 0.97), 0.05), (horn(1.07, 0.36, 1.05), 0.055), (horn(0.80, 0.43, 1.20), 0.006)], 1.0), ROCK).lifted(0.16));
            }
            for n in 0..LEGS {
                let l = self.stands(n);
                let sole = [l.ankle[0], l.ankle[1], l.ankle[2] - 0.09];
                out.push(Part::new(Loft::limb(&[(l.hip, 0.20), (l.knee, 0.17)], 1.0), HIDE));
                out.push(Part::new(ball(sole, 0.19), HIDE));
                out.push(Part::new(Loft::limb(&[(l.knee, 0.17), (mix3(l.knee, l.ankle, 0.5), 0.20), (l.ankle, 0.20)], 1.0), ROCK).lifted(0.04));
            }
        }
        for (i, m) in MORTARS.iter().enumerate().filter(|(i, _)| !(self.broken && *i == LOST)) {
            let on = |k: f64| here(self.on_cannon(i, add(m.at, mul(m.way, k * m.size))));
            out.push(Part::new(Loft::limb(&[(on(0.0), 0.16 * m.size), (on(0.3), 0.15 * m.size), (on(0.34), 0.19 * m.size), (on(BARREL), 0.18 * m.size)], 1.0), IRON).lifted(0.20));
            out.push(Part::new(ball(on(BARREL - 0.02), 0.12 * m.size), light(hot[2])).lifted(0.24));
        }
        out
    }
}

impl Body for Fortress {
    fn step(&mut self, dt: f64, d: &Drive) {
        if dt <= 0.0 {
            return;
        }
        let at = on_board(d, SIZE);
        // put elsewhere all at once: all of it is there
        let by = sub(at, self.at);
        if len(by) > 1.5 {
            self.at = at;
            for f in &mut self.feet {
                f.set(add(f.at, by));
            }
            for p in &mut self.ankles {
                p.p = add(p.p, by);
            }
        }
        self.landed.clear();
        self.feel(d);
        self.k = d.beat.k;
        let n = (dt / STEP).ceil().max(1.0);
        let from = self.at;
        for i in 0..n as u32 {
            self.at = mix3(from, at, (i + 1) as f64 / n);
            self.sub(dt / n, d);
        }
    }

    fn draw(&self, c: &Ctx, white: f64) {
        let _ = c.scale(SIZE, SIZE);
        let power = self.power();
        // dead it goes up in smoke
        let left = if self.what == What::Dying { 1.0 - smooth((self.k - 0.88) / 0.12) } else { 1.0 };
        c.set_global_alpha(left);
        self.draw_glow(c, power);
        self.draw_streaks(c, false);
        let lids = if self.blink < 0.0 || self.what == What::Dazed || power < 0.15 { 0.16 } else { 1.2 };
        let light = Light { veins: self.lava(), fury: RAGE, floor: FLOOR, glow: power.min(1.0), rage: self.rage.x.clamp(0.0, 1.0), lids, line: 0.022, time: self.t };
        if !mesh::draw(c, Boss::Turtle, &self.bones(), &light, &[(0, white)]) {
            solid::draw(c, self.parts(), &Look { ink: INK, line: 0.036, glow: power.min(1.0), white });
        }
        self.draw_streaks(c, true);
        self.draw_wound(c, power);
        self.draw_shots(c);
        c.set_global_alpha(1.0);
    }

    fn cast(&self) -> Vec<Vec<((f64, f64), f64)>> {
        let here = |p: V3| sub(p, self.at);
        // the higher it is the smaller
        let k = 1.0 - 0.6 * (self.high / 11.0).clamp(0.0, 1.0);
        // reared up, what is high over its hind feet falls nearer to them: a shadow ahead of them
        // would have it in the air
        let back = [0, 1].map(|s| self.stands(2 + s).ankle);
        let feet = [(back[0][0] + back[1][0]) / 2.0, (back[0][1] + back[1][1]) / 2.0];
        let spot = |(p, r): (V3, f64)| {
            let near = self.h(REACH).clamp(0.0, 1.0) * ((p[2] - 0.3) / 1.2).clamp(0.0, 0.8);
            ((mix(p[0], feet[0], near) * SIZE * k, mix(p[1], feet[1], near) * SP * SIZE * k), r * SIZE * k)
        };
        let out = 1.0 - self.tuck();
        // round its middle, for it to be as short as the shell looks when that stands up
        let shell = (0..=10).map(|i| (f64::from(i) * TAU / 10.0).sin_cos()).map(|(s, f)| (here(self.place([f * 0.62, s * 0.54, 0.5])), 0.46)).collect();
        let middle = vec![(here(self.place([0.0, -0.4, 0.5])), 0.45), (here(self.place([0.0, 0.4, 0.5])), 0.45)];
        let head = vec![(here(self.on_neck(0, [0.90, 0.0, 0.58])), 0.24 * out), (here(self.on_head([1.20, 0.0, 0.7])), 0.30 * out), (here(self.on_head([1.55, 0.0, 0.6])), 0.13 * out)];
        let tail = vec![(here(self.on_tail(0, [-1.00, 0.0, 0.4])), 0.13 * out), (here(self.on_tail(1, [-1.34, 0.0, 0.3])), 0.04 * out)];
        let legs = (0..LEGS).map(|n| {
            let l = self.stands(n);
            vec![(l.hip, 0.20 * out), (l.ankle, 0.23 * out)]
        });
        let lost = self.flying.iter().filter(|f| f.lies()).map(|f| (here(f.at()), 0.22)).collect();
        [shell, middle, head, tail, lost].into_iter().chain(legs).map(|line| line.into_iter().map(spot).collect()).collect()
    }

    fn landed(&self) -> &[(f64, f64)] {
        &self.landed
    }

    fn deep(&self) -> f64 {
        -self.high
    }

    fn head(&self) -> V3 {
        mul(sub(self.on_head([1.22, 0.0, 0.98]), self.at), SIZE)
    }

    #[cfg(test)]
    fn points(&self) -> Vec<(&'static str, V3)> {
        let at = |p: V3| mul(sub(p, self.at), SIZE);
        let mut out = vec![
            ("beak", at(self.on_head([1.74, 0.0, 0.42]))),
            ("chin", at(self.on_jaw([1.60, 0.0, 0.50]))),
            ("horn", at(self.on_head([0.80, 0.43, 1.20]))),
            ("tail", at(self.on_tail(1, [-1.38, 0.0, 0.27]))),
        ];
        out.extend([0.0, 1.0, 2.0, 3.0].map(|k: f64| ("rim", at(self.place([1.165 * (k * PI / 2.0).cos(), 1.05 * (k * PI / 2.0).sin(), 0.6])))));
        out.extend((0..MORTARS.len()).filter(|&i| i != LOST).map(|i| ("muzzle", at(self.muzzle(i)))));
        out.extend((0..PLATES).map(|i| ("plate", at(self.on_plate(i, [0.0, 0.0, 1.30])))));
        for n in 0..LEGS {
            let l = self.stands(n);
            let names = if n < 2 { ["hip", "knee", "paw"] } else { ["hip", "knee", "foot"] };
            let sole = [l.ankle[0], l.ankle[1], l.ankle[2] - ANKLE * self.small()];
            out.extend(names.into_iter().zip([l.hip, l.knee, sole]).map(|(name, p)| (name, mul(p, SIZE))));
            // and how each part of it is turned
            for b in &self.bones()[LEG_BONES + 3 * n..][..3] {
                out.push(("front of a leg", mul([b[0][0] * 0.3, b[1][0] * 0.3, b[2][0] * 0.3], SIZE)));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bosses::stiff::{FLIES, LIES, SINKS};

    const WAYS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    fn beat(what: What) -> Beat {
        Beat { what, k: 0.5, left: 0.5 }
    }

    fn standing(dir: Dir) -> (Fortress, Drive) {
        let d = Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir, beat: beat(What::Roam), angry: false, hit: false, look: None };
        let mut s = Fortress::new(&d);
        (0..120).for_each(|_| s.step(1.0 / 60.0, &d));
        (s, d)
    }

    /// Every vertex of its model is on a bone it has; standing it is as it was modelled, and no
    /// part of it is under the floor.
    #[test]
    fn its_model_is_on_its_bones() {
        let m = crate::mesh::tests::model("fortress");
        for dir in WAYS {
            let (mut s, _) = standing(dir);
            s.t = 0.0;
            s.tail.x = s.body.x;
            let bones = s.bones();
            for k in 0..m.len() {
                assert!(m.held(k, 0..LEG_BONES + 3 * LEGS), "vertex {k}");
                let (p, was) = (m.moved(k, &bones), m.modelled(k));
                let (x, y) = round(bearing(dir), was[0], was[1]);
                // its jaw is a little open
                assert!(len(sub(p, [x, y, was[2]])) < 0.07, "{dir:?}: vertex {k} is at {p:?}, and was made at {was:?}");
                assert!(p[2] > -0.06, "{dir:?}: vertex {k} is under the floor at {p:?}");
            }
        }
    }

    /// Its mortars stand where the model has them: the mouth of each is the furthest along it.
    #[test]
    fn its_mortars_are_where_they_were_made() {
        let m = crate::mesh::tests::model("fortress");
        for (i, c) in MORTARS.iter().enumerate() {
            let own = (0..m.len()).filter(|&k| m.held(k, CANNON + i..CANNON + i + 1)).map(|k| sub(m.modelled(k), c.at));
            let (mut top, mut wide) = (0.0f64, 0.0f64);
            for p in own {
                let up = crate::rig::dot(p, c.way);
                top = top.max(up);
                wide = wide.max(len(sub(p, mul(c.way, up))));
            }
            assert!((top / c.size - BARREL).abs() < 0.03 && (wide / c.size - 0.20).abs() < 0.01, "mortar {i}: {top:.3} long, {wide:.3} wide");
        }
    }

    /// As it gets angry one mortar breaks off, once: it flies without a jump, comes to lie on
    /// its side and is gone; the shell stays cracked; and a boss of a new round is whole.
    #[test]
    fn a_mortar_breaks_off_as_it_gets_angry() {
        for dir in WAYS {
            let (mut s, mut d) = standing(dir);
            let m = &MORTARS[LOST];
            let on = |s: &Fortress, far: f64| mesh::put(&s.bones()[CANNON + LOST], add(m.at, mul(m.way, far)));
            let (whole, mut last) = (s.crack(), on(&s, MIDDLE));
            (d.angry, d.hit) = (true, true);
            let (mut frames, mut struck, mut highest) = (0, 0, 0.0f64);
            loop {
                s.step(1.0 / 60.0, &d);
                d.hit = false;
                let Some(f) = &s.flying else { break };
                if f.t > FLIES + 0.3 && f.lies() {
                    let way = sub(on(&s, 0.4), on(&s, 0.0));
                    assert!(way[2].abs() < 0.1, "{dir:?}: it does not lie, {way:?}");
                }
                let now = on(&s, MIDDLE);
                assert!(len(sub(now, last)) < 0.35, "{dir:?}, frame {frames}: it leaps {:.2}", len(sub(now, last)));
                (last, highest, frames, struck) = (now, highest.max(now[2]), frames + 1, struck + s.landed.len());
            }
            let secs = f64::from(frames) / 60.0;
            assert!((secs - FLIES - LIES - SINKS).abs() < 0.1 && struck == 1 && highest > 2.0, "{dir:?}: {secs:.2} s, struck {struck} times, {highest:.2} high");
            assert!(last[2] < -0.4 && s.bones()[CANNON + LOST] == NONE, "{dir:?}: it is gone from {:.2} up", last[2]);
            assert!(s.crack() > whole + 0.08, "its shell has not cracked: {:.2}", s.crack());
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

    /// Its mortars fire one after another on the ticks their sound is made, each thrown back;
    /// when one is off, the others fire for it.
    #[test]
    fn its_mortars_fire_in_turn() {
        for angry in [false, true] {
            let (_, mut d) = standing(Dir::Down);
            d.angry = angry;
            let mut s = Fortress::new(&d);
            let mut at = Vec::new();
            for left in (0..48u16).rev() {
                d.beat = super::super::beat(bb_sim::Act::Erupt(left + 1));
                let (was, kicks) = (s.fired, s.kicks.map(|k| k.v));
                s.step(1.0 / 60.0, &d);
                if s.fired > was {
                    let i = (0..3).max_by(|&a, &b| (s.kicks[a].v - kicks[a]).total_cmp(&(s.kicks[b].v - kicks[b]))).unwrap();
                    assert!(s.shots.last().unwrap().way[2] > 0.9, "it aims up");
                    at.push((left + 1, i));
                }
            }
            let of = if angry { [0, 2, 0] } else { [0, 2, 1] };
            assert_eq!(at, SHOT_TICKS.into_iter().zip(of).collect::<Vec<_>>());
            d.beat = beat(What::Roam);
            (0..60).for_each(|_| s.step(1.0 / 60.0, &d));
            assert!(s.shots.is_empty() && s.fired == 0);
        }
    }

    /// It falls into the round shut in its shell, and its legs come out of it there.
    #[test]
    fn it_falls_in_its_shell() {
        let land = |left: f64| Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir: Dir::Down, beat: Beat { what: What::Land, k: 1.0 - left, left }, angry: false, hit: false, look: None };
        let mut s = Fortress::new(&land(1.0));
        assert!(s.high > 8.0 && s.tuck() > 0.99);
        for t in (1..60).rev() {
            s.step(1.0 / 60.0, &land(f64::from(t) / 60.0));
            assert!(s.tuck() > 0.99, "{t} ticks before it lands it is open");
        }
        let on = Drive { beat: beat(What::Roam), ..land(0.0) };
        s.step(1.0 / 60.0, &on);
        assert!(s.high == 0.0 && s.landed.len() == 8);
        (0..90).for_each(|_| s.step(1.0 / 60.0, &on));
        assert!(s.tuck() < 0.02 && s.spin == 0.0 && (0..LEGS).all(|n| (s.stands(n).ankle[2] - ANKLE).abs() < 0.01));
    }

    /// Dead it lies on its belly with its legs out, and its lava has gone cold.
    #[test]
    fn its_lava_goes_cold() {
        let (mut s, mut d) = standing(Dir::Left);
        let apart = |s: &Fortress| len(sub(s.stands(2).ankle, s.stands(3).ankle));
        let was = apart(&s);
        d.beat = Beat { what: What::Dying, k: 0.9, left: 0.2 };
        (0..120).for_each(|_| s.step(1.0 / 60.0, &d));
        let belly = sub(s.place([0.0, 0.0, 0.20]), s.at)[2];
        assert!(s.power() < 0.05 && belly.abs() < 0.06 && apart(&s) > was * 1.15, "power {:.2}, belly {belly:.2} up, hind feet {:.2} apart from {was:.2}", s.power(), apart(&s));
    }
}
