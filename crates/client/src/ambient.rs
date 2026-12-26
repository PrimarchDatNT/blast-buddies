//! Life and light that are only for looks. On the lake small fish swim in the
//! raft's holes under the water lilies, the water shimmers like a mirror, and
//! fireflies drift over the board and over the page round it; the paper lanterns'
//! warm light and the dusk at the board's edges lie in the floor, drawn once
//! (`floor_light`). The other maps have none yet. Nothing here touches the game.
//!
//! Cheap on purpose: the lanterns' light wavering like candles every frame, the
//! dusk laid over the whole board every frame, fireflies as gradients mirrored in
//! the water under a clip, took the lake from 60 frames a second to about 24
//! (headless Chrome, 2x). Each frame now draws no gradient but one, no clip,
//! and only small pictures.

use std::f64::consts::TAU;

use bb_sim::{H, Tile, W};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::render::{GAME_H, GAME_W, HUD, OX, OY, T, cell_hash};
use crate::sprites::{self, Sheet};
use crate::style::{oval, star};

/// The water in the lake's holes, each frame: fish swimming round, a pale sheen
/// sliding slowly across the whole lake, the water lilies on top (`lilies`, the
/// lake's wall pictures, once loaded), and here and there a glint that flares
/// and fades. Under everything that stands. Each hole is filled on its own
/// rather than clipped to: a clip of all of them every frame was slow.
pub fn water(ctx: &CanvasRenderingContext2d, tiles: &[Tile], lilies: Option<Sheet>, time: f64) {
    let holes: Vec<(usize, f64, f64)> = (0..tiles.len())
        .filter(|&c| tiles[c] == Tile::Wall)
        .map(|c| (c, OX + (c % W as usize) as f64 * T, OY + (c / W as usize) as f64 * T))
        .collect();
    if holes.is_empty() {
        return;
    }
    let (w, h) = (W as f64 * T, H as f64 * T);
    for &(c, x, y) in &holes {
        swim(ctx, c, x + T / 2.0, y + T / 2.0, time);
    }
    // the sheen: a broad band at 45 degrees, crossing the lake every 11 s
    let d = (time / 11_000.0).fract() * (w + h + 600.0) - 300.0;
    let (cx, cy) = (OX + d / 2.0, OY + d / 2.0);
    let sheen = ctx.create_linear_gradient(cx - 90.0, cy - 90.0, cx + 90.0, cy + 90.0);
    let _ = sheen.add_color_stop(0.0, "rgba(255,255,255,0)");
    let _ = sheen.add_color_stop(0.5, "rgba(240,255,252,0.38)");
    let _ = sheen.add_color_stop(1.0, "rgba(255,255,255,0)");
    ctx.set_fill_style_canvas_gradient(&sheen);
    for &(_, x, y) in &holes {
        // only the holes the band is crossing
        if (x + y + T - (cx + cy)).abs() < 260.0 {
            ctx.fill_rect(x, y, T, T);
        }
    }
    if let Some(sheet) = lilies {
        for &(c, x, y) in &holes {
            let r = cell_hash(c, 59);
            if r % 4 == 3 {
                continue; // open water
            }
            let side = T * 0.78;
            let (lx, ly) = (x + T * 0.5 + (r >> 4) as f64 % 9.0 - 4.0, y + T * 0.56 + (r >> 9) as f64 % 7.0 - 3.0);
            sprites::draw(ctx, sheet, (r >> 2) as usize % 3, false, (lx - side / 2.0, ly - side / 2.0, side, side));
        }
    }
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
}

/// The fish of the hole round (`cx`, `cy`), if it has any: one or two, each
/// going round its own oval inside the hole, its tail beating, a faint shadow
/// on the bottom below it. Mostly small dark minnows, now and then an orange koi.
fn swim(ctx: &CanvasRenderingContext2d, c: usize, cx: f64, cy: f64, time: f64) {
    let r = cell_hash(c, 79);
    let n = [0, 1, 1, 2][r as usize % 4];
    for k in 0..n {
        let r = cell_hash(c * 2 + k, 89);
        let way = if r & 1 == 0 { 1.0 } else { -1.0 };
        let speed = 0.45 + (r >> 3) as f64 % 40.0 / 100.0; // turns a second
        let a = time / 1000.0 * speed * way + (r >> 9) as f64 / 97.0;
        let (rx, ry) = (T * (0.2 + (r >> 13) as f64 % 8.0 / 100.0), T * (0.13 + (r >> 17) as f64 % 6.0 / 100.0));
        let (x, y) = (cx + a.cos() * rx, cy + a.sin() * ry);
        let heading = (a.cos() * ry * way).atan2(-a.sin() * rx * way);
        let koi = r.is_multiple_of(5);
        let len = if koi { 13.0 } else { 9.0 + (r >> 21) as f64 % 3.0 };
        let wag = (time / 120.0 + k as f64).sin() * 0.35;
        fish(ctx, x + 2.5, y + 3.5, heading, len, wag, "rgba(4,46,38,0.22)");
        fish(ctx, x, y, heading, len, wag, if koi { "#ff8f3f" } else { "rgba(24,74,64,0.85)" });
        if koi {
            blob_at(ctx, x, y, heading, len * 0.1, "#fff4e6");
        }
    }
}

/// A fish `len` long at (`x`, `y`) heading `heading`, its tail turned by `wag`.
fn fish(ctx: &CanvasRenderingContext2d, x: f64, y: f64, heading: f64, len: f64, wag: f64, color: &str) {
    ctx.save();
    let _ = ctx.translate(x, y);
    let _ = ctx.rotate(heading);
    oval(ctx, 0.0, 0.0, len * 0.5, len * 0.2, 0.0);
    ctx.set_fill_style_str(color);
    ctx.fill();
    let _ = ctx.rotate(wag);
    ctx.begin_path();
    ctx.move_to(-len * 0.38, 0.0);
    ctx.line_to(-len * 0.72, -len * 0.2);
    ctx.line_to(-len * 0.72, len * 0.2);
    ctx.close_path();
    ctx.fill();
    ctx.restore();
}

/// A koi's pale patch, a little ahead of its middle.
fn blob_at(ctx: &CanvasRenderingContext2d, x: f64, y: f64, heading: f64, ahead: f64, color: &str) {
    oval(ctx, x + heading.cos() * ahead, y + heading.sin() * ahead, 2.2, 1.6, heading);
    ctx.set_fill_style_str(color);
    ctx.fill();
}


/// The light that does not move, drawn with the floor (once, and again when a
/// crate breaks): a pool of warm light round the foot of each paper lantern
/// (`lit`, their cells), on the raft and the water, then dusk at the board's
/// edges, darkening toward its corners. It wavered like candlelight each frame
/// for a while, and the frames slowed down.
pub fn floor_light(ctx: &CanvasRenderingContext2d, lit: &[usize]) {
    ctx.save();
    let _ = ctx.set_global_composite_operation("lighter");
    for &c in lit {
        let (x, y) = (OX + ((c % W as usize) as f64 + 0.5) * T, OY + ((c / W as usize) as f64 + 0.88) * T);
        let reach = T * 1.15;
        let Ok(light) = ctx.create_radial_gradient(x, y, 0.0, x, y, reach) else { continue };
        let _ = light.add_color_stop(0.0, "rgba(255,198,118,0.36)");
        let _ = light.add_color_stop(0.45, "rgba(255,186,104,0.15)");
        let _ = light.add_color_stop(1.0, "rgba(255,186,104,0)");
        ctx.set_fill_style_canvas_gradient(&light);
        ctx.fill_rect(x - reach, y - reach, 2.0 * reach, 2.0 * reach);
    }
    ctx.restore();
    let (w, h) = (W as f64 * T, H as f64 * T);
    let (cx, cy) = (OX + w / 2.0, OY + h / 2.0);
    let Ok(dusk) = ctx.create_radial_gradient(cx, cy, h * 0.3, cx, cy, w * 0.6) else { return };
    let _ = dusk.add_color_stop(0.0, "rgba(6,40,32,0)");
    let _ = dusk.add_color_stop(1.0, "rgba(6,40,32,0.24)");
    ctx.set_fill_style_canvas_gradient(&dusk);
    ctx.fill_rect(OX, OY, w, h);
}

const FIREFLIES: usize = 30;
/// Mint green, and a few warm yellow.
const FLY_COLOURS: [&str; 2] = ["150,255,210", "255,214,120"];

thread_local! {
    /// A firefly's soft glow in each of `FLY_COLOURS`, drawn once: a firefly is
    /// one of these laid down at its own strength, far cheaper than a gradient
    /// of its own every frame.
    static GLOWS: [Option<HtmlCanvasElement>; 2] = FLY_COLOURS.map(glow_picture);
}

fn glow_picture(rgb: &str) -> Option<HtmlCanvasElement> {
    const SIDE: f64 = 64.0;
    let canvas: HtmlCanvasElement = web_sys::window()?.document()?.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(SIDE as u32);
    canvas.set_height(SIDE as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let r = SIDE / 2.0;
    let g = ctx.create_radial_gradient(r, r, 0.0, r, r, r).ok()?;
    let _ = g.add_color_stop(0.0, "rgba(255,255,240,1)");
    let _ = g.add_color_stop(0.1, &format!("rgba({rgb},0.95)"));
    let _ = g.add_color_stop(0.35, &format!("rgba({rgb},0.45)"));
    let _ = g.add_color_stop(1.0, &format!("rgba({rgb},0)"));
    ctx.set_fill_style_canvas_gradient(&g);
    ctx.fill_rect(0.0, 0.0, SIDE, SIDE);
    Some(canvas)
}

/// Fireflies, each wandering round a spot of its own and glowing gently
/// brighter and dimmer, over the board and the page round it.
pub fn fireflies(ctx: &CanvasRenderingContext2d, time: f64) {
    let t = time / 1000.0;
    GLOWS.with(|glows| {
        for i in 0..FIREFLIES {
            let r = cell_hash(i, 71);
            let Some(glow) = &glows[usize::from(r.is_multiple_of(3))] else { continue };
            let p = (r >> 20) as f64 / 4096.0 * TAU;
            let bx = (r % 1009) as f64 / 1009.0 * GAME_W as f64;
            let by = HUD + ((r >> 10) % 1013) as f64 / 1013.0 * (GAME_H as f64 - HUD);
            let x = bx + (t * 0.31 + p).sin() * 46.0 + (t * 0.17 + 2.0 * p).sin() * 30.0;
            let y = by + (t * 0.23 + 1.3 * p).cos() * 34.0 + (t * 0.41 + p).sin() * 12.0;
            let pulse = 0.5 + 0.5 * (t * (0.9 + (r % 7) as f64 * 0.1) + p).sin();
            let halo = 13.0 + pulse * 6.0;
            ctx.set_global_alpha(0.55 + 0.4 * pulse);
            let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(glow, x - halo, y - halo, 2.0 * halo, 2.0 * halo);
        }
    });
    ctx.set_global_alpha(1.0);
}
