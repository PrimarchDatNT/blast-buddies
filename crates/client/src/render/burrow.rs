//! Heroes digging under the ground (`bb_sim`'s `burrow`). They are gone from the
//! map: all there is to see of one, for itself as for everybody, is a
//! shark's fin that stands out of the floor over the spot it is under, and the
//! water it cuts through (`wake`). Under a crate or a wall there is not even that.

use super::*;
use bb_sim::BURROW_TICKS;

/// How long a hero takes to sink into the ground or to come out of it.
pub(super) const DIVE_MS: f64 = 240.0;
/// How deep a hero sinks until nothing of it shows, in px.
const DEEP: f64 = 66.0;
/// Half of what the fin takes up of the floor, in px: nearly a cell.
const HALF: f64 = T / 2.0 - 2.0;
/// The side of the fin's cell as it is drawn, and how far under the middle of
/// the hero's cell it stands, in px.
const FIN_CELL: f64 = 58.0;
pub(super) const FIN_FOOT: f64 = 9.0;
/// Turned further than this from its side, the fin is seen edge on (`Swim::side`).
const EDGE_ON: f64 = 0.36;
/// How far from a block the fin is all out, in cells: less than from the middle of the
/// next cell.
const CLEAR: f64 = 0.42;
/// How far over the feet of a hero under the ground its name goes.
pub(super) const FIN_ROOM: f64 = 50.0;

/// Whether only the fin over hero `p` shows.
pub(super) fn buried(p: &Player) -> bool {
    p.alive && p.burrowing()
}

/// Whether the viewer is told who hero `i` is: of one digging only its team is.
pub(super) fn known(v: &View, i: usize) -> bool {
    let p = &v.st.players[i];
    let team = v.me.and_then(|m| v.st.players.get(m)).map(|p| p.team);
    if buried(p) { team == Some(p.team) } else { seen(v, p.layer) }
}

/// The last row with something `there` that stands `high` px over the floor and would
/// hide some of a fin at grid (gx, gy).
fn hider((gx, gy): (f64, f64), high: f64, there: impl Fn(usize) -> bool) -> Option<i32> {
    let r = HALF / T;
    let (left, right) = ((gx - r).floor() as i32, (gx + r).floor() as i32);
    let rows = (gy - r).floor() as i32..=(gy + r + high / T).floor() as i32;
    rows.rev().find(|&y| (left..=right).any(|x| in_bounds(x, y) && there(idx(x, y))))
}

/// Where what lies on the water at `at` comes in the order things are drawn in: right
/// after the last row of the upper floor's boards (`open`) that would hide it. 0, under
/// all that stands, where there are none.
pub(super) fn water_order(at: (f64, f64), open: Option<&[bool]>) -> f64 {
    open.and_then(|o| hider(at, UPPER_Z, |c| o[c])).map_or(0.0, |y| y as f64 + 1.0)
}

/// The same for the sand over a digging boss, which shows on the blocks too.
pub(super) fn sand_order(at: (f64, f64), tiles: &[Tile], open: Option<&[bool]>) -> f64 {
    let block = hider(at, WALL_H, |c| matches!(tiles[c], Tile::Wall | Tile::Crate)).map_or(0.0, |y| y as f64 + 0.5);
    block.max(water_order(at, open))
}

/// Where the fin at grid (gx, gy) comes in that order: with a `block` beside it in its
/// row, it goes in behind that.
pub(super) fn fin_order((gx, gy): (f64, f64), block: impl Fn(usize) -> bool, open: Option<&[bool]>) -> f64 {
    let (r, row) = (HALF / T, gy.floor());
    let beside = ((gx - r).floor() as i32..=(gx + r).floor() as i32).any(|x| in_bounds(x, row as i32) && block(idx(x, row as i32)));
    (if beside { row + 0.49 } else { gy }).max(water_order((gx, gy), open))
}

/// Whether a tile of a map of `kind` stands on the floor and hides the fin under it. The
/// lake's walls are holes in the raft: open water.
pub(super) fn blocks(kind: usize, tile: Tile) -> bool {
    tile == Tile::Crate || tile == Tile::Wall && base(kind) != LAKE
}

/// How much (0..1) of the fin at grid (gx, gy) is out for the blocks round it: it goes
/// down before a `block` and is gone under it.
pub(super) fn fin_clear((gx, gy): (f64, f64), block: impl Fn(usize) -> bool) -> f64 {
    let (tx, ty) = (gx.floor() as i32, gy.floor() as i32);
    let off = |at: f64, t: i32| (t as f64 - at).max(at - t as f64 - 1.0).max(0.0);
    let cells = (ty - 1..=ty + 1).flat_map(|y| (tx - 1..=tx + 1).map(move |x| (x, y)));
    let near = cells.filter(|&(x, y)| in_bounds(x, y) && block(idx(x, y))).map(|(x, y)| off(gx, x).hypot(off(gy, y)));
    crate::rig::smooth((near.fold(CLEAR, f64::min) / CLEAR).min(1.0))
}

/// How deep a hero is, 0 standing to 1 gone, `k` (0..1) of the way in: it hops, then
/// plunges.
fn plunge(k: f64) -> f64 {
    k * (2.0 * k - 1.0)
}

/// Hero `i`, `k` (0..1) of the way into the ground.
pub(super) fn draw_sinking(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize, k: f64) {
    let (gx, gy) = player_grid(v, i);
    let (x, y) = feet(gx, gy);
    ctx.save();
    ctx.begin_path();
    ctx.rect(x - T, y - 2.5 * T, 2.0 * T, 2.5 * T + 2.0);
    ctx.clip();
    let _ = ctx.translate(0.0, plunge(k) * DEEP);
    draw_player(ctx, v, fx, i);
    ctx.restore();
}

/// How far (0..1) the fin of a hero with `dug` ticks left stands out of the
/// ground: up once the hero is in, down again as its time runs out.
pub(super) fn fin_out(dug: u16) -> f64 {
    let since = BURROW_TICKS.saturating_sub(dug) as f64 - DIVE_MS / 1000.0 * TICK_HZ as f64;
    (since / 10.0).min(dug as f64 / 24.0).clamp(0.0, 1.0)
}

/// The shark's fin over hero `i`, `out` (0..1) of the floor, cutting through it the way
/// it goes.
pub(super) fn draw_fin(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize, out: f64) {
    if out < 0.02 {
        return;
    }
    let p = &v.st.players[i];
    let (gx, gy) = player_grid(v, i);
    let (x, y) = pos(gx, gy);
    let y = y + FIN_FOOT;
    let (side, pace) = fx.swims.get(i).and_then(Option::as_ref).map_or((p.facing.delta().0 as f64, 0.0), |s| (s.side, s.pace));
    let edge_on = side.abs() < EDGE_ON;
    // it leans back as it swims
    let sway = (v.time / 85.0).sin() * 0.07 * pace + (v.time / 420.0).sin() * 0.05 * (1.0 - pace) - side * pace * 0.08;
    ctx.save();
    ctx.begin_path();
    ctx.rect(x - T, y - 2.0 * T, 2.0 * T, 2.0 * T);
    ctx.clip();
    let _ = ctx.translate(x, y + (1.0 - out) * FIN_CELL);
    let _ = ctx.rotate(sway);
    if !edge_on {
        // narrower as it turns
        let _ = ctx.scale(side, 1.0);
    }
    if sprites::loaded(Sheet::Fin) {
        // a little deeper than its flat foot, which would show as it sways
        sprites::draw(ctx, Sheet::Fin, edge_on as usize, false, (-FIN_CELL / 2.0, 4.0 - FIN_CELL, FIN_CELL, FIN_CELL));
    } else {
        let w = if edge_on { 6.0 } else { 17.0 };
        ctx.begin_path();
        ctx.move_to(-w, 6.0);
        ctx.quadratic_curve_to(-w * 0.4, -18.0, if edge_on { 0.0 } else { -14.0 }, -40.0);
        ctx.quadratic_curve_to(w * 0.7, -26.0, w, 6.0);
        inked(ctx, "#5b84b4", 2.4);
    }
    ctx.restore();
    wake::draw_foam(ctx, &wake::WATER, (x, y), side, pace, out, v.time);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::{Mode, PlayerSpec, maps, new_game};

    /// The fin comes up after the hero has gone in, and is down when its time is up.
    #[test]
    fn the_fin_comes_up_and_goes_down_in_time() {
        assert_eq!(fin_out(BURROW_TICKS), 0.0, "the hero is still seen going in");
        assert_eq!(fin_out(BURROW_TICKS / 2), 1.0);
        assert!(fin_out(12) < 1.0 && fin_out(12) > fin_out(6), "it warns that the time runs out");
        assert_eq!(fin_out(0), 0.0);
    }

    /// Going in, a hero hops first and then goes down faster and faster, out of sight.
    #[test]
    fn a_hero_hops_and_plunges() {
        assert_eq!((plunge(0.0), plunge(1.0)), (0.0, 1.0));
        assert!((-0.2..-0.1).contains(&plunge(0.25)), "a little hop");
        assert!((26..=100).all(|k| plunge(k as f64 / 100.0) > plunge((k - 1) as f64 / 100.0)), "then only down");
    }

    /// Going under a crate the fin is behind it and sinks as it gets there: nothing of
    /// it shows under the crate, all of it does in the middle of the cells round that.
    #[test]
    fn a_crate_hides_the_fin_under_it() {
        let crate_at = |c: usize| c == idx(5, 4);
        for k in 0..=100 {
            let t = k as f64 / 100.0;
            for at in [(4.5 + 2.0 * t, 4.5), (5.5, 3.5 + 2.0 * t), (4.5 + 2.0 * t, 3.5 + 2.0 * t)] {
                let (out, inside) = (fin_clear(at, crate_at), (5.0..=6.0).contains(&at.0) && (4.0..=5.0).contains(&at.1));
                assert!(!inside || out == 0.0, "{out} of it shows at {at:?}");
                assert!(k % 100 != 0 || out == 1.0, "only {out} of it in the next cell, {at:?}");
            }
        }
        let outs: Vec<f64> = (0..=50).map(|k| fin_clear((4.5 + k as f64 / 100.0, 4.5), crate_at)).collect();
        assert!(outs.windows(2).all(|w| w[1] <= w[0] && w[0] - w[1] < 0.06), "it goes down bit by bit: {outs:?}");
        assert_eq!(fin_order((4.7, 4.5), crate_at, None), 4.49, "behind the crate beside it, whose row comes at 4.5");
        assert_eq!(fin_order((4.5, 4.5), crate_at, None), 4.5, "not before it gets there");
        assert_eq!(fin_order((5.5, 5.2), crate_at, None), 5.2, "in front of the one north of it");
        // the lake's walls are open water
        assert!(blocks(LAKE, Tile::Crate) && !blocks(LAKE, Tile::Wall) && blocks(0, Tile::Wall) && !blocks(0, Tile::Floor));
    }

    /// The water lies under all blocks, and on the boards over it; a boss's sand is on both.
    #[test]
    fn the_sand_comes_over_what_would_hide_it_only() {
        let mut tiles = vec![Tile::Floor; CELLS];
        assert_eq!(sand_order((5.5, 4.5), &tiles, None), 0.0, "on the floor, in its own row");
        tiles[idx(5, 3)] = Tile::Wall;
        tiles[idx(6, 4)] = Tile::Crate;
        assert_eq!(sand_order((5.5, 4.5), &tiles, None), 0.0, "not hidden by what is behind it or beside it");
        assert_eq!(sand_order((5.8, 4.5), &tiles, None), 4.5, "half under the crate");
        assert_eq!(sand_order((5.5, 3.5), &tiles, None), 3.5, "under the wall, and still behind a hero south of it");
        assert_eq!(sand_order((5.5, 2.5), &tiles, None), 3.5, "the wall's top hides the row behind it");
        let mut open = vec![false; CELLS];
        open[idx(5, 5)] = true;
        assert_eq!(sand_order((5.5, 4.5), &tiles, Some(&open)), 6.0, "the upper floor's boards stand higher");
        assert_eq!(sand_order((0.5, 14.5), &tiles, Some(&open)), 0.0, "in the corner of the board");
        assert_eq!((water_order((5.5, 3.5), None), water_order((5.5, 4.5), Some(&open))), (0.0, 6.0));
    }

    /// Nobody but its team is told who is under the ground, wherever they look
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
