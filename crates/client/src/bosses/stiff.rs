//! What the bosses that are all of stiff parts share: bones read off where their points go,
//! and a part that breaks off one, flies, lies on the floor and is gone.

use std::f64::consts::TAU;

use bb_sim::{H, W};

use super::{Drive, round};
use crate::mesh::{self, Bone, Frame};
use crate::rig::{V3, add, cross, dot, mix, mix3, mul, smooth, sub};
use crate::solid::SP;

/// For how long what broke off flies, lies there and sinks, in seconds.
pub const FLIES: f64 = 0.75;
pub const LIES: f64 = 2.0;
pub const SINKS: f64 = 0.6;

/// Where on the board a boss is whose own length is `size` cells, as its feet see it.
pub fn on_board(d: &Drive, size: f64) -> V3 {
    [d.at.0 / size, d.at.1 / SP / size, 0.0]
}

/// `p` of the model turned about `at` (forward, up): its front up by `up` and round by `yaw`.
pub fn joined(p: V3, at: (f64, f64), up: f64, yaw: f64) -> V3 {
    let ((n, c), f, z) = (up.sin_cos(), p[0] - at.0, p[2] - at.1);
    let (f, s) = round(yaw, f * c - z * n, p[1]);
    let z = (p[0] - at.0) * n + z * c;
    [at.0 + f, s, at.1 + z]
}

/// `v` turned by `angle` about `axis`, which is one long.
pub fn spun(v: V3, axis: V3, angle: f64) -> V3 {
    let (n, c) = angle.sin_cos();
    add(add(mul(v, c), mul(cross(axis, v), n)), mul(axis, dot(axis, v) * (1.0 - c)))
}

/// What a bone does that takes the model where `of` takes its points.
pub fn bone(of: impl Fn(V3) -> V3) -> Bone {
    let o = of([0.0; 3]);
    let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| sub(of(e), o));
    [0, 1, 2].map(|k| [x[k], y[k], z[k], o[k]])
}

/// The bone of a part drawn along x from its joint at `at`: `x` its way and how much longer
/// it is drawn than it is, `y` across it.
pub fn along(Frame { at, axes: [x, y, z] }: Frame) -> Bone {
    [0, 1, 2].map(|k| [x[k], y[k], z[k], at[k]])
}

/// A part on its way off.
pub struct Flying {
    /// The seconds since.
    pub t: f64,
    /// Where its middle was, on the board, and where it comes to lie.
    from: V3,
    pub to: V3,
    /// What it was when it broke, as it was held then.
    was: Bone,
    /// What it turns over about, how far in all, and how much flatter it is drawn lying.
    about: V3,
    turns: f64,
    flat: f64,
}

impl Flying {
    /// Off from `from` and down `by` from there, `low` up as it lies, but not over the edge of
    /// the board of a boss whose own length is `size` cells. It turns twice over about `about`.
    pub fn new(was: Bone, from: V3, by: (f64, f64), low: f64, about: V3, size: f64) -> Flying {
        let to = [(from[0] + by.0).clamp(0.6 / size, (W as f64 - 0.6) / size), (from[1] + by.1).clamp(0.4 / SP / size, (H as f64 - 0.8) / SP / size), low];
        Flying { t: 0.0, from, to, was, about, turns: 2.0 * TAU, flat: 0.85 }
    }

    /// Turning by so much more (or less) in all, and drawn lying as thick as it is.
    pub fn round(self, more: f64) -> Flying {
        Flying { turns: self.turns + more, flat: 1.0, ..self }
    }

    /// Where its middle is on the board.
    pub fn at(&self) -> V3 {
        let k = (self.t / FLIES).min(1.0);
        let gone = ((self.t - FLIES - LIES) / SINKS).clamp(0.0, 1.0);
        // it bounces once
        let b = ((self.t - FLIES) / 0.24).clamp(0.0, 1.0);
        let [x, y, z] = mix3(self.from, self.to, k);
        [x, y, z + 1.5 * 4.0 * k * (1.0 - k) + 0.14 * 4.0 * b * (1.0 - b) - 0.7 * gone * gone]
    }

    /// On by `dt`: whether it has just come down.
    pub fn step(&mut self, dt: f64) -> bool {
        let flew = self.t < FLIES;
        self.t += dt;
        flew && self.t >= FLIES
    }

    /// It lies there to be seen, and throws a shadow.
    pub fn lies(&self) -> bool {
        self.t < FLIES + LIES
    }

    pub fn done(&self) -> bool {
        self.t > FLIES + LIES + SINKS
    }

    /// The bone that holds it, `off` from the board to where it is drawn.
    pub fn bone(&self, off: V3) -> Bone {
        let level = smooth(self.t / FLIES);
        let here = add(self.at(), off);
        let flat = |v: V3| [v[0], v[1], v[2] * mix(1.0, self.flat, level)];
        bone(|p| add(here, flat(spun(sub(mesh::put(&self.was, p), self.from), self.about, self.turns * level))))
    }
}
