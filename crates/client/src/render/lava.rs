//! Lava on the floor: what the volcano's tortoise leaves behind as it slides, and the blow
//! of its feet, under which each cell it sets on fire throws up a spout of it, from the
//! tortoise outward, whatever the style of the blasts is.
//!
//! A pool is drawn as long as its cell burns: it wells up, runs together with those next to
//! it, and shrinks to nothing as it cools. Drawn in three goes, as explosions are
//! (`bursts`): on the floor, in the glow layer and over everything.

use super::shocks::Shock;
use super::*;
use bb_sim::FLAME_LAVA;
use bb_sim::monsters::LAVA_TICKS;

/// How long a spout stands, in ticks, how long its drops fly, and how high it goes, in cells.
const SPOUT: f64 = 19.0;
const DROPS: f64 = 24.0;
const HIGH: f64 = 1.35;

/// Its crust, which is the ink round it, and it from its edge inward.
const CRUST: &str = "#2b100c";
const RED: &str = "#d63a0a";
const ORANGE: &str = "#f9680f";
const GOLD: &str = "#ff9a22";
const YELLOW: &str = "#ffc938";
const WHITE: &str = "#fff4c4";
/// The top of a slab of crust.
const STONE: &str = "#4a2a25";

/// A cell under lava, in game pixels.
pub(super) struct Pool {
    cell: usize,
    at: (f64, f64),
    /// How much (0..1) of the cell it covers.
    size: f64,
}

impl Pool {
    /// Of a cell that has burnt for `age` ticks and has `left` to go.
    fn new(cell: usize, age: f64, left: f64) -> Pool {
        let (tx, ty) = cell_grid(cell);
        let grown = ((age + 2.0) / 7.0).clamp(0.3, 1.0);
        Pool { cell, at: pos(tx as f64 + 0.5, ty as f64 + 0.5), size: grown * (left / 22.0).min(1.0).sqrt() }
    }

    fn rnd(&self, k: u32) -> f64 {
        (cell_hash(self.cell, k) % 1000) as f64 / 1000.0
    }
}

/// The lava a slide has left.
pub(super) fn trail(st: &State) -> Vec<Pool> {
    let burns = |&c: &usize| st.flames[c] > 0 && st.flame_shape[c] & FLAME_LAVA != 0;
    (0..CELLS).filter(burns).map(|c| Pool::new(c, LAVA_TICKS.saturating_sub(st.flames[c]) as f64, st.flames[c] as f64)).collect()
}

/// The lava under the spouts.
pub(super) fn under(spouts: &[Shock]) -> Vec<Pool> {
    spouts.iter().map(|s| Pool::new(s.cell, s.t, s.left * 2.0)).collect()
}

/// Adds all pools to the path, `inset` px smaller all round, run together where they meet.
fn pool_path(ctx: &CanvasRenderingContext2d, pools: &[Pool], inset: f64) {
    let half = |size: f64| (T / 2.0 + 1.5) * size - inset;
    for p in pools {
        let r = half(p.size);
        if r > 0.5 {
            rrect_path(ctx, (p.at.0 - r, p.at.1 - r), (2.0 * r, 2.0 * r), r * 0.5);
        }
        for n in pools.iter().filter(|n| n.cell == p.cell + 1 && n.cell % W as usize != 0 || n.cell == p.cell + W as usize) {
            let r = half(p.size.min(n.size)) * 0.94;
            if r > 0.5 {
                let down = n.cell != p.cell + 1;
                let (w, h) = if down { (2.0 * r, n.at.1 - p.at.1) } else { (n.at.0 - p.at.0, 2.0 * r) };
                ctx.rect(p.at.0 - if down { r } else { 0.0 }, p.at.1 - if down { 0.0 } else { r }, w, h);
            }
        }
        // four that meet at a corner leave no hole there
        let size = |d: usize| pools.iter().find(|n| n.cell == p.cell + d).map_or(0.0, |n| n.size);
        let least = [1, W as usize, W as usize + 1].map(size).into_iter().fold(p.size, f64::min);
        if (p.cell + 1) % W as usize != 0 && least > 0.0 {
            let r = T / 2.0 * least;
            ctx.rect(p.at.0 + T / 2.0 - r, p.at.1 + T / 2.0 - r, 2.0 * r, 2.0 * r);
        }
    }
}

/// A box with round corners, clockwise as `rect` goes, added to the path.
fn rrect_path(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), (w, h): (f64, f64), r: f64) {
    ctx.move_to(x + r, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, r);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, r);
    let _ = ctx.arc_to(x, y + h, x, y, r);
    let _ = ctx.arc_to(x, y, x + w, y, r);
    ctx.close_path();
}

fn fill(ctx: &CanvasRenderingContext2d, color: &str) {
    ctx.set_fill_style_str(color);
    ctx.fill();
}

/// The pools: a crust, the lava in it with slabs of rock adrift, and bubbles that swell and burst.
pub(super) fn draw_floor(ctx: &CanvasRenderingContext2d, pools: &[Pool], time: f64) {
    if pools.is_empty() {
        return;
    }
    for (inset, color) in [(0.0, CRUST), (3.0, RED), (6.5, ORANGE)] {
        ctx.begin_path();
        pool_path(ctx, pools, inset);
        fill(ctx, color);
    }
    let blob = |x: f64, y: f64, rx: f64, ry: f64, turn: f64| {
        ctx.move_to(x + rx * turn.cos(), y + rx * turn.sin());
        let _ = ctx.ellipse(x, y, rx, ry, turn, 0.0, TAU);
    };
    // where it is hottest, slowly on the move
    for (grow, color) in [(1.0, GOLD), (0.62, YELLOW)] {
        ctx.begin_path();
        for p in pools {
            let a = time / 1900.0 + p.rnd(0) * TAU;
            let far = T * 0.16 * p.size;
            let (x, y) = (p.at.0 + a.cos() * far, p.at.1 + (a * 1.3).sin() * far);
            blob(x, y, T * (0.26 + 0.10 * p.rnd(4)) * p.size * grow, T * 0.15 * p.size * grow, (p.rnd(8) - 0.5) * 1.6);
        }
        fill(ctx, color);
    }
    // slabs of crust adrift on it, in some cells only, each of its own shape
    for (grow, color) in [(1.0, RED), (0.80, CRUST), (0.50, STONE)] {
        ctx.begin_path();
        for p in pools.iter().filter(|p| p.rnd(11) < 0.7) {
            let a = time / 2600.0 + p.rnd(12) * TAU;
            let (x, y) = (p.at.0 + T * (0.5 * (p.rnd(13) - 0.5) + 0.05 * a.cos()) * p.size, p.at.1 + T * (0.5 * (p.rnd(14) - 0.5) + 0.05 * a.sin()) * p.size);
            let r = T * (0.15 + 0.10 * p.rnd(15)) * p.size * grow;
            for i in 0..6 {
                let (turn, far) = ((i as f64 + 0.5 * p.rnd(16 + i)) / 6.0 * TAU + 0.15 * a.sin(), r * (0.75 + 0.45 * p.rnd(22 + i)));
                let at = (x + turn.cos() * far, y + turn.sin() * far * 0.72);
                if i == 0 { ctx.move_to(at.0, at.1) } else { ctx.line_to(at.0, at.1) }
            }
            ctx.close_path();
        }
        fill(ctx, color);
    }
    for (grow, color) in [(1.0, RED), (0.72, WHITE)] {
        ctx.begin_path();
        for p in pools {
            let f = (time / 900.0 + p.rnd(30)).fract();
            let n = ((time / 900.0 + p.rnd(30)).floor() as u32).wrapping_mul(31);
            let r = T * 0.085 * f * p.size * grow;
            let (x, y) = (p.at.0 + T * 0.5 * (p.rnd(n.wrapping_add(31)) - 0.5) * p.size, p.at.1 + T * 0.5 * (p.rnd(n.wrapping_add(32)) - 0.5) * p.size);
            ctx.move_to(x + r, y);
            let _ = ctx.arc(x, y, r, 0.0, TAU);
        }
        fill(ctx, color);
    }
}

/// Its light, in the glow layer.
pub(super) fn draw_glow(g: &CanvasRenderingContext2d, pools: &[Pool], spouts: &[Shock]) {
    g.set_shadow_color("rgba(255,110,20,1)");
    g.set_shadow_blur(15.0 / GLOW_SCALE);
    g.begin_path();
    pool_path(g, pools, 9.0);
    fill(g, "rgba(255,120,24,0.55)");
    g.begin_path();
    for s in spouts.iter().filter(|s| (0.0..SPOUT).contains(&s.t)) {
        let r = T * 0.24;
        let high = T * HIGH * height(s.t);
        g.move_to(s.at.0 + r, s.at.1 - high);
        let _ = g.arc(s.at.0, s.at.1 - high, r, 0.0, TAU);
    }
    fill(g, "rgba(255,170,50,0.7)");
    g.set_shadow_blur(0.0);
}

/// How high (0..1) a spout stands `t` ticks after it broke out: there at once, and it sinks back.
fn height(t: f64) -> f64 {
    let k = (t / SPOUT).clamp(0.0, 1.0);
    (PI * k.powf(0.62)).sin().max(0.0)
}

/// What stands up from the lava, over everything on the board: the embers over the pools,
/// and the spouts with their drops.
pub(super) fn draw_over(ctx: &CanvasRenderingContext2d, pools: &[Pool], spouts: &[Shock], time: f64) {
    if !pools.is_empty() {
        ctx.begin_path();
        for p in pools {
            for k in 0..2 {
                let f = (time / 1100.0 + p.rnd(40 + k)).fract();
                let (x, y) = (p.at.0 + T * (0.6 * (p.rnd(44 + k) - 0.5) + 0.08 * (f * 7.0 + p.rnd(k)).sin()), p.at.1 - T * 0.75 * f);
                let r = 2.0 * (1.0 - f) * p.size;
                ctx.move_to(x + r, y);
                let _ = ctx.arc(x, y, r, 0.0, TAU);
            }
        }
        fill(ctx, YELLOW);
    }
    if spouts.is_empty() {
        return;
    }
    for (k, grow, color) in [(1.0, 2.0, CRUST), (1.0, 0.0, RED), (0.72, 0.0, ORANGE), (0.40, 0.0, YELLOW)] {
        ctx.begin_path();
        for s in spouts.iter().filter(|s| (0.0..SPOUT).contains(&s.t)) {
            spout_path(ctx, s, k, grow);
        }
        for s in spouts {
            for (x, y, r) in drops(s) {
                let r = (r * (0.4 + 0.6 * k)).max(0.0) + grow * 0.7;
                ctx.move_to(x + r, y);
                let _ = ctx.arc(x, y, r, 0.0, TAU);
            }
        }
        fill(ctx, color);
    }
}

/// Adds the spout of a cell, `k` of its width and `grow` px wider all round: a broad foot, a
/// waist, and a heavy head.
fn spout_path(ctx: &CanvasRenderingContext2d, s: &Shock, k: f64, grow: f64) {
    let up = height(s.t);
    let thin = (1.0 - s.t / SPOUT).powf(0.35);
    let high = T * HIGH * up * (0.85 + 0.3 * s.rnd(50)) * (0.94 + 0.06 * k);
    let (x, y) = (s.at.0, s.at.1 + T * 0.12);
    let lean = T * 0.16 * (s.rnd(51) - 0.5) * 2.0;
    let (foot, waist, head) = (T * 0.36 * k * thin + grow, T * 0.15 * k * thin + grow, T * 0.19 * k * thin + grow);
    ctx.move_to(x - foot, y);
    ctx.quadratic_curve_to(x - waist, y - high * 0.15, x + lean * 0.5 - waist, y - high * 0.55);
    ctx.line_to(x + lean - head, y - high);
    let _ = ctx.arc(x + lean, y - high, head, PI, TAU);
    ctx.line_to(x + lean * 0.5 + waist, y - high * 0.55);
    ctx.quadratic_curve_to(x + waist, y - high * 0.15, x + foot, y);
    // its foot is round, as it stands on the floor
    ctx.quadratic_curve_to(x, y + foot * 0.62, x - foot, y);
    ctx.close_path();
}

/// The drops a spout throws off, up and back down: each is (x, y, radius).
fn drops(s: &Shock) -> impl Iterator<Item = (f64, f64, f64)> + '_ {
    let t = s.t - 2.0;
    let n = if (0.0..DROPS).contains(&t) { 6 } else { 0 };
    (0..n).map(move |i| {
        let a = -FRAC_PI_2 + (s.rnd(60 + i) - 0.5) * 1.7;
        let v = T * (0.085 + 0.05 * s.rnd(70 + i));
        let (x, y) = (s.at.0 + a.cos() * v * t, s.at.1 - T * 0.3 + a.sin() * v * t + 0.0052 * T * t * t);
        (x, y.min(s.at.1 + T * 0.3), (2.6 + 2.2 * s.rnd(80 + i)) * (1.0 - t / DROPS))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lava is to be seen for as long as it burns, the trail's and the spouts'.
    #[test]
    fn lava_shows_while_it_burns() {
        for age in 0..LAVA_TICKS {
            let p = Pool::new(idx(5, 5), age as f64, (LAVA_TICKS - age) as f64);
            assert!(p.size > 0.2 && p.size <= 1.0, "after {age} ticks it is {:.2} of its cell", p.size);
        }
        for out in 0..5 {
            for t in 0..FLAME_TICKS {
                let s = [Shock::new(idx(5, 5), out, t as f64, (FLAME_TICKS - t) as f64)];
                assert!(under(&s)[0].size > 0.25, "{out} cells out, {t} ticks on");
            }
        }
    }

    /// Each spout breaks out after the one before it, and has sunk back before its fire is out.
    #[test]
    fn spouts_run_outward_and_sink_back() {
        let high = |out: i32, t: u8| {
            let s = Shock::new(idx(5, 5), out, t as f64, (FLAME_TICKS - t) as f64);
            if (0.0..SPOUT).contains(&s.t) { height(s.t) } else { 0.0 }
        };
        let highest = |out: i32| (0..FLAME_TICKS).max_by(|&a, &b| high(out, a).total_cmp(&high(out, b))).unwrap();
        for out in 0..5 {
            assert!(high(out, highest(out)) > 0.97 && high(out, FLAME_TICKS - 2) < 0.05);
            assert!(out == 0 || highest(out) > highest(out - 1));
        }
    }
}
