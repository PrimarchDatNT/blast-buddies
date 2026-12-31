//! What bodies in motion are made of, whoever they belong to: numbers and points on
//! springs, ropes that trail, feet that stand still while the body goes on, and
//! limbs that reach them. Mun (`mun`) and the bosses (`bosses`) are built of these.

use std::f64::consts::{PI, TAU};

pub type V3 = [f64; 3];

/// Seconds of motion worked out at a time: small, or the springs would burst.
pub const STEP: f64 = 1.0 / 240.0;

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `a` as an angle in -π..π.
pub fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// A number that follows `to`: `w` is how fast, `z` how little it swings past.
#[derive(Clone, Copy)]
pub struct Spring {
    pub x: f64,
    pub v: f64,
    pub to: f64,
    pub w: f64,
    pub z: f64,
}

impl Spring {
    pub fn new(x: f64, w: f64, z: f64) -> Spring {
        Spring { x, v: 0.0, to: x, w, z }
    }

    pub fn step(&mut self, dt: f64) {
        self.v += (self.w * self.w * (self.to - self.x) - 2.0 * self.z * self.w * self.v) * dt;
        self.x += self.v * dt;
    }

    /// Puts it at `x`, at rest.
    pub fn set(&mut self, x: f64) {
        (self.x, self.to, self.v) = (x, x, 0.0);
    }
}

/// A way for a body to hold itself, as numbers: `base` with some of them changed.
pub const fn but<const H: usize, const N: usize>(base: [f64; H], changes: [(usize, f64); N]) -> [f64; H] {
    let mut h = base;
    let mut i = 0;
    while i < N {
        h[changes[i].0] = changes[i].1;
        i += 1;
    }
    h
}

/// A point on a spring in space: the tips of the ears, the tail.
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub p: [f64; 3],
    pub v: [f64; 3],
}

impl Point {
    /// Follows `to` like a `Spring`; `drag` pulls it back.
    pub fn step(&mut self, to: [f64; 3], w: f64, z: f64, drag: [f64; 3], dt: f64) {
        for k in 0..3 {
            self.v[k] += (w * w * (to[k] - self.p[k]) - 2.0 * z * w * self.v[k] - drag[k]) * dt;
            self.p[k] += self.v[k] * dt;
        }
    }
}

/// A number 0..1 that is the same for the same `x`.
pub fn dice(x: f64) -> f64 {
    ((x * 91.7).sin() * 4375.5).rem_euclid(1.0)
}

// ---------------------------------------------------------------- vectors

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` made one long; nothing in particular when it is nowhere.
pub fn unit(a: V3) -> V3 {
    mul(a, 1.0 / len(a).max(1e-9))
}

pub fn mix3(a: V3, b: V3, t: f64) -> V3 {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}

// ---------------------------------------------------------------- ropes and limbs

/// Keeps a rope of points in one piece: none further than `longest` from the one before
/// it, and none lower than `low`.
pub fn leash(rope: &mut [Point], longest: f64, low: f64) {
    for i in 1..rope.len() {
        let base = rope[i - 1].p;
        let q = &mut rope[i];
        let d = sub(q.p, base);
        let far = len(d);
        if far > longest {
            q.p = add(base, mul(d, longest / far));
        }
        q.p[2] = q.p[2].max(low);
    }
}

/// Where the joint of a limb of two bones, `a` and `b` long, from `root` to `end` is: bent
/// towards `out`. The limb stretches when `end` is out of its reach.
pub fn joint(root: V3, end: V3, a: f64, b: f64, out: V3) -> V3 {
    let d = sub(end, root);
    let far = len(d).max(1e-6);
    let along = mul(d, 1.0 / far);
    // how far along the straight line the joint is, and how far off it
    let on = if far >= a + b { far * a / (a + b) } else { ((far * far + a * a - b * b) / (2.0 * far)).clamp(-a, a) };
    let off = (a * a - on * on).max(0.0).sqrt() * if far >= a + b { 0.0 } else { 1.0 };
    let side = unit(sub(out, mul(along, dot(out, along))));
    add(root, add(mul(along, on), mul(side, off)))
}

// ---------------------------------------------------------------- feet

/// How a kind of body walks: how far a foot may be left behind before it steps (and how
/// far before it does so whatever the others do), how long a step takes, how high it goes
/// and how far ahead it reaches, in seconds of the way.
#[derive(Clone, Copy)]
pub struct Gait {
    pub slack: f64,
    pub most: f64,
    pub secs: f64,
    pub high: f64,
    pub ahead: f64,
}

/// A foot that stands still on the board until the body has gone on too far, then steps
/// to where it belongs.
#[derive(Clone, Copy)]
pub struct Foot {
    /// Where it is on the board.
    pub at: V3,
    from: V3,
    /// How far (0..1) it is through a step, 1 when it stands.
    k: f64,
}

impl Foot {
    pub fn new(at: V3) -> Foot {
        Foot { at, from: at, k: 1.0 }
    }

    pub fn stands(&self) -> bool {
        self.k >= 1.0
    }

    /// Puts it down at `at`.
    pub fn set(&mut self, at: V3) {
        *self = Foot::new(at);
    }

    /// Moves it on by `dt`: it belongs at `home`, which moves at `v`; `may` it start a
    /// step now?
    pub fn step(&mut self, home: V3, v: (f64, f64), g: &Gait, may: bool, dt: f64) {
        let goal = [home[0] + v.0 * g.ahead, home[1] + v.1 * g.ahead, 0.0];
        if self.stands() {
            let off = (self.at[0] - home[0]).hypot(self.at[1] - home[1]);
            if off < g.slack || !may && off < g.most {
                return;
            }
            (self.from, self.k) = (self.at, 0.0);
        }
        self.k = (self.k + dt / g.secs).min(1.0);
        self.at = mix3(self.from, goal, smooth(self.k));
        self.at[2] = g.high * (PI * self.k).sin();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: Gait = Gait { slack: 0.2, most: 0.5, secs: 0.16, high: 0.2, ahead: 0.17 };

    /// A foot that stands does not slide, one that steps goes up and comes down, and none
    /// is left further behind than it may be.
    #[test]
    fn a_foot_stands_or_steps() {
        let (mut home, mut foot, dt) = ([0.0; 3], Foot::new([0.0; 3]), 1.0 / 240.0);
        let (mut steps, mut highest) = (0, 0.0f64);
        for n in 0..2400 {
            // it may not step half of the time
            let (was, may) = (foot, n / 120 % 2 == 0);
            home[0] += 2.0 * dt;
            foot.step(home, (2.0, 0.0), &G, may, dt);
            highest = highest.max(foot.at[2]);
            if was.stands() && foot.stands() {
                assert_eq!(was.at, foot.at, "it slides");
            }
            steps += u32::from(was.stands() && !foot.stands());
            assert!((foot.at[0] - home[0]).abs() < 0.75, "{:.2} away", foot.at[0] - home[0]);
        }
        assert!((20..60).contains(&steps) && (0.19..0.21).contains(&highest), "{steps} steps, {highest:.2} high");
    }

    /// The joint of a limb is as far from both ends as its bones are long, on the side
    /// it is to bend to, and on the line between them when they are too far apart.
    #[test]
    fn a_limb_bends_the_right_way() {
        let (root, end) = ([0.0, 0.0, 1.0], [0.6, 0.2, 0.2]);
        let j = joint(root, end, 0.7, 0.6, [0.0, 0.0, 1.0]);
        assert!((len(sub(j, root)) - 0.7).abs() < 1e-9 && (len(sub(j, end)) - 0.6).abs() < 1e-9);
        assert!(j[2] > mix3(root, end, 0.5)[2], "up");
        let j = joint(root, [3.0, 0.0, 1.0], 0.7, 0.7, [0.0, 0.0, 1.0]);
        assert!(len(sub(j, [1.5, 0.0, 1.0])) < 1e-6, "straight: {j:?}");
    }

    /// A rope pulled away stays in one piece and off the ground.
    #[test]
    fn a_leash_holds() {
        let mut rope = [Point::default(); 5];
        rope[4].p = [9.0, 0.0, -3.0];
        leash(&mut rope, 0.3, 0.1);
        assert!(rope.windows(2).skip(1).all(|w| len(sub(w[1].p, w[0].p)) < 0.45 && w[1].p[2] >= 0.1), "{:?}", rope.map(|q| q.p));
    }
}
