//! Heroes digging under the ground (`bb_sim`'s `burrow`). They are gone from the
//! map: all there is to see of one, for itself as for everybody, is a cell of
//! loose earth over the spot it is under.

use super::*;

/// How long a hero takes to sink into the ground or to come out of it.
pub(super) const DIVE_MS: f64 = 240.0;
/// How deep a hero sinks until nothing of it shows, in px.
const DEEP: f64 = 66.0;
/// Half the side of the earth over a hero, in px: a cell, less its rim.
const HALF: f64 = T / 2.0 - 2.0;
/// How far over the feet of a hero under its earth its name goes.
pub(super) const EARTH_ROOM: f64 = 42.0;

/// The edge of that earth, as shares of HALF: nearly a square.
const RIM: [(f64, f64); 16] = [
    (-0.86, -0.92), (-0.4, -0.98), (0.0, -0.9), (0.46, -1.0), (0.88, -0.9), (0.98, -0.44), (0.9, 0.04), (1.0, 0.5),
    (0.88, 0.9), (0.42, 0.96), (0.02, 1.0), (-0.44, 0.92), (-0.9, 0.96), (-1.0, 0.42), (-0.92, -0.02), (-1.0, -0.48),
];

/// The earth of a theme: its light and its shade, and its clods.
struct Soil {
    light: &'static str,
    shade: &'static str,
    clod: &'static str,
}

fn soil(kind: usize) -> Soil {
    let [light, shade, clod] = match base(kind) {
        FROST | CHRISTMAS => ["#eef6ff", "#a9c4e4", "#ffffff"],
        LAVA => ["#6d5450", "#40302f", "#8a6a60"],
        LAKE => ["#b98a55", "#7d5a34", "#d8ac74"],
        DESERT => ["#d9a862", "#a8763a", "#f6d998"],
        _ => ["#9a6a3e", "#6f4626", "#b78452"],
    };
    Soil { light, shade, clod }
}

/// Whether only the earth over hero `p` shows.
pub(super) fn buried(p: &Player) -> bool {
    p.alive && p.burrowing()
}

/// Whether the viewer is told who hero `i` is: of one digging only its team is.
pub(super) fn known(v: &View, i: usize) -> bool {
    let p = &v.st.players[i];
    let team = v.me.and_then(|m| v.st.players.get(m)).map(|p| p.team);
    if buried(p) { team == Some(p.team) } else { seen(v, p.layer) }
}

/// Where the earth at grid (gx, gy) comes in the order things are drawn in: right
/// after the last row of blocks or of the upper floor's boards (`open`) that would
/// hide some of it, before all else that stands there. On open floor it comes first.
pub(super) fn earth_order((gx, gy): (f64, f64), tiles: &[Tile], open: Option<&[bool]>) -> f64 {
    let r = HALF / T;
    let (left, right) = ((gx - r).floor() as i32, (gx + r).floor() as i32);
    // the last row whose tops, `high` px over the floor, reach over the earth
    let last = |high: f64, there: &dyn Fn(usize) -> bool| {
        let rows = (gy - r).floor() as i32..=(gy + r + high / T).floor() as i32;
        rows.rev().find(|&y| (left..=right).any(|x| in_bounds(x, y) && there(idx(x, y))))
    };
    let block = last(WALL_H, &|c| matches!(tiles[c], Tile::Wall | Tile::Crate)).map_or(0.0, |y| y as f64 + 0.5);
    let board = open.and_then(|o| last(UPPER_Z, &|c| o[c])).map_or(0.0, |y| y as f64 + 1.0);
    block.max(board)
}

/// The earth over hero `i`, and the hero while it still sinks in.
pub(super) fn draw_buried(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize) {
    match fx.dive(i, true, v.time) {
        Some(k) => draw_through(ctx, v, fx, i, 1.0 - k),
        None => draw_earth(ctx, v, i, 1.0),
    }
}

/// Hero `i` part way through the ground, `out` (0..1) of it above.
pub(super) fn draw_through(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize, out: f64) {
    draw_earth(ctx, v, i, ((1.0 - out) * 2.5).min(1.0));
    let (gx, gy) = player_grid(v, i);
    let (x, y) = feet(gx, gy);
    ctx.save();
    ctx.begin_path();
    ctx.rect(x - T, y - 2.5 * T, 2.0 * T, 2.5 * T + 2.0);
    ctx.clip();
    let _ = ctx.translate(0.0, (1.0 - out) * DEEP);
    draw_player(ctx, v, fx, i);
    ctx.restore();
}

/// The cell of loose earth over hero `i`, grown to `k` (0..1) of its size.
/// Its clods stir while the hero moves.
fn draw_earth(ctx: &CanvasRenderingContext2d, v: &View, i: usize, k: f64) {
    if k <= 0.0 {
        return;
    }
    let (gx, gy) = player_grid(v, i);
    let (x, y) = pos(gx, gy);
    let earth = soil(theme_kind(v.st.theme));
    let r = HALF * k;
    // a cell with a crumbling edge, its near side in the shade
    let rim = |inset: f64, low: f64| {
        let pts: Vec<(f64, f64)> = RIM.iter().map(|&(dx, dy)| (x + dx * (r - inset), y + dy * (r - inset) - low)).collect();
        poly(ctx, &pts);
    };
    rim(0.0, 0.0);
    inked(ctx, earth.shade, 2.4);
    rim(3.0, 2.5);
    ctx.set_fill_style_str(earth.light);
    ctx.fill();
    // turned over: short furrows and loose clods, which stir while it moves
    ctx.begin_path();
    for (dx, dy, len) in [(-0.62, -0.5, 0.5), (0.18, -0.62, 0.42), (-0.2, -0.12, 0.62), (-0.68, 0.24, 0.36), (0.1, 0.36, 0.52)] {
        ctx.move_to(x + dx * r, y + dy * r);
        ctx.quadratic_curve_to(x + (dx + len / 2.0) * r, y + (dy + 0.16) * r, x + (dx + len) * r, y + dy * r);
    }
    ctx.set_stroke_style_str(earth.shade);
    ctx.set_line_width(3.0 * k);
    ctx.set_line_cap("round");
    ctx.stroke();
    ctx.set_line_cap("butt");
    let stir = if v.st.players[i].moving { 5.0 } else { 0.0 };
    for (n, (dx, dy, size)) in [(-0.42, -0.24, 3.6), (0.5, -0.28, 4.2), (0.62, 0.3, 3.0), (-0.24, 0.52, 4.0), (0.02, -0.4, 2.6)].into_iter().enumerate() {
        let hop = (v.time / 60.0 + n as f64 * 1.9).sin().max(0.0) * stir;
        blob(ctx, earth.shade, x + dx * r, y + dy * r + 1.6, size * k, size * k * 0.8);
        blob(ctx, earth.clod, x + dx * r, y + dy * r - hop, size * k, size * k * 0.85);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Mode, PlayerSpec, maps, new_game};

    /// The earth lies over the blocks that would hide it, and under a hero who
    /// stands in front of them.
    #[test]
    fn earth_lies_over_what_would_hide_it_only() {
        let mut tiles = vec![Tile::Floor; CELLS];
        assert_eq!(earth_order((5.5, 4.5), &tiles, None), 0.0, "on the floor, under everybody");
        tiles[idx(5, 3)] = Tile::Wall;
        tiles[idx(6, 4)] = Tile::Crate;
        assert_eq!(earth_order((5.5, 4.5), &tiles, None), 0.0, "not hidden by what is behind it or beside it");
        assert_eq!(earth_order((5.8, 4.5), &tiles, None), 4.5, "half under the crate");
        assert_eq!(earth_order((5.5, 3.5), &tiles, None), 3.5, "under the wall, and still behind a hero south of it");
        assert_eq!(earth_order((5.5, 2.5), &tiles, None), 3.5, "the wall's top hides the row behind it");
        let mut open = vec![false; CELLS];
        open[idx(5, 5)] = true;
        assert_eq!(earth_order((5.5, 4.5), &tiles, Some(&open)), 6.0, "the upper floor's boards stand higher");
        assert_eq!(earth_order((0.5, 14.5), &tiles, Some(&open)), 0.0, "in the corner of the board");
    }

    /// Nobody but its team is told who is under the earth, wherever they look
    /// from, and the digger goes on seeing the map above it.
    #[test]
    fn a_digger_is_known_to_its_team_only() {
        let specs: Vec<PlayerSpec> = [0, 0, 1].iter().enumerate().map(|(i, &team)| PlayerSpec { team, hero: i as u8, skin: 0 }).collect();
        let mut st = new_game(maps::first(Mode::Battle), 3, &specs);
        (st.players[0].dug, st.players[0].layer) = (100, Level::Under);
        let sees = |st: &State, me: Option<usize>| {
            let v = View { st, me, names: &[], offsets: &[], time: 0.0, ping: None, hint: None };
            (known(&v, 0), below(&v))
        };
        assert_eq!(sees(&st, Some(0)), (true, false), "itself");
        assert_eq!(sees(&st, Some(1)), (true, false), "a teammate");
        assert_eq!(sees(&st, Some(2)), (false, false), "an enemy");
        assert_eq!(sees(&st, None), (false, false), "someone watching");
        st.players[2].layer = Level::Under;
        assert_eq!(sees(&st, Some(2)), (false, true), "an enemy in a tunnel");
        st.players[0].dug = 0;
        assert_eq!(sees(&st, Some(2)), (true, true), "once both walk in one");
    }
}
