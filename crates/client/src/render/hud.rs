//! The heads-up display and the cards over the board: countdown, start, end of round.

use super::*;

/// Length of a round in this mode.
pub(super) fn round_ticks(st: &State) -> u32 {
    st.mode.rules().round_ticks()
}

/// A heart for lives in the HUD.
pub(super) fn heart(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, full: bool) {
    ctx.begin_path();
    ctx.move_to(x, y + r);
    ctx.bezier_curve_to(x - r * 1.6, y - r * 0.2, x - r * 0.9, y - r * 1.5, x, y - r * 0.55);
    ctx.bezier_curve_to(x + r * 0.9, y - r * 1.5, x + r * 1.6, y - r * 0.2, x, y + r);
    ctx.close_path();
    inked(ctx, if full { "#e8493a" } else { PAPER }, 1.3);
}

pub(super) fn draw_hud(ctx: &CanvasRenderingContext2d, v: &View, teams: bool) {
    let st = v.st;
    let gw = GAME_W as f64;

    let clock_w = 96.0;
    let n = st.players.len().max(1) as f64;
    let cw = ((gw - 20.0 - clock_w - 10.0) / n).min(180.0);
    for (i, p) in st.players.iter().enumerate() {
        let (x, y, w, h) = (10.0 + i as f64 * cw, 9.0, cw - 8.0, HUD - 22.0);
        let me = v.me == Some(i);
        let pastel = if teams { TEAM_PASTELS[p.team as usize % 4] } else { PLAYER_PASTELS[i % 8] };
        card(ctx, (x, y, w, h), 10.0, if me { KNOW } else { CARD }, 3.0);
        // portrait in a rounded, tinted frame
        let ps = h - 10.0;
        let (px, py) = (x + 5.0, y + 5.0);
        rrect(ctx, px, py, ps, ps, 8.0);
        ctx.set_fill_style_str(pastel);
        ctx.fill();
        ctx.save();
        ctx.clip();
        heroes::portrait(ctx, p.hero as usize, px + ps / 2.0, py + ps / 2.0, ps);
        ctx.restore();
        rrect(ctx, px, py, ps, ps, 8.0);
        ctx.set_stroke_style_str(INK);
        ctx.set_line_width(1.5);
        ctx.stroke();
        if p.trapped > 0 {
            bubble(ctx, px + ps / 2.0, py + ps / 2.0, ps / 2.0 - 1.0, v.time);
        }
        let lives = st.mode.rules().lives();
        if lives > 1 {
            for k in 0..lives {
                let hx = px + ps / 2.0 + (k as f64 - (lives as f64 - 1.0) / 2.0) * 10.0;
                heart(ctx, hx, py + ps - 1.0, 4.2, k < p.lives);
            }
        }
        // name and stats
        let (sx, room) = (px + ps + 7.0, w - ps - 16.0);
        // the range shows the full-range arrows while they last, and blinks between
        // the two when they are nearly over
        let boost = p.boost > 3 * TICK_HZ as u16 || (p.boost / 10) % 2 == 1;
        let stats = [(Item::BombUp, p.bombs), (if boost { Item::RangeMax } else { Item::RangeUp }, p.reach()), (Item::SpeedUp, p.speed + 1), (Item::Needle, p.needles)];
        if room >= 58.0 {
            let has = [
                (Item::Kick, p.kick as u8),
                (Item::Shield, p.shield),
                (Item::Glove, p.glove as u8),
                (Item::Remote, p.remote as u8),
                (Item::Blink, p.blinks),
                (Item::Burrow, p.digs.max(p.burrowing() as u8)),
                // a ride counts the hits it still takes, as shields do
                (p.mount.map_or(Item::Jetpack, |m| m.kind.item()), p.mount.map_or(0, |m| m.hits.max(1))),
            ];
            let has: Vec<(Item, u8)> = has.into_iter().filter(|h| h.1 > 0).collect();
            // closer together when there are too many beside the player's dot
            let gap = ((room - 21.0) / (has.len() as f64 - 1.0).max(1.0)).min(15.0);
            for (k, (item, count)) in has.iter().rev().enumerate() {
                let hx = x + w - 11.0 - k as f64 * gap;
                // a ride, or the ground over a digger, blinks in its last
                // seconds, its tank under it: ticks left, of how many, and when
                // it runs short
                let ride = p.mount.filter(|m| m.kind.item() == *item).map(|m| (m.fuel, m.kind.spec().fuel, 3 * TICK_HZ as u16));
                let tank = ride.or((*item == Item::Burrow && p.burrowing()).then_some((p.dug, bb_sim::BURROW_TICKS, TICK_HZ as u16)));
                if tank.is_some_and(|(left, _, short)| left < short && (left / 10) % 2 == 0) {
                    ctx.set_global_alpha(0.35);
                }
                if !item_icon(ctx, *item, hx, y + 13.0, 16.0) {
                    circle(ctx, hx, y + 13.0, 7.0);
                    inked(ctx, item_fill(*item), 1.3);
                    item_glyph(ctx, *item, hx, y + 13.0, 4.6);
                }
                ctx.set_global_alpha(1.0);
                if let Some((left, all, short)) = tank {
                    let full = 14.0;
                    ctx.set_fill_style_str(INK);
                    ctx.fill_rect(hx - full / 2.0 - 1.0, y + 22.0, full + 2.0, 4.0);
                    ctx.set_fill_style_str(if left < short { RED_D } else { "#ffb020" });
                    ctx.fill_rect(hx - full / 2.0, y + 23.0, full * left.min(all) as f64 / all as f64, 2.0);
                }
                if *count > 1 {
                    ink_text(ctx, &count.to_string(), (hx + 5.0, y + 20.0), 9.0, 800, INK, "center");
                }
            }
            let name = v.names.get(i).map(String::as_str).unwrap_or("?");
            // a long name gets smaller letters (0.6 em wide each), then is cut
            let left = room - 11.0 - has.len() as f64 * gap;
            let size = (left / (name.chars().count() as f64 * 0.6)).clamp(8.5, 11.0);
            let max = (left / (size * 0.6) + 0.01).max(3.0) as usize;
            dot(ctx, sx + 4.0, y + 13.0, 3.5, player_color(st, i, teams));
            // no room for three letters beside a full set of power-ups
            if left >= 15.0 {
                ink_text(ctx, &short_name(name, max), (sx + 11.0, y + 13.5), size, 800, INK, "left");
            }
            let fit = ((room + 4.0) / 29.0).floor().min(4.0) as usize;
            for (k, (item, value)) in stats.iter().take(fit).enumerate() {
                let ix = sx + k as f64 * 29.0;
                item_glyph(ctx, *item, ix + 6.0, y + 33.0, 6.0);
                ink_text(ctx, &value.to_string(), (ix + 15.0, y + 33.5), 11.0, 700, INK, "left");
            }
        } else if room >= 18.0 {
            for (k, (item, value)) in stats.iter().take(2).enumerate() {
                let iy = y + 12.0 + k as f64 * 20.0;
                item_glyph(ctx, *item, sx + 5.0, iy, 6.0);
                ink_text(ctx, &value.to_string(), (sx + 14.0, iy + 0.5), 11.0, 700, INK, "left");
            }
        }
        if !p.alive && p.respawn > 0 {
            rrect(ctx, px, py, ps, ps, 8.0);
            ctx.set_fill_style_str("rgba(242,235,223,0.8)");
            ctx.fill();
            ink_text(ctx, &p.respawn.div_ceil(TICK_HZ as u16).to_string(), (px + ps / 2.0, py + ps / 2.0), 20.0, 800, INK, "center");
        } else if !p.alive {
            rrect(ctx, x, y, w, h, 10.0);
            ctx.set_fill_style_str("rgba(242,235,223,0.72)");
            ctx.fill();
            ctx.set_stroke_style_str(RED_D);
            ctx.set_line_width(3.0);
            ctx.set_line_cap("round");
            ctx.begin_path();
            ctx.move_to(px + 8.0, py + 8.0);
            ctx.line_to(px + ps - 8.0, py + ps - 8.0);
            ctx.move_to(px + ps - 8.0, py + 8.0);
            ctx.line_to(px + 8.0, py + ps - 8.0);
            ctx.stroke();
            ctx.set_line_cap("butt");
        }
    }

    let (kx, ky, kh) = (gw - clock_w - 10.0, 9.0, HUD - 22.0);
    let secs = st.time_left.div_ceil(TICK_HZ);
    let hurry = secs <= 30;
    // no clock runs for one practising alone
    let endless = st.mode.rules().solo();
    card(ctx, (kx, ky, clock_w, kh), 10.0, if hurry { RED } else { PAPER }, 3.0);
    let clock = if endless { "∞".to_string() } else { format!("{}:{:02}", secs / 60, secs % 60) };
    let clock_y = if v.ping.is_some() { ky + 18.0 } else { ky + kh / 2.0 + 1.0 };
    ink_text(ctx, &clock, (kx + clock_w / 2.0, clock_y), if endless { 30.0 } else { 21.0 }, 800, if hurry { RED_D } else { INK }, "center");
    if let Some(ms) = v.ping {
        ink_text(ctx, &format!("{ms:.0} ms"), (kx + clock_w / 2.0, ky + 37.0), 10.0, 600, MUTED, "center");
    }
}

pub(super) fn draw_overlay(ctx: &CanvasRenderingContext2d, v: &View, teams: bool) {
    let st = v.st;
    let (cx, cy) = pos(W as f64 / 2.0, H as f64 / 2.0);
    match st.phase {
        Phase::Countdown(t) => {
            let n = (t as u32).div_ceil(TICK_HZ);
            let pop = 1.0 + (t as f64 % TICK_HZ as f64) / TICK_HZ as f64 * 0.25;
            let r = 44.0 * pop;
            circle(ctx, cx, cy + 5.0, r);
            ctx.set_fill_style_str(INK);
            ctx.fill();
            circle(ctx, cx, cy, r);
            inked(ctx, PAPER, 3.0);
            ink_text(ctx, &n.to_string(), (cx, cy + 2.0), 52.0 * pop, 800, INK, "center");
            if t == COUNTDOWN_TICKS || n == 3 {
                let note = modes::copy(st.mode).intro;
                pill(ctx, cx, cy + r + 30.0, note, 14.0, None, AMBER);
            }
        }
        Phase::Playing if st.time_left > round_ticks(st) - 50 => {
            let (w, h) = (300.0, 76.0);
            card(ctx, (cx - w / 2.0, cy - h / 2.0, w, h), 16.0, GREEN, 4.0);
            ink_text(ctx, "BẮT ĐẦU!", (cx, cy + 2.0), 38.0, 800, INK, "center");
        }
        Phase::Playing if st.waves().is_some_and(|w| w.wave_in > bb_sim::monsters::WAVE_GAP / 3) => {
            let (w, h) = (380.0, 86.0);
            let wob = (v.time / 70.0).sin() * 2.0;
            card(ctx, (cx - w / 2.0, cy - h / 2.0 - 60.0 + wob, w, h), 16.0, RED, 4.0);
            ink_text(ctx, "BOSS ĐANG TỚI!", (cx, cy - 72.0 + wob), 32.0, 800, RED_D, "center");
            ink_text(ctx, "Tránh xa vòng đỏ", (cx, cy - 40.0 + wob), 12.0, 700, INK, "center");
        }
        Phase::Over { winner, .. } => {
            rect(ctx, "rgba(42,37,33,0.28)", 0.0, HUD, GAME_W as f64, GAME_H as f64 - HUD);
            let mine = v.me.map(|m| st.players[m].team);
            let together = st.mode.rules().co_op();
            let copy = modes::copy(st.mode);
            let title = match winner {
                Some(_) if together => copy.win.to_string(),
                None if together && st.time_left == 0 => "HẾT GIỜ!".to_string(),
                None if together => "THUA RỒI…".to_string(),
                None => "HOÀ!".to_string(),
                Some(w) if mine == Some(w) => copy.win.to_string(),
                Some(w) if teams => format!("Đội {} thắng", TEAM_NAMES[w as usize % 4]),
                Some(w) => {
                    let who = st.players.iter().position(|p| p.team == w).and_then(|i| v.names.get(i));
                    format!("{} thắng", who.map(String::as_str).unwrap_or("?"))
                }
            };
            let fill = match winner {
                Some(_) if together => GREEN,
                None if together => RED,
                None => AMBER,
                Some(w) if mine == Some(w) => GREEN,
                _ => PAPER,
            };
            let w = (text_width(ctx, &title, 36.0, 800) + 80.0).max(380.0);
            let h = if v.hint.is_some() { 150.0 } else { 118.0 };
            let (x, y) = (cx - w / 2.0, cy - h / 2.0);
            card(ctx, (x, y, w, h), 16.0, fill, 5.0);
            ink_text(ctx, "KẾT THÚC VÁN", (cx, y + 24.0), 11.0, 700, MUTED, "center");
            ink_text(ctx, &title, (cx, y + 62.0), 36.0, 800, INK, "center");
            if let Some(hint) = v.hint {
                rect(ctx, LINE, x + 20.0, y + 98.0, w - 40.0, 1.5);
                ink_text(ctx, hint, (cx, y + 122.0), 12.0, 600, MUTED, "center");
            }
        }
        _ => {}
    }
}

