//! The layers besides the ground (`bb_sim::Layer`, here `Level`: a `Layer` is
//! an offscreen canvas): the upper floor raised over the board, the tunnels,
//! shown only to whoever is in them, and the clouds of the sky. What stands on
//! a layer is drawn from a copy of the state with that layer's cells where the
//! ground's are (`layer_view`), lifted to the layer's height.

use super::*;
use bb_sim::Layer as Level;

/// How far the upper floor is raised over the ground, in px.
pub(super) const UPPER_Z: f64 = 34.0;
/// How much of the upper floor shows where a hero stands under it.
pub(super) const SEE_THROUGH: f64 = 0.45;
/// What covers the world above while the viewer is in the tunnels, and how much.
const DARK: &str = "rgb(10,8,20)";
pub(super) const TUNNEL_SHADE: f64 = 0.6;

/// The upper floor's boards: their tops, lit from the back, and their fronts.
const BOARD: [&str; 2] = ["#efcb8f", "#d6a565"];
const BOARD_FRONT: [&str; 2] = ["#b27a42", "#7b4f27"];
const BOARD_SEAM: &str = "rgba(122,76,36,0.5)";
/// Stairs: each tread and the riser above it, darker the lower.
const TREADS: [&str; 4] = ["#e0b070", "#c99a5c", "#b0834b", "#946b3b"];
const RISERS: [&str; 4] = ["#8a5d30", "#7a5129", "#6a4522", "#5a3a1c"];
/// The tunnels' floor, and the rock face behind it.
const EARTH: [&str; 2] = ["#94704f", "#6a4d36"];
const ROCK_FACE: &str = "#4c3c46";
/// A hole: its rim, its inside, the ladder in it.
const RIM: &str = "#9a7148";
const PIT: [&str; 2] = ["#5c3f28", "#140d08"];
const LADDER: &str = "#d2a064";

/// `st` with the cells of `layer` where the ground's are, and only its bombs.
/// Monsters, the air raid and the airdrop are the ground's. The heroes stay,
/// numbered as they are: whoever draws a layer draws only those on it.
pub(super) fn layer_view(st: &State, layer: Level) -> State {
    let mut v = st.clone();
    if layer != Level::Ground {
        let from = layer.slot() * CELLS..(layer.slot() + 1) * CELLS;
        v.tiles.copy_within(from.clone(), 0);
        v.items.copy_within(from.clone(), 0);
        v.flames.copy_within(from.clone(), 0);
        v.flame_shape.copy_within(from.clone(), 0);
        v.flame_foe.copy_within(from, 0);
        v.monsters.clear();
        v.raid = None;
        v.airdrop = None;
    }
    v.bombs.retain(|b| b.layer == layer);
    v
}

/// `v` showing `st` instead.
pub(super) fn view_of<'a>(v: &View<'a>, st: &'a State) -> View<'a> {
    View { st, me: v.me, names: v.names, offsets: v.offsets, time: v.time, ping: v.ping, hint: v.hint }
}

/// How high what is on `layer` is drawn, in px.
pub(super) fn height(layer: Level) -> f64 {
    if layer == Level::Upper { UPPER_Z } else { 0.0 }
}

/// Whether the viewer's hero is in the tunnels.
pub(super) fn below(v: &View) -> bool {
    v.me.and_then(|i| v.st.players.get(i)).is_some_and(|p| p.layer == Level::Under)
}

/// Whether the viewer sees what is on `layer`: the tunnels only from inside.
pub(super) fn seen(v: &View, layer: Level) -> bool {
    layer != Level::Under || below(v)
}

// ---------------------------------------------------------------- upper floor

/// The upper floor: its cells, and those drawn see-through because a hero on
/// the ground stands under them.
pub(super) struct Deck {
    tiles: Vec<Tile>,
    /// The cells it covers, which never change: its shadow lies in the
    /// ground's floor.
    pub(super) open: Vec<bool>,
    pub(super) fade: Vec<bool>,
}

impl Deck {
    /// The upper floor of `v`'s map, if it has one.
    pub(super) fn of(v: &View) -> Option<Deck> {
        let st = v.st;
        if st.levels & Level::Upper.bit() == 0 {
            return None;
        }
        let from = Level::Upper.slot() * CELLS;
        let tiles = st.tiles[from..from + CELLS].to_vec();
        let mut fade = vec![false; CELLS];
        for (i, p) in st.players.iter().enumerate() {
            if !p.alive || p.layer != Level::Ground {
                continue;
            }
            let (gx, gy) = player_grid(v, i);
            // the floor over a hero and its head, and in front of its feet;
            // the viewer sees further round its own
            let k = if v.me == Some(i) { 1.0 } else { 0.0 };
            for y in (gy - 1.4 - k).floor() as i32..=(gy + 0.9 + k).floor() as i32 {
                for x in (gx - 0.6 - k).floor() as i32..=(gx + 0.6 + k).floor() as i32 {
                    if in_bounds(x, y) {
                        fade[idx(x, y)] = true;
                    }
                }
            }
        }
        let open = tiles.iter().map(|&t| t != Tile::Void).collect();
        Some(Deck { tiles, open, fade })
    }

    fn open(&self, x: i32, y: i32) -> bool {
        in_bounds(x, y) && self.tiles[idx(x, y)] != Tile::Void
    }

    /// Whether cell (x, y) shows its front: open, with nothing of the floor
    /// before it. Stairs come down there instead.
    fn front(&self, x: i32, y: i32) -> bool {
        self.open(x, y) && !self.open(x, y + 1) && self.tiles[idx(x, y)] != Tile::Stairs
    }

    /// The rows that have some floor.
    pub(super) fn rows(&self) -> Vec<i32> {
        (0..H).filter(|&y| (0..W).any(|x| self.open(x, y))).collect()
    }

    /// Where the floor covers the ground on screen, as a path round all the
    /// rest of the picture: what stands on the ground but over everything
    /// (`Over`) is kept off it. A rectangle a stretch of a row.
    pub(super) fn clip_off(&self, ctx: &CanvasRenderingContext2d) {
        ctx.begin_path();
        ctx.rect(-4000.0, -4000.0, 12000.0, 12000.0);
        for y in 0..H {
            let mut x = 0;
            while x < W {
                if !self.open(x, y) {
                    x += 1;
                    continue;
                }
                let ahead = self.open(x, y + 1);
                let from = x;
                while x < W && self.open(x, y) && self.open(x, y + 1) == ahead {
                    x += 1;
                }
                let (l, back) = pos(from as f64, y as f64);
                let (r, front) = pos(x as f64, y as f64 + 1.0);
                let bottom = if ahead { front - UPPER_Z } else { front };
                // the other way round from the outer rect: a hole in it
                ctx.move_to(l, back - UPPER_Z);
                ctx.line_to(l, bottom);
                ctx.line_to(r, bottom);
                ctx.line_to(r, back - UPPER_Z);
                ctx.close_path();
            }
        }
        ctx.clip();
    }

    /// What the picture of row `ty` depends on: which cells of it and of the
    /// rows behind and before it are floor, and which are stairs.
    pub(super) fn key(&self, ty: i32) -> DeckKey {
        std::array::from_fn(|k| {
            let (x, y) = (k as i32 % W, ty - 1 + k as i32 / W);
            match in_bounds(x, y).then(|| self.tiles[idx(x, y)]) {
                None | Some(Tile::Void) => 0,
                Some(Tile::Stairs) => 2,
                Some(_) => 1,
            }
        })
    }

    /// How the ground's row `ty` is laid onto the board, a column of cells at
    /// a time: not where the floor covers all of it, its row and the next, but
    /// where it is see-through over a hero.
    pub(super) fn over_ground(&self, ty: i32) -> [f64; W as usize] {
        let shut = |x: i32, y: i32| self.open(x, y) && !self.fade[idx(x, y)];
        std::array::from_fn(|x| if shut(x as i32, ty) && shut(x as i32, ty + 1) { 0.0 } else { 1.0 })
    }

    /// How the upper floor's walls and crates of row `ty` (of `tiles`, the
    /// layer's) are laid onto it: the columns with a block in them or the
    /// edge of one, see-through over a hero on the ground.
    pub(super) fn over_blocks(&self, ty: i32, tiles: &[Tile]) -> [f64; W as usize] {
        let own = |x: i32| {
            (in_bounds(x, ty) && matches!(tiles[idx(x, ty)], Tile::Wall | Tile::Crate))
                .then(|| if self.fade[idx(x, ty)] { SEE_THROUGH } else { 1.0 })
        };
        std::array::from_fn(|x| {
            let x = x as i32;
            own(x).or_else(|| own(x - 1)).or_else(|| own(x + 1)).unwrap_or(0.0)
        })
    }

    /// How row `ty`'s picture is laid onto the board, a column of cells at a
    /// time: see-through over a hero on the ground, and not at all where
    /// there is no floor but for the edge of its neighbour's outline.
    pub(super) fn alphas(&self, ty: i32) -> [f64; W as usize] {
        let own = |x: i32| match (self.open(x, ty), in_bounds(x, ty) && self.fade[idx(x, ty)]) {
            (false, _) => None,
            (true, true) => Some(SEE_THROUGH),
            (true, false) => Some(1.0),
        };
        std::array::from_fn(|x| {
            let x = x as i32;
            own(x).or_else(|| own(x - 1)).or_else(|| own(x + 1)).unwrap_or(0.0)
        })
    }

    /// Row `ty` of the floor's boards, raised UPPER_Z: their tops, their
    /// fronts where nothing of the floor stands before them, stairs going
    /// down; with `fade`, see-through where a hero stands under them.
    pub(super) fn draw_row(&self, ctx: &CanvasRenderingContext2d, ty: i32, fade: Option<&[bool]>) {
        let faded = |x: i32| fade.is_some_and(|f| f[idx(x, ty)]);
        let mut x = 0;
        while x < W {
            if !self.open(x, ty) {
                x += 1;
                continue;
            }
            let faded_here = faded(x);
            let from = x;
            while x < W && self.open(x, ty) && faded(x) == faded_here {
                x += 1;
            }
            let faded = faded_here;
            ctx.set_global_alpha(if faded { SEE_THROUGH } else { 1.0 });
            self.draw_run(ctx, ty, from, x);
        }
        ctx.set_global_alpha(1.0);
    }

    /// Cells x0..x1 of row `ty`.
    fn draw_run(&self, ctx: &CanvasRenderingContext2d, ty: i32, x0: i32, x1: i32) {
        let z = UPPER_Z;
        let (l, back) = pos(x0 as f64, ty as f64);
        let (r, front) = pos(x1 as f64, ty as f64 + 1.0);
        let (back, front) = (back - z, front - z);
        let top = ctx.create_linear_gradient(0.0, back, 0.0, front);
        let _ = top.add_color_stop(0.0, BOARD[0]);
        let _ = top.add_color_stop(1.0, BOARD[1]);
        ctx.set_fill_style_canvas_gradient(&top);
        ctx.fill_rect(l, back, r - l, front - back);
        let fronts: Vec<i32> = (x0..x1).filter(|&x| self.front(x, ty)).collect();
        if !fronts.is_empty() {
            let side = ctx.create_linear_gradient(0.0, front, 0.0, front + z);
            let _ = side.add_color_stop(0.0, BOARD_FRONT[0]);
            let _ = side.add_color_stop(1.0, BOARD_FRONT[1]);
            ctx.set_fill_style_canvas_gradient(&side);
            for &x in &fronts {
                ctx.fill_rect(pos(x as f64, 0.0).0, front, T, z);
            }
        }
        // three boards a row, their ends here and there, and a beam in front
        ctx.begin_path();
        for k in 1..3 {
            let y = back + T * k as f64 / 3.0;
            ctx.move_to(l, y);
            ctx.line_to(r, y);
        }
        for x in x0..x1 {
            for k in 0..3u32 {
                let h = cell_hash(idx(x, ty), k + 11);
                if h.is_multiple_of(3) {
                    continue;
                }
                let jx = pos(x as f64 + 0.25 + 0.5 * ((h >> 4) & 1) as f64, 0.0).0;
                let y = back + T * k as f64 / 3.0;
                ctx.move_to(jx, y);
                ctx.line_to(jx, y + T / 3.0);
            }
        }
        for &x in &fronts {
            let xl = pos(x as f64, 0.0).0;
            ctx.move_to(xl, front + z * 0.55);
            ctx.line_to(xl + T, front + z * 0.55);
        }
        ctx.set_stroke_style_str(BOARD_SEAM);
        ctx.set_line_width(1.2);
        ctx.stroke();
        for x in (x0..x1).filter(|&x| self.tiles[idx(x, ty)] == Tile::Stairs) {
            stairs(ctx, x, back);
        }
        // one outline: the edges over the void, and between top and front
        ctx.begin_path();
        for x in x0..x1 {
            let (xl, xr) = (pos(x as f64, 0.0).0, pos(x as f64 + 1.0, 0.0).0);
            let down = if self.front(x, ty) { z } else { 0.0 };
            if !self.open(x, ty - 1) {
                ctx.move_to(xl, back);
                ctx.line_to(xr, back);
            }
            if !self.open(x - 1, ty) {
                ctx.move_to(xl, back);
                ctx.line_to(xl, front + down);
            }
            if !self.open(x + 1, ty) {
                ctx.move_to(xr, back);
                ctx.line_to(xr, front + down);
            }
            if down > 0.0 {
                ctx.move_to(xl, front);
                ctx.line_to(xr, front);
                ctx.move_to(xl, front + z);
                ctx.line_to(xr, front + z);
            }
        }
        ctx.set_stroke_style_str(INK);
        ctx.set_line_width(LW);
        ctx.stroke();
    }
}

/// Stairs going down through cell column `x` of the upper floor, from its top
/// at `back` on screen to the ground: four steps, each tread lower and darker.
/// What lies past the cell's front is covered by the next row of the floor.
fn stairs(ctx: &CanvasRenderingContext2d, x: i32, back: f64) {
    let (l, r) = (pos(x as f64, 0.0).0 + 6.0, pos(x as f64 + 1.0, 0.0).0 - 6.0);
    let (run, rise) = (T / 4.0, UPPER_Z / 4.0);
    ctx.begin_path();
    for k in 0..4 {
        let y = back + k as f64 * (run + rise);
        ctx.set_fill_style_str(RISERS[k]);
        ctx.fill_rect(l, y, r - l, rise);
        ctx.set_fill_style_str(TREADS[k]);
        ctx.fill_rect(l, y + rise, r - l, run);
        ctx.move_to(l, y + rise);
        ctx.line_to(r, y + rise);
    }
    let bottom = back + T + UPPER_Z;
    ctx.move_to(l, back);
    ctx.line_to(l, bottom);
    ctx.move_to(r, back);
    ctx.line_to(r, bottom);
    ctx.move_to(l, back);
    ctx.line_to(r, back);
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(1.6);
    ctx.stroke();
}

/// What stands on the upper floor, raised UPPER_Z over the ground: its walls
/// and crates (see-through where a hero stands under them), items, bombs,
/// blasts and heroes. The boards themselves go between the ground's rows
/// (`Deck::draw_row`), as they cover what stands under them.
pub(super) fn draw_upper(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, v: &View, fx: &Fx, zoom: f64, deck: &Deck) {
    let st = layer_view(v.st, Level::Upper);
    let up = view_of(v, &st);
    ctx.save();
    let _ = ctx.translate(0.0, -UPPER_Z);
    if let Some(l) = layers.as_deref_mut() {
        l.at = Level::Upper;
    }
    draw_level(ctx, layers.as_deref_mut(), &up, fx, zoom, Level::Upper, Some(deck));
    draw_sparks(ctx, &up, fx, Level::Upper);
    if let Some(l) = layers {
        l.at = Level::Ground;
    }
    ctx.restore();
}

/// The layer under the ground, while the viewer's hero is there: the world
/// above goes dark, and the tunnels show with their crates, items, bombs,
/// blasts and heroes, and the holes of those digging. The rock is the dark: on a
/// map without tunnels, all there is.
pub(super) fn draw_under(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, v: &View, fx: &Fx, zoom: f64) {
    if !below(v) {
        return;
    }
    let mut st = layer_view(v.st, Level::Under);
    if st.levels & Level::Under.bit() == 0 {
        st.tiles[..CELLS].fill(Tile::Void);
    }
    for t in &mut st.tiles[..CELLS] {
        if *t == Tile::Wall {
            *t = Tile::Void;
        }
    }
    draw_tunnels(ctx, &st.tiles[..CELLS], shade(v, fx));
    let down = view_of(v, &st);
    draw_burrows(ctx, &down, fx);
    draw_way_up(ctx, v);
    if let Some(l) = layers.as_deref_mut() {
        l.at = Level::Under;
    }
    draw_level(ctx, layers.as_deref_mut(), &down, fx, zoom, Level::Under, None);
    draw_sparks(ctx, &down, fx, Level::Under);
    if let Some(l) = layers {
        l.at = Level::Ground;
    }
}

/// The shadow of the upper floor on the ground, out to the right of the
/// cells it covers (`open`) and in front of them. It lies in the floor.
pub(super) fn draw_deck_shadow(ctx: &CanvasRenderingContext2d, open: &[bool]) {
    ctx.begin_path();
    for c in (0..CELLS).filter(|&c| open[c]) {
        let (x, y) = cell_grid(c);
        let (l, t) = pos(x as f64 + 0.3, y as f64 + 0.25);
        ctx.rect(l, t, T, T);
    }
    ctx.set_fill_style_str(SHADOW);
    ctx.fill();
}

/// What a row of the upper floor's picture depends on (`Deck::key`).
pub(super) type DeckKey = [u8; 3 * W as usize];

// ---------------------------------------------------------------- the ground's ways

/// What leads to the other layers, in the ground's floor: the foot of the
/// stairs, and holes down to the tunnels with a ladder in them.
pub(super) fn draw_ways(ctx: &CanvasRenderingContext2d, tiles: &[Tile]) {
    for (c, tile) in tiles.iter().enumerate() {
        let (x, y) = cell_grid(c);
        match tile {
            Tile::Hole => hole(ctx, x as f64 + 0.5, y as f64 + 0.5, false),
            Tile::Stairs => {
                // the last step, on the ground under the upper floor
                let (l, t) = pos(x as f64, y as f64);
                rrect(ctx, l + 6.0, t + 10.0, T - 12.0, T - 16.0, 4.0);
                inked(ctx, TREADS[3], 1.6);
                line(ctx, (l + 8.0, t + T * 0.5), (l + T - 8.0, t + T * 0.5), 1.2, BOARD_SEAM);
            }
            _ => {}
        }
    }
}

/// A hole at grid (gx, gy): a dark pit in an earth rim with a ladder going
/// down; from `under`, the light falling in and the ladder going up.
fn hole(ctx: &CanvasRenderingContext2d, gx: f64, gy: f64, under: bool) {
    let (cx, cy) = pos(gx, gy);
    if under {
        let light = ctx.create_linear_gradient(0.0, cy - T * 0.5, 0.0, cy + T * 0.45);
        let _ = light.add_color_stop(0.0, "rgba(255,238,196,0.75)");
        let _ = light.add_color_stop(1.0, "rgba(255,238,196,0.12)");
        oval(ctx, cx, cy, T * 0.42, T * 0.36, 0.0);
        ctx.set_fill_style_canvas_gradient(&light);
        ctx.fill();
    } else {
        oval(ctx, cx, cy + 1.0, T * 0.44, T * 0.36, 0.0);
        inked(ctx, RIM, LW);
        let pit = ctx.create_linear_gradient(0.0, cy - T * 0.26, 0.0, cy + T * 0.3);
        let _ = pit.add_color_stop(0.0, PIT[0]);
        let _ = pit.add_color_stop(1.0, PIT[1]);
        oval(ctx, cx, cy + 3.0, T * 0.33, T * 0.25, 0.0);
        ctx.set_fill_style_canvas_gradient(&pit);
        ctx.fill();
    }
    // the ladder's rails and rungs
    let (top, bottom) = if under { (cy - T * 0.5, cy + T * 0.2) } else { (cy - T * 0.2, cy + T * 0.18) };
    ctx.begin_path();
    for side in [-1.0, 1.0] {
        ctx.move_to(cx + side * 7.0, top);
        ctx.line_to(cx + side * 6.0, bottom);
    }
    for k in 0..3 {
        let y = top + (bottom - top) * (k as f64 + 0.5) / 3.0;
        ctx.move_to(cx - 6.5, y);
        ctx.line_to(cx + 6.5, y);
    }
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(4.6);
    ctx.stroke();
    ctx.set_stroke_style_str(LADDER);
    ctx.set_line_width(2.4);
    ctx.stroke();
}

// ---------------------------------------------------------------- tunnels

/// The tunnels' floor under what stands in them: earth where one can walk,
/// a rock face where the rock is behind, light falling down the holes. The
/// rock is the dark over the world above, `shade` (0..1) of it.
pub(super) fn draw_tunnels(ctx: &CanvasRenderingContext2d, tiles: &[Tile], shade: f64) {
    let dug = |x: i32, y: i32| in_bounds(x, y) && !matches!(tiles[idx(x, y)], Tile::Wall | Tile::Void);
    ctx.set_global_alpha(shade);
    ctx.set_fill_style_str(DARK);
    ctx.fill_rect(0.0, HUD, GAME_W as f64, GAME_H as f64 - HUD);
    ctx.set_global_alpha(1.0);
    let (top, bottom) = (pos(0.0, 0.0).1, pos(0.0, H as f64).1);
    let earth = ctx.create_linear_gradient(0.0, top, 0.0, bottom);
    let _ = earth.add_color_stop(0.0, EARTH[0]);
    let _ = earth.add_color_stop(1.0, EARTH[1]);
    ctx.begin_path();
    for c in 0..CELLS {
        let (x, y) = cell_grid(c);
        if dug(x, y) {
            let (l, t) = pos(x as f64, y as f64);
            ctx.rect(l, t, T, T);
        }
    }
    ctx.set_fill_style_canvas_gradient(&earth);
    ctx.fill();
    ctx.set_fill_style_str(ROCK_FACE);
    for c in 0..CELLS {
        let (x, y) = cell_grid(c);
        if dug(x, y) && !dug(x, y - 1) {
            let (l, t) = pos(x as f64, y as f64);
            ctx.fill_rect(l, t, T, 9.0);
        }
    }
    ctx.begin_path();
    for c in 0..CELLS {
        let (x, y) = cell_grid(c);
        if !dug(x, y) {
            continue;
        }
        let (l, t) = pos(x as f64, y as f64);
        for (dx, dy, a, b) in [(0, -1, (l, t), (l + T, t)), (0, 1, (l, t + T), (l + T, t + T)), (-1, 0, (l, t), (l, t + T)), (1, 0, (l + T, t), (l + T, t + T))] {
            if !dug(x + dx, y + dy) {
                ctx.move_to(a.0, a.1);
                ctx.line_to(b.0, b.1);
            }
        }
    }
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(LW);
    ctx.stroke();
    for (c, tile) in tiles.iter().enumerate().take(CELLS) {
        if *tile == Tile::Hole {
            let (x, y) = cell_grid(c);
            hole(ctx, x as f64 + 0.5, y as f64 + 0.5, true);
        }
    }
}

// ---------------------------------------------------------------- sky

/// Clouds: where each starts (px), its row, its size and how fast it drifts
/// (px a second).
const CLOUDS: [(f64, f64, f64, f64); 6] = [
    (40.0, 1.6, 1.0, 9.0),
    (520.0, 4.2, 0.8, 13.0),
    (300.0, 7.4, 1.2, 7.0),
    (860.0, 9.8, 0.9, 11.0),
    (140.0, 12.6, 1.1, 8.0),
    (700.0, 13.9, 0.75, 14.0),
];
/// A cloud's puffs: offset and radii, in px at size 1.
const PUFFS: [(f64, f64, f64, f64); 4] = [(-30.0, 4.0, 26.0, 15.0), (0.0, -6.0, 30.0, 20.0), (30.0, 2.0, 25.0, 16.0), (6.0, 10.0, 36.0, 12.0)];
/// How far past the board a cloud drifts before it comes round again.
const CLOUD_PAD: f64 = 120.0;

/// Clouds drifting over the board when the map has a sky, their shadows on
/// whatever is under them. Plain ellipses, one fill a cloud.
pub(super) fn draw_sky(ctx: &CanvasRenderingContext2d, v: &View) {
    if v.st.levels & Level::Sky.bit() == 0 {
        return;
    }
    let span = W as f64 * T + 2.0 * CLOUD_PAD;
    let spots: Vec<(f64, f64, f64)> = CLOUDS
        .iter()
        .enumerate()
        .map(|(k, &(x0, gy, s, speed))| {
            let x = OX - CLOUD_PAD + (x0 + v.time / 1000.0 * speed).rem_euclid(span);
            let y = pos(0.0, gy).1 + (v.time / 2300.0 + k as f64).sin() * 3.0;
            (x, y, s)
        })
        .collect();
    for &(x, y, s) in &spots {
        puffs(ctx, x + 44.0, y + 64.0, s, "rgba(28,30,52,0.1)");
    }
    for &(x, y, s) in &spots {
        puffs(ctx, x, y + 5.0 * s, s, "rgba(206,218,240,0.22)");
        puffs(ctx, x, y, s, "rgba(255,255,255,0.42)");
    }
}

/// One cloud's puffs, as one path filled once.
fn puffs(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64, fill: &str) {
    ctx.begin_path();
    for &(dx, dy, rx, ry) in &PUFFS {
        let (cx, cy) = (x + dx * s, y + dy * s);
        ctx.move_to(cx + rx * s, cy);
        let _ = ctx.ellipse(cx, cy, rx * s, ry * s, 0.0, 0.0, TAU);
    }
    ctx.set_fill_style_str(fill);
    ctx.fill();
}
