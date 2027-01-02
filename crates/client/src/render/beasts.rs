//! Bosses that are bodies in motion (`crate::bosses`) on the board: what the game does
//! to one, told to its body frame by frame, and what it does to the sand.

use std::f64::consts::{FRAC_PI_4, PI};

use super::wake::{DUST, SAND, Splash, Swim};
use super::*;
use crate::bosses::{self, Body, Drive, What, beat};
use crate::rig::V3;
use crate::solid::{SP, flat};
use bb_sim::monsters::BOSS_HURT_TICKS;

/// How far under the middle of its cells the spot is that a boss stands on, and how
/// far over the line its feet are on, in cells.
const SPOT: f64 = 0.35;
const OVER_FEET: f64 = 0.9 - SPOT;
/// How much larger than a hero's its splashes are, its wake, and the foam at its fin; and
/// how long the wake lasts, in ms.
const SPLASH: f64 = 2.0;
const WAKE: f64 = 1.45;
const WAKE_LASTS: f64 = 1300.0;
const FOAM: f64 = 1.5;
/// It goes through the sand's surface this deep, in lengths of its body.
const SURFACE: f64 = 0.45;
/// How fast the sand of a storm goes round, in radians a second.
const GALE: f64 = 8.5;
/// Frames of a flash after a hit, and how white it starts.
const FLASH_TICKS: f64 = 11.0;
const FLASH: f64 = 0.8;
/// How long the dust under a hand lasts, in ms.
const DUST_MS: f64 = 380.0;

/// One boss's body, and what it leaves on the sand.
pub(super) struct Beast {
    id: u32,
    body: Box<dyn Body>,
    hp: i32,
    at: (i32, i32),
    tick: u32,
    v: (f64, f64),
    /// Its fin on its way under the sand, on a board whose cells are `WAKE` times as large,
    /// so that all of it is that much larger; the splashes likewise.
    swim: Swim,
    splashes: Vec<Splash>,
    deep: f64,
    /// Where on the board its hands have come down, when, and whether on the near side of it.
    dust: Vec<((f64, f64), f64, bool)>,
    /// How far round the sand of its storm has gone.
    gale: f64,
}

/// A place on the board, on one whose cells are `big` times as large, where a fin's foot
/// would be there; and back.
fn shrunk((gx, gy): (f64, f64), big: f64) -> (f64, f64) {
    (gx / big, gy / big - FIN_FOOT / T)
}

fn grown((gx, gy): (f64, f64), big: f64) -> (f64, f64) {
    (gx * big, (gy + FIN_FOOT / T) * big)
}

impl Beast {
    fn new(m: &Monster, body: Box<dyn Body>, tick: u32) -> Beast {
        let deep = body.deep();
        Beast { id: m.id, body, hp: m.hp as i32, at: (m.x, m.y), tick, v: (0.0, 0.0), swim: Swim::new(shrunk(spot(m), WAKE), m.facing, WAKE_LASTS), splashes: Vec::new(), deep, dust: Vec::new(), gale: 0.0 }
    }

    /// On by `dt` seconds to what `m` does at `now`.
    fn step(&mut self, st: &State, m: &Monster, now: f64, dt: f64) {
        let ticks = st.tick.wrapping_sub(self.tick);
        if ticks > 0 {
            let by = |a: i32, b: i32| units_to_tiles(a - b) * TICK_HZ as f64 / ticks as f64;
            let v = (by(m.x, self.at.0), by(m.y, self.at.1));
            // further than it can go is the server's word on where it is
            self.v = if ticks < 10 && v.0.hypot(v.1) < 8.0 { v } else { (0.0, 0.0) };
            (self.at, self.tick) = ((m.x, m.y), st.tick);
        }
        let d = Drive { v: self.v, hit: (m.hp as i32) < self.hp, look: prey(st, m), ..Drive::still(m) };
        self.hp = m.hp as i32;
        self.body.step(dt, &d);
        let (was, deep) = (self.deep, self.body.deep());
        self.deep = deep;
        if (was < SURFACE) != (deep < SURFACE) {
            self.splashes.push(Splash::new(shrunk(spot(m), SPLASH), false, now));
        }
        self.splashes.retain(|s| now - s.start < wake::SPLASH_MS);
        self.dust.retain(|d| now - d.1 < DUST_MS);
        let (x, y) = spot(m);
        self.dust.extend(self.body.landed().iter().map(|p| ((x + p.0, y + p.1), now, p.1 > 0.0)));
        let swims = (d.beat.what == What::Under).then(|| shrunk(spot(m), WAKE));
        self.swim.step(swims, m.facing, self.v != (0.0, 0.0), now, dt);
        self.gale += GALE * self.body.whirl() * dt;
    }

    /// Where on the board its fin has stirred up the sand.
    pub(super) fn places(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        self.swim.places().filter(|_| !self.swim.calm()).map(|at| grown(at, WAKE))
    }

    /// The shadow of all of it, as it stands: `m` is where.
    pub(super) fn draw_shadow(&self, ctx: &CanvasRenderingContext2d, m: &Monster, color: &str) {
        let at = spot(m);
        shade(ctx, &*self.body, pos(at.0, at.1), color);
    }

    /// The sand its hands throw up as they come down: puffs that run apart along the floor.
    fn draw_dust(&self, ctx: &CanvasRenderingContext2d, front: bool, now: f64) {
        if self.dust.iter().all(|d| d.2 != front) {
            return;
        }
        // it digs with its hands: what treads on points stirs up less
        let (big, of) = if self.body.digs() { (1.0, &SAND) } else { (0.6, &DUST) };
        ctx.begin_path();
        for &((gx, gy), start, _) in self.dust.iter().filter(|d| d.2 == front) {
            let (k, (x, y)) = (((now - start) / DUST_MS).clamp(0.0, 1.0), pos(gx, gy));
            for n in 0..5 {
                let (s, c) = (PI * (n as f64 + 0.5) / 5.0 + 0.3 * (gx * 7.0).sin()).sin_cos();
                let far = (8.0 + 15.0 * (1.0 - (1.0 - k).powi(3))) * big;
                let r = 5.4 * big * (1.0 - k).sqrt() * if n % 2 == 0 { 1.0 } else { 0.72 };
                let (px, py) = (x + c * far, y + s * far * 0.5 - 5.0 * k);
                ctx.move_to(px + r, py);
                let _ = ctx.arc(px, py, r, 0.0, TAU);
            }
        }
        wake::foam(ctx, of);
    }

    /// The trail of its fin.
    pub(super) fn draw_furrow(&self, ctx: &CanvasRenderingContext2d, now: f64) {
        if !self.swim.calm() {
            larger(ctx, WAKE, || wake::draw_wake(ctx, &SAND, &self.swim, 1.0, now));
        }
    }
}

/// The shadow of `body` over (x, y).
pub(super) fn shade(ctx: &CanvasRenderingContext2d, body: &dyn Body, (x, y): (f64, f64), color: &str) {
    ctx.begin_path();
    for line in body.cast() {
        for (k, &((ax, ay), a)) in line.iter().enumerate() {
            if a > 0.0 {
                ctx.move_to(x + (ax + a) * T, y + ay * T);
                let _ = ctx.ellipse(x + ax * T, y + ay * T, a * T, a * SP * T, 0.0, 0.0, TAU);
            }
            // and what is between it and the next, turned the way the spots are, for the two
            // would cut holes in one another
            let Some(&((bx, by), b)) = line.get(k + 1).filter(|s| s.1 + a > 0.0) else { continue };
            let (dx, dy) = (bx - ax, (by - ay) / SP);
            let far = dx.hypot(dy).max(1e-6);
            let (nx, ny) = (-dy / far, dx / far);
            let at = |(px, py): (f64, f64), r: f64| (x + (px + nx * r) * T, y + (py + ny * r * SP) * T);
            for (n, (px, py)) in [at((ax, ay), a), at((ax, ay), -a), at((bx, by), -b), at((bx, by), b)].into_iter().enumerate() {
                if n == 0 { ctx.move_to(px, py) } else { ctx.line_to(px, py) }
            }
            ctx.close_path();
        }
    }
    ctx.set_fill_style_str(color);
    ctx.fill();
}

/// Where on the board a boss's body stands.
fn spot(m: &Monster) -> (f64, f64) {
    (units_to_tiles(m.x), units_to_tiles(m.y) + SPOT)
}

/// The nearest hero it can see, from it.
fn prey(st: &State, m: &Monster) -> Option<(f64, f64)> {
    let on = st.players.iter().filter(|p| p.alive && p.layer == Level::Ground && !p.burrowing());
    on.map(|p| (units_to_tiles(p.x - m.x), units_to_tiles(p.y - m.y) - SPOT)).min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
}

/// The spot on the screen a body is over whose feet are along (x, y).
pub(super) fn over((x, y): (f64, f64)) -> (f64, f64) {
    (x, y - OVER_FEET * T)
}

/// Draws on a board whose cells are `big` times as large.
fn larger(ctx: &CanvasRenderingContext2d, big: f64, draw: impl FnOnce()) {
    ctx.save();
    let _ = ctx.translate(OX, OY);
    let _ = ctx.scale(big, big);
    let _ = ctx.translate(-OX, -OY);
    draw();
    ctx.restore();
}

impl Fx {
    /// Moves the bosses that have a body on to `v.time`, `dt` seconds after the last frame.
    pub(super) fn stir(&mut self, v: &View, dt: f64) {
        let st = v.st;
        self.beasts.retain(|b| st.monsters.iter().any(|m| m.id == b.id && m.big()));
        for m in st.monsters.iter().filter(|m| m.big()) {
            if !self.beasts.iter().any(|b| b.id == m.id) {
                let Some(body) = bosses::body(monsters::boss_of(st.theme).kind, &Drive::still(m)) else { continue };
                self.beasts.push(Beast::new(m, body, st.tick));
            }
            if let Some(b) = self.beasts.iter_mut().find(|b| b.id == m.id) {
                b.step(st, m, v.time, dt);
            }
        }
    }

    pub(super) fn beast(&self, id: u32) -> Option<&Beast> {
        self.beasts.iter().find(|b| b.id == id)
    }
}

/// Draws boss `m`, its feet along (x, y), if it is one with a body: the one in `fx`, or
/// for a picture one that holds still.
pub(super) fn draw(ctx: &CanvasRenderingContext2d, m: &Monster, look: &monsters::Boss, fx: &Fx, (x, y): (f64, f64), time: f64) -> bool {
    let (x, y) = over((x, y));
    let known = fx.beast(m.id);
    let posed = if known.is_none() { bosses::posed(look.kind, m) } else { None };
    let Some(body) = known.map(|b| &*b.body).or(posed.as_deref()) else { return false };
    let gale = known.map_or(time / 1000.0 * GALE, |b| b.gale);
    let beat = beat(m.act);
    let whirl = body.whirl();
    larger(ctx, SPLASH, || known.iter().flat_map(|b| &b.splashes).for_each(|s| wake::draw_rings(ctx, &SAND, s, time)));
    let crowns = |front: bool| {
        for s in known.iter().flat_map(|b| &b.splashes) {
            larger(ctx, SPLASH, || wake::draw_crown(ctx, &SAND, s, front, time));
        }
    };

    let dust = |front: bool| known.iter().for_each(|b| b.draw_dust(ctx, front, time));

    if body.digs() && matches!(beat.what, What::Rise | What::Land) && beat.left > 0.1 {
        boil(ctx, (x, y), beat.k, time);
    }
    crowns(false);
    if whirl > 0.02 {
        storm(ctx, (x, y), whirl, gale, false);
        sweeps(ctx, (x, y), body.tips(), whirl, false);
    }
    dust(false);
    ctx.save();
    let _ = ctx.translate(x, y);
    let _ = ctx.scale(T, T);
    body.draw(ctx, white(m));
    ctx.restore();
    dust(true);
    if whirl > 0.02 {
        sweeps(ctx, (x, y), body.tips(), whirl, true);
        storm(ctx, (x, y), whirl, gale, true);
    }
    if let (What::Under, Some(b)) = (beat.what, known) {
        ctx.save();
        let _ = ctx.translate(x, y + 2.0);
        let _ = ctx.scale(FOAM, FOAM);
        let out = ((b.deep - SURFACE) / 0.5).clamp(0.0, 1.0);
        wake::draw_foam(ctx, &SAND, (0.0, 0.0), b.swim.side, b.swim.pace, out, time);
        ctx.restore();
    }
    crowns(true);

    let (hx, hy) = flat(body.head());
    let (hx, hy) = (x + hx * T, y + hy * T);
    match beat.what {
        What::Dazed => {
            ctx.save();
            let _ = ctx.translate(hx, hy);
            let _ = ctx.scale(1.35, 1.35);
            monsters::dizzy_stars(ctx, 0.0, 4.0, time / 1000.0);
            ctx.restore();
        }
        What::Roar if beat.k > 0.25 => monsters::sound_waves(ctx, hx, hy + 20.0, 0.0, 66.0, time / 1000.0),
        What::Dying if beat.k > 0.4 => {
            for s in [-1.0, 1.0] {
                monsters::puffs(ctx, look.smoke, x + s * 34.0, y + 6.0, time / 500.0 + s, 3, 9.0, 34.0);
            }
        }
        _ => {}
    }
    true
}

/// How white it is: it flashes once as it is hit, and glimmers while nothing hurts it.
fn white(m: &Monster) -> f64 {
    let since = BOSS_HURT_TICKS.saturating_sub(m.hurt) as f64;
    match m.hurt {
        0 => 0.0,
        _ => (FLASH * (1.0 - since / FLASH_TICKS)).max(0.16 * (since * FRAC_PI_4 / 4.0).sin().powi(2)),
    }
}

/// The sand over a boss about to come up, `k` (0..1) of the way there: rings run
/// together and grains leap, more and more.
fn boil(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), k: f64, time: f64) {
    for n in 0..3 {
        let f = (time / 620.0 + n as f64 / 3.0).fract();
        ctx.set_global_alpha(f * (0.25 + 0.75 * k));
        wake::ripple(ctx, &SAND, (x, y), (1.0 - f) * (30.0 + 26.0 * k) + 6.0, 1.0 + 3.0 * f * k);
    }
    ctx.set_global_alpha(1.0);
    ctx.begin_path();
    for n in 0..12 {
        let f = (time / 380.0 + n as f64 * 0.618).fract();
        let (s, c) = (n as f64 * 2.4).sin_cos();
        let far = (8.0 + 30.0 * ((n * 7) % 12) as f64 / 12.0) * (0.6 + 0.4 * k);
        let r = (1.4 + 2.2 * k) * (1.0 - 0.5 * f);
        let (gx, gy) = (x + c * far, y + s * far * SP - 4.0 * f * (1.0 - f) * (8.0 + 30.0 * k));
        ctx.move_to(gx + r, gy);
        let _ = ctx.arc(gx, gy, r, 0.0, TAU);
    }
    wake::foam(ctx, &SAND);
}

// ---------------------------------------------------------------- the storm

/// Rings of sand one over another: how high, and how wide, in px.
const RINGS: usize = 8;
const HIGH: f64 = 92.0;

fn ring(level: f64) -> (f64, f64) {
    (level * HIGH, 46.0 + 30.0 * level.powf(0.85))
}

/// The parts of the angles from `a` on for `long` that are in front (over 0 to π), or behind.
fn half(a: f64, long: f64, front: bool) -> Vec<(f64, f64)> {
    let from = if front { 0.0 } else { PI };
    let turn = ((a - from) / TAU).floor() * TAU + from;
    [turn, turn + TAU].iter().map(|&s| (a.max(s), (a + long).min(s + PI))).filter(|(p, q)| q - p > 0.02).collect()
}

/// Adds what is in front, or behind, of a sickle to the path: round (x, y) at radius `r`
/// from angle `a` on for `long`, `wide` in its middle; `lean` (0..1) puts the middle
/// further on.
fn sickle(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), r: f64, (a, long): (f64, f64), wide: f64, lean: f64, front: bool) {
    for (p, q) in half(a, long, front) {
        // as many corners as it takes to look round: half a px off
        let n = ((q - p) * r.sqrt() / 2.0).ceil().max(2.0) as usize;
        let edge = |k: usize, side: f64| {
            let at = p + (q - p) * k as f64 / n as f64;
            let u = ((at - a) / long).clamp(0.0, 1.0);
            let far = r + side * wide * (PI * u.powf(1.0 + lean)).sin().max(0.0).powf(0.8);
            (x + at.cos() * far, y + at.sin() * far * SP * 0.8)
        };
        for (k, (px, py)) in (0..=n).map(|k| edge(k, 1.0)).chain((0..=n).rev().map(|k| edge(k, -1.0))).enumerate() {
            if k == 0 { ctx.move_to(px, py) } else { ctx.line_to(px, py) }
        }
        ctx.close_path();
    }
}

/// The half of a sandstorm behind the one that makes it, or in front: `k` (0..1) of its
/// full strength, gone round by `gale`.
fn storm(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), k: f64, gale: f64, front: bool) {
    let grow = 0.55 + 0.45 * k;
    // dust in the air
    let wall = |side: f64| (0..=6).map(move |n| {
        let (up, r) = ring(n as f64 / 6.0);
        (x + side * r * grow * (1.0 + 0.04 * (gale * 0.7 + n as f64 * 1.7).sin()), y - up * grow)
    });
    let around = |level: f64, from: f64| (0..=10).map(move |n| {
        let ((up, r), a) = (ring(level), from + PI * n as f64 / 10.0);
        (x + a.cos() * r * grow, y - up * grow + a.sin() * r * grow * SP * 0.8)
    });
    let (top, foot) = if front { (PI * 2.0, 0.0) } else { (PI, 0.0) };
    let haze: Vec<(f64, f64)> = wall(-1.0).chain(around(1.0, if front { PI } else { top })).chain(wall(1.0).collect::<Vec<_>>().into_iter().rev()).chain(around(0.0, foot)).collect();
    poly(ctx, &haze);
    ctx.set_fill_style_str(&format!("rgba(236,190,112,{:.3})", if front { 0.24 } else { 0.42 } * k));
    ctx.fill();
    // bands of it going round, the lower ones faster
    for (color, wide, shift) in [("164,103,40", 8.6, 0.0), ("231,184,105", 6.4, 0.06), ("255,238,196", 2.2, 0.15)] {
        ctx.begin_path();
        for n in 0..RINGS {
            let level = n as f64 / (RINGS - 1) as f64;
            let (up, r) = ring(level);
            let turn = gale * (1.15 - 0.35 * level) + n as f64 * 2.1;
            let sway = (gale * 0.31 + level * 3.0).sin() * 5.0 * level;
            // the light catches one in two
            for s in 0..if wide < 3.0 { 1 } else { 2 } {
                let long = 1.9 + 0.5 * ((n + s) % 3) as f64;
                let a = turn + s as f64 * PI + shift;
                sickle(ctx, (x + sway * k, y - up * grow), r * grow * (1.0 + 0.10 * s as f64), (a, long * (1.0 - shift)), wide * k * (0.75 + 0.45 * level), 0.35, front);
            }
        }
        ctx.set_fill_style_str(&format!("rgba({color},{:.3})", 0.86 * k));
        ctx.fill();
    }
    // clouds of dust running round its foot
    ctx.begin_path();
    for n in 0..22 {
        let a = gale * 0.8 + n as f64 * TAU / 22.0;
        let (s, c) = a.sin_cos();
        if (s >= 0.0) == front {
            let far = (56.0 + 5.0 * ((n * 5) % 4) as f64) * grow;
            let r = (4.8 + 1.9 * ((n * 7) % 4) as f64) * k;
            let (px, py) = (x + c * far, y + 6.0 + s * far * SP * 0.8);
            ctx.move_to(px + r * 1.25, py);
            let _ = ctx.ellipse(px, py, r * 1.25, r, 0.0, 0.0, TAU);
        }
    }
    wake::foam(ctx, &SAND);
    // grains flung off
    ctx.begin_path();
    for n in 0..10 {
        let f = (gale * 0.11 + n as f64 * 0.618).fract();
        let a = gale * 0.9 + n as f64 * 2.4;
        let (s, c) = a.sin_cos();
        if (s >= 0.0) == front {
            let far = (60.0 + 34.0 * f) * grow;
            let r = 2.4 * (1.0 - f) * k;
            let (px, py) = (x + c * far, y - (14.0 + 74.0 * ((n * 7) % 10) as f64 / 10.0) * grow + s * far * SP * 0.8);
            ctx.move_to(px + r, py);
            let _ = ctx.arc(px, py, r, 0.0, TAU);
        }
    }
    ctx.set_fill_style_str(&format!("rgba(150,94,36,{:.3})", 0.9 * k));
    ctx.fill();
}

/// The light its claws and its tail draw through the storm, the half behind it or in front.
fn sweeps(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), tips: Vec<V3>, k: f64, front: bool) {
    for (wide, color, back) in [(7.0, "34,190,84", 1.45), (3.6, "150,255,90", 1.10), (1.3, "240,255,205", 0.70)] {
        ctx.begin_path();
        for &[tx, ty, tz] in &tips {
            let (r, a) = (tx.hypot(ty) * T, ty.atan2(tx));
            let long = back * k;
            sickle(ctx, (x, y - tz * crate::solid::CP * T), r, (a - long, long), wide * k, 1.6, front);
        }
        ctx.set_fill_style_str(&format!("rgba({color},{:.3})", 0.8 * k));
        ctx.fill();
    }
}

// ---------------------------------------------------------------- its picture

thread_local! {
    /// The face of the last boss asked for, calm or angry, drawn once.
    static FACE: RefCell<Option<((bb_sim::Boss, bool), HtmlCanvasElement)>> = const { RefCell::new(None) };
}

/// The face of boss `look` in a box of `size` px round (x, y), if it is one with a body.
pub(super) fn icon(ctx: &CanvasRenderingContext2d, look: &monsters::Boss, angry: bool, (x, y): (f64, f64), size: f64) -> bool {
    FACE.with(|face| {
        let mut face = face.borrow_mut();
        if face.as_ref().is_none_or(|f| f.0 != (look.kind, angry)) {
            *face = picture(look, angry).map(|p| ((look.kind, angry), p));
        }
        let Some((_, picture)) = face.as_ref() else { return false };
        ctx.draw_image_with_html_canvas_element_and_dw_and_dh(picture, x - size / 2.0, y - size / 2.0, size, size).is_ok()
    })
}

fn picture(look: &monsters::Boss, angry: bool) -> Option<HtmlCanvasElement> {
    const SIDE: f64 = 112.0;
    // cells across it
    const SHOWS: f64 = 1.25;
    let mut m = sheets::sample(Kind::Boss, Dir::Down, Act::Roam);
    if angry {
        m.hp = 1;
    }
    let body = bosses::posed(look.kind, &m)?;
    let canvas: HtmlCanvasElement = web_sys::window()?.document()?.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(SIDE as u32);
    canvas.set_height(SIDE as u32);
    let c: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let (hx, hy) = flat(body.head());
    let _ = c.scale(SIDE / SHOWS, SIDE / SHOWS);
    let _ = c.translate(SHOWS / 2.0 - hx, SHOWS / 2.0 - hy - 0.12);
    body.draw(&c, 0.0);
    Some(canvas)
}
