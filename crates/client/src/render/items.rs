//! Item pickups: their art, icons and badges.

use super::*;

// ---------------------------------------------------------------- items

thread_local! {
    /// The power-up icon sheet, once the page has loaded it.
    pub(super) static ITEM_ART: RefCell<Option<HtmlImageElement>> = const { RefCell::new(None) };
}

/// How large a power-up on the floor is drawn, in game px.
pub(super) const ITEM_SIZE: f64 = 44.0;

/// Switches the power-up icons from vectors to the generated art in `img`.
pub fn set_item_art(img: HtmlImageElement) {
    ITEM_ART.with(|a| *a.borrow_mut() = Some(img));
}

pub(super) fn item_fill(item: Item) -> &'static str {
    match item {
        Item::BombUp => "#5b97ea",
        Item::RangeUp => "#ee6f5c",
        Item::SpeedUp => "#e2453c",
        Item::RangeMax => "#f2b01c",
        Item::Needle => "#9271e3",
        Item::Kick => "#1fb5b0",
        Item::Shield => "#f06aa8",
        Item::Glove => "#f28a2e",
        Item::Remote => "#55657f",
        Item::Blink => "#ff4fb0",
        Item::Skull => "#6b6478",
        Item::Jetpack => "#3aa0e8",
        Item::Plane => "#39c46e",
        Item::Burrow => "#c98a4a",
    }
}

/// A little rainbow arch on two clouds, the picture of a blast's reach.
pub(super) fn rainbow_glyph(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64) {
    let (cx, cy) = (x, y + s * 0.42);
    let (outer, inner) = (s * 0.98, s * 0.4);
    let bands = &RAINBOW[..6];
    let step = (outer - inner) / bands.len() as f64;
    let arch = |r0: f64, r1: f64| {
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r0, PI, TAU);
        let _ = ctx.arc_with_anticlockwise(cx, cy, r1, TAU, PI, true);
        ctx.close_path();
    };
    for (i, color) in bands.iter().enumerate() {
        let r0 = outer - step * i as f64;
        arch(r0, r0 - step);
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
    arch(outer, inner);
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(1.3);
    ctx.stroke();
    let foot = (outer + inner) / 2.0;
    for side in [-1.0, 1.0] {
        circle(ctx, cx + side * foot, cy - s * 0.02, s * 0.3);
        inked(ctx, PAPER, 1.1);
    }
}

/// The painted icon of a power-up, `side` px large. False if it has not loaded.
pub(super) fn item_icon(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64, side: f64) -> bool {
    let Some(img) = ITEM_ART.with(|a| a.borrow().clone()) else { return false };
    let (sx, sy) = item_art::cell(item as usize);
    heroes::smooth(ctx, "high");
    let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &img, sx, sy, item_art::CELL, item_art::CELL, x - side / 2.0, y - side / 2.0, side, side,
    );
    true
}

/// The picture of a power-up within radius `s`, on the HUD and on the badges that
/// stand in for missing art.
pub(super) fn item_glyph(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64, s: f64) {
    if item_icon(ctx, item, x, y, s * 2.7) {
        return;
    }
    match item {
        Item::BombUp => {
            let (bx, by) = (x - s * 0.12, y + s * 0.2);
            line(ctx, (bx + s * 0.3, by - s * 0.5), (x + s * 0.55, y - s * 0.66), 1.3, INK);
            circle(ctx, bx, by, s * 0.62);
            inked(ctx, CHARCOAL, 1.2);
            blob(ctx, "rgba(255,255,255,0.55)", bx - s * 0.22, by - s * 0.22, s * 0.16, s * 0.11);
            star(ctx, x + s * 0.62, y - s * 0.74, s * 0.4, 5, ORANGE, 0.0);
        }
        Item::RangeUp => rainbow_glyph(ctx, x, y, s),
        Item::SpeedUp => {
            let pts = [(0.2, -1.0), (-0.55, 0.15), (-0.05, 0.15), (-0.25, 1.0), (0.55, -0.2), (0.05, -0.2)];
            poly(ctx, &pts.map(|(px, py)| (x + px * s, y + py * s)));
            inked(ctx, GOLD, 1.3);
        }
        Item::RangeMax => {
            rainbow_glyph(ctx, x - s * 0.08, y + s * 0.12, s);
            star(ctx, x + s * 0.62, y - s * 0.62, s * 0.4, 5, PAPER, 1.1);
        }
        Item::Shield => {
            circle(ctx, x, y, s * 0.85);
            inked(ctx, "#bfeaff", 1.3);
            circle(ctx, x, y, s * 0.55);
            ctx.set_stroke_style_str("#2bb5e8");
            ctx.set_line_width(2.0);
            ctx.stroke();
            blob(ctx, "rgba(255,255,255,0.9)", x - s * 0.3, y - s * 0.32, s * 0.2, s * 0.13);
        }
        Item::Glove => {
            rrect(ctx, x - s * 0.75, y + s * 0.25, s * 1.0, s * 0.55, s * 0.15);
            inked(ctx, ORANGE, 1.2);
            circle(ctx, x - s * 0.15, y - s * 0.15, s * 0.6);
            inked(ctx, PAPER, 1.2);
            circle(ctx, x + s * 0.6, y - s * 0.65, s * 0.3);
            inked(ctx, CHARCOAL, 1.0);
        }
        Item::Remote => {
            line(ctx, (x + s * 0.35, y - s * 0.2), (x + s * 0.6, y - s * 0.95), 1.6, INK);
            rrect(ctx, x - s * 0.7, y - s * 0.25, s * 1.3, s * 1.0, s * 0.2);
            inked(ctx, "#e8413a", 1.2);
            circle(ctx, x - s * 0.05, y + s * 0.25, s * 0.28);
            inked(ctx, GOLD, 1.0);
        }
        Item::Jetpack => {
            // a square machine with a wing on each side and two flames under it
            for side in [-1.0, 1.0] {
                let at = |dx: f64, dy: f64| (x + side * s * dx, y + s * dy);
                poly(ctx, &[at(0.12, 0.35), at(0.44, 0.35), at(0.28, 0.95)]);
                inked(ctx, "#ffb020", 1.0);
                poly(ctx, &[at(0.4, -0.35), at(1.0, -0.75), at(0.92, -0.3), at(0.4, 0.1)]);
                inked(ctx, "#e8413a", 1.1);
            }
            rrect(ctx, x - s * 0.52, y - s * 0.7, s * 1.04, s * 1.1, s * 0.14);
            inked(ctx, "#eef3fa", 1.2);
            rrect(ctx, x - s * 0.2, y - s * 0.35, s * 0.4, s * 0.4, s * 0.06);
            inked(ctx, "#35d6f2", 1.1);
        }
        Item::Plane => {
            // a small plane seen from above, nose up: wings, tail, body, cockpit
            rrect(ctx, x - s * 0.95, y - s * 0.05, s * 1.9, s * 0.42, s * 0.16);
            inked(ctx, "#e8413a", 1.1);
            rrect(ctx, x - s * 0.45, y + s * 0.6, s * 0.9, s * 0.26, s * 0.1);
            inked(ctx, "#e8413a", 1.0);
            rrect(ctx, x - s * 0.22, y - s * 0.95, s * 0.44, s * 1.85, s * 0.22);
            inked(ctx, PAPER, 1.2);
            circle(ctx, x, y - s * 0.45, s * 0.14);
            inked(ctx, "#3aa0e8", 0.9);
        }
        Item::Burrow => {
            // a shark's fin out of a heap of earth
            ctx.begin_path();
            ctx.move_to(x - s * 0.6, y + s * 0.5);
            ctx.quadratic_curve_to(x - s * 0.4, y - s * 0.6, x + s * 0.4, y - s * 0.95);
            ctx.quadratic_curve_to(x + s * 0.1, y - s * 0.2, x + s * 0.55, y + s * 0.5);
            inked(ctx, "#2f8df5", 1.2);
            poly(ctx, &[(x - s * 0.95, y + s * 0.8), (x - s * 0.4, y + s * 0.25), (x + s * 0.4, y + s * 0.25), (x + s * 0.95, y + s * 0.8)]);
            inked(ctx, "#9a6a3e", 1.2);
        }
        Item::Blink => {
            for k in 0..2 {
                let ax = x + (k as f64 - 0.5) * s * 0.8;
                poly(ctx, &[(ax - s * 0.45, y - s * 0.7), (ax + s * 0.45, y), (ax - s * 0.45, y + s * 0.7)]);
                inked(ctx, "#ff8fd0", 1.2);
            }
        }
        Item::Skull => {
            rrect(ctx, x - s * 0.4, y + s * 0.2, s * 0.8, s * 0.6, s * 0.15);
            inked(ctx, PAPER, 1.2);
            circle(ctx, x, y - s * 0.15, s * 0.7);
            inked(ctx, PAPER, 1.2);
            blob(ctx, INK, x - s * 0.28, y - s * 0.08, s * 0.18, s * 0.22);
            blob(ctx, INK, x + s * 0.28, y - s * 0.08, s * 0.18, s * 0.22);
        }
        Item::Kick => {
            // a sneaker seen from the side, toe to the right
            let pts = [(-0.75, -0.85), (-0.2, -0.85), (-0.1, -0.2), (0.6, 0.0), (0.9, 0.35), (0.9, 0.6), (-0.75, 0.6)];
            poly(ctx, &pts.map(|(px, py)| (x + px * s, y + py * s)));
            inked(ctx, "#5fcf3a", 1.3);
            rrect(ctx, x - s * 0.8, y + s * 0.45, s * 1.75, s * 0.4, s * 0.15);
            inked(ctx, PAPER, 1.1);
        }
        Item::Needle => {
            let (a, b) = ((x - s * 0.75, y + s * 0.75), (x + s * 0.6, y - s * 0.6));
            ctx.set_line_cap("round");
            line(ctx, a, b, 3.4, INK);
            line(ctx, a, b, 1.5, "#e8edf4");
            ctx.begin_path();
            ctx.move_to(b.0 - s * 0.1, b.1 + s * 0.1);
            ctx.quadratic_curve_to(x + s * 1.05, y + s * 0.15, x + s * 0.15, y + s * 0.55);
            ctx.set_stroke_style_str(RED_D);
            ctx.set_line_width(1.2);
            ctx.stroke();
        }
    }
}

/// A power-up on the floor: its icon alone, nearly as large as the cell.
pub(crate) fn draw_item(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64) {
    if !item_icon(ctx, item, x, y, ITEM_SIZE) {
        draw_badge(ctx, item, x, y, 15.0);
    }
}

/// A power-up's vector icon on a badge with a hard ink shadow, for want of the art.
pub(super) fn draw_badge(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64, r: f64) {
    circle(ctx, x, y + 2.5, r);
    ctx.set_fill_style_str(INK);
    ctx.fill();
    circle(ctx, x, y, r);
    inked(ctx, item_fill(item), LW);
    item_glyph(ctx, item, x, y, r * 0.64);
}

/// The colours of the range power-up's rainbow, outside in.
pub(super) const RAINBOW: [&str; 6] = ["#ff2d55", "#ff8a1f", "#ffe02e", "#2ee86b", "#1fb2ff", "#9b5cff"];
