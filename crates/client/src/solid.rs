//! Solid bodies drawn as cartoons: every part of one is a tube of rings in space, thick
//! or flat as they are, so it looks right from whichever side it is seen, and turning is
//! no more than turning. A part is filled in two or three flat tones by the way its
//! surface faces the light, with an ink line round it; lines and patches (seams, eyes)
//! lie on the surface and go round with it.
//!
//! Lengths are in cells of the board. Axes: x right, y towards the viewer, z up.

use web_sys::CanvasRenderingContext2d;

use crate::rig::{V3, add, cross, dot, len, mix, mix3, mul, sub, unit};

type Ctx = CanvasRenderingContext2d;

/// How far the camera looks down on bodies: sine and cosine of 40°.
pub const SP: f64 = 0.642_787_609_686_539_3;
pub const CP: f64 = 0.766_044_443_118_978;
const TO_EYE: V3 = [0.0, CP, SP];
/// Where the light comes from: over the viewer's left shoulder. One long.
const LIGHT: V3 = [-0.462, 0.422, 0.780];
/// How much a surface has to face the light for the middle and the bright tone.
const MID: f64 = 0.12;
const LIT: f64 = 0.80;

/// Where a point shows on screen, y down, from where [0, 0, 0] does.
pub fn flat(p: V3) -> (f64, f64) {
    (p[0], p[1] * SP - p[2] * CP)
}

/// How near the viewer it is.
pub fn near(p: V3) -> f64 {
    dot(p, TO_EYE)
}

// ---------------------------------------------------------------- colours

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub f64, pub f64, pub f64);

/// The colour 0xRRGGBB.
pub const fn rgb(hex: u32) -> Rgb {
    Rgb(((hex >> 16) & 255) as f64, ((hex >> 8) & 255) as f64, (hex & 255) as f64)
}

impl Rgb {
    pub fn mix(self, to: Rgb, k: f64) -> Rgb {
        Rgb(mix(self.0, to.0, k), mix(self.1, to.1, k), mix(self.2, to.2, k))
    }

    pub fn css(self, a: f64) -> String {
        format!("rgba({:.0},{:.0},{:.0},{:.3})", self.0, self.1, self.2, a)
    }
}

const WHITE: Rgb = rgb(0xffffff);

/// The tones of a part, dark to bright, at its first ring and at its last: it runs from
/// the one to the other.
#[derive(Clone, Copy)]
pub struct Skin {
    pub root: [Rgb; 3],
    pub tip: [Rgb; 3],
}

impl Skin {
    pub const fn plain(tones: [Rgb; 3]) -> Skin {
        Skin { root: tones, tip: tones }
    }
}

// ---------------------------------------------------------------- shapes

/// Points round a ring.
pub const ROUND: usize = 16;

/// An ellipse in space: its middle and its two half axes.
#[derive(Clone, Copy)]
pub struct Ring {
    pub at: V3,
    pub a: V3,
    pub b: V3,
}

/// A tube through rings, one after another.
#[derive(Clone)]
pub struct Loft {
    /// Its outline has hollows: it is drawn ring by ring, where one that bulges all over
    /// is a single outline, a tenth of the work.
    hollow: bool,
    /// Which ring of the whole tube each one is: a tube cut off at the ground has lost some,
    /// and what is on it must not slide along for that.
    rows: Vec<f64>,
    mids: Vec<V3>,
    pts: Vec<[V3; ROUND]>,
    /// The way the surface faces there.
    face: Vec<[V3; ROUND]>,
}

impl Loft {
    pub fn new(rings: &[Ring]) -> Loft {
        let pts: Vec<[V3; ROUND]> = rings
            .iter()
            .map(|r| {
                std::array::from_fn(|k| {
                    let (s, c) = (k as f64 / ROUND as f64 * std::f64::consts::TAU).sin_cos();
                    add(r.at, add(mul(r.a, c), mul(r.b, s)))
                })
            })
            .collect();
        let last = pts.len() - 1;
        let face = (0..=last)
            .map(|i| {
                let (up, down) = (i.saturating_sub(1), (i + 1).min(last));
                std::array::from_fn(|k| {
                    let along = sub(pts[down][k], pts[up][k]);
                    let round = sub(pts[i][(k + 1) % ROUND], pts[i][(k + ROUND - 1) % ROUND]);
                    let n = cross(round, along);
                    let out = sub(pts[i][k], rings[i].at);
                    // a ring drawn together to a point faces the way the tube ends
                    let n = if len(n) < 1e-7 { if i == 0 { mul(along, -1.0) } else { along } } else { n };
                    unit(if dot(n, out) < 0.0 { mul(n, -1.0) } else { n })
                })
            })
            .collect();
        Loft { hollow: false, rows: (0..=last).map(|i| i as f64).collect(), mids: rings.iter().map(|r| r.at).collect(), pts, face }
    }

    /// The same, to be drawn with the hollows it has.
    pub fn hollow(mut self) -> Loft {
        self.hollow = true;
        self
    }

    /// A round limb through points as thick as they say, `tall` times as high as wide,
    /// closed with round ends.
    pub fn limb(path: &[(V3, f64)], tall: f64) -> Loft {
        // sideways: level, or towards the viewer for a limb that stands upright
        Loft::bone(path, tall, |d| {
            let level = cross([0.0, 0.0, 1.0], d);
            if len(level) < 0.15 { unit(cross(TO_EYE, d)) } else { unit(level) }
        })
    }

    /// The same with turn 0 where `side` says for a direction: what is on it stays there
    /// however it is held.
    pub fn bone(path: &[(V3, f64)], tall: f64, side: impl Fn(V3) -> V3) -> Loft {
        let last = path.len() - 1;
        let along = |i: usize| unit(sub(path[(i + 1).min(last)].0, path[i.saturating_sub(1)].0));
        let mut rings = Vec::with_capacity(path.len() + 4);
        let ring = |at: V3, d: V3, r: f64| {
            let side = side(d);
            Ring { at, a: mul(side, r), b: mul(cross(d, side), r * tall) }
        };
        let (d0, d1) = (along(0), along(last));
        for (back, k) in [(0.97, 0.24), (0.68, 0.73)] {
            rings.push(ring(sub(path[0].0, mul(d0, path[0].1 * back)), d0, path[0].1 * k));
        }
        rings.extend((0..=last).map(|i| ring(path[i].0, along(i), path[i].1)));
        for (on, k) in [(0.68, 0.73), (0.97, 0.24)] {
            rings.push(ring(add(path[last].0, mul(d1, path[last].1 * on)), d1, path[last].1 * k));
        }
        Loft::new(&rings)
    }

    /// A ball.
    pub fn ball(at: V3, r: f64) -> Loft {
        let ring = |t: f64| {
            let (s, c) = t.sin_cos();
            Ring { at: add(at, [0.0, 0.0, -c * r]), a: [s * r, 0.0, 0.0], b: [0.0, s * r, 0.0] }
        };
        Loft::new(&std::array::from_fn::<Ring, 7, _>(|k| ring(0.12 + k as f64 / 6.0 * 2.9)))
    }

    /// Its middle.
    pub fn mid(&self) -> V3 {
        mul(self.mids.iter().fold([0.0; 3], |a, &b| add(a, b)), 1.0 / self.mids.len() as f64)
    }

    /// The point of the surface at `row` (counted in rings) and `turn` (0..1 round the ring),
    /// and the way it faces.
    pub fn on(&self, row: f64, turn: f64) -> (V3, V3) {
        let last = self.pts.len() - 1;
        let i = self.rows.partition_point(|&r| r <= row).saturating_sub(1).min(last.saturating_sub(1));
        let (from, to) = (self.rows[i], self.rows[(i + 1).min(last)]);
        let t = if to > from { ((row - from) / (to - from)).clamp(0.0, 1.0) } else { 0.0 };
        let q = turn.rem_euclid(1.0) * ROUND as f64;
        let (k, u) = (q as usize % ROUND, q.fract());
        let of = |g: &[[V3; ROUND]]| {
            let at = |i: usize| mix3(g[i][k], g[i][(k + 1) % ROUND], u);
            mix3(at(i), at((i + 1).min(last)), t)
        };
        (of(&self.pts), of(&self.face))
    }

    /// Whether `row` is on what is left of it.
    fn has(&self, row: f64) -> bool {
        self.rows[0] <= row && row <= self.rows[self.rows.len() - 1]
    }

    /// What of it is over the ground (`z` 0), or None. The rest is cut off flat.
    pub fn above(&self) -> Option<Loft> {
        let top = |i: usize| self.pts[i].iter().map(|p| p[2]).fold(f64::MIN, f64::max);
        let tops: Vec<f64> = (0..self.pts.len()).map(top).collect();
        if self.pts.iter().flatten().all(|p| p[2] >= 0.0) {
            return Some(self.clone());
        }
        let mut out = Loft { hollow: self.hollow, rows: Vec::new(), mids: Vec::new(), pts: Vec::new(), face: Vec::new() };
        for i in 0..tops.len() {
            if tops[i] > 0.0 {
                out.rows.push(self.rows[i]);
                out.mids.push(self.mids[i]);
                out.pts.push(self.pts[i]);
                out.face.push(self.face[i]);
            }
            if i + 1 < tops.len() && (tops[i] > 0.0) != (tops[i + 1] > 0.0) {
                let t = tops[i] / (tops[i] - tops[i + 1]);
                out.rows.push(mix(self.rows[i], self.rows[i + 1], t));
                out.mids.push(mix3(self.mids[i], self.mids[i + 1], t));
                out.pts.push(std::array::from_fn(|k| mix3(self.pts[i][k], self.pts[i + 1][k], t)));
                out.face.push(std::array::from_fn(|k| unit(mix3(self.face[i][k], self.face[i + 1][k], t))));
            }
        }
        for p in out.pts.iter_mut().flatten() {
            p[2] = p[2].max(0.0);
        }
        (out.pts.len() > 1).then_some(out)
    }

    /// Adds to the path what of the surface `keep` is more than 0 for, by the way it faces.
    fn trace(&self, c: &Ctx, keep: impl Fn(V3) -> f64) {
        let rings = self
            .pts
            .iter()
            .zip(&self.face)
            .map(|(pts, face)| {
                let v: [f64; ROUND] = std::array::from_fn(|k| keep(face[k]));
                let mut out = Vec::with_capacity(ROUND);
                for k in 0..ROUND {
                    let n = (k + 1) % ROUND;
                    if v[k] > 0.0 {
                        out.push(flat(pts[k]));
                    }
                    if (v[k] > 0.0) != (v[n] > 0.0) {
                        out.push(flat(mix3(pts[k], pts[n], v[k] / (v[k] - v[n]))));
                    }
                }
                out
            });
        if !self.hollow {
            let all: Vec<(f64, f64)> = rings.flatten().collect();
            if all.len() > 2 {
                hull(c, all);
            }
            return;
        }
        let kept: Vec<Vec<(f64, f64)>> = rings.collect();
        for w in kept.windows(2) {
            if !w[0].is_empty() && !w[1].is_empty() {
                hull(c, w[0].iter().chain(&w[1]).copied().collect());
            }
        }
    }
}

/// Points of an outline nearer to the last one than this are left out.
const FINE: f64 = 0.012;

/// Adds the outline of the points to the path, always the same way round, so that
/// outlines that overlap become one shape.
fn hull(c: &Ctx, mut p: Vec<(f64, f64)>) {
    let mut last = None::<(f64, f64)>;
    for (x, y) in outline(&mut p) {
        match last {
            None => c.move_to(x, y),
            Some(l) if (x - l.0).abs() + (y - l.1).abs() < FINE => continue,
            _ => c.line_to(x, y),
        }
        last = Some((x, y));
    }
    c.close_path();
}

/// The points of the convex outline of `p`, in order.
fn outline(p: &mut [(f64, f64)]) -> Vec<(f64, f64)> {
    p.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let turn = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(p.len() + 1);
    for back in [false, true] {
        let from = out.len();
        let mut go = |q: (f64, f64)| {
            while out.len() >= from + 2 && turn(out[out.len() - 2], out[out.len() - 1], q) <= 0.0 {
                out.pop();
            }
            out.push(q);
        };
        if back { p.iter().rev().for_each(|&q| go(q)) } else { p.iter().for_each(|&q| go(q)) }
        out.pop();
    }
    out
}

// ---------------------------------------------------------------- parts

/// Something on the surface of a part. Places are (row, turn), as `Loft::on` takes them.
pub enum Mark {
    /// A line from place to place with light in it, thinner towards its start.
    Vein { via: Vec<(f64, f64)>, start: f64 },
    /// A line from place to place.
    Line { via: Vec<(f64, f64)>, wide: f64, color: Rgb },
    /// A patch, with an ink line round it if `inked`.
    Patch { edge: Vec<(f64, f64)>, color: Rgb, inked: bool },
}

pub struct Part {
    pub loft: Loft,
    pub skin: Skin,
    pub marks: Vec<Mark>,
    /// Added to how near the viewer it is, to put it before or behind its neighbours.
    pub lift: f64,
    /// How near it counts as, where its middle would not say it.
    pub near: Option<f64>,
}

impl Part {
    pub fn new(loft: Loft, skin: Skin) -> Part {
        Part { loft, skin, marks: Vec::new(), lift: 0.0, near: None }
    }

    pub fn with(mut self, marks: Vec<Mark>) -> Part {
        self.marks = marks;
        self
    }

    pub fn lifted(mut self, lift: f64) -> Part {
        self.lift = lift;
        self
    }
}

/// How all of a body is drawn.
#[derive(Clone, Copy)]
pub struct Look {
    pub ink: Rgb,
    /// How wide the ink line is, in cells.
    pub line: f64,
    /// The colour of the seams, and how brightly (0..1) they glow.
    pub seam: Rgb,
    pub glow: f64,
    /// Turned white by this much (0..1): just hit.
    pub white: f64,
}

impl Look {
    fn tint(&self, c: Rgb) -> String {
        c.mix(WHITE, self.white).css(1.0)
    }
}

/// Draws the parts, the farthest first. [0, 0, 0] shows at the origin, a cell is one long.
pub fn draw(c: &Ctx, mut parts: Vec<Part>, look: &Look) {
    parts.retain_mut(|p| match p.loft.above() {
        Some(l) => {
            p.loft = l;
            true
        }
        None => false,
    });
    let depth = |p: &Part| p.near.unwrap_or_else(|| near(p.loft.mid())) + p.lift;
    parts.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
    c.set_line_join("round");
    c.set_line_cap("round");
    for p in &parts {
        paint(c, p, look);
    }
}

fn paint(c: &Ctx, p: &Part, look: &Look) {
    let l = &p.loft;
    c.begin_path();
    l.trace(c, |_| 1.0);
    c.set_stroke_style_str(&look.tint(look.ink));
    c.set_line_width(look.line * 2.0);
    c.stroke();
    let (a, b) = (flat(l.mids[0]), flat(l.mids[l.mids.len() - 1]));
    let fades = p.skin.root != p.skin.tip && (a.0 - b.0).hypot(a.1 - b.1) > 0.04;
    let fill = |tone: usize| {
        let (root, tip) = (p.skin.root[tone], p.skin.tip[tone]);
        if fades {
            let g = c.create_linear_gradient(a.0, a.1, b.0, b.1);
            let _ = g.add_color_stop(0.0, &look.tint(root));
            let _ = g.add_color_stop(1.0, &look.tint(tip));
            c.set_fill_style_canvas_gradient(&g);
        } else {
            c.set_fill_style_str(&look.tint(root.mix(tip, 0.5)));
        }
        c.fill();
    };
    fill(0);
    for (tone, least) in [(1, MID), (2, LIT)] {
        c.begin_path();
        l.trace(c, |n| (dot(n, LIGHT) - least).min(dot(n, TO_EYE)));
        fill(tone);
    }
    for m in &p.marks {
        mark(c, l, m, look);
    }
}

/// The places of a line with three more between each two.
fn fine(via: &[(f64, f64)]) -> impl Iterator<Item = (f64, f64)> + '_ {
    let steps = via.windows(2).flat_map(|w| (0..4).map(move |k| (mix(w[0].0, w[1].0, k as f64 / 4.0), mix(w[0].1, w[1].1, k as f64 / 4.0))));
    steps.chain(via.last().copied())
}

fn mark(c: &Ctx, l: &Loft, m: &Mark, look: &Look) {
    // what of a line can be seen from here
    let trail = |via: &mut dyn Iterator<Item = (f64, f64)>| {
        c.begin_path();
        let mut on = false;
        for (row, turn) in via {
            let (p, n) = l.on(row, turn);
            let seen = l.has(row) && dot(n, TO_EYE) > 0.02;
            let (x, y) = flat(p);
            if seen && on { c.line_to(x, y) } else if seen { c.move_to(x, y) }
            on = seen;
        }
    };
    match m {
        Mark::Vein { via, start } => {
            // in two pieces, as a line is as thick all along
            let half = via.len() / 2;
            for (piece, thick) in [(&via[..=half], mix(*start, 1.0, 0.4)), (&via[half..], 1.0)] {
                trail(&mut fine(piece));
                for (wide, a, white) in [(0.095, 0.30 * look.glow, 0.0), (0.050, 1.0, 0.0), (0.018, look.glow, 0.7)] {
                    c.set_stroke_style_str(&look.seam.mix(WHITE, f64::max(white, look.white)).css(a));
                    c.set_line_width(wide * thick);
                    c.stroke();
                }
            }
        }
        Mark::Line { via, wide, color } => {
            trail(&mut fine(via));
            c.set_stroke_style_str(&look.tint(*color));
            c.set_line_width(*wide);
            c.stroke();
        }
        Mark::Patch { edge, color, inked } => {
            let on: Vec<(V3, V3)> = edge.iter().map(|&(row, turn)| l.on(row, turn)).collect();
            // it narrows to a line where the surface turns away
            if on.iter().map(|(_, n)| dot(*n, TO_EYE)).sum::<f64>() / on.len() as f64 <= 0.05 {
                return;
            }
            c.begin_path();
            for (k, (p, _)) in on.iter().enumerate() {
                let (x, y) = flat(*p);
                if k == 0 { c.move_to(x, y) } else { c.line_to(x, y) }
            }
            c.close_path();
            if *inked {
                c.set_stroke_style_str(&look.tint(look.ink));
                c.set_line_width(look.line * 1.3);
                c.stroke();
            }
            c.set_fill_style_str(&look.tint(*color));
            c.fill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_on_a_tube_stays_where_it_is_as_the_ground_cuts_it() {
        // standing on its end, the first two rings under the ground
        let rings: Vec<Ring> = (0..6).map(|i| Ring { at: [0.0, 0.0, i as f64 - 1.5], a: [0.3, 0.0, 0.0], b: [0.0, 0.3, 0.0] }).collect();
        let whole = Loft::new(&rings);
        let cut = whole.above().unwrap();
        for row in [1.8, 2.0, 3.3, 4.9] {
            let (a, b) = (whole.on(row, 0.3).0, cut.on(row, 0.3).0);
            assert!(cut.has(row) && len(sub(a, b)) < 1e-9, "{row}: {a:?} {b:?}");
        }
        assert!(!cut.has(1.0) && whole.has(1.0));
    }
}
