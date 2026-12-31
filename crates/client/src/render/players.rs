//! Heroes: colours, poses, deaths, ghosts and name labels.

use super::*;

/// The ghost leaves the body from this long after a death, and is all there
/// `GHOST_IN` later. How solid our own ghost is, and the others'.
pub(super) const GHOST_AT: f64 = 250.0;
pub(super) const GHOST_IN: f64 = 700.0;
pub(super) const GHOST_MINE: f64 = 0.68;
pub(super) const GHOST_OTHERS: f64 = 0.46;
pub(super) fn is_team_game(st: &State) -> bool {
    st.players.iter().enumerate().any(|(i, p)| st.players[..i].iter().any(|q| q.team == p.team))
}

pub(super) fn player_color(st: &State, i: usize, teams: bool) -> &'static str {
    if teams { TEAM_COLORS[st.players[i].team as usize % 4] } else { PLAYER_COLORS[i % 8] }
}

pub(super) fn player_grid(v: &View, i: usize) -> (f64, f64) {
    let p = &v.st.players[i];
    let o = v.offsets.get(i).copied().unwrap_or((0.0, 0.0));
    (units_to_tiles(p.x) + o.0, units_to_tiles(p.y) + o.1)
}

/// The shield around a hero: a turning dashed ring of light with two
/// sparkles, unlike the soap bubble of a trapped one.
pub(super) fn shield_ring(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, time: f64) {
    let r = r + (time / 180.0).sin() * 1.5;
    ctx.save();
    ctx.set_shadow_color("#7fe3ff");
    ctx.set_shadow_blur(8.0);
    oval(ctx, x, y, r, r * 1.05, 0.0);
    ctx.set_stroke_style_str("rgba(43,181,232,0.9)");
    ctx.set_line_width(2.6);
    let dash = js_sys::Array::of2(&10.0.into(), &6.0.into());
    let _ = ctx.set_line_dash(&dash);
    ctx.set_line_dash_offset(-time / 30.0);
    ctx.stroke();
    let _ = ctx.set_line_dash(&js_sys::Array::new());
    ctx.restore();
    for k in 0..2 {
        let a = time / 400.0 + k as f64 * PI;
        star(ctx, x + a.cos() * r, y + a.sin() * r * 1.05, 3.6, 4, PAPER, 1.0);
    }
}

/// A soap bubble around a trapped hero.
pub(super) fn bubble(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, t: f64) {
    let wob = (t / 160.0).sin() * 0.04;
    let (rx, ry) = (r * (1.0 + wob), r * (1.0 - wob));
    oval(ctx, x, y, rx, ry, 0.0);
    ctx.set_fill_style_str("rgba(200,224,250,0.40)");
    ctx.fill();
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(LW);
    ctx.stroke();
    ctx.begin_path();
    let _ = ctx.ellipse(x, y, rx * 0.74, ry * 0.74, 0.0, PI * 1.08, PI * 1.4);
    ctx.set_stroke_style_str("rgba(255,255,255,0.95)");
    ctx.set_line_width(3.0);
    ctx.stroke();
    blob(ctx, "rgba(255,255,255,0.95)", x + r * 0.45, y + r * 0.3, 2.0, 2.0);
}

/// A line on screen, from its first point to its last.
pub(super) type Span = ((f64, f64), (f64, f64));

/// A countdown on the home cell of each player about to come back.
pub(super) fn draw_homecomings(ctx: &CanvasRenderingContext2d, v: &View) {
    for (i, p) in v.st.players.iter().enumerate() {
        if p.alive || p.respawn == 0 {
            continue;
        }
        let (x, y) = pos(p.home.0 as f64 + 0.5, p.home.1 as f64 + 0.5);
        let k = p.respawn as f64 / bb_sim::RESPAWN_TICKS as f64;
        circle(ctx, x, y, 17.0);
        ctx.set_fill_style_str("rgba(255,253,248,0.75)");
        ctx.fill();
        ctx.begin_path();
        let _ = ctx.arc(x, y, 17.0, -FRAC_PI_2, -FRAC_PI_2 + (1.0 - k) * TAU);
        ctx.set_stroke_style_str(player_color(v.st, i, false));
        ctx.set_line_width(4.0);
        ctx.stroke();
        circle(ctx, x, y, 17.0);
        ctx.set_stroke_style_str(INK);
        ctx.set_line_width(1.5);
        ctx.stroke();
        ink_text(ctx, &p.respawn.div_ceil(TICK_HZ as u16).to_string(), (x, y + 1.0), 15.0, 800, INK, "center");
    }
}

/// The free player facing `d` nearest to cell `at`, if one is within a cell
/// of it: who just kicked or threw a bomb from there.
pub(super) fn nearest_facing(st: &State, at: (i32, i32), d: Dir) -> Option<usize> {
    let (ax, ay) = (at.0 * TILE + TILE / 2, at.1 * TILE + TILE / 2);
    st.players
        .iter()
        .enumerate()
        .filter(|(_, p)| p.alive && p.trapped == 0 && p.facing == d)
        .map(|(i, p)| (i, (p.x - ax).abs().max((p.y - ay).abs())))
        .filter(|&(_, far)| far <= TILE + TILE / 2)
        .min_by_key(|&(_, far)| far)
        .map(|(i, _)| i)
}

pub(super) fn player_pose(v: &View, fx: &Fx, i: usize) -> Pose {
    let st = v.st;
    let p = &st.players[i];
    let won = matches!(st.phase, Phase::Over { winner: Some(w), .. } if w == p.team);
    // a draw is not a loss; a boss round ends without a winner when it is lost
    let lost = matches!(st.phase, Phase::Over { winner, .. }
        if winner.is_some_and(|w| w != p.team) || (winner.is_none() && st.mode.rules().co_op()));
    let placing = fx.placed.get(i).is_some_and(|&t| v.time - t < PLACE_MS);
    let kicking = fx.kicked.get(i).is_some_and(|&t| v.time - t < KICK_MS);
    let throwing = fx.thrown.get(i).is_some_and(|&t| v.time - t < THROW_MS);
    let mut pose = Pose {
        back: p.facing == Dir::Up,
        side: matches!(p.facing, Dir::Left | Dir::Right),
        flip: p.facing == Dir::Right,
        time: v.time,
        ..Pose::default()
    };
    if p.trapped > 0 {
        pose.back = false;
        pose.side = false;
        pose.arms = Arms::Up;
        pose.eyes = Eyes::Wide;
        pose.lift = 12.0 + (v.time / 280.0).sin() * 3.0;
        pose.tilt = (v.time / 330.0).sin() * 0.12;
    } else if p.frozen > 0 {
        // stiff: not even the idle motion
        pose.time = 0.0;
        pose.eyes = Eyes::Wide;
        pose.moment = Moment::Frozen;
    } else if won {
        pose.back = false;
        pose.side = false;
        pose.arms = Arms::Up;
        pose.eyes = Eyes::Happy;
        pose.lift = (v.time / 170.0).sin().abs() * 8.0;
    } else if lost {
        pose.back = false;
        pose.side = false;
        pose.moment = Moment::Sad;
    } else if kicking {
        pose.moment = Moment::Kick;
    } else if throwing {
        pose.back = false;
        pose.side = false;
        pose.moment = Moment::Throw;
    } else if placing && !p.moving {
        pose.arms = Arms::Forward;
    } else if p.moving {
        pose.walk = Some((p.walk % 28) as f64 / 28.0);
    }
    if p.trapped == 0 && fx.mun(i).is_some() {
        // it jumps for joy by itself
        pose.lift = 0.0;
    }
    pose
}

/// Hero `i` itself with its feet at (x, y): Mun as it moves, the others in `pose`.
fn draw_body(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize, (x, y): (f64, f64), pose: &Pose) {
    match fx.mun(i) {
        Some(m) => m.draw(ctx, x, y - pose.lift, T),
        None => heroes::draw_hero(ctx, v.st.players[i].hero as usize, x, y, 1.0, pose),
    }
}

/// The lake mirrors the players walking by: one standing just above a hole
/// shows in it upside down from its feet, faint. Clipped to the few holes
/// below each player, not to the whole lake.
pub(super) fn mirror_players(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx) {
    let st = v.st;
    let hole = |x: i32, y: i32| (0..W).contains(&x) && (0..H).contains(&y) && st.tiles[(y * W + x) as usize] == Tile::Wall;
    for (i, p) in st.players.iter().enumerate() {
        if !p.alive || p.layer != Level::Ground {
            continue;
        }
        let (gx, gy) = player_grid(v, i);
        let (tx, ty) = (gx.floor() as i32, gy.floor() as i32);
        let below: Vec<(i32, i32)> = (ty + 1..=ty + 2).flat_map(|y| (tx - 1..=tx + 1).map(move |x| (x, y))).filter(|&(x, y)| hole(x, y)).collect();
        if below.is_empty() {
            continue;
        }
        let (x, y) = feet(gx, gy);
        ctx.save();
        ctx.begin_path();
        for (hx, hy) in below {
            // under the raft's last pole, not over it
            let top = if hole(hx, hy - 1) { 0.0 } else { 7.0 };
            ctx.rect(OX + hx as f64 * T, OY + hy as f64 * T + top, T, T - top);
        }
        ctx.clip();
        let _ = ctx.translate(x, y);
        let _ = ctx.scale(1.0, -1.0);
        let _ = ctx.translate(-x, -y);
        ctx.set_global_alpha(0.5);
        draw_body(ctx, v, fx, i, (x, y), &player_pose(v, fx, i));
        ctx.restore();
    }
}

/// A jump: a ring of stars where it began and where it ended, and between them
/// a streak that fades from the start on. `t` runs from 0 to 1.
pub(super) fn draw_blink(ctx: &CanvasRenderingContext2d, from: (f64, f64), to: (f64, f64), t: f64) {
    let ((ax, ay), (bx, by)) = (feet(from.0, from.1), feet(to.0, to.1));
    let left = (1.0 - t).clamp(0.0, 1.0);
    ctx.set_global_alpha(left);
    for k in 0..7 {
        let f = k as f64 / 6.0;
        let r = 9.0 * (left * 1.4 - (1.0 - f) * 0.6).clamp(0.0, 1.0);
        if r > 0.5 {
            blob(ctx, if k % 2 == 0 { "#ffc0ea" } else { "#ff4fb0" }, ax + (bx - ax) * f, ay + (by - ay) * f - 20.0, r, r);
        }
    }
    for ((x, y), out) in [((ax, ay), 26.0), ((bx, by), 34.0)] {
        for k in 0..8 {
            let a = k as f64 / 8.0 * TAU + t * 1.5;
            let r = 8.0 + t * out;
            star(ctx, x + a.cos() * r, y - 20.0 + a.sin() * r * 0.8, 5.0 * left + 1.0, 4, if k % 2 == 0 { "#ff8fd0" } else { PAPER }, 1.0);
        }
    }
    ctx.set_global_alpha(1.0);
}

/// Whether a skull's curse is to be seen over the player's head.
pub(super) fn cursed(p: &Player) -> bool {
    p.alive && p.trapped == 0 && p.slow.max(p.dizzy) > 0
}

/// Over the head of a player under a curse: the skull, nodding, and the way
/// its keys go: a snail's two dots for slow, two arrows for turned round.
pub(super) fn draw_curse(ctx: &CanvasRenderingContext2d, p: &Player, x: f64, y: f64, time: f64) {
    let left = p.slow.max(p.dizzy);
    // it blinks when nearly over
    if left < TICK_HZ as u16 && (left / 6) % 2 == 1 {
        return;
    }
    let y = y + (time / 160.0).sin() * 2.0;
    let side = 22.0;
    if !item_icon(ctx, Item::Skull, x, y, side) {
        item_glyph(ctx, Item::Skull, x, y, side / 2.7);
    }
    let sway = (time / 120.0).sin() * 1.5;
    for d in [-1.0, 1.0] {
        let ax = x + d * (17.0 + sway);
        if p.dizzy > 0 {
            // arrows that point back at each other
            poly(ctx, &[(ax + d * 4.0, y - 5.0), (ax - d * 4.0, y), (ax + d * 4.0, y + 5.0)]);
            inked(ctx, "#ff5db1", 1.3);
        } else {
            // two bars sinking
            for k in 0..2 {
                let ky = y - 3.0 + k as f64 * 6.0;
                poly(ctx, &[(ax - 5.0, ky - 2.5), (ax + 5.0, ky - 2.5), (ax, ky + 2.5)]);
                inked(ctx, "#6fb7ff", 1.2);
            }
        }
    }
}

pub(super) fn draw_player(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize) {
    let st = v.st;
    let p = &st.players[i];
    let (gx, gy) = player_grid(v, i);
    let (x, y) = feet(gx, gy);
    let y = y - flight(p);
    let mut pose = player_pose(v, fx, i);
    if p.invuln > 0 && (st.tick / 4).is_multiple_of(2) {
        ctx.set_global_alpha(0.45);
    }
    let ride = p.mount.map(|m| m.kind);
    // on a plane only its face shows, in a bubble over the plane: who flies it
    let pilot_at = (x, y - PILOT_Y);
    if let Some(m) = p.mount.filter(|m| m.kind == MountKind::Plane) {
        pose.lift = 0.0;
        ridden_plane(ctx, p, m, x, y, v.time);
        let pastel = if is_team_game(st) { TEAM_PASTELS[p.team as usize % 4] } else { PLAYER_PASTELS[i % 8] };
        pilot(ctx, p.hero as usize, pastel, pilot_at);
        if m.hits < m.kind.spec().hits {
            smoke(ctx, x, y, heading(p.facing), m, v.time);
        }
    } else {
        // on its back: behind it, but when it shows its back; Mun's reaches further out
        let behind = if fx.mun(i).is_some() && pose.side { if pose.flip { -11.0 } else { 11.0 } } else { 0.0 };
        if ride == Some(MountKind::Jetpack) && !pose.back {
            jetpack(ctx, x + behind, y - pose.lift, &pose, p.fuel(), v.time);
        }
        draw_body(ctx, v, fx, i, (x, y), &pose);
        if ride == Some(MountKind::Jetpack) && pose.back {
            jetpack(ctx, x, y - pose.lift, &pose, p.fuel(), v.time);
        }
    }
    ctx.set_global_alpha(1.0);
    if p.frozen > 0 {
        // it rattles when about to break
        let shake = if p.frozen < 24 { (v.time / 25.0).sin() * 1.8 } else { 0.0 };
        ice_block(ctx, x + shake, y);
    }
    if p.shield > 0 && p.trapped == 0 {
        // round the hero, or round the bubble of one flying a plane
        let ((sx, sy), r) = if ride == Some(MountKind::Plane) { (pilot_at, PILOT_R + 7.0) } else { ((x, y - pose.lift - 22.0), 27.0) };
        shield_ring(ctx, sx, sy, r, v.time);
        if p.shield > 1 {
            shield_ring(ctx, sx, sy, r + 7.0, -v.time);
        }
    }
    if cursed(p) {
        // under the name when there is no room above the head
        let above = y - pose.lift - head_room(p) + 4.0;
        draw_curse(ctx, p, x, if above >= HUD + 14.0 { above } else { y + 40.0 }, v.time);
    }

    if p.trapped > 0 {
        let (bx, by, r) = (x, y - pose.lift - 24.0, 28.0);
        bubble(ctx, bx, by, r, v.time);
        let frac = p.trapped as f64 / TRAP_TICKS as f64;
        ctx.set_stroke_style_str(if frac < 0.3 { RED_D } else { "rgba(42,37,33,0.7)" });
        ctx.set_line_width(2.5);
        ctx.set_line_cap("round");
        ctx.begin_path();
        let start = -FRAC_PI_2;
        let _ = ctx.arc(bx, by, r + 5.0, start, start + frac * TAU);
        ctx.stroke();
        ctx.set_line_cap("butt");
    }
}

/// How high a hero on a mount of `kind` is drawn, in px: over the walls.
pub(super) fn lift(kind: MountKind) -> f64 {
    match kind {
        MountKind::Jetpack => 24.0,
        MountKind::Plane => 30.0,
    }
}

/// How high hero `p` is drawn over its feet's cell.
pub(super) fn flight(p: &Player) -> f64 {
    p.mount.map_or(0.0, |m| lift(m.kind))
}

/// Where a hero facing `d` points, as an angle from +x.
pub(super) fn heading(d: Dir) -> f64 {
    match d {
        Dir::Right => 0.0,
        Dir::Down => FRAC_PI_2,
        Dir::Left => PI,
        Dir::Up => -FRAC_PI_2,
    }
}

/// Length of a ridden plane, in px.
pub(super) const RIDE_PLANE: f64 = 1.5 * T;

/// Radius of the bubble with the face of a plane's rider, and how far its
/// middle is over the plane's.
const PILOT_R: f64 = 15.0;
const PILOT_Y: f64 = 6.0;

/// How far over the feet of hero `p` its name goes: less over a plane, where
/// only its face shows.
pub(super) fn head_room(p: &Player) -> f64 {
    if p.mount.is_some_and(|m| m.kind == MountKind::Plane) { 30.0 + PILOT_Y + PILOT_R } else { 70.0 }
}

/// The face of `hero` in a round bubble centred on (x, y), tinted `pastel`
/// like its portrait on the HUD, sitting on the plane it flies.
fn pilot(ctx: &CanvasRenderingContext2d, hero: usize, pastel: &str, (x, y): (f64, f64)) {
    let r = PILOT_R;
    oval(ctx, x + 1.5, y + r * 0.75, r * 0.95, r * 0.4, 0.0);
    ctx.set_fill_style_str("rgba(0,0,0,0.22)");
    ctx.fill();
    circle(ctx, x, y, r);
    ctx.set_fill_style_str(pastel);
    ctx.fill();
    ctx.save();
    ctx.clip();
    heroes::portrait(ctx, hero, x, y + 1.0, r * 2.3);
    ctx.restore();
    oval(ctx, x - r * 0.42, y - r * 0.5, r * 0.34, r * 0.18, -0.6);
    ctx.set_fill_style_str("rgba(255,255,255,0.6)");
    ctx.fill();
    circle(ctx, x, y, r);
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(2.0);
    ctx.stroke();
}

/// Which of the raid planes hero `p` rides.
pub(super) fn plane_of(p: &Player) -> usize {
    p.hero as usize % PLANES.len()
}

/// The plane under a hero whose feet are at (x, y), its nose where the hero
/// faces, sputtering as the tank runs dry.
fn ridden_plane(ctx: &CanvasRenderingContext2d, p: &Player, m: Mount, x: f64, y: f64, time: f64) {
    let dry = m.fuel < 3 * TICK_HZ as u16 && (time / 90.0) as i64 % 3 == 0;
    let alpha = ctx.global_alpha();
    if dry {
        ctx.set_global_alpha(alpha * 0.5);
    }
    planes::draw_ridden(ctx, plane_of(p), (x, y), heading(p.facing), RIDE_PLANE, false, time);
    ctx.set_global_alpha(alpha);
}

/// Smoke from a plane that has been hit, its nose toward `angle`: puffs that
/// leave its tail and rise, growing and fading, over its rider.
fn smoke(ctx: &CanvasRenderingContext2d, x: f64, y: f64, angle: f64, m: Mount, time: f64) {
    let alpha = ctx.global_alpha();
    let (bx, by) = (-angle.cos(), -angle.sin());
    // thicker as it is about to go down for good
    let dark = if m.hits == 0 { "#2e2e33" } else { "#55555c" };
    ctx.set_fill_style_str(dark);
    for k in 0..4 {
        let f = (time / 520.0 + k as f64 / 4.0).fract();
        let d = RIDE_PLANE * 0.4 + f * 16.0;
        circle(ctx, x + bx * d, y + by * d - 10.0 - f * 30.0, 4.0 + f * 7.0);
        ctx.set_global_alpha(alpha * 0.7 * (1.0 - f));
        ctx.fill();
    }
    ctx.set_global_alpha(alpha);
}

/// The side of the jetpack's cell as it is drawn, in px: from wing tip to wing tip.
const PACK: f64 = 64.0;
/// How far over the feet of a hero its nozzles are.
const PACK_Y: f64 = 9.0;

/// A jetpack on the back of a hero whose feet are at (x, y): a square machine whose
/// wings reach out past its shoulders, a flame under each nozzle, sputtering as the
/// tank runs dry (`wings` ticks left).
fn jetpack(ctx: &CanvasRenderingContext2d, x: f64, y: f64, pose: &Pose, wings: u16, time: f64) {
    let dry = wings < 3 * TICK_HZ as u16 && (time / 90.0) as i64 % 3 == 0;
    ctx.save();
    // seen from the side its back is away from where it looks
    let _ = ctx.translate(x + if !pose.side { 0.0 } else if pose.flip { -14.0 } else { 14.0 }, y - PACK_Y);
    if pose.side && pose.flip {
        let _ = ctx.scale(-1.0, 1.0);
    }
    let nozzles: &[f64] = if pose.side { &[-4.6] } else { &[-8.4, 8.4] };
    if !dry {
        for (n, &nx) in nozzles.iter().enumerate() {
            let f = 12.0 + (time / 40.0 + n as f64 * 1.3).sin().abs() * 6.0;
            let drop = |w: f64, len: f64| {
                ctx.begin_path();
                ctx.move_to(nx - w, -3.0);
                ctx.bezier_curve_to(nx - w * 1.5, len * 0.5, nx - w * 0.4, len * 0.7, nx, len);
                ctx.bezier_curve_to(nx + w * 0.4, len * 0.7, nx + w * 1.5, len * 0.5, nx + w, -3.0);
                ctx.close_path();
            };
            drop(3.9, f);
            inked(ctx, "#ff8a1f", 1.4);
            drop(2.1, f * 0.62);
            ctx.set_fill_style_str("#fff3a0");
            ctx.fill();
        }
    }
    if sprites::loaded(Sheet::Jetpack) {
        sprites::draw(ctx, Sheet::Jetpack, pose.side as usize, false, (-PACK / 2.0, 1.0 - PACK, PACK, PACK));
    } else {
        let (left, right) = if pose.side { (-12.0, 4.0) } else { (-16.0, 16.0) };
        poly(ctx, &[(right - 2.0, -26.0), (right + 17.0, -36.0), (right + 14.0, -24.0), (right - 2.0, -14.0)]);
        inked(ctx, "#e8413a", 1.4);
        if !pose.side {
            poly(ctx, &[(left + 2.0, -26.0), (left - 17.0, -36.0), (left - 14.0, -24.0), (left + 2.0, -14.0)]);
            inked(ctx, "#e8413a", 1.4);
        }
        rrect(ctx, left, -34.0, right - left, 32.0, 4.0);
        inked(ctx, "#eef3fa", 1.8);
        rrect(ctx, (left + right) / 2.0 - 5.0, -24.0, 10.0, 10.0, 2.0);
        inked(ctx, "#35d6f2", 1.4);
    }
    ctx.restore();
}

pub(super) fn draw_death(ctx: &CanvasRenderingContext2d, fx: &Fx, d: &Death, now: f64) {
    let t = now - d.start;
    let (x, y) = feet(d.gx, d.gy);
    let fade = ((DEATH_MS - t) / (DEATH_MS - 1150.0)).clamp(0.0, 1.0);
    if let Some(m) = fx.mun(d.player) {
        ctx.set_global_alpha(fade);
        m.draw(ctx, x, y, T);
        if t < 650.0 {
            m.dizzy(ctx, x, y, T, now);
        }
        ctx.set_global_alpha(1.0);
        return;
    }
    let pose = Pose { eyes: Eyes::Dizzy, blink: false, time: now, ..Pose::default() };
    if t < 650.0 {
        heroes::draw_hero(ctx, d.hero, x, y, 1.0, &Pose { tilt: (t / 90.0).sin() * 0.18, ..pose });
    } else {
        ctx.set_global_alpha(fade);
        heroes::draw_hero(ctx, d.hero, x, y, 1.0, &Pose { squash: 0.32, eyes: Eyes::Shut, ..pose });
        ctx.set_global_alpha(1.0);
    }
}

/// How far player `i`'s ghost has come out of its body (0..1).
pub(super) fn ghost_out(v: &View, fx: &Fx, i: usize) -> f64 {
    fx.deaths.iter().find(|d| d.player == i).map_or(1.0, |d| ((v.time - d.start - GHOST_AT) / GHOST_IN).clamp(0.0, 1.0))
}

/// The dead, flying over everything on the board: faint, our own less so.
pub(super) fn draw_ghosts(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx) {
    let mut dead: Vec<usize> = (0..v.st.players.len()).filter(|&i| !v.st.players[i].alive && seen(v, v.st.players[i].layer)).collect();
    dead.sort_by_key(|&i| (v.me == Some(i), v.st.players[i].y));
    for i in dead {
        let p = &v.st.players[i];
        let (gx, gy) = player_grid(v, i);
        let (x, y) = feet(gx, gy);
        let y = y - height(p.layer);
        let pose = Pose {
            back: p.facing == Dir::Up,
            side: matches!(p.facing, Dir::Left | Dir::Right),
            flip: p.facing == Dir::Right,
            walk: p.moving.then_some(0.0),
            time: v.time,
            ..Pose::default()
        };
        let solid = if v.me == Some(i) { GHOST_MINE } else { GHOST_OTHERS };
        heroes::draw_ghost(ctx, p.hero as usize, x, y, &pose, solid * ghost_out(v, fx, i));
    }
}

// ---------------------------------------------------------------- labels

pub(super) const LABEL_SIZE: f64 = 10.0;

/// Name pills above the heroes, last so nothing covers them. Pills that
/// would overlap move a row up or down, the ghosts' out of the way of the
/// living's; our own goes on top.
pub(super) fn draw_labels(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, teams: bool) {
    let st = v.st;
    let h = LABEL_SIZE + 9.0;
    let step = h + 3.0;
    let mut order: Vec<usize> = (0..st.players.len()).filter(|&i| known(v, i)).collect();
    // heroes further forward keep their place, the ones behind them move
    order.sort_by(|&a, &b| {
        let (pa, pb) = (&st.players[a], &st.players[b]);
        pb.alive.cmp(&pa.alive).then(pb.y.cmp(&pa.y))
    });
    let mut placed: Vec<(f64, f64, f64, usize)> = Vec::new();
    for i in order {
        let p = &st.players[i];
        let (gx, gy) = player_grid(v, i);
        let (cx, fy) = feet(gx, gy);
        let fy = fy - height(p.layer) - flight(p);
        let lift = if !p.alive { -10.0 } else if p.trapped > 0 || cursed(p) { -26.0 } else { 0.0 };
        // under the hero when there is no room above it
        let above = fy - if buried(p) { FIN_ROOM } else { head_room(p) } + lift;
        let base = if above >= HUD + 14.0 { above } else { fy + if buried(p) { 30.0 } else { 16.0 } };
        let name = v.names.get(i).map(String::as_str).unwrap_or("?");
        let half = pill_width(ctx, name, LABEL_SIZE, true) / 2.0;
        let free = |y: f64| !placed.iter().any(|&(x, w, py, _)| (cx - x).abs() < half + w && (y - py).abs() < h + 2.0);
        // try the usual spot, then one row up, one down, two up, …
        let y = (0..12u32)
            .map(|k| {
                let sign = if k % 2 == 1 { -1.0 } else { 1.0 };
                base + sign * step * k.div_ceil(2) as f64
            })
            .find(|&y| y >= HUD + 14.0 && free(y))
            .unwrap_or(base);
        placed.push((cx, half, y, i));
    }
    placed.sort_by_key(|p| v.me == Some(p.3));
    for (cx, _, y, i) in placed {
        if !st.players[i].alive {
            ctx.set_global_alpha(ghost_out(v, fx, i) * if v.me == Some(i) { 0.8 } else { 0.5 });
        }
        draw_label(ctx, v, i, teams, cx, y);
        ctx.set_global_alpha(1.0);
    }
}

pub(super) fn draw_label(ctx: &CanvasRenderingContext2d, v: &View, i: usize, teams: bool, cx: f64, y: f64) {
    let name = v.names.get(i).map(String::as_str).unwrap_or("?");
    let me = v.me == Some(i);
    let top = pill(ctx, cx, y, name, LABEL_SIZE, Some(player_color(v.st, i, teams)), if me { GREEN } else { PAPER });
    if me {
        let tip = top - 3.0 + (v.time / 180.0).sin() * 1.5;
        if tip - 7.0 > HUD {
            poly(ctx, &[(cx - 5.0, tip - 7.0), (cx + 5.0, tip - 7.0), (cx, tip)]);
            ctx.set_fill_style_str(INK);
            ctx.fill();
        }
    }
}

// ---------------------------------------------------------------- HUD

/// `name` in at most `max` letters. A number at its end stays: the bots of a
/// map differ in nothing else.
pub(super) fn short_name(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_string();
    }
    let number = name.rsplit(' ').next().filter(|n| n.len() + 2 <= max && n.bytes().all(|b| b.is_ascii_digit())).unwrap_or("");
    let head: String = name.chars().take(max.saturating_sub(1 + number.len())).collect();
    format!("{}…{number}", head.trim_end())
}

