//! Monsters' and the boss's marks: warnings on the floor, attacks, ice, the landing spot, the boss bar.

use super::*;

pub(super) fn add_cell(ctx: &CanvasRenderingContext2d, c: usize, inset: f64) {
    let (tx, ty) = cell_grid(c);
    add_rect(ctx, tx as f64 + inset, ty as f64 + inset, tx as f64 + 1.0 - inset, ty as f64 + 1.0 - inset);
}

/// Marks on the floor for what the boss is about to do: the cells a stomp
/// will burn, the lane it will slide along, the spot it lands on.
pub(super) fn draw_warnings(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    let pulse = 0.5 + 0.5 * (time / 80.0).sin();
    let mark = |ctx: &CanvasRenderingContext2d, alpha: f64| {
        ctx.set_fill_style_str(&format!("rgba(226,62,40,{alpha:.3})"));
        ctx.fill();
        ctx.set_stroke_style_str(RED_D);
        ctx.set_line_width(2.0);
        ctx.stroke();
    };
    if let Some(r) = st.raid {
        ctx.begin_path();
        let mut any = false;
        for (x, y, k, _) in r.targets() {
            if Raid::lands(k) > r.t {
                add_cell(ctx, (y * W + x) as usize, 0.08);
                any = true;
            }
        }
        if any {
            let k = (r.t as f64 / RAID_WARN as f64).min(1.0);
            mark(ctx, 0.22 + 0.3 * k * (0.6 + 0.4 * pulse));
        }
    }
    for m in st.monsters.iter().filter(|m| m.big()) {
        match m.act {
            Act::Stomp(left) => {
                let k = 1.0 - left as f64 / STOMP_TICKS as f64;
                ctx.begin_path();
                for (c, _) in stomp_cells(st, m) {
                    add_cell(ctx, c, 0.1);
                }
                mark(ctx, 0.12 + 0.3 * k * (0.6 + 0.4 * pulse));
            }
            Act::Spin(_) | Act::Slide => {
                let (ax, ay) = m.anchor();
                let (dx, dy) = m.facing.delta();
                ctx.begin_path();
                let mut n = 0;
                for s in 1..W {
                    let (x, y) = (ax + dx * s, ay + dy * s);
                    if [(0, 0), (1, 0), (0, 1), (1, 1)].iter().any(|&(i, j)| st.tile(x + i, y + j) == Tile::Wall) {
                        break;
                    }
                    // the leading edge of the shell at this step
                    let (ex, ey) = (if dx > 0 { x + 1 } else { x }, if dy > 0 { y + 1 } else { y });
                    for (i, j) in if dx != 0 { [(0, 0), (0, 1)] } else { [(0, 0), (1, 0)] } {
                        add_cell(ctx, ((ey + j) * W + ex + i) as usize, 0.14);
                    }
                    n += 1;
                }
                if n > 0 {
                    mark(ctx, 0.12 + 0.12 * pulse);
                }
            }
            Act::Land(_) => land_mark(ctx, m.anchor(), pulse),
            Act::Pounce { to: (x, y), .. } | Act::Rise { to: (x, y), .. } => land_mark(ctx, (x as i32, y as i32), pulse),
            Act::Zap { t, .. } if t < ZAP_CHARGE => {
                let k = t as f64 / ZAP_CHARGE as f64;
                ctx.begin_path();
                for (c, _) in zap_cells(st, m) {
                    add_cell(ctx, c, 0.1);
                }
                ctx.set_fill_style_str(&format!("rgba(255,196,32,{:.3})", 0.2 + 0.36 * k * (0.6 + 0.4 * pulse)));
                ctx.fill();
                ctx.set_stroke_style_str("#7a4f00");
                ctx.set_line_width(2.5);
                ctx.stroke();
            }
            Act::Spray { t, .. } if t < SPRAY_CHARGE => {
                let k = t as f64 / SPRAY_CHARGE as f64;
                ctx.begin_path();
                for c in spray_cells(st, m) {
                    add_cell(ctx, c, 0.1);
                }
                ctx.set_fill_style_str(&format!("rgba(32,128,236,{:.3})", 0.2 + 0.34 * k * (0.6 + 0.4 * pulse)));
                ctx.fill();
                ctx.set_stroke_style_str("#123f86");
                ctx.set_line_width(2.5);
                ctx.stroke();
            }
            Act::Frost { t, .. } => {
                // the cells the wave has yet to reach
                let k = (t as f64 / FROST_CHARGE as f64).min(1.0);
                ctx.begin_path();
                for (c, r) in frost_cells(st, m) {
                    if t < spike_at(r) {
                        add_cell(ctx, c, 0.1);
                    }
                }
                // deep blue: it has to show on the icy floor
                ctx.set_fill_style_str(&format!("rgba(38,84,196,{:.3})", 0.22 + 0.34 * k * (0.6 + 0.4 * pulse)));
                ctx.fill();
                ctx.set_stroke_style_str("#1c3f8f");
                ctx.set_line_width(2.5);
                ctx.stroke();
            }
            _ => {}
        }
    }
    if let Some(w) = st.waves().filter(|w| w.wave_in > 0) {
        land_mark(ctx, (w.lair.0 as i32, w.lair.1 as i32), pulse);
    }
}

/// The spider's lightning just after it strikes and the hippo's jet, over the
/// board.
pub(super) fn draw_boss_moves(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    for m in st.monsters.iter().filter(|m| m.big()) {
        match m.act {
            Act::Zap { t, .. } if t >= ZAP_CHARGE => {
                let fade = 1.0 - (t - ZAP_CHARGE) as f64 / ZAP_SHOW as f64;
                ctx.set_global_alpha(fade.clamp(0.0, 1.0));
                // a new zigzag every few frames: it flickers
                let seed = (time / 60.0) as u32;
                let lanes = zap_lanes(st, m);
                // thick and bright: it has to show over the rainbow fire it leaves
                for (color, width) in [("#0b2a12", 12.0), ("#56ff3a", 7.5), ("#f8ffe9", 2.8)] {
                    for (k, &lane) in lanes.iter().enumerate() {
                        bolt(ctx, lane, seed.wrapping_add(k as u32 * 977), color, width);
                    }
                }
                ctx.set_global_alpha(1.0);
            }
            Act::Spray { t, dir } if t >= SPRAY_CHARGE => {
                let reach = ((t - SPRAY_CHARGE) as f64 / 8.0).min(1.0);
                let ends: Vec<Span> = spray_lanes(st, m)
                    .into_iter()
                    .map(|((x0, y0), (x1, y1))| {
                        let (dx, dy) = dir.delta();
                        let a = (x0 as f64 + 0.5 - dx as f64 * 0.5, y0 as f64 + 0.5 - dy as f64 * 0.5);
                        let b = (x1 as f64 + 0.5 + dx as f64 * 0.45, y1 as f64 + 0.5 + dy as f64 * 0.45);
                        (pos3(a.0, a.1, 12.0), pos3(a.0 + (b.0 - a.0) * reach, a.1 + (b.1 - a.1) * reach, 12.0))
                    })
                    .collect();
                jet(ctx, &ends, time);
            }
            _ => {}
        }
    }
}

/// A lightning bolt along a lane, its first and last cells.
pub(super) fn bolt(ctx: &CanvasRenderingContext2d, ((x0, y0), (x1, y1)): ((i32, i32), (i32, i32)), seed: u32, color: &str, width: f64) {
    let along_x = y0 == y1 && x0 != x1;
    let (a, b) = if along_x {
        (pos3(x0 as f64, y0 as f64 + 0.5, 10.0), pos3(x1 as f64 + 1.0, y1 as f64 + 0.5, 10.0))
    } else {
        (pos3(x0 as f64 + 0.5, y0 as f64, 10.0), pos3(x1 as f64 + 0.5, y1 as f64 + 1.0, 10.0))
    };
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let n = ((len / (T * 0.45)) as usize).max(2);
    ctx.begin_path();
    ctx.move_to(a.0, a.1);
    for k in 1..n {
        let f = k as f64 / n as f64;
        let off = (cell_hash(k, seed) % 17) as f64 - 8.0;
        let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
        if along_x { ctx.line_to(x, y + off) } else { ctx.line_to(x + off, y) }
    }
    ctx.line_to(b.0, b.1);
    ctx.set_line_join("miter");
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(width);
    ctx.stroke();
    ctx.set_line_join("round");
}

/// The hippo's jet along lanes from their start to their end on screen; side
/// by side lanes run together into one wide jet.
pub(super) fn jet(ctx: &CanvasRenderingContext2d, lanes: &[Span], time: f64) {
    ctx.set_line_cap("round");
    for (color, width) in [(INK, T * 0.66 + 5.0), ("#6cc8f5", T * 0.66), ("#bdeeff", T * 0.36)] {
        for &(a, b) in lanes {
            ctx.begin_path();
            ctx.move_to(a.0, a.1);
            ctx.line_to(b.0, b.1);
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(width);
            ctx.stroke();
        }
    }
    // foam rushing along it
    let _ = ctx.set_line_dash(&js_sys::Array::of2(&10.0.into(), &16.0.into()));
    ctx.set_line_dash_offset(-time / 6.0);
    for &(a, b) in lanes {
        ctx.begin_path();
        ctx.move_to(a.0, a.1);
        ctx.line_to(b.0, b.1);
        ctx.set_stroke_style_str("#ffffff");
        ctx.set_line_width(3.0);
        ctx.stroke();
    }
    let _ = ctx.set_line_dash(&js_sys::Array::new());
    ctx.set_line_dash_offset(0.0);
    ctx.set_line_cap("butt");
    // a splash where it ends
    for &(_, b) in lanes {
        for k in 0..5 {
            let p = (time / 400.0 + k as f64 / 5.0).fract();
            let a = k as f64 * 1.3;
            circle(ctx, b.0 + a.cos() * (6.0 + p * 18.0), b.1 + a.sin() * 6.0 - p * (1.0 - p) * 40.0, 4.5 - p * 2.5);
            inked(ctx, "#bdeeff", 1.4);
        }
    }
}

/// How far out a spike is, 0..1, `age` ticks after it came up: it shoots
/// out and sinks back.
pub(super) fn spike_height(age: u16) -> f64 {
    let out = (age + 1) as f64 / 3.0;
    let left = (SPIKE_TICKS - age) as f64 / 4.0;
    out.min(left).min(1.0)
}

/// Three ice spikes standing on (x, y), `k` (0..1) of their full height.
pub(super) fn ice_spikes(ctx: &CanvasRenderingContext2d, x: f64, y: f64, k: f64) {
    for (dx, w, h) in [(-13.0, 7.0, 22.0), (13.0, 7.0, 26.0), (0.0, 10.0, 40.0)] {
        let (bx, top) = (x + dx, y - h * k);
        let tip = (bx + dx * 0.25, top);
        poly(ctx, &[(bx - w, y), tip, (bx + w, y)]);
        inked(ctx, "#d8f4ff", 2.2);
        poly(ctx, &[(bx + 1.0, y - 1.5), tip, (bx + w - 1.5, y - 1.5)]);
        ctx.set_fill_style_str("#79c6ee");
        ctx.fill();
    }
}

/// The block of ice around a frozen hero, whose feet are at (x, y).
pub(super) fn ice_block(ctx: &CanvasRenderingContext2d, x: f64, y: f64) {
    rrect(ctx, x - 22.0, y - 52.0, 44.0, 57.0, 9.0);
    ctx.set_fill_style_str("rgba(150,215,255,0.42)");
    ctx.fill();
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(LW);
    ctx.stroke();
    ctx.begin_path();
    ctx.move_to(x - 15.0, y - 30.0);
    ctx.line_to(x - 15.0, y - 44.0);
    ctx.line_to(x - 6.0, y - 45.0);
    ctx.move_to(x + 15.0, y - 4.0);
    ctx.line_to(x + 8.0, y - 3.0);
    ctx.set_stroke_style_str("rgba(255,255,255,0.95)");
    ctx.set_line_width(3.0);
    ctx.stroke();
}

/// A target over the 2×2 cells from (ax, ay), where the boss will land.
pub(super) fn land_mark(ctx: &CanvasRenderingContext2d, (ax, ay): (i32, i32), pulse: f64) {
    let (x, y) = pos(ax as f64 + 1.0, ay as f64 + 1.0);
    oval(ctx, x, y, T * 0.95, T * 0.8, 0.0);
    ctx.set_fill_style_str(&format!("rgba(226,62,40,{:.3})", 0.12 + 0.16 * pulse));
    ctx.fill();
    ctx.set_stroke_style_str(RED_D);
    ctx.set_line_width(3.0);
    let _ = ctx.set_line_dash(&js_sys::Array::of2(&8.0.into(), &6.0.into()));
    ctx.stroke();
    let _ = ctx.set_line_dash(&js_sys::Array::new());
    ink_text(ctx, "!", (x, y + 1.0), 30.0, 800, RED_D, "center");
}

/// Boss mode: the boss's health bar, or how many monsters are left, in the
/// strip above the board.
pub(super) fn draw_boss_status(ctx: &CanvasRenderingContext2d, v: &View) {
    let st = v.st;
    if st.waves().is_none() {
        return;
    }
    let cx = GAME_W as f64 / 2.0;
    let cy = HUD + MARGIN / 2.0;
    if let Some(b) = st.monsters.iter().find(|m| m.big()) {
        let look = monsters::boss_of(st.theme);
        let (w, h) = (470.0, 24.0);
        let (x, y) = (cx - w / 2.0, cy - h / 2.0);
        card(ctx, (x, y, w, h), h / 2.0, PAPER, 2.0);
        circle(ctx, x + 18.0, cy, 15.0);
        inked(ctx, RED, 2.0);
        ctx.save();
        circle(ctx, x + 18.0, cy, 14.0);
        ctx.clip();
        if !beasts::icon(ctx, look, b.angry(), (x + 18.0, cy), 28.0) {
            monsters::icon(ctx, Kind::Boss, look, x + 18.0, cy + 3.0, 34.0, v.time);
        }
        ctx.restore();
        circle(ctx, x + 18.0, cy, 15.0);
        ctx.set_stroke_style_str(INK);
        ctx.set_line_width(2.0);
        ctx.stroke();
        ink_text(ctx, look.name, (x + 40.0, cy + 0.5), 11.0, 800, INK, "left");
        let (bx, bw) = (x + 160.0, w - 172.0);
        rrect(ctx, bx, cy - 6.0, bw, 12.0, 6.0);
        ctx.set_fill_style_str(LINE);
        ctx.fill();
        let frac = b.hp as f64 / b.max_hp.max(1) as f64;
        if frac > 0.0 {
            rrect(ctx, bx, cy - 6.0, (bw * frac).max(12.0), 12.0, 6.0);
            let flash = b.hurt > 0 && (b.hurt / 4).is_multiple_of(2);
            ctx.set_fill_style_str(if flash { "#ffffff" } else if b.angry() { RED_D } else { "#e0453a" });
            ctx.fill();
        }
        rrect(ctx, bx, cy - 6.0, bw, 12.0, 6.0);
        ctx.set_stroke_style_str(INK);
        ctx.set_line_width(2.0);
        ctx.stroke();
    } else if st.waves().is_some_and(|w| w.wave_in > 0) {
        pill(ctx, cx, cy, "Boss sắp tới!", 12.0, None, RED);
    } else if st.waves().is_some_and(|w| w.wave == 1) {
        let left = st.monsters.iter().filter(|m| m.alive()).count();
        pill(ctx, cx, cy, &format!("Đợt 1 · còn {left} quái"), 12.0, None, AMBER);
    }
}

