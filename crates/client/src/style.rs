//! Colours, fonts and the paper-and-ink drawing pieces shared by the
//! renderer: flat fills, thick ink outlines, hard ink shadows.

use std::f64::consts::TAU;

use web_sys::CanvasRenderingContext2d;

pub const INK: &str = "#2a2521";
pub const PAPER: &str = "#fffdf8";
pub const CARD: &str = "#fbf7f0";
pub const PANEL: &str = "#f2ebdf";
pub const BG: &str = "#f8f3ea";
pub const GRID: &str = "#ebe2d3";
pub const LINE: &str = "#e2d7c5";
pub const MUTED: &str = "#7a6f63";
pub const GREEN: &str = "#bfe0a6";
pub const KNOW: &str = "#e3f1d8";
pub const AMBER: &str = "#f6dfa6";
pub const RED: &str = "#f7d4cf";
pub const RED_D: &str = "#b8442f";
pub const ORANGE: &str = "#ef8a3a";
pub const GOLD: &str = "#f8c75a";
pub const CHARCOAL: &str = "#3a332c";

pub const TEAM_COLORS: [&str; 4] = ["#e0604a", "#4a86d8", "#5f9a45", "#e2a92a"];
pub const TEAM_NAMES: [&str; 4] = ["Đỏ", "Xanh", "Lá", "Vàng"];
pub const TEAM_PASTELS: [&str; 4] = ["#f7d4cf", "#d7e6fb", "#d6efc4", "#f6dfa6"];
/// Colours for free-for-all rounds, one per player.
pub const PLAYER_COLORS: [&str; 8] = ["#e0604a", "#4a86d8", "#5f9a45", "#e2a92a", "#8f6fd8", "#e07d2e", "#2fa89e", "#d8609a"];
pub const PLAYER_PASTELS: [&str; 8] = ["#f7d4cf", "#d7e6fb", "#d6efc4", "#f6dfa6", "#e6ddf8", "#fbdcc0", "#cdf0ec", "#f8d6e6"];

pub fn font(size: f64, weight: u32) -> String {
    format!("{weight} {size}px 'JetBrains Mono', ui-monospace, Menlo, monospace")
}

pub fn ink_text(ctx: &CanvasRenderingContext2d, s: &str, (x, y): (f64, f64), size: f64, weight: u32, color: &str, align: &str) {
    ctx.set_font(&font(size, weight));
    ctx.set_text_align(align);
    ctx.set_text_baseline("middle");
    ctx.set_fill_style_str(color);
    let _ = ctx.fill_text(s, x, y);
}

pub fn text_width(ctx: &CanvasRenderingContext2d, s: &str, size: f64, weight: u32) -> f64 {
    ctx.set_font(&font(size, weight));
    ctx.measure_text(s).map(|m| m.width()).unwrap_or(s.chars().count() as f64 * size * 0.6)
}

pub fn rect(ctx: &CanvasRenderingContext2d, color: &str, x: f64, y: f64, w: f64, h: f64) {
    ctx.set_fill_style_str(color);
    ctx.fill_rect(x, y, w, h);
}

/// Fills the current path, then outlines it in ink.
pub fn inked(ctx: &CanvasRenderingContext2d, fill: &str, width: f64) {
    ctx.set_fill_style_str(fill);
    ctx.fill();
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(width);
    ctx.stroke();
}

pub fn poly(ctx: &CanvasRenderingContext2d, pts: &[(f64, f64)]) {
    ctx.begin_path();
    if let Some(&(x, y)) = pts.first() {
        ctx.move_to(x, y);
    }
    for &(x, y) in &pts[1.min(pts.len())..] {
        ctx.line_to(x, y);
    }
    ctx.close_path();
}

pub fn circle(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64) {
    ctx.begin_path();
    let _ = ctx.arc(x, y, r.max(0.0), 0.0, TAU);
}

pub fn oval(ctx: &CanvasRenderingContext2d, x: f64, y: f64, rx: f64, ry: f64, rot: f64) {
    ctx.begin_path();
    let _ = ctx.ellipse(x, y, rx.max(0.0), ry.max(0.0), rot, 0.0, TAU);
}

/// A filled ellipse without outline (shadows, glows).
pub fn blob(ctx: &CanvasRenderingContext2d, color: &str, x: f64, y: f64, rx: f64, ry: f64) {
    oval(ctx, x, y, rx, ry, 0.0);
    ctx.set_fill_style_str(color);
    ctx.fill();
}

pub fn line(ctx: &CanvasRenderingContext2d, (x0, y0): (f64, f64), (x1, y1): (f64, f64), width: f64, color: &str) {
    ctx.begin_path();
    ctx.move_to(x0, y0);
    ctx.line_to(x1, y1);
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(width);
    ctx.stroke();
}

pub fn rrect(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    ctx.begin_path();
    ctx.move_to(x + r, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, r);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, r);
    let _ = ctx.arc_to(x, y + h, x, y, r);
    let _ = ctx.arc_to(x, y, x + w, y, r);
    ctx.close_path();
}

/// A rounded card with an ink outline and a hard ink shadow `lift` below.
pub fn card(ctx: &CanvasRenderingContext2d, (x, y, w, h): (f64, f64, f64, f64), r: f64, fill: &str, lift: f64) {
    if lift > 0.0 {
        rrect(ctx, x, y + lift, w, h, r);
        ctx.set_fill_style_str(INK);
        ctx.fill();
    }
    rrect(ctx, x, y, w, h, r);
    inked(ctx, fill, 2.0);
}

pub fn dot(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, fill: &str) {
    circle(ctx, x, y, r);
    inked(ctx, fill, 1.5);
}

/// A star with `n` points (sparks, badges).
pub fn star(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, n: usize, fill: &str, outline: f64) {
    let pts: Vec<(f64, f64)> = (0..n * 2)
        .map(|k| {
            let a = k as f64 / (n * 2) as f64 * TAU - TAU / 4.0;
            let rr = if k % 2 == 0 { r } else { r * 0.45 };
            (x + a.cos() * rr, y + a.sin() * rr)
        })
        .collect();
    poly(ctx, &pts);
    if outline > 0.0 {
        inked(ctx, fill, outline);
    } else {
        ctx.set_fill_style_str(fill);
        ctx.fill();
    }
}

/// A text pill centred on (cx, cy), with an optional colour dot; returns
/// its top edge.
pub fn pill(ctx: &CanvasRenderingContext2d, cx: f64, cy: f64, s: &str, size: f64, mark: Option<&str>, fill: &str) -> f64 {
    let tw = text_width(ctx, s, size, 700);
    let h = size + 9.0;
    let dw = if mark.is_some() { size * 0.75 + 5.0 } else { 0.0 };
    let w = tw + 16.0 + dw;
    let (x, y) = (cx - w / 2.0, cy - h / 2.0);
    card(ctx, (x, y, w, h), h / 2.0, fill, 2.0);
    if let Some(c) = mark {
        dot(ctx, x + 8.0 + size * 0.36, cy, size * 0.34, c);
    }
    ink_text(ctx, s, (x + 8.0 + dw, cy + 0.5), size, 700, INK, "left");
    y
}

/// Width of a pill made by `pill`.
pub fn pill_width(ctx: &CanvasRenderingContext2d, s: &str, size: f64, mark: bool) -> f64 {
    text_width(ctx, s, size, 700) + 16.0 + if mark { size * 0.75 + 5.0 } else { 0.0 }
}
