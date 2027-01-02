//! The blow of the workshop's spider: each cell its scythes set on fire goes off as
//! electricity, from the spider outward, whatever the style of the blasts is.
//!
//! A cell goes off with a jagged star of light and two bolts leaping out of it, a ring runs out
//! over the floor and sparks fly; then arcs crawl over its charred plate, from cell to
//! cell along the lane, until its fire is out, so a cell that still burns always shows. Drawn
//! in three goes, as explosions are (`bursts`): on the floor, in the glow layer and over
//! everything.

use super::*;

/// Ticks between one cell going off and the next one out.
const STAGGER: f64 = 1.5;
/// How long a cell's star and its bolts last, its ring runs and its sparks fly.
const STAR: f64 = 15.0;
const LEAP: f64 = 12.0;
const RING: f64 = 13.0;
const SPARKS: f64 = 18.0;
const SPIKES: usize = 9;

/// Dark under the light, as the ink round everything else is: it has to show on the pale floor.
const DARK: &str = "rgba(5,40,16,0.9)";
const GREEN: &str = "#4dff3a";
const LIME: &str = "#dcff4a";
const WHITE: &str = "#fbfff0";

/// One cell of the blow, in game pixels.
pub(super) struct Shock {
    pub(super) cell: usize,
    /// The middle of it on the floor.
    pub(super) at: (f64, f64),
    /// How many cells out from the spider it is: 0 right beside it.
    out: i32,
    /// Ticks since it went off; below 0 it has not yet.
    pub(super) t: f64,
    /// Ticks its fire has left.
    pub(super) left: f64,
}

impl Shock {
    pub(super) fn new(cell: usize, out: i32, since: f64, left: f64) -> Shock {
        let (tx, ty) = cell_grid(cell);
        Shock { cell, at: pos(tx as f64 + 0.5, ty as f64 + 0.5), out, t: since - out as f64 * STAGGER, left }
    }

    /// 1, falling to 0 over the fire's last ticks.
    fn ending(&self) -> f64 {
        (self.left / 7.0).min(1.0)
    }

    /// How large its star is, 0 to 1: there at once, and gone again slower.
    fn star(&self) -> f64 {
        if !(0.0..STAR).contains(&self.t) {
            return 0.0;
        }
        ((self.t + 1.0) / 3.0).min(1.0) * (1.0 - ((self.t - 6.0) / (STAR - 6.0)).max(0.0).powi(2))
    }

    /// Its dice, which fall anew every `ARC_MS`.
    fn dice(&self, time: f64, salt: u32) -> Spark {
        Spark(cell_hash(self.cell, ((time / ARC_MS) as u32).wrapping_mul(7919).wrapping_add(salt)) | 1)
    }

    /// A number from 0 to 1, the same for this cell every frame.
    pub(super) fn rnd(&self, k: u32) -> f64 {
        (cell_hash(self.cell, k) % 1000) as f64 / 1000.0
    }
}

fn ease_out(x: f64) -> f64 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

/// Strokes the path there is, once for each colour and width.
fn strokes(ctx: &CanvasRenderingContext2d, of: &[(&str, f64)]) {
    for &(color, width) in of {
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(width);
        ctx.stroke();
    }
}

fn line(ctx: &CanvasRenderingContext2d, pts: &[(f64, f64)]) {
    for (k, &(x, y)) in pts.iter().enumerate() {
        if k == 0 { ctx.move_to(x, y) } else { ctx.line_to(x, y) }
    }
}

/// The live floor: charred plates with a bright rim, arcs crawling over them, and the rings.
pub(super) fn draw_floor(ctx: &CanvasRenderingContext2d, shocks: &[Shock], time: f64) {
    ctx.save();
    ctx.set_line_join("miter");
    ctx.set_miter_limit(5.0);
    for s in shocks {
        let (x, y) = (s.at.0 - T / 2.0, s.at.1 - T / 2.0);
        ctx.set_global_alpha(s.ending());
        rrect(ctx, x + 2.5, y + 2.5, T - 5.0, T - 5.0, 6.0);
        ctx.set_fill_style_str("rgba(6,48,20,0.55)");
        ctx.fill();
        strokes(ctx, &[(DARK, 4.0), (GREEN, 2.2)]);
    }
    // all arcs in one path: one cell's own, out of its middle, and those to the next cell out
    let fade = shocks.iter().map(Shock::ending).fold(0.0, f64::max);
    ctx.set_global_alpha(fade);
    ctx.begin_path();
    for s in shocks.iter().filter(|s| s.t >= 0.0) {
        let mut dice = s.dice(time, 1);
        let turn = dice.next() * PI;
        for k in 0..3 {
            let a = turn + k as f64 * TAU / 3.0 + dice.next() * 0.5;
            let r = T * (0.36 + 0.1 * dice.next());
            line(ctx, &jag(s.at, (s.at.0 + a.cos() * r, s.at.1 + a.sin() * r), 0.5, 2, &mut dice));
        }
        for n in shocks.iter().filter(|n| n.out == s.out + 1 && n.t >= 0.0 && (n.at.0 - s.at.0).abs() + (n.at.1 - s.at.1).abs() < T * 1.1) {
            line(ctx, &jag(s.at, n.at, 0.34, 3, &mut dice));
        }
    }
    strokes(ctx, &[(DARK, 5.4), (LIME, 3.2), (WHITE, 1.3)]);
    for s in shocks.iter().filter(|s| (0.0..RING).contains(&s.t)) {
        let p = s.t / RING;
        let r = T * (0.2 + 0.75 * ease_out(p));
        oval(ctx, s.at.0, s.at.1, r, r * 0.62, 0.0);
        ctx.set_global_alpha(1.0 - p);
        strokes(ctx, &[(GREEN, 6.0 * (1.0 - p) + 1.0), (WHITE, 2.4 * (1.0 - p) + 0.4)]);
    }
    ctx.restore();
}

/// Its light, in the glow layer: bright as each cell goes off, low while it burns on.
pub(super) fn draw_glow(g: &CanvasRenderingContext2d, shocks: &[Shock], time: f64) {
    g.set_shadow_color("rgba(70,255,50,1)");
    g.set_shadow_blur(16.0 / GLOW_SCALE);
    g.begin_path();
    for s in shocks {
        let r = T * (0.24 * s.ending() + 0.36 * s.star());
        g.move_to(s.at.0 + r, s.at.1);
        let _ = g.ellipse(s.at.0, s.at.1, r, r * 0.85, 0.0, 0.0, TAU);
    }
    g.set_fill_style_str("rgba(90,255,60,0.6)");
    g.fill();
    g.begin_path();
    for s in shocks {
        leap(g, s, 1.0, time);
    }
    g.set_fill_style_str("rgba(190,255,80,0.9)");
    g.fill();
    g.set_shadow_blur(0.0);
}

/// Adds the bolts that leap out of a cell, `k` of their width: sharp zigzags, thick at the star
/// and pointed at the far end.
fn leap(ctx: &CanvasRenderingContext2d, s: &Shock, k: f64, time: f64) {
    if !(0.0..LEAP).contains(&s.t) {
        return;
    }
    let mut dice = s.dice(time, 2);
    let from = (s.at.0, s.at.1 - T * 0.1);
    let grown = ease_out((s.t + 1.5) / 4.0) * (1.0 - (s.t / LEAP).powi(4));
    for side in [-1.0, 1.0] {
        let a = -FRAC_PI_2 + side * (0.25 + 0.75 * s.rnd(if side < 0.0 { 4 } else { 5 })) + dice.next() * 0.12;
        let long = T * (1.05 + 0.45 * s.rnd(if side < 0.0 { 6 } else { 7 })) * grown;
        let ((ux, uy), kink) = ((a.cos(), a.sin()), T * 0.13 * if dice.next() < 0.0 { -1.0 } else { 1.0 });
        // along it, aside, and half as wide as it is there
        let bends = [(0.0, 0.0, 6.5), (0.40, kink, 4.6), (0.50, -kink * 0.8, 4.0), (0.76, kink * 0.5, 2.6), (0.82, -kink * 0.4, 2.0)];
        let at = |(f, off, _): (f64, f64, f64), w: f64| (from.0 + ux * long * f - uy * (off + w), from.1 + uy * long * f + ux * (off + w));
        let tip = long * (0.9 + 0.1 * k);
        let (x, y) = at(bends[0], -bends[0].2 * k);
        ctx.move_to(x, y);
        for b in &bends[1..] {
            let (x, y) = at(*b, -b.2 * k);
            ctx.line_to(x, y);
        }
        ctx.line_to(from.0 + ux * tip, from.1 + uy * tip);
        for b in bends.iter().rev() {
            let (x, y) = at(*b, b.2 * k);
            ctx.line_to(x, y);
        }
        ctx.close_path();
    }
}

/// What stands up from the cells, over everything on the board: bolts, stars and sparks.
pub(super) fn draw_over(ctx: &CanvasRenderingContext2d, shocks: &[Shock], time: f64) {
    if shocks.is_empty() {
        return;
    }
    ctx.save();
    for (k, color) in [(1.0, LIME), (0.42, WHITE)] {
        ctx.begin_path();
        for s in shocks {
            leap(ctx, s, k, time);
        }
        if k == 1.0 {
            ctx.set_line_join("round");
            strokes(ctx, &[(DARK, 4.0)]);
        }
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
    for (k, color) in [(1.0, DARK), (0.86, GREEN), (0.58, LIME), (0.34, WHITE)] {
        ctx.begin_path();
        for s in shocks.iter().filter(|s| s.star() > 0.0) {
            star_path(ctx, s, k, time);
        }
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
    for (grow, color) in [(1.6, DARK), (0.0, LIME)] {
        ctx.begin_path();
        for s in shocks {
            for (x, y, r) in sparks(s) {
                ctx.move_to(x + r + grow, y);
                let _ = ctx.arc(x, y, r + grow, 0.0, TAU);
            }
        }
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
    ctx.restore();
}

/// Adds the star of a cell, `k` of its size: long spikes and short ones, new ones every moment.
fn star_path(ctx: &CanvasRenderingContext2d, s: &Shock, k: f64, time: f64) {
    let mut dice = s.dice(time, 3);
    let size = T * s.star() * if s.out == 0 { 0.98 } else { 0.84 };
    let (x, y) = (s.at.0, s.at.1 - T * 0.1);
    let turn = dice.next();
    for i in 0..SPIKES * 2 {
        let a = turn + i as f64 * PI / SPIKES as f64;
        let r = size * if i % 2 == 0 { k * (0.84 + 0.2 * dice.next()) } else { k * 0.44 };
        let (px, py) = (x + a.cos() * r, y + a.sin() * r);
        if i == 0 { ctx.move_to(px, py) } else { ctx.line_to(px, py) }
    }
    ctx.close_path();
}

/// The sparks of a cell, thrown up and falling back: each is (x, y, radius).
fn sparks(s: &Shock) -> impl Iterator<Item = (f64, f64, f64)> + '_ {
    let n = if (0.0..SPARKS).contains(&s.t) { 5 } else { 0 };
    (0..n).map(move |i| {
        let a = -FRAC_PI_2 + (s.rnd(20 + i) - 0.5) * 2.6;
        let v = T * (0.07 + 0.05 * s.rnd(30 + i));
        let (x, y) = (s.at.0 + a.cos() * v * s.t, s.at.1 - T * 0.1 + a.sin() * v * s.t + 0.0042 * T * s.t * s.t);
        (x, y.min(s.at.1 + T * 0.3), (1.6 + 1.4 * s.rnd(40 + i)) * (1.0 - s.t / SPARKS))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It goes off from the spider outward, and every cell is done by the time its fire is out.
    #[test]
    fn a_shock_runs_outward_and_is_over_with_the_fire() {
        let at = |out: i32, t: u8| Shock::new(idx(5, 5), out, t as f64, (FLAME_TICKS - t) as f64);
        assert!(at(0, 0).star() > 0.0 && at(1, 0).star() == 0.0);
        for out in 0..5 {
            let first = (0..FLAME_TICKS).find(|&t| at(out, t).star() > 0.0).expect("it goes off");
            assert_eq!(first, (out as f64 * STAGGER).ceil() as u8);
            assert!(at(out, FLAME_TICKS - 1).star() == 0.0 && at(out, FLAME_TICKS - 1).ending() < 0.2);
            assert!((0..FLAME_TICKS - 8).all(|t| at(out, t).ending() == 1.0), "its plate shows while it burns");
        }
    }
}
