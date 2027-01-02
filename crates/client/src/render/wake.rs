//! The water round a digger: to its fin the floor is a sea. The fin leaves a wake
//! behind it, foam stands round its foot, and a hero going in or coming out
//! makes a splash. All of it is a few filled paths, and none of it is in the game's
//! state: `Fx` keeps where each fin has been.

use std::collections::VecDeque;

use web_sys::CanvasGradient;

use super::*;

/// How long the water stays stirred up where a hero's fin went by.
pub(super) const WAKE_MS: f64 = 640.0;
/// How long a splash takes, and how long after a hero's jump it hits the water.
pub(super) const SPLASH_MS: f64 = 660.0;
const HITS_AFTER: f64 = 110.0;
/// How far apart the spots of a trail are, and how far a fin cannot have swum in
/// a frame, in cells.
const STEP: f64 = 0.07;
const TOO_FAR: f64 = 1.2;
/// Spots either side of one that its place in the wake is evened out over: enough for
/// the inner arm not to fold over itself in a corner.
const EVEN: usize = 7;
/// Cells behind the fin over which the arms part, however old the water there is.
const PARTS: f64 = 0.45;
/// Cells from one crest outside the wake to the next.
const CREST: f64 = 0.36;
/// The sea seen from the side: how much lower than wide things on it are.
const FLAT: f64 = 0.5;

/// The colours of what a fin swims in, and how wide the line round its foam is.
pub(super) struct Sea {
    foam: &'static str,
    edge: &'static str,
    /// The stirred up trail behind a fin, "r,g,b", and how strong; its edge and its foam.
    trail: (&'static str, f64),
    arms: (&'static str, &'static str),
    /// The crown of a splash, from its points to its foot: the half in front, and behind.
    crown: [(&'static str, &'static str); 2],
    line: f64,
}

/// Round a hero under the ground.
pub(super) const WATER: Sea = Sea {
    foam: "#f6fdff",
    edge: "#3c9fee",
    trail: ("58,160,255", 0.42),
    arms: ("60,159,238", "246,253,255"),
    crown: [("rgba(255,255,255,0.97)", "rgba(150,214,255,0.92)"), ("rgba(214,240,255,0.95)", "rgba(96,184,250,0.92)")],
    line: 1.7,
};

/// Round the boss of the desert (`beasts`).
pub(super) const SAND: Sea = Sea {
    foam: "#ffeec4",
    edge: "#a5692a",
    trail: ("139,84,28", 0.50),
    arms: ("165,105,42", "255,238,196"),
    crown: [("rgba(255,241,205,0.98)", "rgba(226,172,92,0.97)"), ("rgba(240,205,140,0.97)", "rgba(188,128,58,0.97)")],
    line: 1.2,
};

/// What comes off the floor of a workshop under a machine: dust, light and grey.
pub(super) const DUST: Sea = Sea { foam: "#f2f4fa", edge: "#8a90a6", ..SAND };

/// A place a fin went by: where, how many cells it had swum by then, when, and on
/// which leg: a new one starts where it turns right back.
#[derive(Clone, Copy)]
struct Spot {
    x: f64,
    y: f64,
    way: f64,
    t: f64,
    leg: u32,
}

/// A place on the middle of the wake, on screen: where, the way it was swum there (a
/// unit), how old it is (0..1), how many cells had been swum, how far
/// the arms have parted behind the fin (0..1) and grown since the leg started (0..1),
/// and how far it turned there, in radians
/// a px (over 0 to the side 1).
#[derive(Clone, Copy)]
struct Reach {
    at: (f64, f64),
    d: (f64, f64),
    age: f64,
    way: f64,
    parted: f64,
    grown: f64,
    bend: f64,
}

impl Reach {
    /// How far out on `side` there is room before the lines beside a bend cross.
    fn room(&self, side: f64) -> f64 {
        0.85 / (self.bend * side).max(1e-6)
    }

    /// The point `off` px beside it, on `side` (-1, 1), and `back` px behind that.
    fn beside(&self, side: f64, off: f64, back: f64) -> (f64, f64) {
        let off = off.min(self.room(side));
        // the sea is seen from the side: up and down it is shorter
        let k = 0.5 + 0.5 * FLAT;
        (self.at.0 - self.d.1 * side * off - self.d.0 * back, self.at.1 + (self.d.0 * side * off - self.d.1 * back) * k)
    }

    /// How far from its middle an arm of the wake is here, and half of how wide it
    /// is, in px. Both ends of a leg are points.
    fn arm(&self) -> (f64, f64) {
        ((4.0 + 19.0 * self.age.powf(0.75)) * self.parted.sqrt(), 2.7 * (1.0 - self.age).powf(0.8) * self.grown * self.parted.sqrt())
    }

    /// Half of how wide the stirred water is here, in px: up to the arms, and closing
    /// in a round end as it calms down.
    fn water(&self) -> f64 {
        let end = ((self.age - 0.55) / 0.45).max(0.0);
        self.arm().0 * ((1.0 - end * end) * self.grown).sqrt()
    }
}

/// A fin on its way: where it is and has lately been, and how it is turned.
pub(super) struct Swim {
    head: (f64, f64),
    trail: VecDeque<Spot>,
    /// How long what it swims in stays stirred up, in ms.
    lasts: f64,
    /// 1 seen from its side going right, -1 going left, 0 edge on, and how fast
    /// that changes.
    pub(super) side: f64,
    turn: f64,
    /// 0 when it keeps still, 1 when it swims.
    pub(super) pace: f64,
    /// It is not to be seen just now: where it comes up again is another leg.
    gone: bool,
}

/// A hero went through the surface: who, where, and when.
pub(super) struct Splash {
    pub(super) at: (f64, f64),
    pub(super) start: f64,
}

impl Splash {
    pub(super) fn new(at: (f64, f64), down: bool, now: f64) -> Splash {
        Splash { at, start: now + if down { HITS_AFTER } else { 0.0 } }
    }

    /// How far (0..1) it is.
    fn age(&self, now: f64) -> f64 {
        (now - self.start) / SPLASH_MS
    }
}

impl Swim {
    pub(super) fn new(at: (f64, f64), d: Dir, lasts: f64) -> Swim {
        Swim { head: at, trail: VecDeque::new(), lasts, side: d.delta().0 as f64, turn: 0.0, pace: 0.0, gone: false }
    }

    /// On to `now`: the fin is `at` a place and wants to go `d`, or is gone.
    pub(super) fn step(&mut self, at: Option<(f64, f64)>, d: Dir, moving: bool, now: f64, dt: f64) {
        let n = (dt / 0.006).ceil().max(1.0);
        for _ in 0..n as u32 {
            let h = dt / n;
            self.turn += (24.0 * 24.0 * (d.delta().0 as f64 - self.side) - 2.0 * 0.72 * 24.0 * self.turn) * h;
            self.side += self.turn * h;
        }
        self.pace += (f64::from(moving && at.is_some()) - self.pace) * (dt * 10.0).min(1.0);
        let back_up = self.gone && at.is_some();
        self.gone = at.is_none();
        if let Some((x, y)) = at {
            self.head = (x, y);
            match self.trail.back().copied() {
                Some(b) if back_up => self.trail.push_back(Spot { x, y, way: 0.0, t: now, leg: b.leg + 1 }),
                Some(b) if (x - b.x).hypot(y - b.y) <= TOO_FAR => {
                    let far = (x - b.x).hypot(y - b.y);
                    if far >= STEP {
                        let before = self.trail.iter().rev().nth(1).filter(|a| a.leg == b.leg);
                        let back = before.is_some_and(|a| (b.x - a.x) * (x - b.x) + (b.y - a.y) * (y - b.y) < 0.0);
                        let leg = b.leg + u32::from(back);
                        if back {
                            self.trail.push_back(Spot { t: now, leg, ..b });
                        }
                        self.trail.push_back(Spot { x, y, way: b.way + far, t: now, leg });
                    }
                }
                _ => {
                    self.trail.clear();
                    self.trail.push_back(Spot { x, y, way: 0.0, t: now, leg: 0 });
                }
            }
        }
        while self.trail.front().is_some_and(|s| now - s.t > self.lasts) {
            self.trail.pop_front();
        }
    }

    /// Whether nothing is left of its wake.
    pub(super) fn calm(&self) -> bool {
        self.trail.is_empty()
    }

    /// Where the fin is and has been, the farthest back first.
    pub(super) fn places(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        self.trail.iter().map(|s| (s.x, s.y)).chain([self.head])
    }

    /// The legs of the wake there still are, the one the fin is on first.
    fn legs(&self) -> impl Iterator<Item = u32> + use<> {
        let of = |s: Option<&Spot>| s.map_or(0, |s| s.leg);
        (of(self.trail.front())..=of(self.trail.back())).rev()
    }

    /// The middle of the wake on `leg` from the fin back.
    fn line(&self, leg: u32, now: f64) -> Vec<Reach> {
        let mut at: Vec<(f64, f64, f64, f64)> = self.trail.iter().rev().filter(|s| s.leg == leg).map(|s| (s.x, s.y, ((now - s.t) / self.lasts).clamp(0.0, 1.0), s.way)).collect();
        let on = self.trail.back().is_some_and(|b| b.leg == leg);
        if let (true, Some(&(x, y, _, way))) = (on, at.first()) {
            let far = (self.head.0 - x).hypot(self.head.1 - y);
            if far > 0.004 {
                at.insert(0, (self.head.0, self.head.1, 0.0, way + far));
            }
        }
        let mean = |i: usize| {
            // as many on each side, so that both ends stay where they are
            let k = EVEN.min(i).min(at.len() - 1 - i);
            let near = &at[i - k..=i + k];
            let n = near.len() as f64;
            (near.iter().map(|p| p.0).sum::<f64>() / n, near.iter().map(|p| p.1).sum::<f64>() / n)
        };
        let even: Vec<(f64, f64)> = (0..at.len()).map(mean).collect();
        let mut line: Vec<Reach> = (0..at.len())
            .filter_map(|i| {
                let (a, b) = (even[(i + 3).min(at.len() - 1)], even[i.saturating_sub(3)]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len = dx.hypot(dy);
                (len > 0.01).then(|| Reach { at: floor(even[i].0, even[i].1), d: (dx / len, dy / len), age: at[i].2, way: at[i].3, parted: ((at[0].3 - at[i].3) / PARTS).min(1.0), grown: ((at[i].3 - at[at.len() - 1].3) / PARTS).min(1.0), bend: 0.0 })
            })
            .collect();
        for i in 0..line.len() {
            let (a, b) = (line[(i + 3).min(line.len() - 1)], line[i.saturating_sub(3)]);
            let turned = (a.d.0 * b.d.1 - a.d.1 * b.d.0).atan2(a.d.0 * b.d.0 + a.d.1 * b.d.1);
            line[i].bend = turned / ((b.way - a.way) * T).max(1.0);
        }
        line
    }
}

/// Where the water at grid (gx, gy) is on screen: at a fin's foot.
fn floor(gx: f64, gy: f64) -> (f64, f64) {
    let (x, y) = pos(gx, gy);
    (x, y + FIN_FOOT)
}

impl Fx {
    /// Moves every fin on to `v.time`, `dt` seconds after the last frame.
    pub(super) fn swim(&mut self, v: &View, dt: f64) {
        self.swims.resize_with(v.st.players.len(), || None);
        // the floor the viewer sees them through
        let from = if below(v) { Level::Under.slot() * CELLS } else { 0 };
        let kind = theme_kind(v.st.theme);
        for (i, p) in v.st.players.iter().enumerate() {
            // under a crate it stirs up no water
            let at = buried(p).then(|| player_grid(v, i)).filter(|&at| fin_clear(at, |c| blocks(kind, v.st.tiles[from + c])) > 0.0);
            if let (None, Some(at)) = (&self.swims[i], at) {
                self.swims[i] = Some(Swim::new(at, p.facing, WAKE_MS));
            }
            if let Some(s) = &mut self.swims[i] {
                s.step(at, p.facing, p.moving, v.time, dt);
                if at.is_none() && s.trail.is_empty() {
                    self.swims[i] = None;
                }
            }
        }
    }
}

/// Adds a closed shape to the path, always the same way round, so that shapes
/// that overlap become one.
fn add(ctx: &CanvasRenderingContext2d, pts: &[(f64, f64)]) {
    let turned: f64 = pts.iter().zip(pts.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    let go = |k: usize, p: (f64, f64)| if k == 0 { ctx.move_to(p.0, p.1) } else { ctx.line_to(p.0, p.1) };
    if turned >= 0.0 {
        pts.iter().enumerate().for_each(|(k, &p)| go(k, p));
    } else {
        pts.iter().rev().enumerate().for_each(|(k, &p)| go(k, p));
    }
    ctx.close_path();
}

/// Adds a drop to the path.
fn drop(ctx: &CanvasRenderingContext2d, x: f64, y: f64, rx: f64, ry: f64) {
    ctx.move_to(x + rx, y);
    let _ = ctx.ellipse(x, y, rx, ry, 0.0, 0.0, TAU);
}

/// `rgb` that thins out to nothing `r` px from (x, y), from `a` (0..1) on.
fn fading(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), r: f64, rgb: &str, a: f64) -> Option<CanvasGradient> {
    let g = ctx.create_radial_gradient(x, y, 0.0, x, y, r).ok()?;
    for (at, k) in [(0.0, 1.0), (0.45, 0.85), (1.0, 0.0)] {
        g.add_color_stop(at, &format!("rgba({rgb},{})", a * k)).ok()?;
    }
    Some(g)
}

/// Fills the path with foam, a line round it that shows on any floor.
pub(super) fn foam(ctx: &CanvasRenderingContext2d, sea: &Sea) {
    ctx.set_stroke_style_str(sea.edge);
    ctx.set_line_width(sea.line);
    ctx.stroke();
    ctx.set_fill_style_str(sea.foam);
    ctx.fill();
}

/// A ring on the water, `w` px wide.
pub(super) fn ripple(ctx: &CanvasRenderingContext2d, sea: &Sea, (x, y): (f64, f64), r: f64, w: f64) {
    if w < 0.15 {
        return;
    }
    oval(ctx, x, y, r, r * FLAT, 0.0);
    ctx.set_stroke_style_str(sea.edge);
    ctx.set_line_width(w + sea.line);
    ctx.stroke();
    ctx.set_stroke_style_str(sea.foam);
    ctx.set_line_width(w);
    ctx.stroke();
}

/// The wake behind a fin that stands `out` (0..1) of the water, and the ripples
/// round one that keeps still.
pub(super) fn draw_wake(ctx: &CanvasRenderingContext2d, sea: &Sea, s: &Swim, out: f64, now: f64) {
    let calm = (1.0 - s.pace) * out;
    if calm > 0.05 {
        let alpha = ctx.global_alpha();
        for k in 0..2 {
            let f = (now / 1300.0 + k as f64 / 2.0).fract();
            ctx.set_global_alpha(alpha * calm * (1.0 - f));
            ripple(ctx, sea, floor(s.head.0, s.head.1), 13.0 + f * 19.0, 1.9 * (1.0 - f));
        }
        ctx.set_global_alpha(alpha);
    }
    for leg in s.legs() {
        draw_leg(ctx, sea, &s.line(leg, now));
    }
}

/// One leg of a wake.
fn draw_leg(ctx: &CanvasRenderingContext2d, sea: &Sea, line: &[Reach]) {
    if line.len() < 3 {
        return;
    }
    // all of it thins out toward its end
    let far = line.iter().map(|p| (p.at.0 - line[0].at.0).hypot(p.at.1 - line[0].at.1)).fold(24.0, f64::max) + 6.0;
    let (Some(water), Some(edge), Some(white)) = (fading(ctx, line[0].at, far, sea.trail.0, sea.trail.1), fading(ctx, line[0].at, far, sea.arms.0, 1.0), fading(ctx, line[0].at, far, sea.arms.1, 1.0)) else {
        return;
    };
    // the water between the arms
    let bank = |side: f64| line.iter().map(move |p| p.beside(side, p.water(), 0.0));
    let pool: Vec<(f64, f64)> = bank(1.0).chain(bank(-1.0).rev()).collect();
    poly(ctx, &pool);
    ctx.set_fill_style_canvas_gradient(&water);
    ctx.fill();
    // the arms, thinner and thinner, and a second, finer pair inside them
    ctx.begin_path();
    for side in [-1.0, 1.0] {
        let along = |sign: f64| line.iter().map(move |p| p.beside(side, p.arm().0 + sign * p.arm().1, 0.0));
        let shape: Vec<(f64, f64)> = along(1.0).chain(along(-1.0).rev()).collect();
        add(ctx, &shape);
        let inner: Vec<&Reach> = line.iter().filter(|p| (0.22..0.8).contains(&p.age)).collect();
        if inner.len() > 2 {
            let thin = |p: &Reach| 1.1 * (PI * (p.age - 0.22) / 0.58).sin();
            let along = |sign: f64| inner.iter().map(move |p| p.beside(side, p.arm().0 * 0.46 + sign * thin(p), 0.0));
            add(ctx, &along(1.0).chain(along(-1.0).rev()).collect::<Vec<_>>());
        }
        // crests outside: slivers that stay where they rose, and drift out
        for w in line.windows(2).filter(|w| (w[0].way / CREST).floor() != (w[1].way / CREST).floor()) {
            let (p, off) = (&w[1], w[1].arm().0 + 4.5 + 3.0 * w[1].age);
            let big = (PI * (p.age * 1.1 + 0.04).min(1.0)).sin();
            if big > 0.15 && off + 8.0 < p.room(side) {
                let long = 13.0 * big;
                let at = |k: f64, out: f64| p.beside(side, off + 5.0 * k * k * big + out, long * (k - 0.5));
                let bulge = |k: f64| 1.25 * big * (PI * k).sin();
                let ks = [0.0, 0.25, 0.5, 0.75, 1.0];
                add(ctx, &ks.iter().map(|&k| at(k, bulge(k))).chain(ks.iter().rev().map(|&k| at(k, -bulge(k)))).collect::<Vec<_>>());
            }
        }
    }
    ctx.set_stroke_style_canvas_gradient(&edge);
    ctx.set_line_width(sea.line);
    ctx.stroke();
    ctx.set_fill_style_canvas_gradient(&white);
    ctx.fill();
}

/// The foam round the foot of a fin at (x, y), in front of it: `side` as in
/// `Swim`, `big` (0..1) as the fin comes out.
pub(super) fn draw_foam(ctx: &CanvasRenderingContext2d, sea: &Sea, (x, y): (f64, f64), side: f64, pace: f64, big: f64, time: f64) {
    if big < 0.05 {
        return;
    }
    let half = (16.0 + 7.0 * side.abs().min(1.0)) * big;
    ctx.begin_path();
    for k in 0..9 {
        let u = k as f64 / 4.0 - 1.0;
        // more of it where the fin cuts in
        let bow = pace * (u * side).max(0.0);
        let r = (3.0 + 1.1 * (time / 120.0 + k as f64 * 2.3).sin() + 2.4 * bow) * big;
        drop(ctx, x + u * half, y + 4.0 * (1.0 - u * u).sqrt() - 1.4 * bow, r * 1.15, r * 0.85);
    }
    // spray off the edge that cuts the water
    for k in 0..3 {
        let f = (time / 330.0 + k as f64 / 3.0).fract();
        let r = 2.1 * (1.0 - f) * pace * side.abs().min(1.0) * big;
        if r > 0.3 {
            let far = half * 0.9 + f * (7.0 + 3.0 * k as f64);
            drop(ctx, x + side.signum() * far, y - 26.0 * f * (1.0 - f) * 1.6 - 2.0, r, r);
        }
    }
    foam(ctx, sea);
}

/// The rings a splash sends out over the water.
pub(super) fn draw_rings(ctx: &CanvasRenderingContext2d, sea: &Sea, s: &Splash, now: f64) {
    let t = s.age(now);
    for k in 0..3 {
        let f = (t - k as f64 * 0.13) / 0.74;
        if (0.0..1.0).contains(&f) {
            ripple(ctx, sea, floor(s.at.0, s.at.1), 9.0 + 36.0 * (1.0 - (1.0 - f).powi(2)), 3.8 * (1.0 - f));
        }
    }
}

/// How high the crown of a splash is over its rim at angle `a`: tall points with
/// round valleys between them, no two the same.
fn point(a: f64) -> f64 {
    let sharp = (0.5 + 0.5 * (a * 8.0).cos()).powf(1.7);
    (0.34 + 0.66 * sharp) * (0.84 + 0.16 * (a * 3.0 + 1.0).sin())
}

/// What a splash throws up: a crown of water, of which the half behind the hero is
/// drawn before it and the half in `front` after it, and drops that fall back.
pub(super) fn draw_crown(ctx: &CanvasRenderingContext2d, sea: &Sea, s: &Splash, front: bool, now: f64) {
    let t = s.age(now);
    if !(0.0..1.0).contains(&t) {
        return;
    }
    let (x, y) = floor(s.at.0, s.at.1);
    let f = t / 0.7;
    if f < 1.0 {
        // up at once, down slower, wider all the while
        let tall = 31.0 * (PI * f.powf(0.55)).sin();
        let (r, lip) = (14.0 + 9.0 * f, 1.16 + 0.34 * f);
        let from = if front { 0.0 } else { PI };
        const N: usize = 48;
        let angle = |k: usize| from + PI * k as f64 / N as f64;
        let rim = (0..=N).map(angle).map(|a| {
            let h = tall * point(a);
            let wide = r * (1.0 + (lip - 1.0) * h / 31.0 * 2.0);
            (x + a.cos() * wide, y + a.sin() * wide * FLAT - h)
        });
        let foot = (0..=N).rev().map(angle).map(|a| (x + a.cos() * r, y + a.sin() * r * FLAT + if front { 2.0 } else { 0.0 }));
        poly(ctx, &rim.chain(foot).collect::<Vec<_>>());
        ctx.set_stroke_style_str(sea.edge);
        ctx.set_line_width(sea.line);
        ctx.stroke();
        let g = ctx.create_linear_gradient(0.0, y - tall, 0.0, y + r * FLAT);
        let (top, low) = sea.crown[usize::from(!front)];
        let _ = g.add_color_stop(0.0, top);
        let _ = g.add_color_stop(1.0, low);
        ctx.set_fill_style_canvas_gradient(&g);
        ctx.fill();
        // foam where it leaves the water
        if front {
            ctx.begin_path();
            for k in 0..=8 {
                let a = PI * k as f64 / 8.0;
                let b = (2.2 + 1.2 * (k as f64 * 2.1).sin().abs()) * (1.0 - f * f);
                drop(ctx, x + a.cos() * r, y + a.sin() * r * FLAT + 1.0, b * 1.3, b);
            }
            foam(ctx, sea);
        }
    }
    // drops off its points
    ctx.begin_path();
    for k in 0..8 {
        let a = k as f64 * TAU / 8.0 + 0.12 * (k as f64 * 5.0).sin();
        if (a.sin() >= 0.0) != front {
            continue;
        }
        let (out, up) = (20.0 + 7.0 * ((k * 3) % 4) as f64, 118.0 + 22.0 * ((k * 5) % 4) as f64);
        let high = up * t * (1.0 - t * 1.08);
        let r = (1.7 + 0.5 * (k % 3) as f64) * (1.0 - t.powi(3));
        if high > 0.0 && r > 0.3 {
            drop(ctx, x + a.cos() * (15.0 + out * t), y + a.sin() * (15.0 + out * t) * FLAT - high, r, r * 1.2);
        }
    }
    foam(ctx, sea);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1.0 / 60.0;

    /// A fin that swims `(d, frames)` one after another, a cell in 12 frames.
    fn swum(legs: &[(Dir, u32)]) -> (Swim, f64) {
        let (mut at, mut now) = ((5.5, 5.5), 0.0);
        let mut s = Swim::new(at, legs[0].0, WAKE_MS);
        for &(d, frames) in legs {
            for _ in 0..frames {
                let (dx, dy) = d.delta();
                at = (at.0 + dx as f64 / 12.0, at.1 + dy as f64 / 12.0);
                now += FRAME * 1000.0;
                s.step(Some(at), d, true, now, FRAME);
            }
        }
        (s, now)
    }

    /// The leg of its wake that `s` is on.
    fn last(s: &Swim, now: f64) -> Vec<Reach> {
        s.legs().next().map(|leg| s.line(leg, now)).unwrap_or_default()
    }

    /// The wake starts at the fin, is as old as it may be at its end, opens on the way
    /// there and runs out thin.
    #[test]
    fn a_wake_opens_behind_the_fin() {
        let (s, now) = swum(&[(Dir::Right, 90)]);
        let line = last(&s, now);
        let (first, last) = (line[0], line[line.len() - 1]);
        assert_eq!(first.at, floor(s.head.0, s.head.1), "from the fin");
        assert!(last.at.0 < first.at.0 - 2.0 * T, "well behind it");
        assert!(line.windows(2).all(|w| w[0].age <= w[1].age && w[1].at.0 <= w[0].at.0), "older and older, further and further");
        assert!(last.arm().0 > first.arm().0 * 3.0 && last.arm().1 < 0.5, "open and thin at its end: {:?}", last.arm());
        let half = &line[line.len() / 2];
        assert!(half.water() > half.arm().0 * 0.95 && last.water() < last.arm().0 * 0.5, "the water fills it, and closes");
        assert!(line.iter().all(|p| (p.d.0 - 1.0).abs() < 1e-6 && p.d.1.abs() < 1e-6), "straight");
    }

    /// It follows the fin round a corner, and what it points along turns bit by bit.
    #[test]
    fn a_wake_bends_round_a_corner() {
        let (s, now) = swum(&[(Dir::Right, 40), (Dir::Down, 14)]);
        let line = last(&s, now);
        assert!(line[0].d.1 > 0.9 && line[line.len() - 1].d.0 > 0.9, "down now, and right before");
        for w in line.windows(2) {
            let turn = (w[0].d.0 * w[1].d.0 + w[0].d.1 * w[1].d.1).clamp(-1.0, 1.0).acos();
            assert!(turn < 0.6, "a kink of {turn:.2}");
        }
    }

    /// Under a crate it leaves no wake: that ends where the fin went in, and another leg
    /// starts where it comes out.
    #[test]
    fn a_wake_stops_at_a_crate() {
        let (mut s, mut now) = swum(&[(Dir::Right, 40)]);
        let inn = s.head.0;
        for k in 1..=24 {
            now += FRAME * 1000.0;
            s.step((k > 12).then_some((inn + k as f64 / 12.0, 5.5)), Dir::Right, true, now, FRAME);
        }
        let (new, old) = (s.line(1, now), s.line(0, now));
        assert!(new.len() > 5 && old.len() > 5 && s.legs().count() == 2);
        let at = |x: f64| floor(x, 5.5).0 + 0.5;
        assert!(new.iter().all(|r| r.at.0 > at(inn + 1.0)) && old.iter().all(|r| r.at.0 < at(inn)), "water under the crate");
    }

    /// Turning right back starts another leg; the one before stays where it was,
    /// straight, until the water is calm there.
    #[test]
    fn turning_back_starts_another_leg() {
        let (mut s, mut now) = swum(&[(Dir::Right, 40), (Dir::Left, 12)]);
        let ways: Vec<f64> = s.legs().map(|leg| s.line(leg, now)).map(|l| { assert!(l.len() > 5 && l.iter().all(|p| p.d.0 == l[0].d.0)); l[0].d.0 }).collect();
        assert_eq!(ways, [-1.0, 1.0]);
        let start = s.line(1, now).pop().unwrap();
        assert!(start.age < 0.5 && start.arm().1 == 0.0 && start.water() == 0.0, "from a point, though the water there is fresh");
        for _ in 0..(WAKE_MS / 1000.0 / FRAME) as u32 {
            now += FRAME * 1000.0;
            s.step(Some((s.head.0 - 1.0 / 12.0, s.head.1)), Dir::Left, true, now, FRAME);
        }
        assert_eq!(s.legs().count(), 1, "calm again");
    }

    /// Where the fin turns back on itself, the arm inside the bend closes up instead
    /// of folding over itself.
    #[test]
    fn a_wake_does_not_fold_in_a_tight_turn() {
        let mut worst = 0.0f64;
        for down in [4, 6, 8] {
            for left in 4..24 {
                let (s, now) = swum(&[(Dir::Right, 40), (Dir::Down, down), (Dir::Left, left)]);
                let line = last(&s, now);
                for (side, w) in [-1.0, 1.0].iter().flat_map(|&s| line.windows(2).map(move |w| (s, w))) {
                    let (a, b) = (w[0].beside(side, w[0].arm().0, 0.0), w[1].beside(side, w[1].arm().0, 0.0));
                    worst = worst.max((b.0 - a.0) * w[0].d.0 + (b.1 - a.1) * w[0].d.1);
                }
            }
        }
        assert!(worst < 3.5, "an arm runs {worst:.1} px the wrong way from one spot to the next");
    }

    /// The water comes up when the hero lands in it, not as it jumps, and at once
    /// when it comes out; then it is still again.
    #[test]
    fn a_splash_waits_for_the_hero() {
        let (down, up) = (Splash::new((5.5, 5.5), true, 1000.0), Splash::new((5.5, 5.5), false, 1000.0));
        assert!(down.age(1000.0 + HITS_AFTER / 2.0) < 0.0 && down.age(1000.0 + HITS_AFTER) == 0.0);
        const { assert!(HITS_AFTER < DIVE_MS, "before the hero is out of sight") };
        assert_eq!((up.age(1000.0), up.age(1000.0 + SPLASH_MS)), (0.0, 1.0));
    }

    /// The water calms down when the fin stops, and after it is gone.
    #[test]
    fn the_water_calms_down() {
        let (mut s, mut now) = swum(&[(Dir::Up, 60)]);
        let head = s.head;
        for frame in 0..(WAKE_MS / 1000.0 / FRAME) as u32 + 2 {
            now += FRAME * 1000.0;
            s.step(Some(head), Dir::Up, false, now, FRAME);
            assert!(frame > 20 || last(&s, now)[0].arm().0 < 4.5, "the arms still meet at the fin");
        }
        assert!(last(&s, now).len() < 3, "no wake round one that keeps still");
        let (mut s, mut now) = swum(&[(Dir::Up, 60)]);
        for _ in 0..(WAKE_MS / 1000.0 / FRAME) as u32 + 2 {
            now += FRAME * 1000.0;
            s.step(None, Dir::Up, false, now, FRAME);
        }
        assert!(s.trail.is_empty(), "nothing left of one that came out");
    }

    /// The server putting a fin elsewhere draws no wake across the board.
    #[test]
    fn a_correction_leaves_no_wake() {
        let (mut s, now) = swum(&[(Dir::Left, 60)]);
        s.step(Some((s.head.0 + 5.0, s.head.1)), Dir::Left, true, now + 16.0, FRAME);
        assert_eq!(s.trail.len(), 1);
    }

    /// A fin turns over from one side to the other without a jump.
    #[test]
    fn a_fin_turns_over_smoothly() {
        let (mut s, mut now) = swum(&[(Dir::Right, 30)]);
        assert!((s.side - 1.0).abs() < 0.01);
        for frame in 0..40 {
            let was = s.side;
            now += FRAME * 1000.0;
            s.step(Some(s.head), Dir::Left, true, now, FRAME);
            assert!((s.side - was).abs() < 0.5, "frame {frame}: {was:.2} to {:.2}", s.side);
        }
        assert!((s.side + 1.0).abs() < 0.02, "all the way round: {}", s.side);
    }
}
