//! The spider's webs: on the floor, on their way there, and round whoever is tied up in one.
//! Pale silk with dark green under it, so that it shows on the workshop's grey floor.

use bb_sim::{WEB_FLY, WEB_LIFE, WEBBED_TICKS, Web};

use super::*;

const SPOKES: usize = 8;
/// Where its rings are, as parts of its radius.
const RINGS: [f64; 3] = [0.36, 0.63, 0.90];
const SILK: &str = "#e6ffd6";
const UNDER: &str = "rgba(6,44,20,0.88)";
/// How far out a web reaches on the floor.
const REACH: f64 = T * 0.49;
/// Ticks over which an old one fades, and over which the last threads round a hero rattle.
const FADES: f64 = 70.0;
const RATTLES: u16 = 30;
/// How high over its target a web flies at most, and where it comes out of the spider.
const ARCH: f64 = T * 1.5;
const POD: f64 = T * 0.75;

/// A web's path, `r` wide, turned by `turn`, no two with the same threads.
fn web_path(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), r: f64, turn: f64, seed: usize) {
    let spokes: Vec<(f64, f64)> = (0..SPOKES)
        .map(|i| {
            let off = |salt: u32| (cell_hash(seed, salt + i as u32) % 100) as f64 / 100.0 - 0.5;
            (turn + (i as f64 + 0.32 * off(10)) * TAU / SPOKES as f64, r * (0.96 + 0.16 * off(30)))
        })
        .collect();
    let at = |i: usize, k: f64| {
        let (a, far) = spokes[i % SPOKES];
        (x + a.cos() * far * k, y + a.sin() * far * k)
    };
    ctx.begin_path();
    for i in 0..SPOKES {
        ctx.move_to(x, y);
        let (px, py) = at(i, 1.0);
        ctx.line_to(px, py);
    }
    for k in RINGS {
        let (px, py) = at(0, k);
        ctx.move_to(px, py);
        for i in 0..SPOKES {
            // each thread sags towards the middle
            let ((ax, ay), (bx, by)) = (at(i, k), at(i + 1, k));
            let (cx, cy) = ((ax + bx) / 2.0, (ay + by) / 2.0);
            ctx.quadratic_curve_to(cx + (x - cx) * 0.34, cy + (y - cy) * 0.34, bx, by);
        }
    }
}

fn silk(ctx: &CanvasRenderingContext2d, thick: f64) {
    for (color, width) in [(UNDER, thick + 2.6), (SILK, thick)] {
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(width);
        ctx.stroke();
    }
}

/// How much (0..1) of a web on the floor there still is.
fn strength(w: &Web) -> f64 {
    (w.left as f64 / FADES).min(1.0)
}

/// The webs on the floor, and the marks where those in the air will come down.
pub(super) fn draw_floor(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    if st.webs.is_empty() {
        return;
    }
    ctx.save();
    ctx.set_line_cap("round");
    for w in &st.webs {
        let (x, y) = pos(w.x as f64 + 0.5, w.y as f64 + 0.5);
        if w.fly > 0 {
            let f = 1.0 - w.fly as f64 / WEB_FLY as f64;
            circle(ctx, x, y, REACH * (0.35 + 0.65 * f));
            ctx.set_fill_style_str(&format!("rgba(20,120,34,{:.3})", 0.16 + 0.24 * f));
            ctx.fill();
            circle(ctx, x, y, REACH);
            ctx.set_stroke_style_str("rgba(8,74,24,0.85)");
            ctx.set_line_width(2.2);
            let _ = ctx.set_line_dash(&js_sys::Array::of2(&7.0.into(), &5.0.into()));
            ctx.stroke();
            let _ = ctx.set_line_dash(&js_sys::Array::new());
            continue;
        }
        // it is pressed flat as it lands, and springs back
        let down = (WEB_LIFE - w.left.min(WEB_LIFE)) as f64;
        let r = REACH * (1.0 + 0.16 * (-down / 5.0).exp() * (down * 0.7).cos());
        ctx.set_global_alpha(strength(w));
        circle(ctx, x, y, r * 0.95);
        ctx.set_fill_style_str("rgba(10,70,26,0.3)");
        ctx.fill();
        web_path(ctx, (x, y), r, 0.2, w.cell());
        silk(ctx, 1.9);
        // a charge runs out along it now and then
        let p = (time / 1500.0 + (w.cell() % 7) as f64 / 7.0).fract();
        circle(ctx, x, y, r * p);
        ctx.set_stroke_style_str(&format!("rgba(110,255,60,{:.3})", 0.75 * (1.0 - p)));
        ctx.set_line_width(2.4);
        ctx.stroke();
        circle(ctx, x, y, 3.6);
        inked(ctx, "#a6ff2e", 1.6);
    }
    ctx.restore();
}

/// The webs in the air: each opens on its way from the spider's pod, a thread behind it.
pub(super) fn draw_flying(ctx: &CanvasRenderingContext2d, st: &State) {
    if st.webs.iter().all(|w| w.fly == 0) {
        return;
    }
    let boss = st.monsters.iter().find(|m| m.big()).map(|m| (units_to_tiles(m.x), units_to_tiles(m.y)));
    ctx.save();
    ctx.set_line_cap("round");
    for w in st.webs.iter().filter(|w| w.fly > 0) {
        let to = (w.x as f64 + 0.5, w.y as f64 + 0.5);
        let from = boss.unwrap_or(to);
        let at = |f: f64| pos3(mix(from.0, to.0, f), mix(from.1, to.1, f), POD * (1.0 - f) + ARCH * 4.0 * f * (1.0 - f));
        let f = 1.0 - w.fly as f64 / WEB_FLY as f64;
        ctx.begin_path();
        for k in 0..=6 {
            let (x, y) = at((f - 0.3 * (1.0 - k as f64 / 6.0)).max(0.0));
            if k == 0 { ctx.move_to(x, y) } else { ctx.line_to(x, y) }
        }
        silk(ctx, 1.8);
        web_path(ctx, at(f), REACH * (0.3 + 0.7 * f), 0.2 + (1.0 - f) * 5.0, w.cell());
        silk(ctx, 0.9 + 0.9 * f);
    }
    ctx.restore();
}

fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

/// How many of `all` threads still hold, `left` ticks before the hero is free: they snap
/// one after the other.
fn holding(all: usize, left: u16) -> usize {
    (all as f64 * left as f64 / WEBBED_TICKS as f64).ceil() as usize
}

/// How far a tied hero and its silk shake to the side: hard as the last of it gives.
fn rattle(left: u16, time: f64) -> f64 {
    if left < RATTLES { (time / 24.0).sin() * 1.7 } else { (time / 62.0).sin() * 0.6 }
}

/// The web a tied hero, whose feet are at (x, y), hangs in, `left` ticks before it is free:
/// behind it.
pub(super) fn draw_net(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), left: u16, i: usize, time: f64) {
    // it snaps up round the hero as it catches it
    let t = WEBBED_TICKS.saturating_sub(left) as f64;
    let r = 33.0 * (1.0 - 0.6 * (-(t + 1.0) / 3.0).exp()) + (time / 130.0).sin() * 0.7;
    ctx.save();
    ctx.set_line_cap("round");
    web_path(ctx, (x + rattle(left, time), y - 20.0), r, 0.35, i + 3);
    silk(ctx, 1.7);
    ctx.restore();
}

/// The threads round its body, over it: they leave its face free.
pub(super) fn draw_ties(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), left: u16, time: f64) {
    /// From where on its left to where on its right, off its feet.
    const ROUND: [(f64, f64); 6] = [(-3.0, -7.0), (-20.0, -4.0), (-6.0, -21.0), (-13.0, -11.0), (-22.0, -15.0), (-9.0, -14.0)];
    let shake = rattle(left, time);
    ctx.save();
    ctx.set_line_cap("round");
    ctx.begin_path();
    for (k, &(a, b)) in ROUND.iter().enumerate().take(holding(ROUND.len(), left)) {
        // in and out with its breath, each thread a little after the one before
        let w = 15.0 + (time / 130.0 + k as f64 * 0.9).sin() * 0.8;
        ctx.move_to(x - w + shake, y + a);
        ctx.quadratic_curve_to(x + shake, y + (a + b) / 2.0 + 5.0, x + w + shake, y + b);
    }
    silk(ctx, 1.7);
    ctx.restore();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The threads snap one after the other, all there at first and one at the least till the end.
    #[test]
    fn threads_snap_one_after_the_other() {
        let all: Vec<usize> = (1..=WEBBED_TICKS).rev().map(|left| holding(6, left)).collect();
        assert_eq!((all[0], *all.last().unwrap()), (6, 1));
        assert!(all.windows(2).all(|w| w[1] == w[0] || w[1] + 1 == w[0]));
        assert_eq!(holding(6, 0), 0);
    }
}
