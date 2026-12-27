//! Blasts as a string of small explosions, one in every burning cell, going
//! off from the bomb outward: the "Nổ xung kích" style (`BlastFx::Burst` in
//! render.rs), with no laser at all.
//!
//! Each cell goes off with a white flash and a small hot core, a shock ring
//! and a ring of dust run out over the floor, bits of floor are thrown up and
//! fall back, and soft smoke rises and thins out. Under it the floor is
//! scorched, with embers glowing in it, until the fire is out, so a cell that
//! still burns always shows. Drawn in three goes: on the floor before
//! anything standing (the scorch, embers, rings and dust), in the glow layer
//! (the light), and over everything (core, smoke, debris, flash).

use std::f64::consts::{PI, TAU};

use bb_sim::{CELLS, Dir, FLAME_CENTER, FLAME_H, FLAME_TICKS, FLAME_V, State, W};
use web_sys::CanvasRenderingContext2d as Ctx;

use crate::render::{GLOW_SCALE, T, burning, cell_grid, cell_hash, pos};
use crate::style::*;

/// Ticks between one cell going off and the next one out along the arm.
const STAGGER: f64 = 0.7;
/// How long a cell's shock ring runs, and how far out it gets, in tiles.
const RING_TICKS: f64 = 12.0;
const RING_REACH: f64 = 1.05;
/// How long the thrown bits of floor last; they shrink away over the last
/// four ticks.
const DEBRIS_TICKS: f64 = 16.0;

/// One burning cell going off, in game pixels.
pub(crate) struct Burst {
    /// The middle of the cell, on the floor.
    x: f64,
    y: f64,
    /// Ticks since it went off; below 0 it has not yet.
    t: f64,
    /// Ticks its fire has left.
    left: f64,
    /// Where the bomb was: a bigger one.
    hub: bool,
    seed: usize,
}

impl Burst {
    /// A number from 0 to 1, the same for this cell every frame.
    fn rnd(&self, k: u32) -> f64 {
        (cell_hash(self.seed, k) % 1000) as f64 / 1000.0
    }

    fn size(&self) -> f64 {
        if self.hub { 1.3 } else { 1.0 }
    }

    /// 1, falling to 0 over the fire's last ticks.
    fn ending(&self) -> f64 {
        (self.left / 6.0).min(1.0)
    }

    /// How hot it burns, 0 to 1: full as it goes off, then a low glow until
    /// the fire is out; a little before it goes off.
    fn heat(&self) -> f64 {
        let t = self.t;
        let h = if t < 0.0 {
            0.3
        } else if t < 9.0 {
            1.0
        } else {
            1.0 - 0.6 * ((t - 9.0) / 9.0).min(1.0)
        };
        h * self.ending()
    }
}

fn ease_out(x: f64) -> f64 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

/// Every burning cell, each going off as many STAGGER ticks after its bomb
/// as it is cells out along the arm (fire with no bomb of its own, like an
/// air raid's, all at once).
pub(crate) fn bursts(st: &State) -> Vec<Burst> {
    let mut out = vec![u8::MAX; CELLS];
    for c in (0..CELLS).filter(|&c| st.flames[c] > 0 && st.flame_shape[c] & FLAME_CENTER != 0) {
        out[c] = 0;
        let (tx, ty) = cell_grid(c);
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let bits = if dx != 0 { FLAME_H } else { FLAME_V };
            let mut k = 1;
            while burning(st, tx + dx * k, ty + dy * k, bits) {
                let n = ((ty + dy * k) * W + tx + dx * k) as usize;
                out[n] = out[n].min(k as u8);
                k += 1;
            }
        }
    }
    (0..CELLS)
        .filter(|&c| st.flames[c] > 0)
        .map(|c| {
            let (tx, ty) = cell_grid(c);
            let (x, y) = pos(tx as f64 + 0.5, ty as f64 + 0.5);
            let age = FLAME_TICKS.saturating_sub(st.flames[c]) as f64;
            let k = if out[c] == u8::MAX { 0.0 } else { out[c] as f64 };
            Burst { x, y, t: age - k * STAGGER, left: st.flames[c] as f64, hub: st.flame_shape[c] & FLAME_CENTER != 0, seed: c }
        })
        .collect()
}

// ---------------------------------------------------------------- floor

/// The floor under the blasts: scorched, embers glowing in it, and the shock
/// rings and dust running out over it.
pub(crate) fn draw_floor(ctx: &Ctx, bursts: &[Burst], time: f64) {
    for b in bursts.iter().filter(|b| b.t > 1.0) {
        let a = ((b.t - 1.0) / 4.0).min(1.0) * b.ending();
        oval(ctx, b.x, b.y + T * 0.06, T * 0.42 * b.size(), T * 0.25 * b.size(), 0.0);
        ctx.set_fill_style_str(&format!("rgba(38,20,10,{:.3})", 0.3 * a));
        ctx.fill();
    }
    // embers in the scorch, flickering, until the fire is out
    ctx.begin_path();
    for b in bursts.iter().filter(|b| b.t > 3.0) {
        for i in 0..4 {
            let flick = 0.5 + 0.5 * (time / 90.0 + b.rnd(i) * TAU).sin();
            let r = (1.0 + 1.3 * flick) * b.ending();
            let (x, y) = (b.x + (b.rnd(i + 4) - 0.5) * T * 0.6, b.y + T * 0.06 + (b.rnd(i + 8) - 0.5) * T * 0.3);
            ctx.move_to(x + r, y);
            let _ = ctx.arc(x, y, r.max(0.0), 0.0, TAU);
        }
    }
    ctx.set_fill_style_str("#ffb240");
    ctx.fill();
    dust(ctx, bursts);
    rings(ctx, bursts);
}

/// A ring running out over the floor from each cell as it goes off.
fn rings(ctx: &Ctx, bursts: &[Burst]) {
    for b in bursts.iter().filter(|b| (0.0..RING_TICKS).contains(&b.t)) {
        let p = b.t / RING_TICKS;
        let rx = T * (0.15 + RING_REACH * ease_out(p)) * b.size();
        oval(ctx, b.x, b.y + T * 0.05, rx, rx * 0.48, 0.0);
        ctx.set_global_alpha(1.0 - p);
        ctx.set_stroke_style_str("#fff4dc");
        ctx.set_line_width(5.0 * (1.0 - p) + 0.6);
        ctx.stroke();
    }
    ctx.set_global_alpha(1.0);
}

/// Dust thrown up off the floor in a slow wide ring.
fn dust(ctx: &Ctx, bursts: &[Burst]) {
    for b in bursts.iter().filter(|b| (1.0..16.0).contains(&b.t)) {
        let p = (b.t - 1.0) / 15.0;
        let rx = T * (0.3 + 0.85 * ease_out(p)) * b.size();
        oval(ctx, b.x, b.y + T * 0.02, rx, rx * 0.5, 0.0);
        ctx.set_stroke_style_str(&format!("rgba(168,140,104,{:.3})", 0.55 * (1.0 - p)));
        ctx.set_line_width(T * 0.18 * (1.0 - 0.5 * p));
        ctx.stroke();
    }
}

// ---------------------------------------------------------------- glow

/// The light of the fire, in the glow layer: bright as each cell goes off,
/// a low glow while it burns on.
pub(crate) fn draw_glow(g: &Ctx, bursts: &[Burst]) {
    g.set_shadow_color("rgba(255,110,20,1)");
    g.set_shadow_blur(10.0 / GLOW_SCALE);
    // small enough that the cells' lights stay apart and never run together
    // into a beam
    for (hot, color) in [(true, "rgba(255,150,50,0.85)"), (false, "rgba(255,120,30,0.5)")] {
        g.begin_path();
        for b in bursts.iter().filter(|b| (b.heat() > 0.6) == hot) {
            let r = glow_radius(b);
            let (x, y) = (b.x, b.y - T * 0.1);
            g.move_to(x + r, y);
            let _ = g.ellipse(x, y, r, r * 0.8, 0.0, 0.0, TAU);
        }
        g.set_fill_style_str(color);
        g.fill();
    }
    // the flash
    g.begin_path();
    for b in bursts.iter().filter(|b| (0.0..3.0).contains(&b.t)) {
        let r = T * 0.6 * b.size() * (1.0 - b.t / 4.0);
        g.move_to(b.x + r, b.y - T * 0.2);
        let _ = g.arc(b.x, b.y - T * 0.2, r, 0.0, TAU);
    }
    g.set_fill_style_str("rgba(255,250,230,0.95)");
    g.fill();
    g.set_shadow_blur(0.0);
}

/// How far a cell's light reaches, across.
fn glow_radius(b: &Burst) -> f64 {
    let heat = b.heat();
    T * if heat > 0.6 { 0.16 + 0.26 * heat } else { 0.2 * b.ending() } * b.size()
}

// ---------------------------------------------------------------- over

/// What stands up from the blasts, over everything on the board.
pub(crate) fn draw_over(ctx: &Ctx, bursts: &[Burst]) {
    if bursts.is_empty() {
        return;
    }
    ctx.save();
    ctx.set_line_join("round");
    ctx.set_line_cap("round");
    smoke(ctx, bursts);
    cores(ctx, bursts);
    debris(ctx, bursts);
    flashes(ctx, bursts);
    ctx.restore();
}

/// One cell's hot core: a few puffs (x, y, radius), and how far it has cooled
/// (0 to 1). It swells fast, rises a little and shrinks to nothing as it
/// cools; gone 15 ticks after the cell goes off.
struct Core {
    puffs: Vec<(f64, f64, f64)>,
    cool: f64,
}

fn core(b: &Burst) -> Option<Core> {
    if !(0.0..15.0).contains(&b.t) {
        return None;
    }
    let grow = ease_out(b.t / 4.0);
    let cool = ((b.t - 7.0) / 8.0).clamp(0.0, 1.0);
    let n = if b.hub { 6 } else { 4 };
    let (cx, cy) = (b.x, b.y - T * 0.2 - b.t * 0.35);
    let base = T * 0.6 * b.size() * grow * (1.0 - cool).powf(0.7);
    let mut puffs: Vec<(f64, f64, f64)> = (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64 + b.rnd(i) * 0.9;
            let d = T * (0.11 + 0.11 * b.rnd(i + 10)) * grow * b.size();
            (cx + a.cos() * d, cy + a.sin() * d * 0.75, base * (0.19 + 0.08 * b.rnd(i + 20)))
        })
        .collect();
    puffs.push((cx, cy, base * 0.26));
    Some(Core { puffs, cool })
}

/// The cores, orange with a white-hot middle that shrinks first.
fn cores(ctx: &Ctx, bursts: &[Burst]) {
    let cores: Vec<Core> = bursts.iter().filter_map(core).collect();
    for (k, color) in [(None, "rgba(255,140,40,0.9)"), (Some(0.6), "#fff1c4")] {
        ctx.begin_path();
        for c in &cores {
            let k = k.map_or(1.0, |k| k * (1.0 - c.cool));
            for &(x, y, r) in &c.puffs {
                let r = r * k;
                if r > 0.0 {
                    ctx.move_to(x + r, y);
                    let _ = ctx.arc(x, y, r, 0.0, TAU);
                }
            }
        }
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
}

/// One cell's smoke: a few puffs (x, y, radius) from when its core cools,
/// rising, swelling and then shrinking away.
fn smoke_puffs(b: &Burst) -> impl Iterator<Item = (f64, f64, f64)> + '_ {
    let s = b.t - 6.0;
    let n = if s < 0.0 { 0 } else if b.hub { 4 } else { 3 };
    let fade = 1.0 - ((s - 8.0) / 12.0).clamp(0.0, 1.0);
    (0..n).map(move |i| {
        let side = (i as f64 - (n - 1) as f64 / 2.0) * T * 0.17 + (b.rnd(30 + i) - 0.5) * T * 0.1;
        let up = T * 0.32 + s * 0.9 + b.rnd(40 + i) * T * 0.1;
        let r = T * (0.13 + 0.17 * ease_out(s / 7.0)) * b.size() * fade * b.ending();
        (b.x + side + s * 0.3 * (b.rnd(50 + i) - 0.5), b.y - up, r)
    })
}

/// The smoke: soft see-through puffs that darken where they overlap, with a
/// lighter top.
fn smoke(ctx: &Ctx, bursts: &[Burst]) {
    for (k, dx, dy, color) in [(1.15, 0.0, 0.0, "rgba(92,86,82,0.42)"), (0.6, -0.2, -0.25, "rgba(170,164,158,0.35)")] {
        ctx.begin_path();
        for b in bursts {
            for (x, y, r) in smoke_puffs(b) {
                let rr = r * k;
                if rr > 0.0 {
                    let (x, y) = (x + dx * r, y + dy * r);
                    ctx.move_to(x + rr, y);
                    let _ = ctx.arc(x, y, rr, 0.0, TAU);
                }
            }
        }
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
}

/// A white flash as each cell goes off, 0.6 of a tile across at most.
fn flashes(ctx: &Ctx, bursts: &[Burst]) {
    for b in bursts.iter().filter(|b| (0.0..3.0).contains(&b.t)) {
        let p = b.t / 3.0;
        circle(ctx, b.x, b.y - T * 0.2, T * 0.6 * b.size() * (0.7 + 0.3 * p));
        ctx.set_global_alpha(1.0 - p);
        ctx.set_fill_style_str("#ffffff");
        ctx.fill();
    }
    ctx.set_global_alpha(1.0);
}

/// One cell's bits of floor: thrown up, falling back, tumbling, then lying
/// on the floor and shrinking away. Each is (x, y, turn, size).
fn debris_bits(b: &Burst) -> impl Iterator<Item = (f64, f64, f64, f64)> + '_ {
    let t = b.t;
    let n = if (0.5..DEBRIS_TICKS).contains(&t) { 4 } else { 0 };
    let fade = 1.0 - ((t - (DEBRIS_TICKS - 4.0)) / 4.0).clamp(0.0, 1.0);
    (0..n).map(move |i| {
        let a = (b.rnd(100 + i) - 0.5) * 2.4 - PI / 2.0;
        let v = T * (0.06 + 0.04 * b.rnd(104 + i));
        let floor = b.y + T * (0.05 + 0.2 * b.rnd(108 + i));
        let x = b.x + a.cos() * v * t;
        let y = (b.y - T * 0.1 + a.sin() * v * t + 0.025 * T * t * t).min(floor);
        let turn = t * 0.5 + b.rnd(112 + i) * TAU;
        (x, y, turn, (2.2 + 1.6 * b.rnd(116 + i)) * fade)
    })
}

/// The bits of floor, brown with a dark outline.
fn debris(ctx: &Ctx, bursts: &[Burst]) {
    ctx.begin_path();
    for (x, y, turn, s) in bursts.iter().flat_map(debris_bits).filter(|d| d.3 > 0.3) {
        for k in 0..4 {
            let q = turn + k as f64 * PI / 2.0;
            let (px, py) = (x + q.cos() * s, y + q.sin() * s * 0.8);
            if k == 0 {
                ctx.move_to(px, py);
            } else {
                ctx.line_to(px, py);
            }
        }
        ctx.close_path();
    }
    ctx.set_fill_style_str("#6a5240");
    ctx.fill();
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(1.2);
    ctx.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Mode, Tile};

    /// A cross of fire `age` ticks old round (bx, by), arms of `arms` cells,
    /// with a strip of an air raid's fire, which has no bomb, at `raid`.
    fn blast(arms: [((i32, i32), i32); 4], (bx, by): (i32, i32), raid: (i32, i32), age: u8) -> State {
        let mut st = bb_sim::new_game(bb_sim::maps::first(Mode::Battle), 7, &[bb_sim::PlayerSpec { team: 0, hero: 0, skin: 0 }]);
        st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
        let mut burn = |x: i32, y: i32, shape: u8| {
            let c = (y * W + x) as usize;
            st.flames[c] = FLAME_TICKS - age;
            st.flame_shape[c] |= shape;
        };
        burn(bx, by, FLAME_CENTER);
        for ((dx, dy), n) in arms {
            for k in 1..=n {
                burn(bx + dx * k, by + dy * k, if dx != 0 { FLAME_H } else { FLAME_V });
            }
        }
        burn(raid.0, raid.1, FLAME_V);
        st
    }

    /// Every burning cell gets one burst, the bomb's the big one, and they go
    /// off one after another from the bomb out to the arms' ends.
    #[test]
    fn every_burning_cell_goes_off_outward_from_its_bomb() {
        let (bx, by) = (11, 7);
        let arms = [((-1, 0), 2), ((1, 0), 4), ((0, -1), 3), ((0, 1), 1)];
        // just past the left arm, but running up and down: not part of it
        let raid = (bx - 3, by);
        let st = blast(arms, (bx, by), raid, 5);
        let bursts = bursts(&st);
        assert_eq!(bursts.len(), 1 + 2 + 4 + 3 + 1 + 1);
        let at = |x: i32, y: i32| {
            let (px, py) = pos(x as f64 + 0.5, y as f64 + 0.5);
            bursts.iter().find(|b| (b.x, b.y) == (px, py)).unwrap_or_else(|| panic!("no burst at ({x}, {y})"))
        };
        let hub = at(bx, by);
        assert!(hub.hub && hub.t == 5.0);
        assert_eq!(bursts.iter().filter(|b| b.hub).count(), 1);
        for ((dx, dy), n) in arms {
            for k in 1..=n {
                let b = at(bx + dx * k, by + dy * k);
                assert!((b.t - (5.0 - k as f64 * STAGGER)).abs() < 1e-9, "cell {k} out along ({dx}, {dy}) went off at {}", b.t);
            }
        }
        assert_eq!(at(raid.0, raid.1).t, 5.0, "fire with no bomb goes off all at once");
    }

    /// Two cells' lights side by side, even the bomb's big one, are together
    /// narrower than a tile, so they never run together into a beam; and each
    /// keeps on until the fire is out.
    #[test]
    fn the_cells_lights_stay_apart_until_the_fire_is_out() {
        let arms = [((-1, 0), 6), ((1, 0), 6), ((0, -1), 6), ((0, 1), 6)];
        for age in 0..FLAME_TICKS {
            for b in bursts(&blast(arms, (11, 7), (2, 2), age)) {
                let r = glow_radius(&b);
                assert!(r <= T * 0.42 * b.size() + 1e-9 && T * 0.42 * (1.0 + 1.3) < T, "age {age}: light {r:.1} px across");
                assert!(r > 1.0, "age {age}: no light with {} ticks of fire left", b.left);
            }
        }
    }

    /// The core, smoke and bits of floor all die down as the fire does, so
    /// nothing is left to vanish at once when it goes out; and the bits land
    /// on the floor near their own cell.
    #[test]
    fn nothing_is_left_to_vanish_when_the_fire_goes_out() {
        let arms = [((-1, 0), 6), ((1, 0), 6), ((0, -1), 6), ((0, 1), 6)];
        for age in 0..FLAME_TICKS {
            for b in bursts(&blast(arms, (11, 7), (2, 2), age)) {
                for (x, y, _, s) in debris_bits(&b) {
                    assert!((x - b.x).abs() <= T * 1.6 && y <= b.y + T * 0.25 && y >= b.y - T * 0.5, "age {age}: a bit at ({:.0}, {:.0}) from its cell", x - b.x, y - b.y);
                    if b.t > DEBRIS_TICKS - 1.0 {
                        assert!(s < 1.0, "age {age}: a bit {s:.1} px big about to vanish");
                    }
                }
                if b.left <= 1.0 {
                    assert!(core(&b).is_none(), "age {age}: a core when the fire goes out");
                    for (_, _, r) in smoke_puffs(&b) {
                        assert!(r < 2.0, "age {age}: smoke {r:.1} px big when the fire goes out");
                    }
                }
                if let Some(c) = core(&b).filter(|_| b.t >= 14.0) {
                    assert!(c.puffs.iter().all(|p| p.2 < 3.0), "age {age}: a core still big as it goes");
                }
            }
        }
    }
}
