//! The planes that fly the air raids, seen from above with the nose toward
//! +x: generated art with the fans, flames and wing beats drawn here
//! (plane_art.rs says where), or one vector plane until the art has loaded.
//! And the plane that brings gifts, drawn by art-direction/cutout/airdrop_art.py.

use std::f64::consts::{FRAC_PI_2, PI};

use bb_sim::State;
use bb_sim::raid::Path;
use web_sys::CanvasRenderingContext2d;

use crate::plane_art::PLANES;
use crate::render::{PLANE_Z, pos};
use crate::sprites::{self, Sheet};
use crate::style::*;

/// Side of the square a plane is drawn in, in px.
const SIZE: f64 = 122.0;
const VECTOR_SCALE: f64 = 1.25;
/// Outline width of the vector plane.
const LW: f64 = 2.6;
const SHADOW_ALPHA: f64 = 0.24;

/// Side of the square the gift plane is drawn in, in px.
const GIFT_SIZE: f64 = 150.0;
/// Its propellers: (x, y, blade length), in fractions of that.
const GIFT_PROPS: [(f64, f64, f64); 2] = [(0.178, -0.203, 0.095), (0.178, 0.203, 0.095)];

/// What the exhausts of a plane burn, by the colour of its flames.
#[derive(Clone, Copy)]
pub enum Fire {
    Orange,
    Ion,
    Acid,
    Void,
}

impl Fire {
    /// A flame's colours, from its edge to its core.
    fn colors(self) -> [&'static str; 3] {
        match self {
            Fire::Orange => ["#ff7a1a", "#ffc93d", "#fffbe0"],
            Fire::Ion => ["#1f86ff", "#45dcff", "#f0feff"],
            Fire::Acid => ["#1fae3c", "#8cf556", "#f6ffe2"],
            Fire::Void => ["#8a2bea", "#f070ff", "#fff0ff"],
        }
    }
}

/// Draws a plane `s` cells along its path and its shadow: `paint` does either,
/// around the origin with the nose toward +x.
pub fn over_board(ctx: &CanvasRenderingContext2d, path: Path, s: f64, time: f64, paint: impl Fn(&CanvasRenderingContext2d, bool)) {
    let i = if path.back { path.steps() as f64 - 1.0 - s } else { s };
    let (x, y) = if path.vertical { pos(path.line as f64 + 0.5, i + 0.5) } else { pos(i + 0.5, path.line as f64 + 0.5) };
    let angle = match (path.vertical, path.back) {
        (false, false) => 0.0,
        (false, true) => PI,
        (true, false) => FRAC_PI_2,
        (true, true) => -FRAC_PI_2,
    };
    for (x, y, shadow) in [(x + 6.0, y + 4.0, true), (x, y - PLANE_Z + (time / 160.0).sin() * 2.5, false)] {
        ctx.save();
        let _ = ctx.translate(x, y);
        let _ = ctx.rotate(angle);
        paint(ctx, shadow);
        ctx.restore();
    }
}

/// The plane that brings gifts, or its shadow.
pub fn draw_gift_plane(ctx: &CanvasRenderingContext2d, shadow: bool, time: f64) {
    let whole = (-GIFT_SIZE / 2.0, -GIFT_SIZE / 2.0, GIFT_SIZE, GIFT_SIZE);
    if !sprites::loaded(Sheet::Airdrop) {
        let _ = ctx.scale(VECTOR_SCALE, VECTOR_SCALE);
        if shadow { vector_shadow(ctx) } else { draw_vector(ctx, time) }
    } else if shadow {
        ctx.set_global_alpha(SHADOW_ALPHA);
        sprites::draw(ctx, Sheet::Airdrop, 0, true, whole);
    } else {
        for (x, y, r) in GIFT_PROPS {
            propeller(ctx, x * GIFT_SIZE, y * GIFT_SIZE, r * GIFT_SIZE, time);
        }
        sprites::draw(ctx, Sheet::Airdrop, 0, false, whole);
    }
}

fn vector_shadow(ctx: &CanvasRenderingContext2d) {
    plane_shape(ctx, |ctx| {
        ctx.set_fill_style_str("rgba(42,37,33,0.22)");
        ctx.fill();
    });
}

/// Which plane flies the raid under way. The wait for the next raid is drawn
/// at random when a raid starts and stands still until it is over, so it picks
/// the same plane for everyone in the room without being sent.
pub fn flying(st: &State) -> usize {
    st.raid_in as usize % PLANES.len()
}

/// Plane `n` or its silhouette: those follow all the planes on the sheet.
fn sprite(ctx: &CanvasRenderingContext2d, n: usize, silhouette: bool) {
    let n = if silhouette { PLANES.len() + n } else { n };
    sprites::draw(ctx, Sheet::Planes, n, false, (-SIZE / 2.0, -SIZE / 2.0, SIZE, SIZE));
}

/// The shadow of plane `n` on the floor.
pub fn draw_shadow(ctx: &CanvasRenderingContext2d, n: usize) {
    ctx.save();
    if sprites::loaded(Sheet::Planes) {
        ctx.set_global_alpha(SHADOW_ALPHA);
        sprite(ctx, n, true);
    } else {
        let _ = ctx.scale(VECTOR_SCALE, VECTOR_SCALE);
        vector_shadow(ctx);
    }
    ctx.restore();
}

/// Plane `n` as a hero rides it, or its shadow: `length` px long, centred on
/// (x, y), its nose toward `angle`.
pub fn draw_ridden(ctx: &CanvasRenderingContext2d, n: usize, (x, y): (f64, f64), angle: f64, length: f64, shadow: bool, time: f64) {
    ctx.save();
    let _ = ctx.translate(x, y);
    let _ = ctx.rotate(angle);
    let k = length / SIZE;
    let _ = ctx.scale(k, k);
    if shadow { draw_shadow(ctx, n) } else { draw_plane(ctx, n, time) }
    ctx.restore();
}

/// Plane `n`, its fans turning, jets burning and wings beating.
pub fn draw_plane(ctx: &CanvasRenderingContext2d, n: usize, time: f64) {
    ctx.save();
    if sprites::loaded(Sheet::Planes) {
        let plane = &PLANES[n];
        // flames go under the plane: nozzles cover their roots
        for &(x, y, r) in plane.jets {
            flame(ctx, x * SIZE, y * SIZE, r * SIZE, plane.fire, time);
        }
        let beat = 1.0 - plane.flap * (0.5 + 0.5 * (time / 70.0).sin());
        let _ = ctx.scale(1.0, beat);
        sprite(ctx, n, false);
        for (k, &(x, y, r)) in plane.fans.iter().enumerate() {
            // neighbours turn against each other, as a drone's do
            fan(ctx, x * SIZE, y * SIZE, r * SIZE, if k % 2 == 0 { time } else { -time });
        }
    } else {
        let _ = ctx.scale(VECTOR_SCALE, VECTOR_SCALE);
        draw_vector(ctx, time);
    }
    ctx.restore();
}

/// A propeller seen edge on, blades reaching `r` either side of its hub.
fn propeller(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, time: f64) {
    oval(ctx, x, y, 3.6, r, 0.0);
    ctx.set_fill_style_str("rgba(255,255,255,0.6)");
    ctx.fill();
    ctx.set_stroke_style_str("rgba(42,37,33,0.35)");
    ctx.set_line_width(1.0);
    ctx.stroke();
    let tip = (time / 25.0).sin() * r * 0.94;
    ctx.set_line_cap("round");
    line(ctx, (x, y - tip), (x, y + tip), 4.0, INK);
}

/// The blades of a fan of radius `r` seen from above, a blur of light as they turn.
fn fan(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, time: f64) {
    circle(ctx, x, y, r);
    ctx.set_fill_style_str("rgba(150,230,255,0.28)");
    ctx.fill();
    ctx.set_line_cap("round");
    for k in 0..3 {
        let (s, c) = (time / 45.0 + k as f64 * PI / 1.5).sin_cos();
        line(ctx, (x + c * r * 0.25, y + s * r * 0.25), (x + c * r * 0.86, y + s * r * 0.86), r * 0.34, "rgba(255,255,255,0.72)");
    }
}

/// A flickering flame blowing back from an exhaust of half width `r`.
fn flame(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, fire: Fire, time: f64) {
    let flicker = 1.0 + 0.16 * (time / 31.0).sin() + 0.10 * (time / 17.0).sin();
    for (color, (w, len)) in fire.colors().into_iter().zip([(1.0, 4.4), (0.68, 3.1), (0.38, 1.9)]) {
        let tail = x - r * len * flicker;
        ctx.begin_path();
        ctx.move_to(x, y - r * w);
        ctx.quadratic_curve_to((x + tail) / 2.0, y - r * w * 1.15, tail, y);
        ctx.quadratic_curve_to((x + tail) / 2.0, y + r * w * 1.15, x, y + r * w);
        ctx.close_path();
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
}

/// Calls `paint` on each part of a plane seen from above, nose toward +x,
/// back to front: wings, tail, body.
fn plane_shape(ctx: &CanvasRenderingContext2d, paint: impl Fn(&CanvasRenderingContext2d)) {
    poly(ctx, &[(-7.0, -36.0), (3.0, -36.0), (11.0, -8.0), (11.0, 8.0), (3.0, 36.0), (-7.0, 36.0)]);
    paint(ctx);
    poly(ctx, &[(-36.0, -15.0), (-29.0, -15.0), (-24.0, -4.0), (-24.0, 4.0), (-29.0, 15.0), (-36.0, 15.0)]);
    paint(ctx);
    rrect(ctx, -38.0, -9.0, 74.0, 18.0, 9.0);
    paint(ctx);
}

/// A chubby cartoon plane seen from above, nose toward +x.
fn draw_vector(ctx: &CanvasRenderingContext2d, time: f64) {
    let parts = std::cell::Cell::new(0);
    plane_shape(ctx, |ctx| {
        let fill = match parts.get() {
            0 => "#ffcf3d",
            1 => "#ffcf3d",
            _ => "#ef4b3c",
        };
        parts.set(parts.get() + 1);
        inked(ctx, fill, LW);
    });
    // stripes on the wings, a white band and the cockpit
    for b in [-24.0, 24.0] {
        line(ctx, (b * 0.09 - 2.0, b), (b * 0.09 + 8.0, b), 3.0, PAPER);
    }
    ctx.set_fill_style_str(PAPER);
    ctx.fill_rect(-20.0, -8.0, 5.0, 16.0);
    oval(ctx, 14.0, 0.0, 8.0, 5.5, 0.0);
    inked(ctx, "#7fd0ff", 1.6);
    blob(ctx, "rgba(255,255,255,0.8)", 12.0, -2.0, 3.0, 1.6);
    propeller(ctx, 39.0, 0.0, 15.0, time);
    circle(ctx, 38.0, 0.0, 4.0);
    inked(ctx, CHARCOAL, 1.4);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sheet has a cell for every plane and one for its shadow: a plane without would
    /// fly unseen.
    #[test]
    fn the_sheet_has_every_plane() {
        let file = include_bytes!("../../../web/assets/planes.webp");
        assert_eq!(&file[12..16], b"VP8X");
        let size = |at: usize| 1 + u32::from_le_bytes([file[at], file[at + 1], file[at + 2], 0]) as usize;
        let (across, down) = (size(24) / 260, size(27) / 260);
        assert!((2 * PLANES.len()).div_ceil(across) == down, "{across} by {down} cells for {} planes", PLANES.len());
    }
}
