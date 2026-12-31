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
/// Half the way from the one tone to the next, where it is half of both.
const SOFT: f64 = 0.07;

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
    /// How far along (0..1) it is half of both.
    pub half: f64,
}

impl Skin {
    pub const fn plain(tones: [Rgb; 3]) -> Skin {
        Skin { root: tones, tip: tones, half: 0.5 }
    }
}

// ---------------------------------------------------------------- shapes

/// Points round a ring.
pub const ROUND: usize = 24;
/// Rings drawn for each one given: those between lie on a curve through them.
const BETWEEN: usize = 4;
/// The corners of a bar, across and up, from its left side round over its top.
const BAR: [(f64, f64); 8] = [(1.0, 0.45), (0.72, 1.0), (-0.72, 1.0), (-1.0, 0.45), (-1.0, -0.45), (-0.72, -1.0), (0.72, -1.0), (1.0, -0.45)];
/// Points of a ring on each of its sides.
const FLAT: usize = ROUND / BAR.len();
/// Where a bar has broken, how far each place across it (-1..1) stands out, in half widths.
const TEETH: [(f64, f64); 6] = [(-1.0, -0.15), (-0.72, 0.45), (-0.24, -0.50), (0.24, 0.60), (0.72, -0.40), (1.0, 0.20)];
/// Steel where it has just broken.
const FRESH: Rgb = rgb(0xeafcff);

/// The points of a bar by their height and how far across they are.
fn bar() -> [(f64, f64); ROUND] {
    std::array::from_fn(|k| {
        let (a, b, t) = (BAR[k / FLAT], BAR[(k / FLAT + 1) % BAR.len()], (k % FLAT) as f64 / FLAT as f64);
        (mix(a.1, b.1, t), mix(a.0, b.0, t))
    })
}

fn circle() -> [(f64, f64); ROUND] {
    std::array::from_fn(|k| (k as f64 / ROUND as f64 * std::f64::consts::TAU).sin_cos())
}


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
    /// Which ring of the whole tube each one is: a tube cut off at the ground has lost some,
    /// and what is on it must not slide along for that.
    rows: Vec<f64>,
    /// The last ring of the whole tube.
    whole: f64,
    /// A bar that has broken: an end of it is not flat.
    broken: bool,
    mids: Vec<V3>,
    pts: Vec<[V3; ROUND]>,
    /// The way the surface faces there.
    face: Vec<[V3; ROUND]>,
}

impl Loft {
    pub fn new(rings: &[Ring]) -> Loft {
        Loft::drawn(rings, BETWEEN, &circle())
    }

    /// The same for something small, with fewer rings between.
    pub fn small(rings: &[Ring]) -> Loft {
        Loft::drawn(rings, BETWEEN / 2, &circle())
    }

    /// A bar with flat sides, straight from ring to ring: a square with its corners cut off.
    pub fn hard(rings: &[Ring]) -> Loft {
        Loft::drawn(rings, 1, &bar())
    }

    /// `section` is the shape of a ring of 1 by 1, each point by its height and its width.
    fn drawn(rings: &[Ring], between: usize, section: &[(f64, f64); ROUND]) -> Loft {
        let given = rings.len() - 1;
        let rows: Vec<f64> = (0..=given * between).map(|i| i as f64 / between as f64).collect();
        let rings: Vec<Ring> = rows
            .iter()
            .map(|&row| {
                let i = (row as usize).min(given - 1);
                let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(given)].map(|k| rings[k]);
                let on = |of: fn(&Ring) -> V3| curve(&near.each_ref().map(of), row - i as f64);
                Ring { at: on(|r| r.at), a: on(|r| r.a), b: on(|r| r.b) }
            })
            .collect();
        let pts: Vec<[V3; ROUND]> = rings.iter().map(|r| section.map(|(s, c)| add(r.at, add(mul(r.a, c), mul(r.b, s))))).collect();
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
        Loft { rows, whole: given as f64, broken: false, mids: rings.iter().map(|r| r.at).collect(), pts, face }
    }

    /// The piece of it from one row to another.
    pub fn piece(&self, from: f64, to: f64) -> Loft {
        let kept = |i: &usize| (from..=to).contains(&self.rows[*i]);
        let of = |g: &Vec<[V3; ROUND]>| (0..g.len()).filter(kept).map(|i| g[i]).collect();
        Loft {
            rows: self.rows.iter().copied().filter(|r| (from..=to).contains(r)).collect(),
            whole: self.whole,
            broken: self.broken,
            mids: (0..self.mids.len()).filter(kept).map(|i| self.mids[i]).collect(),
            pts: of(&self.pts),
            face: of(&self.face),
        }
    }

    /// The two pieces of a bar broken across at `row`, that fit into one another.
    pub fn snapped(&self, row: f64) -> (Loft, Loft) {
        let i = self.rows.partition_point(|&r| r <= row) - 1;
        let t = (row - self.rows[i]) / (self.rows[i + 1] - self.rows[i]);
        let along = unit(sub(self.mids[i + 1], self.mids[i]));
        let mid = mix3(self.mids[i], self.mids[i + 1], t);
        let even: [V3; ROUND] = std::array::from_fn(|k| mix3(self.pts[i][k], self.pts[i + 1][k], t));
        let wide = len(sub(even[0], even[ROUND / 2])) / 2.0;
        let across = bar();
        let pts = std::array::from_fn(|k| {
            let x = across[k].1;
            let n = TEETH.partition_point(|q| q.0 <= x).clamp(1, TEETH.len() - 1);
            let ((x0, y0), (x1, y1)) = (TEETH[n - 1], TEETH[n]);
            add(even[k], mul(along, wide * mix(y0, y1, (x - x0) / (x1 - x0))))
        });
        let (mut root, mut tip) = (self.piece(f64::MIN, row), self.piece(row, f64::MAX));
        let face = self.face[i];
        for (l, at) in [(&mut root, i + 1), (&mut tip, 0)] {
            l.broken = true;
            l.rows.insert(at, row);
            l.mids.insert(at, mid);
            l.pts.insert(at, pts);
            l.face.insert(at, face);
        }
        (root, tip)
    }

    /// A round limb through points as thick as they say, `tall` times as high as wide,
    /// closed with round ends.
    pub fn limb(path: &[(V3, f64)], tall: f64) -> Loft {
        let last = path.len() - 1;
        let along = |i: usize| unit(sub(path[(i + 1).min(last)].0, path[i.saturating_sub(1)].0));
        let mut rings = Vec::with_capacity(path.len() + 4);
        let ring = |at: V3, d: V3, r: f64| {
            // sideways: level, or towards the viewer for a limb that stands upright
            let level = cross([0.0, 0.0, 1.0], d);
            let side = if len(level) < 0.15 { unit(cross(TO_EYE, d)) } else { unit(level) };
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


    /// The middle of the ring at `row`.
    pub fn core(&self, row: f64) -> V3 {
        mix3(self.on(row, 0.0).0, self.on(row, 0.5).0, 0.5)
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

    /// What of it is over the ground (`z` 0), or None. Its rings may still
    /// be partly under.
    pub fn above(&self) -> Option<Loft> {
        let top = |i: usize| self.pts[i].iter().map(|p| p[2]).fold(f64::MIN, f64::max);
        let tops: Vec<f64> = (0..self.pts.len()).map(top).collect();
        if self.pts.iter().flatten().all(|p| p[2] >= 0.0) {
            return Some(self.clone());
        }
        let mut out = Loft { rows: Vec::new(), whole: self.whole, broken: self.broken, mids: Vec::new(), pts: Vec::new(), face: Vec::new() };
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
        (out.pts.len() > 1).then_some(out)
    }

    /// The piece of each ring over the ground that `keep` is more than 0 for, by the way the
    /// surface faces.
    fn arcs(&self, keep: impl Fn(V3) -> f64) -> Vec<Arc> {
        let kept = |pts: &[V3; ROUND], face: &[V3; ROUND]| Arc::of(pts, std::array::from_fn(|k| keep(face[k]).min(over(pts[k]))));
        self.pts.iter().zip(&self.face).map(|(pts, face)| kept(pts, face)).collect()
    }

    /// Adds what of the surface its arcs cover to the path, from one row to another.
    fn trace(&self, c: &Ctx, arcs: &[Arc], (from, to): (f64, f64)) {
        let first = self.rows.partition_point(|&r| r < from);
        let arcs = &arcs[first..self.rows.partition_point(|&r| r <= to).max(first)];
        for w in arcs.windows(2) {
            if let (Arc::All(a), Arc::All(b) | Arc::Some(b)) | (Arc::Some(a), Arc::All(b)) = (&w[0], &w[1]) {
                hull(c, a.iter().chain(b).copied().collect());
            }
        }
        // arcs one after another make one shape, with their ends for its sides
        for run in arcs.split(|a| !matches!(a, Arc::Some(_))) {
            sides(c, run);
        }
    }

    /// Adds the discs it is open at to the path.
    fn ends(&self, c: &Ctx) {
        for ring in [&self.pts[0], &self.pts[self.pts.len() - 1]] {
            if let Arc::Some(p) | Arc::All(p) = Arc::of(ring, ring.map(over)) {
                hull(c, p);
            }
        }
    }
}

/// What of a ring is kept.
enum Arc {
    None,
    Some(Vec<(f64, f64)>),
    All(Vec<(f64, f64)>),
}

impl Arc {
    /// What of a ring `v` is more than 0 for.
    fn of(pts: &[V3; ROUND], v: [f64; ROUND]) -> Arc {
        let starts = (0..ROUND).filter(|&k| v[k] <= 0.0 && v[(k + 1) % ROUND] > 0.0);
        let long = |k: usize| (1..ROUND).take_while(|n| v[(k + n) % ROUND] > 0.0).count();
        let edge = |k: usize, n: usize| flat(mix3(pts[k], pts[n], v[k] / (v[k] - v[n])));
        match starts.map(|k| (long(k), k)).max() {
            Some((n, k)) => {
                let mut arc = Vec::with_capacity(n + 2);
                arc.push(edge(k, (k + 1) % ROUND));
                arc.extend((1..=n).map(|n| flat(pts[(k + n) % ROUND])));
                arc.push(edge((k + n) % ROUND, (k + n + 1) % ROUND));
                Arc::Some(arc)
            }
            None if v[0] > 0.0 => Arc::All(pts.map(flat).into()),
            None => Arc::None,
        }
    }
}

/// More than 0 over the ground: far more than any way to face counts, but right at it.
fn over(p: V3) -> f64 {
    (p[2] + 0.004) * 20.0
}

/// The point `t` (0..1) of the way from the second to the third, on a curve through all four.
fn curve(p: &[V3; 4], t: f64) -> V3 {
    let (t2, t3) = (t * t, t * t * t);
    std::array::from_fn(|i| {
        let [a, b, c, d] = p.map(|p| p[i]);
        0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3)
    })
}

/// Every row there is.
pub const ALL: (f64, f64) = (f64::MIN, f64::MAX);

/// Points of an outline nearer to the last one than this are left out.
const FINE: f64 = 0.015;

/// Adds the outline of the points to the path, always the same way round, so that
/// outlines that overlap become one shape.
fn hull(c: &Ctx, mut p: Vec<(f64, f64)>) {
    shape(c, outline(&mut p).into_iter());
}

/// Adds the shape that arcs one after another make, the same way round as `hull`.
fn sides(c: &Ctx, run: &[Arc]) {
    let of = |a: &Arc| match a {
        Arc::Some(a) => (a[0], a[a.len() - 1]),
        _ => ((0.0, 0.0), (0.0, 0.0)),
    };
    let [Arc::Some(first), between @ .., Arc::Some(last)] = run else { return };
    let mut p = first.clone();
    p.extend(between.iter().map(|a| of(a).1));
    p.extend(last.iter().rev());
    p.extend(between.iter().rev().map(|a| of(a).0));
    let area: f64 = (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    if area < 0.0 { shape(c, p.into_iter().rev()) } else { shape(c, p.into_iter()) }
}

fn shape(c: &Ctx, p: impl Iterator<Item = (f64, f64)>) {
    let mut last = None::<(f64, f64)>;
    for (x, y) in p {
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
    /// Lines with light in them, in colours that run from the one point in space to the other.
    /// They are points in space, as one may go on from part to part.
    Veins { lines: Vec<Vec<Bead>>, run: Run },
    /// A line from place to place, that runs out to a point at both ends.
    Line { via: Vec<(f64, f64)>, wide: f64, color: Rgb },
    /// A colour that comes and goes softly, all round it: from nothing `far` rows before
    /// `at` to `deep` there and back.
    Shade { at: f64, far: f64, color: Rgb, deep: f64 },
    /// A patch, with an ink line round it if `inked`.
    Patch { edge: Vec<(f64, f64)>, color: Rgb, inked: bool },
}

/// A point of a vein: where it is, the way the surface faces there, and how wide it is (0..1).
#[derive(Clone, Copy)]
pub struct Bead {
    pub at: V3,
    pub face: V3,
    pub wide: f64,
}

/// The colours of what runs from one point in space to another.
#[derive(Clone, Copy)]
pub struct Run {
    pub from: (V3, Rgb),
    pub to: (V3, Rgb),
}

pub struct Part {
    pub loft: Loft,
    pub skin: Skin,
    pub marks: Vec<Mark>,
    /// Added to how near the viewer it is, to put it before or behind its neighbours.
    pub lift: f64,
    /// How near it counts as, where its middle would not say it.
    pub near: Option<f64>,
    /// It is joined to others that say this too: it has ink of its own along these rows only,
    /// and beyond them goes over into the others without a line, all inked round as one.
    pub joined: Option<(f64, f64)>,
    /// Of steel: its sides are flat, with edges between them.
    pub steel: bool,
    /// Come off the body: it does not turn white with it.
    pub loose: bool,
}

impl Part {
    pub fn new(loft: Loft, skin: Skin) -> Part {
        Part { loft, skin, marks: Vec::new(), lift: 0.0, near: None, joined: None, steel: false, loose: false }
    }

    pub fn with(mut self, marks: Vec<Mark>) -> Part {
        self.marks = marks;
        self
    }

    /// The same of steel. For a loft made `hard`.
    pub fn steel(mut self) -> Part {
        self.steel = true;
        self
    }

    pub fn loose(mut self) -> Part {
        self.loose = true;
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
    /// How brightly (0..1) the light in its veins glows.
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
    let seen: Vec<Vec<Arc>> = parts.iter().map(|p| p.loft.arcs(|n| dot(n, TO_EYE))).collect();
    let all = || parts.iter().zip(&seen);
    let first = parts.iter().position(|p| p.joined.is_some());
    for (i, (p, seen)) in all().enumerate() {
        if Some(i) == first {
            for (p, seen) in all().filter(|(p, _)| p.joined.is_some()) {
                ink(c, &p.loft, seen, Some(ALL), look);
            }
        }
        if p.steel {
            steel(c, p, &Look { white: if p.loose { 0.0 } else { look.white }, ..*look });
            continue;
        }
        ink(c, &p.loft, seen, p.joined, look);
        paint(c, p, seen, look);
    }
}

/// The ink round it, or for one that is joined to others along its sides between two rows.
fn ink(c: &Ctx, l: &Loft, seen: &[Arc], joined: Option<(f64, f64)>, look: &Look) {
    c.begin_path();
    l.trace(c, seen, joined.unwrap_or(ALL));
    if joined.is_none() {
        l.ends(c);
    }
    c.set_stroke_style_str(&look.tint(look.ink));
    c.set_line_width(look.line * 2.0);
    c.stroke();
}

fn paint(c: &Ctx, p: &Part, seen: &[Arc], look: &Look) {
    let l = &p.loft;
    let (a, b) = (flat(l.mids[0]), flat(l.mids[l.mids.len() - 1]));
    let fades = p.skin.root != p.skin.tip && (a.0 - b.0).hypot(a.1 - b.1) > 0.04;
    // tone 1.5 is half way from 1 to 2
    let fill = |tone: f64| {
        let of = |t: &[Rgb; 3]| t[tone as usize].mix(t[(tone as usize + 1).min(2)], tone.fract());
        let (root, tip) = (of(&p.skin.root), of(&p.skin.tip));
        if fades {
            let g = c.create_linear_gradient(a.0, a.1, b.0, b.1);
            let _ = g.add_color_stop(0.0, &look.tint(root));
            let _ = g.add_color_stop(p.skin.half as f32, &look.tint(root.mix(tip, 0.5)));
            let _ = g.add_color_stop(1.0, &look.tint(tip));
            c.set_fill_style_canvas_gradient(&g);
        } else {
            c.set_fill_style_str(&look.tint(root.mix(tip, 0.5)));
        }
        c.fill();
    };
    c.begin_path();
    l.trace(c, seen, ALL);
    if p.joined.is_none() {
        l.ends(c);
    }
    fill(0.0);
    for (tone, least) in [(0.5, MID - SOFT), (1.0, MID + SOFT), (1.5, LIT - SOFT), (2.0, LIT + SOFT)] {
        c.begin_path();
        l.trace(c, &l.arcs(|n| (dot(n, LIGHT) - least).min(dot(n, TO_EYE))), ALL);
        fill(tone);
    }
    for m in &p.marks {
        mark(c, l, seen, m, look);
    }
}

/// What of a flat shape is over the ground.
fn dug_out(shape: &[V3]) -> Vec<V3> {
    let mut out = Vec::with_capacity(shape.len() + 2);
    for (i, &a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        if a[2] >= 0.0 {
            out.push(a);
        }
        if (a[2] >= 0.0) != (b[2] >= 0.0) {
            out.push(mix3(a, b, a[2] / (a[2] - b[2])));
        }
    }
    out
}

/// A part of steel: every flat side in one tone, a glint across the broad ones, and light
/// on the edges.
fn steel(c: &Ctx, p: &Part, look: &Look) {
    let l = &p.loft;
    let last = l.pts.len() - 1;
    let corner = |i: usize, j: usize| l.pts[i][j % BAR.len() * FLAT];
    // where it has broken an end is not straight from corner to corner
    let step = if l.broken { 1 } else { FLAT };
    let rim = |i: usize, from: usize, to: usize| (from..=to).step_by(step).map(move |k| l.pts[i][k % ROUND]);
    // the way a side of it faces, by its diagonals, away from the middle
    let faces = |q: &[V3; 4], m: V3| {
        let n = unit(cross(sub(q[2], q[0]), sub(q[3], q[1])));
        let out = sub(mul(add(add(q[0], q[1]), add(q[2], q[3])), 0.25), m);
        if dot(n, out) < 0.0 { mul(n, -1.0) } else { n }
    };
    let side = |i: usize, j: usize| {
        let q = [corner(i, j), corner(i, j + 1), corner(i + 1, j + 1), corner(i + 1, j)];
        let n = faces(&q, mix3(l.mids[i], l.mids[i + 1], 0.5));
        (dot(n, TO_EYE) > 0.0).then_some((q, n))
    };
    let shape = |i: usize, j: usize| -> Vec<V3> {
        let (from, to) = (j * FLAT, (j + 1) * FLAT);
        rim(i, from, to).chain(rim(i + 1, from, to).collect::<Vec<_>>().into_iter().rev()).collect()
    };
    let mut sides: Vec<(usize, usize, [V3; 4], V3)> = (0..last).flat_map(|i| (0..BAR.len()).map(move |j| (i, j))).filter_map(|(i, j)| side(i, j).map(|(q, n)| (i, j, q, n))).collect();
    sides.sort_by(|a, b| near(add(a.2[0], a.2[2])).total_cmp(&near(add(b.2[0], b.2[2]))));
    // the blunt ends, with the way they face; the last one is mostly a point
    let pointed = len(sub(corner(last, 0), l.mids[last])) < 0.02;
    let ends = [(0, 1), (last, last - 1)].into_iter().filter(|&(i, _)| i == 0 || !pointed);
    let ends: Vec<(usize, V3, Vec<V3>)> = ends.map(|(i, on)| (i, unit(sub(l.mids[i], l.mids[on])), rim(i, 0, ROUND - step).collect())).filter(|e| dot(e.1, TO_EYE) > 0.0).collect();
    let add_shape = |shape: &[V3]| {
        for (k, q) in dug_out(shape).into_iter().enumerate() {
            let (x, y) = flat(q);
            if k == 0 { c.move_to(x, y) } else { c.line_to(x, y) }
        }
        c.close_path();
    };
    // square corners stay square, sharper ones get no spike of ink
    c.set_line_join("miter");
    c.set_miter_limit(1.6);
    c.begin_path();
    sides.iter().for_each(|s| add_shape(&shape(s.0, s.1)));
    ends.iter().for_each(|e| add_shape(&e.2));
    c.set_stroke_style_str(&look.tint(look.ink));
    c.set_line_width(look.line * 2.0);
    c.stroke();
    // but for the one at its point, that is as sharp as it comes
    let tip = l.mids[last];
    if pointed && tip[2] > 0.0 {
        let end = flat(tip);
        let mut round: Vec<(f64, f64)> = (0..BAR.len()).map(|j| flat(corner(last - 1, j))).collect();
        round.push(end);
        let round = outline(&mut round);
        // seen end on it has no point to its outline
        if let Some(k) = round.iter().position(|&p| p == end) {
            let (a, b) = (round[(k + round.len() - 1) % round.len()], round[(k + 1) % round.len()]);
            c.set_miter_limit(5.0);
            c.begin_path();
            c.move_to(a.0, a.1);
            c.line_to(end.0, end.1);
            c.line_to(b.0, b.1);
            c.stroke();
        }
    }
    let tone = |row: f64, n: V3| {
        let light = ((dot(n, LIGHT) + 0.32) / 1.60).clamp(0.0, 1.0) * 1.999;
        let of = |t: &[Rgb; 3]| t[light as usize].mix(t[light as usize + 1], light.fract());
        let (t, half) = (row / l.whole, p.skin.half);
        let t = if t < half { t / half * 0.5 } else { 0.5 + (t - half) / (1.0 - half) * 0.5 };
        look.tint(of(&p.skin.root).mix(of(&p.skin.tip), t))
    };
    let fill = |shape: &[V3], style: &str| {
        c.begin_path();
        add_shape(shape);
        c.set_fill_style_str(style);
        c.fill();
    };
    for (i, n, end) in &ends {
        let row = l.rows[*i];
        fill(end, &if l.broken && row > 0.0 { look.tint(FRESH) } else { tone(row, *n) });
    }
    c.set_line_width(0.014);
    for (i, j, q, n) in &sides {
        c.begin_path();
        add_shape(&shape(*i, *j));
        let (a, b) = (flat(mix3(q[0], q[1], 0.5)), flat(mix3(q[3], q[2], 0.5)));
        let g = c.create_linear_gradient(a.0, a.1, b.0, b.1);
        let _ = g.add_color_stop(0.0, &tone(l.rows[*i], *n));
        let _ = g.add_color_stop(1.0, &tone(l.rows[i + 1], *n));
        c.set_fill_style_canvas_gradient(&g);
        c.fill();
        c.set_stroke_style_canvas_gradient(&g);
        c.stroke();
        // the broad sides are the second and the sixth
        if j % 4 == 1 && len(sub(q[3], q[0])) > 0.3 && dot(*n, LIGHT) > 0.0 {
            let on = |u: f64, v: f64| mix3(mix3(q[0], q[3], u), mix3(q[1], q[2], u), v);
            for (u, wide) in [(0.26, 0.13), (0.47, 0.045)] {
                fill(&[on(u, 0.0), on(u + wide, 0.0), on(u + wide + 0.14, 1.0), on(u + 0.14, 1.0)], &WHITE.css(0.42));
            }
        }
        // an edge between two sides that both show
        if side(*i, j + BAR.len() - 1).is_some() && q[0][2] > 0.0 && q[3][2] > 0.0 {
            let (a, b) = (flat(q[0]), flat(q[3]));
            c.begin_path();
            c.move_to(a.0, a.1);
            c.line_to(b.0, b.1);
            c.set_stroke_style_str(&WHITE.css(0.55));
            c.stroke();
        }
    }
    c.set_line_join("round");
}

/// What of a line from place to place is on the rows from `from` to `to`, cut off right there.
fn within(line: &[V3], from: f64, to: f64) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::with_capacity(line.len());
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let at = |row: f64| if a[0] == b[0] { 0.0 } else { ((row - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0) };
        let (t0, t1) = (at(from).min(at(to)), at(from).max(at(to)));
        if t0 < t1 {
            if out.is_empty() {
                out.push(mix3(a, b, t0));
            }
            out.push(mix3(a, b, t1));
        }
    }
    out
}

/// The points of a line on the surface as they show, and how wide it is there: 1 all along
/// but for the ends, that run out to a point, and nothing where the surface turns away.
fn ribbon(l: &Loft, via: &[(f64, f64)]) -> Vec<((f64, f64), f64)> {
    let last = via.len() - 1;
    // row, turn, and how far along the line
    let places: Vec<V3> = (0..=last * 4)
        .map(|k| {
            let i = (k / 4).min(last - 1);
            let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(last)].map(|k| [via[k].0, via[k].1, 0.0]);
            let [row, turn, _] = curve(&near, k as f64 / 4.0 - i as f64);
            [row, turn, k as f64 / (last * 4) as f64]
        })
        .collect();
    let on = |[row, turn, t]: V3| {
        let (p, face) = l.on(row, turn);
        (flat(p), shows(p, face) * point(t.min(1.0 - t)))
    };
    within(&places, l.rows[0], l.rows[l.rows.len() - 1]).into_iter().map(on).collect()
}

/// How wide a line is so far (0..1) from an end that runs out to a point.
pub fn point(far: f64) -> f64 {
    (far * 4.0).clamp(0.0, 1.0).sqrt()
}

/// How much of what lies on a surface shows, 0..1: nothing where that turns away or goes
/// into the ground.
fn shows(p: V3, face: V3) -> f64 {
    (dot(face, TO_EYE) * 5.0).clamp(0.0, 1.0) * (p[2] * 25.0).clamp(0.0, 1.0)
}

/// Adds a line to the path, `wide` where it is as wide as it gets.
fn band(c: &Ctx, on: &[((f64, f64), f64)], wide: f64) {
    if on.len() < 2 {
        return;
    }
    let n = on.len() - 1;
    let edge = |k: usize, side: f64| {
        let ((a, _), (b, _), (p, r)) = (on[k.saturating_sub(1)], on[(k + 1).min(n)], on[k]);
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let by = r * wide / 2.0 * side / x.hypot(y).max(1e-6);
        (p.0 - y * by, p.1 + x * by)
    };
    for k in 0..=n {
        let (x, y) = edge(k, 1.0);
        if k == 0 { c.move_to(x, y) } else { c.line_to(x, y) }
    }
    for k in (0..=n).rev() {
        let (x, y) = edge(k, -1.0);
        c.line_to(x, y);
    }
    c.close_path();
}

/// Lines with light in them.
fn glowing(c: &Ctx, lines: &[Vec<((f64, f64), f64)>], run: &Run, look: &Look) {
    if lines.iter().all(|l| l.len() < 2) {
        return;
    }
    let (a, b) = (flat(run.from.0), flat(run.to.0));
    for (wide, alpha, white) in [(0.110, 0.30 * look.glow, 0.0), (0.056, 1.0, 0.0), (0.020, look.glow, 0.7)] {
        let g = c.create_linear_gradient(a.0, a.1, b.0, b.1);
        for (at, color) in [(0.0, run.from.1), (1.0, run.to.1)] {
            let _ = g.add_color_stop(at, &color.mix(WHITE, f64::max(white, look.white)).css(alpha));
        }
        c.begin_path();
        lines.iter().for_each(|l| band(c, l, wide));
        c.set_fill_style_canvas_gradient(&g);
        c.fill();
    }
}

fn mark(c: &Ctx, l: &Loft, seen: &[Arc], m: &Mark, look: &Look) {
    match m {
        Mark::Veins { lines, run } => {
            let shown = |b: &Bead| (flat(b.at), b.wide * shows(b.at, b.face));
            let lines: Vec<Vec<_>> = lines.iter().map(|v| v.iter().map(shown).collect()).collect();
            glowing(c, &lines, run, look);
        }
        Mark::Line { via, wide, color } => {
            c.begin_path();
            band(c, &ribbon(l, via), *wide);
            c.set_fill_style_str(&look.tint(*color));
            c.fill();
        }
        Mark::Shade { at, far, color, deep } => {
            const COATS: i32 = 8;
            c.set_fill_style_str(&color.mix(WHITE, look.white).css(1.0 - (1.0 - deep).powf(1.0 / f64::from(COATS))));
            for k in 0..COATS {
                let by = far * (1.0 - f64::from(k) / f64::from(COATS));
                c.begin_path();
                l.trace(c, seen, (at - by, at + by));
                c.fill();
            }
        }
        Mark::Patch { edge, color, inked } => {
            let on: Vec<(V3, V3)> = edge.iter().map(|&(row, turn)| l.on(row, turn)).collect();
            // it narrows to a line where the surface turns away
            if on.iter().map(|(_, n)| dot(*n, TO_EYE)).sum::<f64>() / on.len() as f64 <= 0.05 {
                return;
            }
            c.begin_path();
            for (k, (p, _)) in on.iter().enumerate() {
                let (x, y) = flat([p[0], p[1], p[2].max(0.0)]);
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
            assert!(len(sub(a, b)) < 1e-9, "{row}: {a:?} {b:?}");
        }
    }

    #[test]
    fn a_line_goes_on_from_one_piece_to_the_next() {
        let line: Vec<V3> = (0..=5).map(|k| [k as f64, 0.1 * k as f64, 0.2 * k as f64]).collect();
        let (one, next) = (within(&line, -1.0, 2.6), within(&line, 2.6, 9.0));
        assert_eq!((one[0], next[next.len() - 1]), (line[0], line[5]));
        let (a, b) = (one[one.len() - 1], next[0]);
        assert!(len(sub(a, b)) < 1e-9 && (a[0] - 2.6).abs() < 1e-9, "{a:?} {b:?}");
        assert!(within(&line, 6.0, 7.0).is_empty());
    }

    /// A bar comes to its corners and no further, and the ground takes a flat bite of it.
    #[test]
    fn a_bar_is_square_and_the_ground_cuts_it_flat() {
        let ring = |x: f64, z: f64| Ring { at: [x, 0.0, z], a: [0.0, 0.2, 0.0], b: [0.0, 0.0, 0.1] };
        let l = Loft::hard(&[ring(0.0, 0.0), ring(1.0, 0.0)]);
        assert_eq!(l.pts.len(), 2, "a ring was put between, that a straight bar has no use for");
        for (j, (across, up)) in BAR.into_iter().enumerate() {
            let far = len(sub(l.pts[0][j * FLAT], [0.0, 0.2 * across, 0.1 * up]));
            assert!(far < 1e-9, "corner {j} is {far} off");
        }
        let end: Vec<V3> = (0..BAR.len()).map(|j| l.pts[0][j * FLAT]).collect();
        let cut = dug_out(&end);
        assert!(cut.iter().all(|p| p[2] >= -1e-9) && cut.iter().filter(|p| p[2].abs() < 1e-9).count() == 2, "{cut:?}");
        assert_eq!(dug_out(&end.iter().map(|p| add(*p, [0.0, 0.0, 1.0])).collect::<Vec<_>>()).len(), BAR.len());
        assert!(dug_out(&end.iter().map(|p| add(*p, [0.0, 0.0, -1.0])).collect::<Vec<_>>()).is_empty());
    }

    /// The two pieces of a broken bar are all of it: one ends in the teeth the other starts
    /// with, and the colours that run along it stay where they were.
    #[test]
    fn what_has_broken_fits_together() {
        let ring = |x: f64| Ring { at: [x, 0.0, 1.0], a: [0.0, 0.2, 0.0], b: [0.0, 0.0, 0.1] };
        let whole = Loft::hard(&[ring(0.0), ring(1.0), ring(2.0), ring(3.0)]);
        let (root, tip) = whole.snapped(1.4);
        assert_eq!((&root.rows[..], &tip.rows[..]), (&[0.0, 1.0, 1.4][..], &[1.4, 2.0, 3.0][..]));
        assert_eq!((root.whole, tip.whole, root.pts[2] == tip.pts[0]), (3.0, 3.0, true));
        assert!(root.pts[..2] == whole.pts[..2] && tip.pts[1..] == whole.pts[2..]);
        let teeth = root.pts[2].map(|p| p[0] - 1.4);
        let (low, high) = teeth.iter().fold((0.0f64, 0.0f64), |m, &x| (m.0.min(x), m.1.max(x)));
        assert!(low < -0.06 && high > 0.06 && high - low < 0.3, "{low:.2} to {high:.2}");
        assert!(root.pts[2].iter().zip(&whole.pts[1]).all(|(p, q)| (p[1] - q[1]).abs() + (p[2] - q[2]).abs() < 1e-9));
    }
}
