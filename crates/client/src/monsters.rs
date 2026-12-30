//! The monsters and the bosses of the boss mode, drawn like the heroes: flat
//! vector shapes with thick ink outlines and a shade on the lower right,
//! around their feet at (x, y). All of them are original designs: a jelly,
//! a grumpy mushroom, a bee, an armoured beetle, the scorpion's sand twister
//! and the bosses: the volcano turtle and, only as generated art, the iceberg
//! crab, the jungle leopard, the meadow mole, the clockwork beetle, the lily
//! hippo and the sand scorpion. Each of the last four has two cells of its
//! own for its own move, where the turtle and the crab have their shell.

use std::f64::consts::{PI, TAU};

use bb_sim::monsters::{
    BOSS_DYING_TICKS, BOSS_HURT_TICKS, CROUCH_TICKS, DAZED_TICKS, DIG_TICKS, DYING_TICKS, ERUPT_TICKS, FROST_CHARGE, LAND_TICKS, LEAP_TICKS, RISE_TICKS,
    ROAR_TICKS, SPIN_TICKS, SPRAY_CHARGE, STOMP_TICKS, SWIRL_TICKS, ZAP_CHARGE,
};
use bb_sim::{Act, Dir, Kind, Monster};
use web_sys::CanvasRenderingContext2d;

use crate::sprites::{self, Sheet};
use crate::style::{GOLD, INK, ORANGE, circle, inked, oval, poly, rrect, star};

type Ctx = CanvasRenderingContext2d;

const LW: f64 = 2.4;
/// Size of the small monsters next to the heroes.
const SMALL: f64 = 1.15;
/// How high the boss starts its drop, px.
pub const LAND_HEIGHT: f64 = 320.0;
/// How high a pounce goes, px.
const LEAP_HEIGHT: f64 = 90.0;

/// One frame of a monster, worked out from its state and the clock.
struct Frame {
    /// Where the eyes look: -1..1 on each axis.
    look: (f64, f64),
    back: bool,
    /// Facing right: mirrored where the shape is not symmetric.
    flip: bool,
    side: bool,
    moving: bool,
    /// Walk cycle 0..1.
    phase: f64,
    /// Seconds, offset per monster.
    t: f64,
    /// Flashing white after a hit.
    pale: bool,
}

impl Frame {
    fn new(m: &Monster, time: f64) -> Frame {
        let look = match m.facing {
            Dir::Down => (0.0, 0.45),
            Dir::Up => (0.0, -0.6),
            Dir::Left => (-1.0, 0.1),
            Dir::Right => (1.0, 0.1),
        };
        Frame {
            look,
            back: m.facing == Dir::Up,
            flip: m.facing == Dir::Right,
            side: matches!(m.facing, Dir::Left | Dir::Right),
            moving: m.moving,
            phase: (m.walk % 24) as f64 / 24.0,
            t: time / 1000.0 + m.id as f64 * 1.37,
            pale: m.hurt > 0 && (m.hurt / 4).is_multiple_of(2),
        }
    }

    fn color<'a>(&self, c: &'a str) -> &'a str {
        if self.pale { "#ffffff" } else { c }
    }

    /// -1 when facing left, 1 right, 0 otherwise.
    fn dir(&self) -> f64 {
        if !self.side {
            0.0
        } else if self.flip {
            1.0
        } else {
            -1.0
        }
    }
}

/// Fills `shape` with `fill` over a `shade` on its lower right, then inks
/// it.
fn shaded(c: &Ctx, shape: &dyn Fn(&Ctx), fill: &str, shade: &str) {
    shape(c);
    c.set_fill_style_str(shade);
    c.fill();
    c.save();
    c.clip();
    let _ = c.translate(-2.6, -2.4);
    shape(c);
    c.set_fill_style_str(fill);
    c.fill();
    c.restore();
    shape(c);
    c.set_stroke_style_str(INK);
    c.set_line_width(LW);
    c.stroke();
}

fn fill(c: &Ctx, color: &str) {
    c.set_fill_style_str(color);
    c.fill();
}

fn stroke(c: &Ctx, color: &str, width: f64) {
    c.set_stroke_style_str(color);
    c.set_line_width(width);
    c.set_line_cap("round");
    c.stroke();
    c.set_line_cap("butt");
}

fn seg(c: &Ctx, (x0, y0): (f64, f64), (x1, y1): (f64, f64), width: f64) {
    c.begin_path();
    c.move_to(x0, y0);
    c.line_to(x1, y1);
    stroke(c, INK, width);
}

/// A round eye looking along `look`.
fn eye(c: &Ctx, x: f64, y: f64, r: f64, look: (f64, f64), white: &str) {
    circle(c, x, y, r);
    inked(c, white, 1.8);
    let (px, py) = (x + look.0 * r * 0.36, y + look.1 * r * 0.36);
    circle(c, px, py, r * 0.52);
    fill(c, INK);
    circle(c, px + r * 0.2, py - r * 0.22, r * 0.17);
    fill(c, "#ffffff");
}

/// Two crossed strokes for a dazed or dying eye.
fn dizzy_eye(c: &Ctx, x: f64, y: f64, r: f64) {
    seg(c, (x - r, y - r), (x + r, y + r), 2.2);
    seg(c, (x - r, y + r), (x + r, y - r), 2.2);
}

/// A frowning brow over an eye at (x, y), slanting down toward `inner`.
fn brow(c: &Ctx, x: f64, y: f64, r: f64, inner: f64) {
    seg(c, (x - inner * r * 1.1, y - r * 1.55), (x + inner * r * 0.9, y - r * 1.05), 2.8);
}

/// Smoke puffs drifting from (x, y) as the clock runs.
#[allow(clippy::too_many_arguments)]
fn puffs(c: &Ctx, color: &str, x: f64, y: f64, t: f64, n: usize, size: f64, rise: f64) {
    for k in 0..n {
        let p = (t * 0.6 + k as f64 / n as f64).fract();
        let (px, py) = (x + (p * 5.0 + k as f64 * 2.1).sin() * 6.0, y - p * rise);
        c.set_global_alpha((1.0 - p) * 0.9);
        circle(c, px, py, size * (0.5 + p * 0.7));
        inked(c, color, 1.6);
    }
    c.set_global_alpha(1.0);
}

/// A burst of little clouds, `p` (0..1) of the way through.
fn poof(c: &Ctx, x: f64, y: f64, p: f64, reach: f64) {
    c.set_global_alpha((1.0 - p).clamp(0.0, 1.0));
    for k in 0..7 {
        let a = k as f64 / 7.0 * TAU + 0.4;
        let d = reach * (0.3 + p * 0.9);
        circle(c, x + a.cos() * d, y + a.sin() * d * 0.6 - p * 10.0, (7.0 - p * 4.0).max(1.0));
        inked(c, "#f4efe8", 1.6);
    }
    c.set_global_alpha(1.0);
}

/// Draws monster `m` with its feet at (x, y). `look` is the boss of its map.
pub fn draw_monster(c: &Ctx, m: &Monster, look: &Boss, x: f64, y: f64, time: f64) {
    let f = Frame::new(m, time);
    if m.big() {
        return boss(c, m, look, &f, x, y, time);
    }
    c.save();
    let _ = c.translate(x, y);
    let _ = c.scale(SMALL, SMALL);
    let _ = c.translate(-x, -y);
    small_at(c, m, f, x, y);
    c.restore();
}

fn small_at(c: &Ctx, m: &Monster, f: Frame, x: f64, y: f64) {
    if let Act::Dying(left) = m.act {
        let p = 1.0 - left as f64 / DYING_TICKS as f64;
        c.save();
        c.set_global_alpha((1.0 - p * 1.6).clamp(0.0, 1.0));
        let _ = c.translate(x, y);
        let _ = c.scale(1.0 + p * 0.5, (1.0 - p * 1.4).max(0.15));
        let _ = c.translate(-x, -y);
        small(c, m, &Frame { pale: true, ..f }, x, y);
        c.restore();
        poof(c, x, y - 12.0, p, 18.0);
        return;
    }
    small(c, m, &f, x, y);
}

fn small(c: &Ctx, m: &Monster, f: &Frame, x: f64, y: f64) {
    match m.kind {
        Kind::Slime => slime(c, f, x, y),
        Kind::Shroom => shroom(c, f, x, y),
        Kind::Bee => bee(c, f, x, y),
        Kind::Beetle => beetle(c, f, x, y, m.hp < m.max_hp),
        Kind::Twister => twister(c, f, m, x, y),
        Kind::Boss => {}
    }
}

/// A sand twister: a spinning funnel of sand, its tip on (x, y), leaning
/// the way it goes.
fn twister(c: &Ctx, f: &Frame, m: &Monster, x: f64, y: f64) {
    let t = f.t;
    let lean = f.look.0 * 5.0;
    // dust round its foot
    for k in 0..5 {
        let a = t * 7.0 + k as f64 / 5.0 * TAU;
        circle(c, x + a.cos() * 13.0, y - 2.0 + a.sin() * 4.0, 2.6);
        inked(c, f.color("#e9cf9c"), 1.2);
    }
    // stacked rings, widest at the top
    for k in 0..5 {
        let up = k as f64 * 8.5;
        let wob = (t * 6.0 + k as f64 * 0.9).sin() * (2.0 + k as f64);
        let (cx, cy) = (x + wob + lean * k as f64 / 4.0, y - 6.0 - up);
        let (rx, ry) = (6.0 + k as f64 * 3.6, 3.4 + k as f64 * 0.9);
        oval(c, cx, cy, rx, ry, 0.0);
        inked(c, f.color(if k % 2 == 0 { "#e2b56a" } else { "#f0cf8e" }), 2.0);
        // a streak going round
        let a = t * 11.0 + k as f64 * 1.3;
        c.begin_path();
        let _ = c.ellipse(cx, cy, rx * 0.7, ry * 0.6, 0.0, a, a + 1.4);
        stroke(c, f.color("#a8742e"), 1.6);
    }
    // grit flying off the top
    for k in 0..3 {
        let p = (t * 1.4 + k as f64 / 3.0).fract();
        let a = k as f64 * 2.1 + t;
        circle(c, x + a.cos() * (16.0 + p * 10.0), y - 44.0 - p * 10.0, 1.8);
        fill(c, if m.hurt > 0 { "#ffffff" } else { "#a8742e" });
    }
}

/// How high a monster's body is above its feet, for shadows and labels.
pub fn hover(m: &Monster, time: f64) -> f64 {
    match m.kind {
        Kind::Bee => 14.0 + (time / 200.0 + m.id as f64).sin() * 2.5,
        Kind::Boss => match m.act {
            Act::Land(left) => (left as f64 / LAND_TICKS as f64).powi(2) * LAND_HEIGHT,
            Act::Pounce { t, .. } if m.airborne() => {
                let k = t as f64 / LEAP_TICKS as f64;
                4.0 * k * (1.0 - k) * LEAP_HEIGHT
            }
            _ => 0.0,
        },
        _ => 0.0,
    }
}

fn slime(c: &Ctx, f: &Frame, x: f64, y: f64) {
    let wob = if f.moving { (f.phase * TAU).sin() } else { (f.t * 3.0).sin() * 0.5 };
    let h = 24.0 * (1.0 + 0.13 * wob);
    let w = 34.0 * (1.0 - 0.08 * wob);
    let dome = |c: &Ctx| {
        c.begin_path();
        c.move_to(x - w / 2.0, y);
        c.bezier_curve_to(x - w / 2.0 - 1.5, y - h * 0.75, x - w * 0.3, y - h, x, y - h);
        c.bezier_curve_to(x + w * 0.3, y - h, x + w / 2.0 + 1.5, y - h * 0.75, x + w / 2.0, y);
        c.quadratic_curve_to(x, y + 3.5, x - w / 2.0, y);
        c.close_path();
    };
    shaded(c, &dome, f.color("#86d86a"), f.color("#57b145"));
    oval(c, x - w * 0.22, y - h * 0.7, w * 0.12, h * 0.1, -0.6);
    fill(c, "rgba(255,255,255,0.85)");
    circle(c, x - w * 0.04, y - h * 0.86, 1.6);
    fill(c, "rgba(255,255,255,0.85)");
    if f.back {
        return;
    }
    let dx = f.look.0 * 3.5;
    let ey = y - h * 0.5;
    for s in [-1.0, 1.0] {
        eye(c, x + s * 6.5 + dx, ey, 4.4, f.look, "#ffffff");
        brow(c, x + s * 6.5 + dx, ey, 4.4, -s);
    }
    // a grumpy mouth with one fang
    let my = y - h * 0.17;
    c.begin_path();
    c.move_to(x - 4.5 + dx, my + 1.0);
    c.quadratic_curve_to(x + dx, my - 2.5, x + 4.5 + dx, my + 1.0);
    stroke(c, INK, 2.0);
    poly(c, &[(x + 1.0 + dx, my - 1.1), (x + 3.4 + dx, my - 0.3), (x + 2.3 + dx, my + 2.6)]);
    inked(c, "#ffffff", 1.2);
}

fn shroom(c: &Ctx, f: &Frame, x: f64, y: f64) {
    let step = if f.moving { (f.phase * TAU).sin() } else { 0.0 };
    let bob = if f.moving { step.abs() * 2.2 } else { (f.t * 2.4).sin() * 0.6 };
    let dir = f.dir();
    for (k, s) in [(-1.0, step), (1.0, -step)] {
        oval(c, x + k * 6.5 + dir * 2.0, y - 2.0 - s.max(0.0) * 3.5, 5.0, 3.2, 0.0);
        inked(c, f.color("#b47c4a"), LW * 0.85);
    }
    let top = y - 26.0 - bob;
    let stem = |c: &Ctx| rrect(c, x - 10.5, top + 5.0, 21.0, 18.0 + bob * 0.5, 8.0);
    shaded(c, &stem, f.color("#fbe6c4"), f.color("#e6c391"));
    if !f.back {
        let dx = f.look.0 * 2.5 + dir * 1.5;
        let ey = top + 13.5;
        for s in [-1.0, 1.0] {
            eye(c, x + s * 4.6 + dx, ey, 3.1, f.look, "#ffffff");
        }
        // one big frowning brow across both eyes
        c.begin_path();
        c.move_to(x - 9.0 + dx, ey - 6.5);
        c.line_to(x + dx, ey - 3.6);
        c.line_to(x + 9.0 + dx, ey - 6.5);
        stroke(c, INK, 2.6);
        c.begin_path();
        c.move_to(x - 3.0 + dx, ey + 6.5);
        c.quadratic_curve_to(x + dx, ey + 4.0, x + 3.0 + dx, ey + 6.5);
        stroke(c, INK, 1.9);
    }
    let cap = |c: &Ctx| {
        c.begin_path();
        c.move_to(x - 19.5, top + 9.0);
        c.bezier_curve_to(x - 21.0, top - 13.0, x + 21.0, top - 13.0, x + 19.5, top + 9.0);
        c.quadratic_curve_to(x, top + 13.5, x - 19.5, top + 9.0);
        c.close_path();
    };
    shaded(c, &cap, f.color("#ef5545"), f.color("#c2372d"));
    for (sx, sy, rx, ry) in [(-9.0, -1.0, 4.4, 3.2), (6.0, -4.5, 5.2, 3.6), (13.5, 3.5, 2.7, 2.2), (-14.5, 5.5, 2.5, 2.0), (0.5, 5.0, 3.0, 2.3)] {
        oval(c, x + sx, top + sy, rx, ry, 0.0);
        inked(c, "#ffffff", 1.3);
    }
}

fn bee(c: &Ctx, f: &Frame, x: f64, y: f64) {
    let lift = 14.0 + (f.t * 5.0).sin() * 2.5;
    let cy = y - lift - 10.0;
    let flap = (f.t * 42.0).sin().abs();
    let dir = f.dir();
    // wings behind the body
    for s in [-1.0, 1.0] {
        let wx = x + s * 8.0 - dir * 3.0;
        oval(c, wx, cy - 11.0, 7.5, 3.5 + flap * 2.5, -s * 0.5);
        c.set_fill_style_str("rgba(255,255,255,0.85)");
        c.fill();
        c.set_stroke_style_str(INK);
        c.set_line_width(1.8);
        c.stroke();
    }
    // stinger
    let (tip, base) = if f.side {
        ((x - dir * 19.0, cy + 2.0), [(x - dir * 11.0, cy - 3.5), (x - dir * 11.0, cy + 5.0)])
    } else {
        ((x, cy + (if f.back { 17.0 } else { 15.0 })), [(x - 4.0, cy + 8.0), (x + 4.0, cy + 8.0)])
    };
    poly(c, &[base[0], tip, base[1]]);
    inked(c, f.color(INK), 1.4);
    let body = |c: &Ctx| oval(c, x, cy, 13.0, 11.5, 0.0);
    body(c);
    fill(c, f.color("#e8a41c"));
    c.save();
    body(c);
    c.clip();
    let _ = c.translate(-2.6, -2.4);
    body(c);
    fill(c, f.color("#ffd23d"));
    let _ = c.translate(2.6, 2.4);
    // stripes: across a body seen from the side, around one seen head-on
    c.begin_path();
    if f.side {
        for k in [-3.0, 4.0] {
            c.rect(x - dir * k - 2.6, cy - 14.0, 5.2, 28.0);
        }
    } else {
        for k in [1.0, 7.0] {
            c.rect(x - 15.0, cy + k - 2.2, 30.0, 4.4);
        }
    }
    fill(c, f.color("#2f2a2a"));
    c.restore();
    body(c);
    c.set_stroke_style_str(INK);
    c.set_line_width(LW);
    c.stroke();
    if f.back {
        return;
    }
    // antennae and face
    for s in [-1.0, 1.0] {
        let bx = x + s * 4.0 + dir * 4.0;
        c.begin_path();
        c.move_to(bx, cy - 10.0);
        c.quadratic_curve_to(bx + s * 2.0, cy - 17.0, bx + s * 6.0 + dir * 2.0, cy - 19.0);
        stroke(c, INK, 1.8);
        circle(c, bx + s * 6.0 + dir * 2.0, cy - 19.0, 2.0);
        fill(c, INK);
    }
    let dx = f.look.0 * 5.0;
    for s in [-1.0, 1.0] {
        if f.side && s == -dir {
            continue;
        }
        eye(c, x + s * 5.0 + dx, cy - 3.0, 4.2, f.look, "#ffffff");
        brow(c, x + s * 5.0 + dx, cy - 3.0, 4.2, -s);
    }
}

fn beetle(c: &Ctx, f: &Frame, x: f64, y: f64, cracked: bool) {
    let step = if f.moving { (f.phase * TAU).sin() } else { 0.0 };
    let dir = f.dir();
    // legs, three a side
    for s in [-1.0, 1.0] {
        for k in 0..3 {
            let kk = k as f64;
            let sw = if k % 2 == 0 { step } else { -step } * s;
            let (hx, hy) = (x + s * 12.0, y - 13.0 + kk * 4.0);
            let (fx, fy) = (x + s * 19.0 + sw * 2.0, y - 6.0 + kk * 3.5 - (sw.max(0.0)) * 2.0);
            seg(c, (hx, hy), (fx, fy), 3.2);
        }
    }
    let shell_y = y - 4.0 - step.abs() * 1.2;
    let shell = |c: &Ctx| {
        c.begin_path();
        c.move_to(x - 17.0, shell_y - 4.0);
        c.bezier_curve_to(x - 19.0, shell_y - 28.0, x + 19.0, shell_y - 28.0, x + 17.0, shell_y - 4.0);
        c.quadratic_curve_to(x, shell_y + 3.0, x - 17.0, shell_y - 4.0);
        c.close_path();
    };
    // the head peeks out in front, or to the side
    let head = |c: &Ctx| {
        let (hx, hy) = (x + dir * 15.0, shell_y - if f.side { 9.0 } else { 2.0 });
        // horn first, then the head over its root
        c.begin_path();
        c.move_to(hx - 4.0 + dir * 2.0, hy - 6.0);
        c.quadratic_curve_to(hx + dir * 10.0, hy - 15.0, hx + dir * 7.0 + 1.0, hy - 24.0);
        c.quadratic_curve_to(hx + 4.5 + dir * 2.0, hy - 12.0, hx + 4.0 + dir * 2.0, hy - 5.0);
        c.close_path();
        inked(c, f.color("#f6c94c"), 1.9);
        let head = |c: &Ctx| oval(c, hx, hy, 12.5, 9.0, 0.0);
        shaded(c, &head, f.color("#4a4672"), f.color("#2f2c4c"));
        for s in [-1.0, 1.0] {
            if f.side && s == -dir {
                continue;
            }
            let ex = hx + s * 5.2 + f.look.0 * 2.5;
            eye(c, ex, hy + 0.5, 3.4, f.look, "#fff3b0");
            brow(c, ex, hy + 0.5, 3.4, -s);
        }
    };
    shaded(c, &shell, f.color("#7181f4"), f.color("#4b56c6"));
    seg(c, (x, shell_y - 25.0), (x, shell_y + 0.5), 1.9);
    for s in [-1.0, 1.0] {
        oval(c, x + s * 8.0, shell_y - 18.0, 3.5, 2.2, s * 0.5);
        fill(c, "rgba(255,255,255,0.7)");
    }
    if cracked {
        c.begin_path();
        c.move_to(x - 13.0, shell_y - 14.0);
        c.line_to(x - 8.0, shell_y - 11.0);
        c.line_to(x - 10.0, shell_y - 7.0);
        c.line_to(x - 5.0, shell_y - 4.0);
        c.move_to(x + 12.0, shell_y - 18.0);
        c.line_to(x + 8.0, shell_y - 14.0);
        c.line_to(x + 11.0, shell_y - 10.0);
        stroke(c, INK, 1.7);
    }
    if !f.back {
        head(c);
    }
}

// ---------------------------------------------------------------- the boss

/// What the boss of a map looks like; what it does is `bb_sim::Boss`.
pub struct Boss {
    pub name: &'static str,
    kind: bb_sim::Boss,
    sheet: Sheet,
    /// The smoking hole on its back in each of the first nine cells of the
    /// sheet: px right of the middle and above the feet. None where it is out of
    /// sight, cold or behind the dizzy stars. The steps share their pose's.
    vents: [Option<(f64, f64)>; 9],
    /// Colours of what the hole spits before a throw, and of its smoke.
    spatter: &'static str,
    smoke: &'static str,
}

const TURTLE: Boss = Boss {
    name: "RÙA HOẢ SƠN",
    kind: bb_sim::Boss::Turtle,
    sheet: Sheet::Boss,
    vents: [Some((2.0, 115.0)), Some((12.0, 114.0)), Some((0.0, 113.0)), Some((2.0, 117.0)), None, None, Some((0.0, 78.0)), Some((0.0, 85.0)), None],
    spatter: ORANGE,
    smoke: "#e9e2da",
};
const CRAB: Boss = Boss {
    name: "CUA BĂNG SƠN",
    kind: bb_sim::Boss::Crab,
    sheet: Sheet::Crab,
    vents: [Some((0.0, 119.0)), Some((22.0, 118.0)), Some((0.0, 118.0)), Some((0.0, 121.0)), None, None, Some((0.0, 93.0)), Some((2.0, 93.0)), None],
    spatter: "#8fe6ff",
    smoke: "#e2f5ff",
};
const LEOPARD: Boss = Boss {
    name: "BÁO HOA MAI",
    kind: bb_sim::Boss::Leopard,
    sheet: Sheet::Leopard,
    vents: [None; 9],
    spatter: "#4fe3c1",
    smoke: "#d5f0de",
};

const MOLE: Boss = Boss {
    name: "CHUỘT CHŨI ĐÀO HẦM",
    kind: bb_sim::Boss::Mole,
    sheet: Sheet::Mole,
    vents: [None; 9],
    spatter: "#a0703f",
    smoke: "#e6d7bf",
};
const BEETLE: Boss = Boss {
    name: "BỌ HUNG CÓT THÉP",
    kind: bb_sim::Boss::Beetle,
    sheet: Sheet::Beetle,
    vents: [None; 9],
    spatter: "#7fd8ff",
    smoke: "#dfe3e8",
};
const HIPPO: Boss = Boss {
    name: "HÀ MÃ HOA SÚNG",
    kind: bb_sim::Boss::Hippo,
    sheet: Sheet::Hippo,
    vents: [None; 9],
    spatter: "#7fd0ff",
    smoke: "#dcf2ff",
};
const SCORPION: Boss = Boss {
    name: "BỌ CẠP CÁT",
    kind: bb_sim::Boss::Scorpion,
    sheet: Sheet::Scorpion,
    vents: [None; 9],
    spatter: "#e2b56a",
    smoke: "#f1e0b8",
};

pub const BOSSES: [&Boss; 7] = [&TURTLE, &CRAB, &LEOPARD, &MOLE, &BEETLE, &HIPPO, &SCORPION];

/// The boss of the maps with this theme.
pub fn boss_of(theme: u8) -> &'static Boss {
    match bb_sim::Boss::of(theme) {
        bb_sim::Boss::Turtle => &TURTLE,
        bb_sim::Boss::Crab => &CRAB,
        bb_sim::Boss::Leopard => &LEOPARD,
        bb_sim::Boss::Mole => &MOLE,
        bb_sim::Boss::Beetle => &BEETLE,
        bb_sim::Boss::Hippo => &HIPPO,
        bb_sim::Boss::Scorpion => &SCORPION,
    }
}

const SKIN: &str = "#7cc95a";
const SKIN_D: &str = "#56a33e";
const SHELL: &str = "#b06c3b";
const SHELL_D: &str = "#7f4625";
const PLATE: &str = "#934f2b";
const RIM: &str = "#efbd62";
const RIM_D: &str = "#c98e38";
const ROCK: &str = "#6d4c40";
const ROCK_D: &str = "#4f342b";
const LAVA: &str = "#ff6b2a";

struct BossPose {
    /// Height above the ground, px.
    lift: f64,
    /// Head and legs pulled into the shell.
    hidden: bool,
    /// Turn of the shell's plates, radians.
    spin: f64,
    /// How bright the crater glows, 0..1.
    glow: f64,
    /// Mouth open, 0..1.
    roar: f64,
    dazed: bool,
    /// Side to side shake, px.
    shake: f64,
    /// 0..1 through the death.
    dying: f64,
    /// How far down in the ground it is, 0..1 of its height: the mole
    /// digging in and coming up.
    sink: f64,
}

fn boss_pose(m: &Monster, look: &Boss, time: f64) -> BossPose {
    let t = time / 1000.0;
    let mut p =
        BossPose { lift: 0.0, hidden: false, spin: 0.0, glow: 0.35 + (t * 3.0).sin() * 0.1, roar: 0.0, dazed: false, shake: 0.0, dying: 0.0, sink: 0.0 };
    match m.act {
        Act::Land(_) => p.lift = hover(m, time),
        Act::Stomp(left) => {
            let k = 1.0 - left as f64 / STOMP_TICKS as f64;
            p.lift = (k * 1.4).min(1.0) * 18.0;
            p.shake = if k > 0.7 { (time / 25.0).sin() * 2.0 } else { 0.0 };
            p.roar = 0.35;
        }
        Act::Erupt(left) => {
            let k = 1.0 - left as f64 / ERUPT_TICKS as f64;
            p.glow = 0.5 + k * 0.5;
            p.shake = (time / 30.0).sin() * 1.5 * k;
        }
        Act::Frost { t, .. } => {
            let k = (t as f64 / FROST_CHARGE as f64).min(1.0);
            p.glow = 0.5 + k * 0.5;
            if t < FROST_CHARGE {
                p.lift = k * 8.0;
                p.shake = (time / 28.0).sin() * 2.0 * k;
            }
            p.roar = if t >= FROST_ROAR { 1.0 } else { 0.0 };
        }
        Act::Pounce { t, .. } => {
            if m.airborne() {
                p.lift = hover(m, time);
            } else {
                let k = 1.0 - (t - LEAP_TICKS) as f64 / CROUCH_TICKS as f64;
                p.shake = (time / 30.0).sin() * 2.0 * k;
            }
        }
        Act::Spin(left) => {
            let k = 1.0 - left as f64 / SPIN_TICKS as f64;
            p.hidden = true;
            p.spin = t * (6.0 + k * 14.0);
        }
        Act::Slide => {
            p.hidden = true;
            p.spin = t * 24.0;
        }
        Act::Dig(left) => {
            let k = 1.0 - left as f64 / DIG_TICKS as f64;
            p.sink = (k * 1.2 - 0.2).clamp(0.0, 1.0);
            p.shake = (time / 26.0).sin() * 2.5;
        }
        Act::Tunnel(_) => p.sink = 1.0,
        Act::Rise { t, .. } => {
            p.sink = if t > BURST_TICKS { 1.0 } else { t as f64 / BURST_TICKS as f64 };
            p.shake = (time / 24.0).sin() * 3.0;
        }
        // just out of the ground, before the daze sets in
        Act::Dazed(left) if bursting(look, m.act) && left > 0 => {}
        Act::Dazed(_) => p.dazed = true,
        Act::Zap { t, .. } => {
            let k = (t as f64 / ZAP_CHARGE as f64).min(1.0);
            p.glow = 0.5 + k * 0.5;
            p.shake = if t < ZAP_CHARGE { (time / 28.0).sin() * 2.0 * k } else { 0.0 };
        }
        Act::Spray { t, .. } => {
            let k = (t as f64 / SPRAY_CHARGE as f64).min(1.0);
            p.shake = (time / if t < SPRAY_CHARGE { 30.0 } else { 18.0 }).sin() * (1.0 + k);
        }
        Act::Swirl(left) => {
            let k = 1.0 - left as f64 / SWIRL_TICKS as f64;
            p.shake = (time / 30.0).sin() * 2.0 * k;
        }
        Act::Roar(left) => {
            let k = 1.0 - left as f64 / ROAR_TICKS as f64;
            p.roar = (k * 3.0).min(1.0);
            p.shake = (time / 35.0).sin() * 1.5;
        }
        Act::Dying(left) => {
            p.dying = 1.0 - left as f64 / BOSS_DYING_TICKS as f64;
            p.dazed = true;
            p.shake = (time / 22.0).sin() * 3.0 * (1.0 - p.dying);
        }
        Act::Roam => {}
    }
    p
}

/// Cells of the boss sheet.
const FRONT: usize = 0;
const SIDE: usize = 1;
const BACK: usize = 2;
const ROAR: usize = 3;
const REAR: usize = 4;
const DAZED: usize = 5;
const SHUT: usize = 6;
const SHUT_TURNED: usize = 7;
const BEATEN: usize = 8;
/// The pixel art sheets' frames after the nine poses: two steps each way it
/// walks, the stomp landing and a flinch.
const WALK_FRONT_A: usize = 9;
const WALK_FRONT_B: usize = 10;
const WALK_SIDE_A: usize = 11;
const WALK_SIDE_B: usize = 12;
const WALK_BACK_A: usize = 13;
const WALK_BACK_B: usize = 14;
const IMPACT: usize = 15;
const HURT: usize = 16;
/// Last ticks of a stomp shown landing, and first ticks of the flash after a
/// hit shown flinching.
const IMPACT_TICKS: u16 = 10;
const HURT_SHOWN: u16 = 16;

/// The pose a frame of the pixel art sheets stands in for, on an older sheet
/// without it.
fn pose_of(cell: usize) -> usize {
    match cell {
        WALK_FRONT_A | WALK_FRONT_B | HURT => FRONT,
        WALK_SIDE_A | WALK_SIDE_B => SIDE,
        WALK_BACK_A | WALK_BACK_B => BACK,
        IMPACT => REAR,
        _ => cell,
    }
}
/// The leopard has no shell: its crouch and its leap, seen from the side
/// facing left, sit in the shell's cells.
const CROUCH: usize = SHUT;
const LEAP: usize = SHUT_TURNED;
/// The mole's dive into the ground and its burst out of it.
const DIVE: usize = SHUT;
const BURST: usize = SHUT_TURNED;
/// The hippo's full cheeks and its jet, seen from the side facing left.
const PUFFED: usize = SHUT;
const JET: usize = SHUT_TURNED;
/// The beetle calling the lightning down, then striking with its horn.
const CHARGE: usize = SHUT;
const STRIKE: usize = SHUT_TURNED;
/// The scorpion whipping up sand, then letting the twisters go.
const WHIP: usize = SHUT;
const FLING: usize = SHUT_TURNED;
/// Last ticks of `Act::Rise` in which the mole comes out of the ground, and
/// ticks after it is out before the daze shows.
const BURST_TICKS: u16 = 10;
const BURST_HOLD: u16 = 24;
/// Ticks before the lightning lands that the beetle strikes with its horn.
const STRIKE_LEAD: u16 = 8;
/// Last ticks of `Act::Swirl` in the FLING pose.
const FLING_TICKS: u16 = 14;

/// The mole coming out of the ground, or just out.
fn bursting(look: &Boss, act: Act) -> bool {
    look.kind == bb_sim::Boss::Mole
        && match act {
            Act::Rise { t, .. } => t <= BURST_TICKS,
            Act::Dazed(left) => left + BURST_HOLD > DAZED_TICKS,
            _ => false,
        }
}

/// When (in `Act::Frost` ticks) the gathering turns into the roar.
const FROST_ROAR: u16 = FROST_CHARGE * 2 / 3;
/// Side of the square a sheet cell is drawn in; the feet are on its lower edge.
const BOSS_SIZE: f64 = 150.0;

/// The boss from its generated sheet, 2×2 cells, feet along (x, y).
#[allow(clippy::too_many_arguments)]
fn boss_art(c: &Ctx, m: &Monster, look: &Boss, f: &Frame, p: &BossPose, pale: bool, x: f64, y: f64) {
    let t = f.t;
    let mut mirror = f.side && f.flip;
    let cell = if p.dying > 0.3 {
        BEATEN
    } else if bursting(look, m.act) {
        BURST
    } else if p.dazed {
        DAZED
    } else if matches!(m.act, Act::Dig(_)) {
        DIVE
    } else if let Act::Spray { t, dir } = m.act {
        match dir {
            _ if t < SPRAY_CHARGE => PUFFED,
            Dir::Left | Dir::Right => JET,
            Dir::Down => ROAR,
            Dir::Up => BACK,
        }
    } else if let Act::Zap { t, .. } = m.act {
        if t + STRIKE_LEAD < ZAP_CHARGE { CHARGE } else { STRIKE }
    } else if let Act::Swirl(left) = m.act {
        if left > FLING_TICKS { WHIP } else { FLING }
    } else if p.hidden {
        // the closed shell turns: two views of it and their mirror images
        let quarter = (p.spin / (TAU / 4.0)) as i64 % 4;
        mirror = quarter >= 2;
        if quarter % 2 == 0 { SHUT } else { SHUT_TURNED }
    } else if matches!(m.act, Act::Pounce { .. }) {
        if m.airborne() { LEAP } else { CROUCH }
    } else if matches!(m.act, Act::Stomp(left) if left <= IMPACT_TICKS) {
        IMPACT
    } else if matches!(m.act, Act::Stomp(_)) || matches!(m.act, Act::Frost { t, .. } if t < FROST_ROAR) {
        REAR
    } else if matches!(m.act, Act::Roar(_) | Act::Frost { .. }) {
        ROAR
    } else if m.act == Act::Roam && m.hurt + HURT_SHOWN > BOSS_HURT_TICKS {
        HURT
    } else {
        // walking: a step on each foot with its standing pose between; side on,
        // the stride, the passing step, the pose, the passing step
        let frames = if f.back {
            [WALK_BACK_A, BACK, WALK_BACK_B, BACK]
        } else if f.side {
            [WALK_SIDE_A, WALK_SIDE_B, SIDE, WALK_SIDE_B]
        } else {
            [WALK_FRONT_A, FRONT, WALK_FRONT_B, FRONT]
        };
        if f.moving { frames[(f.phase * 4.0 + 0.5) as usize % 4] } else { frames[1 + f.side as usize] }
    };
    let cell = if sprites::cell(look.sheet, cell, false).is_some() { cell } else { pose_of(cell) };
    let pose = pose_of(cell);
    // a heavy waddle, or slow breathing; the steps show the walk, so less of it
    let step = (f.phase * TAU).sin();
    let walk_frames = cell != pose;
    let (tilt, squash) = match pose {
        FRONT | SIDE | BACK if f.moving && walk_frames => (step * 0.015, 1.0 - step.abs() * 0.015),
        FRONT | SIDE | BACK if f.moving => (step * 0.045, 1.0 - step.abs() * 0.03),
        FRONT | SIDE | BACK | ROAR => (0.0, 1.0 + (t * 2.2).sin() * 0.012),
        _ => (0.0, 1.0),
    };
    let base = y - p.lift - if f.moving { step.abs() * 2.5 } else { 0.0 };
    c.save();
    if p.sink > 0.0 {
        // only what is above the ground shows
        c.begin_path();
        c.rect(x - BOSS_SIZE, y - BOSS_SIZE * 2.0, BOSS_SIZE * 2.0, BOSS_SIZE * 2.0 - 6.0);
        c.clip();
    }
    let base = base + p.sink * BOSS_SIZE * 0.8;
    let _ = c.translate(x, base);
    let _ = c.rotate(tilt);
    let _ = c.scale(if mirror { -1.0 } else { 1.0 }, squash);
    sprites::draw(c, look.sheet, cell, pale, (-BOSS_SIZE / 2.0, -BOSS_SIZE, BOSS_SIZE, BOSS_SIZE));
    if let Some((cx, up)) = look.vents.get(pose).copied().flatten() {
        vent(c, look, p, cx, -up, t);
    }
    c.restore();
    if matches!(cell, DIVE | BURST) && look.kind == bb_sim::Boss::Mole {
        dirt_ring(c, &EARTH, x, y, t, if cell == DIVE { p.sink } else { 1.0 - p.sink }, 1.0);
    }
    if matches!(cell, CHARGE | STRIKE) && look.kind == bb_sim::Boss::Beetle {
        sparks(c, x, base - if cell == CHARGE { 128.0 } else { 40.0 }, t);
    }
    match cell {
        ROAR if p.roar > 0.9 => sound_waves(c, x, base - 58.0, 0.0, 64.0, t),
        DAZED => dizzy_stars(c, x, base - 90.0, t),
        _ if p.hidden => speed_lines(c, x, base, t),
        _ => {}
    }
}

/// The boss, 2×2 cells, feet along (x, y): without its art, any of them is the
/// volcano turtle in vectors.
fn boss(c: &Ctx, m: &Monster, look: &Boss, f: &Frame, x: f64, y: f64, time: f64) {
    let p = boss_pose(m, look, time);
    if m.underground() && !bursting(look, m.act) {
        let grow = match m.act {
            // (a boss other than the mole never rises, but the monster sheet shows it)
            Act::Rise { t, .. } => 1.0 + (1.0 - t.saturating_sub(BURST_TICKS) as f64 / (RISE_TICKS - BURST_TICKS) as f64) * 0.45,
            _ => 1.0,
        };
        return mound(c, &EARTH, x + p.shake, y - 22.0, 36.0 * grow, f.t, f.moving);
    }
    let t = f.t;
    let pale = f.pale || (p.dying > 0.0 && p.dying < 0.6 && (time / 110.0) as i64 % 2 == 0);
    let col = |s: &'static str| if pale { "#ffffff" } else { s };
    let x = x + p.shake;
    let step = if f.moving { (f.phase * TAU).sin() } else { 0.0 };
    let bob = if f.moving { step.abs() * 2.0 } else { (t * 1.6).sin() * 0.8 };
    let base = y - p.lift - bob;
    let dir = f.dir();

    c.save();
    if p.dying > 0.6 {
        let k = (p.dying - 0.6) / 0.4;
        c.set_global_alpha((1.0 - k).clamp(0.0, 1.0));
        let _ = c.translate(x, y);
        let _ = c.scale(1.0 + k * 0.2, (1.0 - k * 0.8).max(0.1));
        let _ = c.translate(-x, -y);
    }

    if sprites::loaded(look.sheet) {
        boss_art(c, m, look, f, &p, pale, x, y);
        c.restore();
        return last_breath(c, look, &p, x, y, t);
    }

    // legs, unless tucked in
    if !p.hidden {
        let legs = [(-34.0, -10.0, step), (34.0, -10.0, -step), (-27.0, 0.0, -step), (27.0, 0.0, step)];
        for (lx, ly, s) in legs {
            let up = s.max(0.0) * 4.0;
            let leg = |c: &Ctx| rrect(c, x + lx - 9.0, base + ly - 20.0 - up, 18.0, 20.0, 7.0);
            shaded(c, &leg, col(SKIN), col(SKIN_D));
            for k in [-4.5, 0.0, 4.5] {
                oval(c, x + lx + k, base + ly - 2.5 - up, 2.2, 1.8, 0.0);
                inked(c, "#fffaf0", 1.2);
            }
        }
    }
    let sy = base + if p.hidden { 8.0 } else { 0.0 };

    // the rim of the shell, then the dome
    let rim = |c: &Ctx| oval(c, x, sy - 22.0, 50.0, 12.5, 0.0);
    shaded(c, &rim, col(RIM), col(RIM_D));
    let dome = |c: &Ctx| {
        c.begin_path();
        c.move_to(x - 47.0, sy - 24.0);
        c.bezier_curve_to(x - 50.0, sy - 62.0, x - 24.0, sy - 76.0, x, sy - 76.0);
        c.bezier_curve_to(x + 24.0, sy - 76.0, x + 50.0, sy - 62.0, x + 47.0, sy - 24.0);
        c.quadratic_curve_to(x, sy - 12.0, x - 47.0, sy - 24.0);
        c.close_path();
    };
    shaded(c, &dome, col(SHELL), col(SHELL_D));
    // plates, turning with the shell when it spins
    c.save();
    dome(c);
    c.clip();
    for k in 0..6 {
        let a = p.spin + k as f64 / 6.0 * TAU;
        let row = if k % 2 == 0 { -38.0 } else { -54.0 };
        let px = x + a.sin() * if k % 2 == 0 { 34.0 } else { 22.0 };
        let front = a.cos();
        if front < -0.2 {
            continue;
        }
        let (rx, ry) = (11.5 * (0.45 + 0.55 * front), 8.5);
        let hex: Vec<(f64, f64)> = (0..6).map(|j| {
            let b = j as f64 / 6.0 * TAU;
            (px + b.cos() * rx, sy + row + b.sin() * ry)
        }).collect();
        poly(c, &hex);
        inked(c, col(PLATE), 1.8);
        oval(c, px - rx * 0.25, sy + row - ry * 0.35, rx * 0.35, ry * 0.22, 0.0);
        fill(c, "rgba(255,255,255,0.25)");
    }
    c.restore();
    if p.hidden {
        speed_lines(c, x, sy, t);
    }

    // the volcano on its back
    let cone = |c: &Ctx| {
        poly(c, &[(x - 21.0, sy - 66.0), (x - 11.0, sy - 90.0), (x + 11.0, sy - 90.0), (x + 21.0, sy - 66.0)]);
    };
    shaded(c, &cone, col(ROCK), col(ROCK_D));
    for (dx, len) in [(-9.0, 12.0), (5.0, 17.0)] {
        c.begin_path();
        c.move_to(x + dx, sy - 89.0);
        c.line_to(x + dx * 1.25, sy - 89.0 + len);
        stroke(c, INK, 6.0);
        c.begin_path();
        c.move_to(x + dx, sy - 89.0);
        c.line_to(x + dx * 1.25, sy - 89.0 + len);
        stroke(c, LAVA, 3.2);
    }
    oval(c, x, sy - 90.0, 11.5, 4.2, 0.0);
    inked(c, if p.glow > 0.7 { GOLD } else { LAVA }, 2.0);
    oval(c, x, sy - 90.5, 6.0, 2.0, 0.0);
    fill(c, "#fff1b8");
    vent(c, look, &p, x, sy - 90.0, t);

    // the head pokes out of the front, or the side, or a tail at the back
    if !p.hidden {
        if f.back {
            poly(c, &[(x - 6.0, sy - 18.0), (x, sy - 4.0), (x + 6.0, sy - 18.0)]);
            inked(c, col(SKIN), LW);
        } else {
            boss_head(c, f, &p, x + dir * 44.0, sy - 24.0 + if f.side { -6.0 } else { 6.0 } - p.roar * 4.0, col(SKIN), col(SKIN_D), t);
        }
    }
    c.restore();
    last_breath(c, look, &p, x, y, t);
}

/// What a heap of earth is made of: its light and its shade, its clods, and
/// whether grass still stands on it.
pub struct Soil {
    pub heap: [&'static str; 2],
    pub clod: &'static str,
    pub grass: bool,
}

/// The meadow's, where the mole lives.
pub const EARTH: Soil = Soil { heap: ["#9a6a3e", "#6f4626"], clod: "#b78452", grass: true };

/// The heap of earth over the mole or a hero under the ground, its foot along
/// y, `w` px each side; clods fly off it while it moves.
pub fn mound(c: &Ctx, soil: &Soil, x: f64, y: f64, w: f64, t: f64, moving: bool) {
    // the mole's is the size it was drawn for
    let s = (w / 36.0).min(1.0);
    let heap = |c: &Ctx| {
        c.begin_path();
        c.move_to(x - w, y);
        c.bezier_curve_to(x - w * 0.8, y - w * 0.62, x + w * 0.8, y - w * 0.62, x + w, y);
        c.quadratic_curve_to(x, y + w * 0.16, x - w, y);
        c.close_path();
    };
    shaded(c, &heap, soil.heap[0], soil.heap[1]);
    for (dx, dy, r) in [(-0.45, -0.22, 0.17), (0.05, -0.36, 0.2), (0.5, -0.18, 0.15), (-0.12, -0.12, 0.12)] {
        circle(c, x + dx * w, y + dy * w, r * w);
        inked(c, soil.clod, 1.6 * s.max(0.7));
    }
    for side in [-1.0, 1.0].into_iter().filter(|_| soil.grass) {
        let (gx, gy) = (x + side * w * 0.3, y - w * 0.4);
        poly(c, &[(gx - 4.0 * s, gy), (gx - s, gy - 9.0 * s), (gx + s, gy - 3.0 * s), (gx + 4.0 * s, gy - 10.0 * s), (gx + 5.0 * s, gy)]);
        inked(c, "#7cc95a", 1.4);
    }
    if moving {
        for k in 0..4 {
            let p = (t * 2.2 + k as f64 / 4.0).fract();
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let (cx, cy) = (x + side * (w * 0.5 + p * 22.0 * s), y - w * 0.5 - (p * (1.0 - p)) * 60.0 * s);
            c.set_global_alpha(1.0 - p * 0.6);
            circle(c, cx, cy, (3.4 - p * 1.5) * s.max(0.75));
            inked(c, soil.heap[0], 1.2);
        }
        c.set_global_alpha(1.0);
    }
}

/// Little blue sparks crackling round (x, y).
fn sparks(c: &Ctx, x: f64, y: f64, t: f64) {
    let flick = (t * 20.0) as i64;
    for k in 0..4 {
        let a = k as f64 / 4.0 * TAU + (flick % 7) as f64 * 0.9;
        let (sx, sy) = (x + a.cos() * 18.0, y + a.sin() * 12.0);
        let (ex, ey) = (x + a.cos() * 34.0, y + a.sin() * 24.0);
        let (mx, my) = ((sx + ex) / 2.0 + a.sin() * 6.0, (sy + ey) / 2.0 - a.cos() * 6.0);
        for (color, width) in [(INK, 4.5), ("#8fe3ff", 2.4), ("#ffffff", 1.0)] {
            c.begin_path();
            c.move_to(sx, sy);
            c.line_to(mx, my);
            c.line_to(ex, ey);
            stroke(c, color, width);
        }
    }
}

/// Earth thrown up round the mole, or a hero `s` its size, going in or out of
/// the ground at (x, y), `k` (0..1) of the way.
pub fn dirt_ring(c: &Ctx, soil: &Soil, x: f64, y: f64, t: f64, k: f64, s: f64) {
    let w = (52.0 + k * 10.0) * s;
    let ring = |c: &Ctx| oval(c, x, y - 6.0 * s, w, 13.0 * s, 0.0);
    shaded(c, &ring, soil.heap[0], soil.heap[1]);
    for j in 0..6 {
        let p = (t * 2.5 + j as f64 / 6.0).fract();
        let a = j as f64 / 6.0 * TAU + 0.3;
        let (cx, cy) = (x + a.cos() * (w * 0.7 + p * 26.0 * s), y + (a.sin() * 8.0 - 8.0 - (p * (1.0 - p)) * 70.0) * s);
        c.set_global_alpha((1.0 - p) * 0.9);
        circle(c, cx, cy, (4.0 - p * 2.0) * s.max(0.7));
        inked(c, soil.heap[0], 1.2);
    }
    c.set_global_alpha(1.0);
}

/// Spatter and smoke over the hole on the boss's back at (x, y).
fn vent(c: &Ctx, look: &Boss, p: &BossPose, x: f64, y: f64, t: f64) {
    if p.glow > 0.55 {
        c.set_global_alpha(((p.glow - 0.55) * 2.0).min(1.0));
        for k in 0..4 {
            let a = t * 9.0 + k as f64 * 1.7;
            let r = 5.0 + (k % 2) as f64 * 2.0;
            circle(c, x + a.sin() * 9.0, y - 8.0 - ((t * 4.0 + k as f64 * 0.37).fract()) * 26.0, r * 0.6);
            inked(c, look.spatter, 1.4);
        }
        c.set_global_alpha(1.0);
    }
    puffs(c, look.smoke, x + 2.0, y - 8.0, t, 3, 6.0 + p.glow * 3.0, 30.0);
}

/// Speed lines beside the spinning shell, whose foot is at (x, y).
fn speed_lines(c: &Ctx, x: f64, y: f64, t: f64) {
    for s in [-1.0, 1.0] {
        for k in 0..3 {
            let yy = y - 30.0 - k as f64 * 10.0;
            let wob = ((t * 20.0) + k as f64).sin() * 3.0;
            seg(c, (x + s * (54.0 + wob), yy), (x + s * (66.0 + wob), yy - 2.0), 2.2);
        }
    }
}

/// Stars circling a dazed head at (x, y).
fn dizzy_stars(c: &Ctx, x: f64, y: f64, t: f64) {
    for k in 0..3 {
        let a = t * 4.0 + k as f64 / 3.0 * TAU;
        star(c, x + a.cos() * 18.0, y - 22.0 + a.sin() * 5.0, 4.5, 5, GOLD, 1.4);
    }
}

/// Sound waves of a roar on each side of the head at (x, y), or ahead when
/// it is seen in profile, from `r0` px away.
fn sound_waves(c: &Ctx, x: f64, y: f64, dir: f64, r0: f64, t: f64) {
    let sides: &[f64] = if dir == 0.0 { &[0.0, PI] } else if dir > 0.0 { &[0.0] } else { &[PI] };
    for k in 0..2 {
        let r = r0 + ((t * 3.0 + k as f64 * 0.5).fract()) * 30.0;
        for &a in sides {
            c.begin_path();
            let _ = c.arc(x, y + 2.0, r, a - 0.35, a + 0.35);
            stroke(c, INK, 2.2);
        }
    }
}

/// Smoke from the boss as it falls, then the cloud it leaves in.
fn last_breath(c: &Ctx, look: &Boss, p: &BossPose, x: f64, y: f64, t: f64) {
    if p.dying > 0.65 {
        poof(c, x, y - 34.0, (p.dying - 0.65) / 0.35, 60.0);
    } else if p.dying > 0.0 {
        puffs(c, look.smoke, x - 26.0, y - 40.0, t * 2.0, 3, 9.0, 40.0);
        puffs(c, look.smoke, x + 26.0, y - 46.0, t * 2.0 + 0.5, 3, 9.0, 40.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn boss_head(c: &Ctx, f: &Frame, p: &BossPose, hx: f64, hy: f64, skin: &str, skin_d: &str, t: f64) {
    let dir = f.dir();
    let head = |c: &Ctx| oval(c, hx, hy, 19.0, 15.5, dir * 0.15);
    shaded(c, &head, skin, skin_d);
    // a heavy jaw and a beak
    let mouth_y = hy + 6.0;
    if p.roar > 0.2 {
        let open = 3.0 + p.roar * 6.0;
        oval(c, hx + dir * 4.0, mouth_y, 9.0, open, 0.0);
        inked(c, "#7a2430", 2.0);
        for k in [-4.0, 4.0] {
            poly(c, &[(hx + dir * 4.0 + k - 2.0, mouth_y - open + 1.0), (hx + dir * 4.0 + k + 2.0, mouth_y - open + 1.0), (hx + dir * 4.0 + k, mouth_y - open + 5.0)]);
            inked(c, "#ffffff", 1.1);
        }
    } else {
        c.begin_path();
        c.move_to(hx - 9.0 + dir * 5.0, mouth_y);
        c.quadratic_curve_to(hx + dir * 5.0, mouth_y + 3.5, hx + 9.0 + dir * 5.0, mouth_y);
        stroke(c, INK, 2.2);
    }
    poly(c, &[(hx + dir * 12.0 - 3.5, hy + 1.0), (hx + dir * 12.0 + 3.5, hy + 1.0), (hx + dir * (12.0 + if f.side { 7.0 } else { 0.0 }), hy + 6.5)]);
    inked(c, GOLD, 1.6);
    // eyes under one angry brow ridge
    let ey = hy - 4.0;
    for s in [-1.0, 1.0] {
        if f.side && s == -dir {
            continue;
        }
        let ex = hx + s * 8.0 + dir * 6.0;
        if p.dazed {
            dizzy_eye(c, ex, ey, 3.4);
        } else {
            eye(c, ex, ey, 5.2, f.look, "#fff8e0");
            brow(c, ex, ey, 5.2, -s);
        }
    }
    if p.dazed {
        dizzy_stars(c, hx, hy, t);
    }
    if p.roar > 0.9 {
        sound_waves(c, hx, hy, dir, 26.0, t);
    }
}

/// A small head-on picture of a monster kind for the HUD, inside a box of
/// `size` px centred on (x, y). `look` is the boss of the map.
pub fn icon(c: &Ctx, kind: Kind, look: &Boss, x: f64, y: f64, size: f64, time: f64) {
    let m = Monster {
        id: 0,
        kind,
        x: 0,
        y: 0,
        facing: Dir::Down,
        moving: false,
        walk: 0,
        hp: 1,
        max_hp: 1,
        hurt: 0,
        act: Act::Roam,
        step_left: 0,
        timer: 0,
        calls: 0,
    };
    let (k, foot) = match kind {
        Kind::Boss => (size / 110.0, 0.42),
        Kind::Bee => (size / 46.0, 0.62),
        _ => (size / 40.0, 0.4),
    };
    c.save();
    let _ = c.translate(x, y + size * foot);
    let _ = c.scale(k, k);
    draw_monster(c, &m, look, 0.0, 0.0, time);
    c.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Mode, maps};
    use std::collections::BTreeSet;

    /// Boss maps of different themes have different bosses, by name and by art,
    /// and every boss has a map.
    #[test]
    fn each_boss_theme_has_its_own_boss() {
        // a brush set's boss map has its theme's boss
        let themes: BTreeSet<u8> = maps::MAPS.iter().filter(|m| m.mode == Mode::Boss).map(|m| maps::base(m.theme)).collect();
        let looks: Vec<&Boss> = themes.into_iter().map(boss_of).collect();
        assert_eq!(looks.len(), BOSSES.len());
        for (i, a) in looks.iter().enumerate() {
            assert!(looks[..i].iter().all(|b| a.name != b.name && a.sheet as usize != b.sheet as usize), "{} twice", a.name);
        }
        let boss_on = |map: &str| boss_of(maps::MAPS.iter().find(|m| m.name == map).unwrap().theme).name;
        assert_eq!(boss_on("Hang Núi Lửa"), "RÙA HOẢ SƠN");
        assert_eq!(boss_on("Cảng Băng Trôi"), "CUA BĂNG SƠN");
        assert_eq!(boss_on("Đền Rừng Cổ"), "BÁO HOA MAI");
    }
}
