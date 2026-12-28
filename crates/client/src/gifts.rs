//! The gift plane's visit: the gifts swinging down on their parachutes, the rings
//! where they will land, and the parachutes folding up on the floor.

use bb_sim::State;
use bb_sim::airdrop::{Airdrop, GIFT_EXIT, GIFT_FALL, GIFT_FOLD, Gift};
use web_sys::CanvasRenderingContext2d;

use crate::planes;
use crate::render::{PLANE_Z, T, draw_item, pos};
use crate::sprites::{self, Sheet};
use crate::style::*;

/// Side of the cell a parachute is drawn in, in px, and how far down it the rim is.
const CANOPY: f64 = 74.0;
const RIM: f64 = 0.595;
/// From a power-up's middle up to the rim of its parachute.
const LINES: f64 = 30.0;
/// How high above the floor a power-up lies.
const REST: f64 = 14.0;
/// Ticks a parachute takes to open.
const OPENS: f64 = 14.0;

/// The floor point below a falling gift, in grid space, and how far down it is, 0..1.
fn below(a: &Airdrop, g: &Gift) -> Option<((f64, f64), f64)> {
    let f = a.t.checked_sub(g.drops()).filter(|&t| t < GIFT_FALL)? as f64 / GIFT_FALL as f64;
    let (x, y) = a.path.cell(g.k as i32);
    let drift = f * f * (3.0 - 2.0 * f);
    let at = |from: i32, to: u8| from as f64 + 0.5 + (to as f64 - from as f64) * drift;
    Some(((at(x, g.to.0), at(y, g.to.1)), f))
}

/// On the floor, below everyone: where each gift in the air will land, and its shadow.
pub fn draw_floor(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    let Some(a) = &st.airdrop else { return };
    for g in &a.gifts {
        let Some(((gx, gy), f)) = below(a, g) else { continue };
        let (x, y) = pos(g.to.0 as f64 + 0.5, g.to.1 as f64 + 0.5);
        let r = T * (0.42 + 0.05 * (time / 110.0).sin());
        for (width, color) in [(6.0, "rgba(20,90,50,0.55)"), (3.0, "#d9ff8f")] {
            oval(ctx, x, y, r, r * 0.8, 0.0);
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(width);
            ctx.stroke();
        }
        let (x, y) = pos(gx, gy);
        blob(ctx, "rgba(42,37,33,0.24)", x, y + 6.0, 9.0 + 7.0 * f, 4.5 + 3.5 * f);
    }
}

/// Over everyone: the gifts in the air and the plane.
pub fn draw_over(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    let Some(a) = &st.airdrop else { return };
    for (n, g) in a.gifts.iter().enumerate() {
        if let Some(((gx, gy), f)) = below(a, g) {
            let open = ((a.t - g.drops()) as f64 / OPENS).min(1.0);
            // a little too wide as it fills with air
            let open = open * (1.0 + 0.5 * (1.0 - open));
            let (x, y) = pos(gx, gy);
            let y = y - PLANE_Z + (PLANE_Z - REST) * f;
            ctx.save();
            // it swings from the top of its parachute
            let _ = ctx.translate(x, y - LINES - 30.0);
            let _ = ctx.rotate((time / 230.0 + n as f64 * 1.9).sin() * 0.15 * (1.0 - f * f));
            let _ = ctx.translate(0.0, 30.0);
            ctx.set_line_cap("round");
            for k in [-1.0, -0.35, 0.35, 1.0] {
                line(ctx, (k * 25.0 * open, 0.0), (k * 7.0, LINES - 12.0), 1.8, INK);
            }
            draw_item(ctx, g.item, 0.0, LINES);
            canopy(ctx, open, open);
            ctx.restore();
        } else if let Some(age) = a.t.checked_sub(g.lands()).filter(|&t| t < GIFT_FOLD) {
            landed(ctx, pos(g.to.0 as f64 + 0.5, g.to.1 as f64 + 0.5), age as f64 / GIFT_FOLD as f64);
        }
    }
    let s = a.plane();
    if s > -(GIFT_EXIT as f64) && s < (a.path.steps() + GIFT_EXIT) as f64 {
        planes::over_board(ctx, a.path, s, time, |ctx, shadow| planes::draw_gift_plane(ctx, shadow, time));
    }
}

/// A parachute with the middle of its rim at the origin.
fn canopy(ctx: &CanvasRenderingContext2d, wide: f64, tall: f64) {
    if sprites::loaded(Sheet::Airdrop) {
        let (w, h) = (CANOPY * wide, CANOPY * tall);
        sprites::draw(ctx, Sheet::Airdrop, 1, false, (-w / 2.0, -h * RIM, w, h));
        return;
    }
    ctx.begin_path();
    let _ = ctx.ellipse(0.0, 0.0, 27.0 * wide, 30.0 * tall, 0.0, std::f64::consts::PI, std::f64::consts::TAU);
    ctx.close_path();
    inked(ctx, "#ff4242", 2.4);
}

/// The moment after a gift touched the floor at (x, y), `t` from 0 to 1: a puff, and
/// the parachute sinking down behind it.
fn landed(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), t: f64) {
    ctx.save();
    ctx.set_global_alpha(1.0 - t);
    for k in [-1.0, 1.0] {
        blob(ctx, "rgba(255,253,248,0.85)", x + k * (12.0 + 16.0 * t), y + 9.0 - 3.0 * t, 8.0 - 3.0 * t, 6.0 - 2.0 * t);
    }
    let _ = ctx.translate(x + 20.0 * t, y - REST - LINES + 34.0 * t);
    let _ = ctx.rotate(0.5 * t);
    canopy(ctx, 1.0 + 0.12 * t, 1.0 - 0.72 * t);
    ctx.restore();
}
