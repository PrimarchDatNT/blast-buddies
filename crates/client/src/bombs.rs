//! Bombs in every look: the skins players choose, the boss's lava bomb and the
//! ones planes drop. Generated art with the sparks and lights drawn here,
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
const EYES: usize = 11;
/// How long the eye takes to turn round once.
const EYE_MS: f64 = 1600.0;
/// How long the last pattern takes to open and close.
const EYE_OPENS_MS: f64 = 3000.0;
/// Strikes of lightning in the storm orb's sheet, after the ball: two small bolts
/// each (art-direction/cutout/storm_paint.py).
const STRIKES: usize = 10;
/// How bright a strike is from one step to the next: it flashes, flickers and dies away.
const FLASH: [f64; 6] = [1.0, 0.4, 1.0, 0.8, 0.5, 0.2];
const FLASH_MS: f64 = 40.0;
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
    if look == Look::Skin(2) && sprites::loaded(Sheet::Storm) {
        return draw_storm(ctx, x, y - r * 1.5, r * 3.75, time, flash, seed);
    }
    if !sprites::loaded(Sheet::Bombs) {
        return draw_vector(ctx, x, y, r, time, flash, seed, look == Look::Lava);
    }
    let side = r * 3.0;
    ctx.save();
    sprites::draw(ctx, Sheet::Bombs, look.cell(), flash, (x - side / 2.0, y - side, side, side));
    match look {
        Look::Skin(0) => spark(ctx, (x + side * 0.185, y - side * 0.945), time, seed),
        Look::Skin(3) if (time / if hurry { 90.0 } else { 260.0 } + seed) as i64 % 2 == 0 => {
            glow(ctx, x + side * 0.072, y - side * 0.33, side * 0.24, "255,60,40", 1.0);
        }
        _ => {}
    }
    ctx.restore();
}

/// The lightning in the storm orb of bomb `seed`: which strike of its sheet, turned
/// how far, how bright. Up to five come and go, each at its own pace; which one
/// strikes, where, and whether it does are left to chance.
fn strikes(time: f64, seed: f64) -> impl Iterator<Item = (usize, f64, f64)> {
    [240.0, 270.0, 310.0, 350.0, 400.0].into_iter().filter_map(move |pace| {
        let clock = time / pace + seed * 0.37;
        let turn = clock.floor();
        let mut dice = (turn as u64 ^ (seed as u64) << 40 ^ (pace as u64) << 52).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        if bb_sim::rand_next(&mut dice) % 5 >= 3 {
            return None;
        }
        let level = *FLASH.get(((clock - turn) * pace / FLASH_MS) as usize)?;
        let strike = 1 + bb_sim::rand_next(&mut dice) as usize % STRIKES;
        Some((strike, bb_sim::rand_next(&mut dice) as f64 / u32::MAX as f64 * TAU, level))
    })
}

/// The lightning orb: a dark ball, and lightning jumping about in it.
fn draw_storm(ctx: &CanvasRenderingContext2d, x: f64, y: f64, side: f64, time: f64, flash: bool, seed: f64) {
    let at = (-side / 2.0, -side / 2.0, side, side);
    ctx.save();
    let _ = ctx.translate(x, y);
    sprites::draw(ctx, Sheet::Storm, 0, flash, at);
    let _ = ctx.set_global_composite_operation("lighter");
    for (strike, angle, level) in strikes(time, seed) {
        let _ = ctx.rotate(angle);
        ctx.set_global_alpha(level);
        sprites::draw(ctx, Sheet::Storm, strike, flash, at);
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

    /// Its sheet has a cell for every pattern of the eye, and one for the triangle.
    #[test]
    fn the_eyes_sheet_has_every_pattern() {
        let file = include_bytes!("../../../web/assets/eye.webp");
        assert_eq!(&file[12..16], b"VP8X");
        let wide = 1 + u32::from_le_bytes([file[24], file[25], file[26], 0]) as usize;
        assert_eq!(wide, 4 + (EYES + 1) * 196);
    }

    #[test]
    fn no_skin_borrows_the_boss_or_plane_bomb() {
        for skin in 0..bb_sim::BOMB_SKINS.len() as u8 {
            let cell = Look::Skin(skin).cell();
            assert!(cell != Look::Lava.cell() && cell != Look::Aerial.cell(), "skin {skin} uses cell {cell}");
        }
    }

    #[test]
    fn lightning_jumps_about_at_random() {
        assert!(strikes(0.0, 0.0).any(|(_, _, level)| level == 1.0), "the menu's picture has lightning");
        for seed in [1.0, 2.0, 77.0] {
            // a minute, looked at 50 times a second
            let seen: Vec<Vec<_>> = (0..3000).map(|k| strikes(k as f64 * 20.0, seed).collect()).collect();
            let dark = seen.iter().filter(|s| s.is_empty()).count();
            assert!((20..600).contains(&dark), "bomb {seed} is dark {dark} times of 3000");
            for n in 1..=STRIKES {
                assert!(seen.iter().flatten().any(|s| s.0 == n), "bomb {seed} never shows strike {n}");
            }
            let quarters: std::collections::HashSet<_> = seen.iter().flatten().map(|s| (s.1 / TAU * 4.0) as u8).collect();
            assert!(quarters.len() >= 4, "bomb {seed} strikes only towards {quarters:?}");
        }
        let minute = |seed| -> std::collections::HashSet<_> {
            (0..3000).flat_map(|k| strikes(k as f64 * 20.0, seed).map(|s| (s.0, s.1.to_bits())).collect::<Vec<_>>()).collect()
        };
        assert!(minute(1.0).is_disjoint(&minute(2.0)), "two bombs share their lightning");
    }
}
