//! Bombs in every look: the skins players choose, the boss's lava bomb and the
//! ones planes drop. Generated art with the sparks, arcs and lights drawn here,
//! orbs that are loops of frames (art-direction/cutout/orb_paint.py), or
//! the vector bomb for all of them until the art has loaded.

use std::f64::consts::TAU;

use web_sys::CanvasRenderingContext2d;

use crate::sprites::{self, Sheet};
use crate::style::*;

/// Outline width of the vector bomb.
const LW: f64 = 2.6;
/// Patterns of the red eye, each a cell of its sheet (art-direction/cutout/eye_paint.py).
/// The last has only a pupil: the cell after it is the triangle that moves over it.
const EYES: usize = 10;
/// How long the eye takes to turn round once.
const EYE_MS: f64 = 1600.0;
/// How long the last pattern takes to open and close.
const EYE_OPENS_MS: f64 = 3000.0;
/// Frames in an orb's loop; as many follow in red, for the end of the fuse.
const ORB_FRAMES: usize = 48;
/// How long the loop takes.
const ORB_MS: f64 = 2600.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A player's bomb, by its skin.
    Skin(u8),
    Lava,
    Aerial,
}

impl Look {
    /// Its cell in the sheet of bombs; an orb that has none there, and has not
    /// loaded, is the classic one.
    fn cell(self) -> usize {
        match self {
            Look::Skin(s) if s < 4 => s as usize,
            Look::Skin(_) => 0,
            Look::Lava => 4,
            Look::Aerial => 5,
        }
    }

    /// The frames of a look that is an orb, once loaded, and how many bomb radii wide
    /// a cell is drawn: the ball is the same size in all of them.
    pub fn orb(self) -> Option<(Sheet, f64)> {
        let (sheet, wide) = match self {
            Look::Skin(1) => (Sheet::Energy, 4.6),
            Look::Skin(4) => (Sheet::Emerald, 5.0),
            _ => return None,
        };
        sprites::loaded(sheet).then_some((sheet, wide))
    }
}

/// A bomb of radius `r` resting on (x, y).
#[allow(clippy::too_many_arguments)]
pub fn draw_bomb(ctx: &CanvasRenderingContext2d, look: Look, x: f64, y: f64, r: f64, time: f64, hurry: bool, seed: f64) {
    let flash = hurry && (time / 90.0) as i64 % 2 == 0;
    if let Some((sheet, wide)) = look.orb() {
        let side = r * wide;
        let n = orb_frame(time, seed) + if flash { ORB_FRAMES } else { 0 };
        return sprites::draw(ctx, sheet, n, false, (x - side / 2.0, y - r * 1.5 - side / 2.0, side, side));
    }
    if look == Look::Skin(5) && sprites::loaded(Sheet::Eye) {
        // as wide as the balls of the orbs
        return draw_eye(ctx, x, y - r * 1.5, r * 3.1, time, flash, seed);
    }
    if !sprites::loaded(Sheet::Bombs) {
        return draw_vector(ctx, x, y, r, time, flash, seed, look == Look::Lava);
    }
    let side = r * 3.0;
    let cy = y - side / 2.0;
    ctx.save();
    if look == Look::Skin(2) {
        glow(ctx, x, cy, side * 0.6, "255,226,90", if (time / 70.0 + seed).sin() > 0.3 { 0.9 } else { 0.5 });
    }
    sprites::draw(ctx, Sheet::Bombs, look.cell(), flash, (x - side / 2.0, y - side, side, side));
    match look {
        Look::Skin(0) => spark(ctx, (x + side * 0.185, y - side * 0.945), time, seed),
        Look::Skin(2) => arcs(ctx, x, cy, side * 0.38, side * 0.62, time, seed),
        Look::Skin(3) if (time / if hurry { 90.0 } else { 260.0 } + seed) as i64 % 2 == 0 => {
            glow(ctx, x + side * 0.072, y - side * 0.33, side * 0.24, "255,60,40", 1.0);
        }
        _ => {}
    }
    ctx.restore();
}

/// The red eye, turning all the time; each bomb has the next pattern.
fn draw_eye(ctx: &CanvasRenderingContext2d, x: f64, y: f64, side: f64, time: f64, flash: bool, seed: f64) {
    let layer = |cell: usize, angle: f64| {
        ctx.save();
        let _ = ctx.translate(x, y);
        let _ = ctx.rotate(angle);
        sprites::draw(ctx, Sheet::Eye, cell, flash, (-side / 2.0, -side / 2.0, side, side));
        ctx.restore();
    };
    let pattern = seed as usize % EYES;
    let turns = time / EYE_MS + seed * 0.37;
    if pattern < EYES - 1 {
        return layer(pattern, turns % 1.0 * TAU);
    }
    // one triangle opens out into a star of three, and closes again
    let apart = (0.5 - 0.5 * (time / EYE_OPENS_MS * TAU).cos()) * TAU / 9.0;
    layer(pattern, 0.0);
    for k in [-1.0, 0.0, 1.0] {
        layer(EYES, turns * 0.7 % 1.0 * TAU + k * apart);
    }
}

/// Where in its loop the orb of bomb `seed` is: no two bombs in step.
fn orb_frame(time: f64, seed: f64) -> usize {
    ((time / ORB_MS + seed * 0.37).rem_euclid(1.0) * ORB_FRAMES as f64) as usize % ORB_FRAMES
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_skin_borrows_the_boss_or_plane_bomb() {
        for skin in 0..bb_sim::BOMB_SKINS.len() as u8 {
            let cell = Look::Skin(skin).cell();
            assert!(cell != Look::Lava.cell() && cell != Look::Aerial.cell(), "skin {skin} uses cell {cell}");
        }
    }
}
