//! Heroes digging under the ground (`bb_sim`'s `burrow`). Seen from above, one
//! is a heap of earth that runs along the floor, over whatever it passes
//! under. To itself, and to whoever is in the tunnels, it shows on its own
//! layer, in the hole it digs, with a mark on the ground where it would come up.

use super::*;
use crate::monsters::{Soil, dirt_ring, mound};
use bb_sim::BURROW_TICKS;

/// How long a hero takes to sink into the ground or to come out of it, and how
/// long the tunnel behind one stays open.
pub(super) const DIVE_MS: f64 = 240.0;
pub(super) const TRAIL_MS: f64 = 700.0;
/// How far a hero walks, in cells, between two points of its trail.
pub(super) const TRAIL_STEP: f64 = 0.12;
/// How deep a hero sinks until nothing of it shows, in px.
const DEEP: f64 = 66.0;
/// How high it jumps to go in, in px.
const LEAP: f64 = 20.0;
/// Half the width of a hero's heap, and how much smaller than the mole's the
/// earth it throws up is.
const HEAP: f64 = 19.0;
const HEAP_RING: f64 = 0.42;
/// How far over the feet of a hero under its heap the name of a teammate goes.
pub(super) const HEAP_ROOM: f64 = 34.0;
/// What covers the world above one that digs: less than over the tunnels, for
/// it has to see where it comes up.
const SHADE: f64 = 0.42;
/// The hole round a digging hero, in px, and its earth.
const HOLE: (f64, f64) = (31.0, 23.0);
const HOLE_EARTH: &str = "#8a6646";
const HOLE_BACK: &str = "#4c3626";

/// The earth of theme `kind`.
fn soil(kind: usize) -> Soil {
    match base(kind) {
        FROST | CHRISTMAS => Soil { heap: ["#eef6ff", "#a9c4e4"], clod: "#ffffff", grass: false },
        WORKSHOP | PLAIN => Soil { heap: ["#a7abb0", "#6f747b"], clod: "#c3c7cb", grass: false },
        LAVA => Soil { heap: ["#6d5450", "#40302f"], clod: "#8a6a60", grass: false },
        LAKE => Soil { heap: ["#b98a55", "#7d5a34"], clod: "#d8ac74", grass: false },
        DESERT => Soil { heap: ["#eac078", "#b98544"], clod: "#f6d998", grass: false },
        _ => monsters::EARTH,
    }
}

/// Whether hero `i` shows as a heap of earth on the ground: it digs, and the
/// viewer is up there.
pub(super) fn heaped(v: &View, i: usize) -> bool {
    let p = &v.st.players[i];
    p.alive && p.burrowing() && !below(v)
}

/// Whether the viewer is told who hero `i` is, wherever it is: the heap of a
/// teammate, not of an enemy.
pub(super) fn known(v: &View, i: usize) -> bool {
    let team = v.me.and_then(|m| v.st.players.get(m)).map(|p| p.team);
    seen(v, v.st.players[i].layer) || (heaped(v, i) && team == Some(v.st.players[i].team))
}

/// Hero `i`, digging, from above: sinking into the ground, then its heap.
pub(super) fn draw_heap(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize) {
    if let Some(k) = fx.dive(i, true, v.time) {
        return draw_through(ctx, v, fx, i, 1.0 - k);
    }
    let (gx, gy) = player_grid(v, i);
    let (x, y) = feet(gx, gy);
    let earth = soil(theme_kind(v.st.theme));
    // what it threw up behind it falls flat again
    for &(tx, ty, k) in &fx.trail(i, v.time) {
        let (tx, ty) = feet(tx, ty);
        let r = (1.0 - k) * HEAP * 0.6;
        oval(ctx, tx, ty + 3.0, r, r * 0.5, 0.0);
        ctx.set_fill_style_str(earth.heap[1]);
        ctx.fill();
    }
    mound(ctx, &earth, x, y + 7.0, HEAP, v.time / 1000.0, v.st.players[i].moving);
}

/// Hero `i` part way through the ground, `out` (0..1) of it above, earth thrown
/// up round it.
pub(super) fn draw_through(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize, out: f64) {
    let (gx, gy) = player_grid(v, i);
    let (x, y) = feet(gx, gy);
    ctx.save();
    ctx.begin_path();
    ctx.rect(x - T, y - 2.5 * T, 2.0 * T, 2.5 * T + 2.0);
    ctx.clip();
    let _ = ctx.translate(0.0, (1.0 - out) * DEEP);
    draw_player(ctx, v, fx, i);
    ctx.restore();
    dirt_ring(ctx, &soil(theme_kind(v.st.theme)), x, y + 4.0, v.time / 1000.0, 1.0 - out, HEAP_RING);
}

/// Hero `i` seen from down there, jumping into the hole it opens.
pub(super) fn draw_leap(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize, k: f64) {
    ctx.save();
    let _ = ctx.translate(0.0, -(k * PI).sin() * LEAP);
    draw_player(ctx, v, fx, i);
    ctx.restore();
}

/// How dark the world above is to the viewer, in the tunnels or digging.
pub(super) fn shade(v: &View, fx: &Fx) -> f64 {
    let Some(i) = v.me.filter(|&i| v.st.players[i].burrowing()) else { return TUNNEL_SHADE };
    SHADE * fx.dive(i, true, v.time).unwrap_or(1.0)
}

/// The holes heroes dig, seen from down there: each round its hero and a way
/// back behind it, falling in. One outline round them all.
pub(super) fn draw_burrows(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx) {
    let mut holes: Vec<(f64, f64, f64)> = Vec::new();
    for (i, p) in v.st.players.iter().enumerate().filter(|(_, p)| p.alive && p.burrowing()) {
        holes.extend(fx.trail(i, v.time).iter().map(|&(gx, gy, k)| (gx, gy, (1.0 - k).sqrt() * 0.86)));
        let (gx, gy) = player_grid(v, i);
        // it opens as the hero falls in, and closes as the time runs out
        let k = fx.dive(i, true, v.time).unwrap_or(1.0) * (p.dug as f64 / 12.0).min(1.0);
        holes.push((gx, gy, 0.35 + 0.65 * k));
    }
    // the ink round it, the wall at its back, its floor
    for ((wide, high), drop, color) in [((2.6, 2.6), 0.0, INK), ((0.0, 0.0), 0.0, HOLE_BACK), ((-2.0, -5.0), 4.5, HOLE_EARTH)] {
        ctx.begin_path();
        for &(gx, gy, k) in &holes {
            let (x, y) = pos(gx, gy);
            // its wall is as low as it is narrow
            let (high, drop) = (if high < 0.0 { high * k } else { high }, drop * k);
            let (rx, ry) = ((HOLE.0 * k + wide).max(0.0), (HOLE.1 * k + high).max(0.0));
            ctx.move_to(x + rx, y + drop);
            let _ = ctx.ellipse(x, y + drop, rx, ry, 0.0, 0.0, TAU);
        }
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
}

/// Over the viewer's own hero while it digs: the cell it would come up in, and
/// round its hole the time it has left.
pub(super) fn draw_way_up(ctx: &CanvasRenderingContext2d, v: &View) {
    let Some(i) = v.me.filter(|&i| v.st.players[i].alive && v.st.players[i].burrowing()) else { return };
    let left = v.st.players[i].dug as f64 / BURROW_TICKS as f64;
    let hurry = v.st.players[i].dug < TICK_HZ as u16;
    let (gx, gy) = player_grid(v, i);
    let (x, y) = pos(gx, gy);
    for (color, width) in [(INK, 6.0), (if hurry { "#ff5a3c" } else { "#ffd23f" }, 3.0)] {
        ctx.begin_path();
        let _ = ctx.ellipse(x, y, HOLE.0 + 6.0, HOLE.1 + 6.0, 0.0, -FRAC_PI_2, -FRAC_PI_2 + left * TAU);
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(width);
        ctx.stroke();
    }
    if let Some((tx, ty)) = v.st.landing(i, Level::Ground) {
        let (l, t) = pos(tx as f64, ty as f64);
        let (inset, arm) = (3.0 + (v.time / 170.0).sin() * 1.5, 11.0);
        ctx.begin_path();
        for (cx, cy, sx, sy) in [(l, t, 1.0, 1.0), (l + T, t, -1.0, 1.0), (l, t + T, 1.0, -1.0), (l + T, t + T, -1.0, -1.0)] {
            let (cx, cy) = (cx + sx * inset, cy + sy * inset);
            ctx.move_to(cx + sx * arm, cy);
            ctx.line_to(cx, cy);
            ctx.line_to(cx, cy + sy * arm);
        }
        for (color, width) in [(INK, 6.4), ("#7dff6a", 3.4)] {
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(width);
            ctx.stroke();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Mode, PlayerSpec, maps, new_game};

    /// From above a digger is a heap, whose name only its team is told; from
    /// down there it is a hero like the rest.
    #[test]
    fn a_heap_tells_its_name_to_its_team_only() {
        let specs: Vec<PlayerSpec> = [0, 0, 1].iter().enumerate().map(|(i, &team)| PlayerSpec { team, hero: i as u8, skin: 0 }).collect();
        let mut st = new_game(maps::first(Mode::Battle), 3, &specs);
        let dig = |st: &mut State, i: usize| (st.players[i].dug, st.players[i].layer) = (100, Level::Under);
        dig(&mut st, 0);
        let sees = |st: &State, me: Option<usize>| {
            let v = View { st, me, names: &[], offsets: &[], time: 0.0, ping: None, hint: None };
            (heaped(&v, 0), known(&v, 0))
        };
        assert_eq!(sees(&st, Some(1)), (true, true), "a teammate");
        assert_eq!(sees(&st, Some(2)), (true, false), "an enemy");
        assert_eq!(sees(&st, None), (true, false), "someone watching");
        assert_eq!(sees(&st, Some(0)), (false, true), "itself");
        dig(&mut st, 2);
        assert_eq!(sees(&st, Some(2)), (false, true), "an enemy down there too");
    }
}
