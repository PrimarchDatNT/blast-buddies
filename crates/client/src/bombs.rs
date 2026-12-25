//! Bombs in every look: the skins players choose, the boss's lava bomb and the
//! ones planes drop. Generated art with the sparks, arcs and lights drawn here,
//! or the vector bomb for all of them until the art has loaded.

use std::f64::consts::TAU;

use bb_sim::BOMB_SKINS;
use web_sys::CanvasRenderingContext2d;

use crate::sprites::{self, Sheet};
use crate::style::*;

/// Outline width of the vector bomb.
const LW: f64 = 2.6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A player's bomb, by its skin.
    Skin(u8),
    Lava,
    Aerial,
}

impl Look {
    /// Its cell in the sheet: the skins, then the other two.
    fn cell(self) -> usize {
        match self {
            Look::Skin(s) => s as usize % BOMB_SKINS.len(),
            Look::Lava => BOMB_SKINS.len(),
            Look::Aerial => BOMB_SKINS.len() + 1,
        }
    }
}

/// A bomb of radius `r` resting on (x, y).
#[allow(clippy::too_many_arguments)]
pub fn draw_bomb(ctx: &CanvasRenderingContext2d, look: Look, x: f64, y: f64, r: f64, time: f64, hurry: bool, seed: f64) {
    let flash = hurry && (time / 90.0) as i64 % 2 == 0;
    if !sprites::loaded(Sheet::Bombs) {
        return draw_vector(ctx, x, y, r, time, flash, seed, look == Look::Lava);
    }
    let side = r * 3.0;
    let cy = y - side / 2.0;
    ctx.save();
    match look {
        Look::Skin(1) => glow(ctx, x, cy, side * 0.62, "120,240,255", 0.75 + 0.25 * (time / 160.0 + seed).sin()),
        Look::Skin(2) => glow(ctx, x, cy, side * 0.6, "255,226,90", if (time / 70.0 + seed).sin() > 0.3 { 0.9 } else { 0.5 }),
        _ => {}
    }
    sprites::draw(ctx, Sheet::Bombs, look.cell(), flash, (x - side / 2.0, y - side, side, side));
    match look {
        Look::Skin(0) => spark(ctx, (x + side * 0.185, y - side * 0.945), time, seed),
        Look::Skin(1) => motes(ctx, x, cy, side * 0.5, time, seed),
        Look::Skin(2) => arcs(ctx, x, cy, side * 0.38, side * 0.62, time, seed),
        Look::Skin(3) if (time / if hurry { 90.0 } else { 260.0 } + seed) as i64 % 2 == 0 => {
            glow(ctx, x + side * 0.072, y - side * 0.33, side * 0.24, "255,60,40", 1.0);
        }
        _ => {}
    }
    ctx.restore();
}

/// The burning end of a fuse.
fn spark(ctx: &CanvasRenderingContext2d, (x, y): (f64, f64), time: f64, seed: f64) {
    let s = 4.2 + (time / 45.0 + seed).sin() * 1.3;
    star(ctx, x, y, s + 1.6, 7, ORANGE, 0.0);
    star(ctx, x, y, s * 0.6, 5, "#fff4cf", 0.0);
}

/// A soft round light in the colour `rgb` ("r,g,b").
fn glow(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, rgb: &str, alpha: f64) {
    let Ok(g) = ctx.create_radial_gradient(x, y, r * 0.2, x, y, r) else { return };
    let _ = g.add_color_stop(0.0, &format!("rgba({rgb},{:.2})", alpha * 0.8));
    let _ = g.add_color_stop(1.0, &format!("rgba({rgb},0)"));
    circle(ctx, x, y, r);
    ctx.set_fill_style_canvas_gradient(&g);
    ctx.fill();
}

/// Specks of light orbiting the energy orb.
fn motes(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, time: f64, seed: f64) {
    for k in 0..3 {
        let a = time / 330.0 + seed + k as f64 / 3.0 * TAU;
        star(ctx, x + a.cos() * r, y + a.sin() * r * 0.45, 3.0 + a.sin(), 4, "#e8ffff", 0.0);
    }
}

/// Sparks jumping off the lightning orb, from radius `r0` to `r1`; a new set
/// every few frames.
fn arcs(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r0: f64, r1: f64, time: f64, seed: f64) {
    let beat = (time / 80.0).floor() + seed * 7.0;
    for k in 0..3 {
        let a = (beat * 2.4 + k as f64 * 2.1) % TAU;
        let at = |r: f64, turn: f64| (x + (a + turn).cos() * r, y + (a + turn).sin() * r);
        let mid = (r0 + r1) / 2.0;
        ctx.begin_path();
        for (i, p) in [at(r0, 0.0), at(mid, 0.22), at(mid * 1.05, -0.12), at(r1, 0.1)].into_iter().enumerate() {
            if i == 0 { ctx.move_to(p.0, p.1) } else { ctx.line_to(p.0, p.1) }
        }
        for (color, width) in [("#ffb300", 3.4), ("#fffbd0", 1.5)] {
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(width);
            ctx.stroke();
        }
    }
}

/// The round black bomb, or the boss's cracked one.
#[allow(clippy::too_many_arguments)]
fn draw_vector(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, time: f64, flash: bool, seed: f64, lava: bool) {
    let cy = y - r - 1.0;
    let cap = (x + r * 0.22, cy - r - 1.0);
    let end = (cap.0 + 7.5, cap.1 - 6.5);
    ctx.set_line_cap("round");
    ctx.begin_path();
    ctx.move_to(cap.0, cap.1);
    ctx.quadratic_curve_to(cap.0 + 1.0, cap.1 - 7.0, end.0, end.1);
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(2.0 + LW * 2.0);
    ctx.stroke();
    ctx.set_stroke_style_str("#d9a86a");
    ctx.set_line_width(2.0);
    ctx.stroke();
    circle(ctx, x, cy, r);
    inked(ctx, if flash { RED_D } else if lava { "#5a2a22" } else { CHARCOAL }, LW);
    if lava {
        // glowing cracks
        ctx.begin_path();
        ctx.move_to(x - r * 0.6, cy + r * 0.1);
        ctx.line_to(x - r * 0.15, cy + r * 0.3);
        ctx.line_to(x + r * 0.1, cy - r * 0.1);
        ctx.line_to(x + r * 0.6, cy + r * 0.2);
        ctx.move_to(x - r * 0.15, cy + r * 0.3);
        ctx.line_to(x - r * 0.05, cy + r * 0.75);
        ctx.set_stroke_style_str(if (time / 120.0 + seed).sin() > 0.0 { "#ff8a3a" } else { GOLD });
        ctx.set_line_width(2.0);
        ctx.stroke();
    }
    oval(ctx, x - r * 0.38, cy - r * 0.38, r * 0.3, r * 0.19, -0.7);
    ctx.set_fill_style_str("rgba(255,255,255,0.5)");
    ctx.fill();
    rrect(ctx, cap.0 - 3.2, cap.1 - 1.5, 6.4, 4.6, 1.5);
    inked(ctx, "#8a8178", 1.4);
    spark(ctx, end, time, seed);
}
