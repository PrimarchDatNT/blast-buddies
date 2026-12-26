//! Light that is only for looks, drawn over a map every frame. On the lake the
//! water in the raft's holes shimmers like a mirror, beams of light fall slant
//! across the board, and fireflies drift over it and over the page round it.
//! The other maps have none yet. Nothing here touches the game.

use bb_sim::{H, Tile, W};
use web_sys::CanvasRenderingContext2d;

use crate::render::{GAME_H, GAME_W, HUD, OX, OY, T, cell_hash};
use crate::style::{circle, star};

/// The water in the lake's holes: a pale sheen sliding slowly across the whole
/// lake, and here and there a glint that flares and fades. Under everything
/// that stands.
pub fn water(ctx: &CanvasRenderingContext2d, tiles: &[Tile], time: f64) {
    let holes: Vec<(usize, f64, f64)> = (0..tiles.len())
        .filter(|&c| tiles[c] == Tile::Wall)
        .map(|c| (c, OX + (c % W as usize) as f64 * T, OY + (c / W as usize) as f64 * T))
        .collect();
    if holes.is_empty() {
        return;
    }
    let (w, h) = (W as f64 * T, H as f64 * T);
    ctx.save();
    ctx.begin_path();
    for &(_, x, y) in &holes {
        ctx.rect(x, y, T, T);
    }
    ctx.clip();
    // the sheen: a broad band at 45 degrees, crossing the lake every 11 s
    let d = (time / 11_000.0).fract() * (w + h + 600.0) - 300.0;
    let (cx, cy) = (OX + d / 2.0, OY + d / 2.0);
    let sheen = ctx.create_linear_gradient(cx - 90.0, cy - 90.0, cx + 90.0, cy + 90.0);
    let _ = sheen.add_color_stop(0.0, "rgba(255,255,255,0)");
    let _ = sheen.add_color_stop(0.5, "rgba(240,255,252,0.38)");
    let _ = sheen.add_color_stop(1.0, "rgba(255,255,255,0)");
    ctx.set_fill_style_canvas_gradient(&sheen);
    ctx.fill_rect(OX, OY, w, h);
    // glints: two a hole, each flaring for a moment every few seconds
    for &(c, x, y) in &holes {
        for k in 0..2 {
            let r = cell_hash(c * 2 + k, 61);
            let period = 2600.0 + (r % 1800) as f64;
            let phase = (time / period + (r >> 11) as f64 / 997.0).fract();
            let flare = (1.0 - (phase * 9.0 - 1.0).abs()).max(0.0);
            if flare <= 0.0 {
                continue;
            }
            let (gx, gy) = (x + 8.0 + ((r >> 3) % 32) as f64, y + 12.0 + ((r >> 7) % 28) as f64);
            ctx.set_global_alpha(flare);
            star(ctx, gx, gy, 2.0 + flare * 3.5, 4, "#ffffff", 0.0);
        }
    }
    ctx.set_global_alpha(1.0);
    ctx.restore();
}

/// Dusk at the edges: the board darkens toward its corners, so that the beams
/// and the fireflies show on the pale raft as they do on the page. On the board
/// only: past it, the canvas's edge would cut the page's picture with a line.
pub fn shade(ctx: &CanvasRenderingContext2d) {
    let (w, h) = (W as f64 * T, H as f64 * T);
    let (cx, cy) = (OX + w / 2.0, OY + h / 2.0);
    let Ok(g) = ctx.create_radial_gradient(cx, cy, h * 0.3, cx, cy, w * 0.6) else { return };
    let _ = g.add_color_stop(0.0, "rgba(6,40,32,0)");
    let _ = g.add_color_stop(1.0, "rgba(6,40,32,0.3)");
    ctx.set_fill_style_canvas_gradient(&g);
    ctx.fill_rect(OX, OY, w, h);
}

/// Beams of light falling from the upper left across the board, each
/// breathing slowly: where it starts along the top (a fraction of the
/// picture's width), how wide it is there, and its phase.
const BEAMS: [(f64, f64, f64); 4] = [(0.06, 70.0, 0.0), (0.27, 44.0, 1.7), (0.5, 96.0, 3.1), (0.76, 40.0, 4.4)];

pub fn rays(ctx: &CanvasRenderingContext2d, time: f64) {
    let (top, bottom) = (HUD, GAME_H as f64);
    let reach = (bottom - top) * 0.62; // how far right a beam goes on the way down
    // on the board only, as `shade`; the page's picture has beams of its own
    ctx.save();
    ctx.begin_path();
    ctx.rect(OX, OY, W as f64 * T, H as f64 * T);
    ctx.clip();
    for (at, width, phase) in BEAMS {
        let a = 0.15 + 0.05 * (time / 3400.0 + phase).sin();
        let x = at * GAME_W as f64 - 120.0;
        let fade = ctx.create_linear_gradient(x, top, x + reach, bottom);
        let _ = fade.add_color_stop(0.0, &format!("rgba(255,250,215,{a:.3})"));
        let _ = fade.add_color_stop(1.0, "rgba(255,250,215,0)");
        ctx.begin_path();
        ctx.move_to(x, top);
        ctx.line_to(x + width, top);
        ctx.line_to(x + reach + width * 1.8, bottom);
        ctx.line_to(x + reach - width * 0.4, bottom);
        ctx.close_path();
        ctx.set_fill_style_canvas_gradient(&fade);
        ctx.fill();
    }
    ctx.restore();
}

const FIREFLIES: usize = 30;

/// How high over the raft a firefly flies: its reflection shows that far below
/// it again, where there is water.
const FLY: f64 = 22.0;

/// Fireflies, mint green and a few warm yellow, each wandering round a spot of
/// its own and glowing brighter and dimmer, and mirrored in the lake's holes. A
/// tinted halo rather than added light, which on the pale raft came out white.
pub fn fireflies(ctx: &CanvasRenderingContext2d, tiles: &[Tile], time: f64) {
    let t = time / 1000.0;
    let flies: Vec<(f64, f64, f64, &str)> = (0..FIREFLIES).map(|i| firefly(i, t)).collect();
    ctx.save();
    ctx.begin_path();
    for c in (0..tiles.len()).filter(|&c| tiles[c] == Tile::Wall) {
        ctx.rect(OX + (c % W as usize) as f64 * T, OY + (c / W as usize) as f64 * T, T, T);
    }
    ctx.clip();
    ctx.set_global_alpha(0.55);
    for &(x, y, pulse, rgb) in &flies {
        glow(ctx, x, y + 2.0 * FLY, pulse * 0.8, rgb);
    }
    ctx.restore();
    for &(x, y, pulse, rgb) in &flies {
        glow(ctx, x, y, pulse, rgb);
    }
}

/// Where firefly `i` is at `t` seconds, how bright, and its colour.
fn firefly(i: usize, t: f64) -> (f64, f64, f64, &'static str) {
    let r = cell_hash(i, 71);
    let p = (r >> 20) as f64 / 4096.0 * std::f64::consts::TAU;
    let bx = (r % 1009) as f64 / 1009.0 * GAME_W as f64;
    let by = HUD + ((r >> 10) % 1013) as f64 / 1013.0 * (GAME_H as f64 - HUD);
    let x = bx + (t * 0.31 + p).sin() * 46.0 + (t * 0.17 + 2.0 * p).sin() * 30.0;
    let y = by + (t * 0.23 + 1.3 * p).cos() * 34.0 + (t * 0.41 + p).sin() * 12.0;
    let pulse = 0.5 + 0.5 * (t * (1.4 + (r % 7) as f64 * 0.17) + p).sin();
    let rgb = if r.is_multiple_of(3) { "255,214,120" } else { "150,255,210" };
    (x, y, pulse, rgb)
}

/// A firefly's halo and its bright core.
fn glow(ctx: &CanvasRenderingContext2d, x: f64, y: f64, pulse: f64, rgb: &str) {
    let halo = 13.0 + pulse * 11.0;
    let Ok(g) = ctx.create_radial_gradient(x, y, 0.0, x, y, halo) else { return };
    let _ = g.add_color_stop(0.0, &format!("rgba({rgb},{:.2})", 0.55 + 0.4 * pulse));
    let _ = g.add_color_stop(0.3, &format!("rgba({rgb},{:.2})", 0.25 + 0.25 * pulse));
    let _ = g.add_color_stop(1.0, &format!("rgba({rgb},0)"));
    ctx.set_fill_style_canvas_gradient(&g);
    circle(ctx, x, y, halo);
    ctx.fill();
    circle(ctx, x, y, 2.2 + pulse * 0.9);
    ctx.set_fill_style_str(&format!("rgba(255,255,240,{:.2})", 0.6 + 0.4 * pulse));
    ctx.fill();
}
