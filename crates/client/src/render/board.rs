//! The board: floor, block shadows, rows of walls and crates, and each theme's floor.

use super::*;

pub(super) fn draw_ground(ctx: &CanvasRenderingContext2d, kind: usize, zoom: f64) {
    begin(ctx, zoom);
    draw_board(ctx, theme(kind), kind);
}

/// The board and the shadows of its blocks, on a clear canvas: the page's
/// picture of the map shows round the board.
/// With `deck`, the cells an upper floor covers, its shadow.
pub(super) fn floor(ctx: &CanvasRenderingContext2d, layers: Option<&mut Layers>, kind: usize, tiles: &[Tile], deck: Option<&[bool]>, zoom: f64) {
    let (w, h) = canvas_size(ctx);
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, w as f64, h as f64);
    match layers {
        Some(l) => l.paint_floor(ctx, kind, tiles, deck, zoom),
        None => {
            draw_ground(ctx, kind, zoom);
            draw_on_floor(ctx, kind, tiles, deck);
        }
    }
}

/// What lies in the floor itself: the lake's holes, the ways to the other
/// layers, then the shadows of the blocks and of the upper floor (`deck`).
pub(super) fn draw_on_floor(ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile], deck: Option<&[bool]>) {
    if base(kind) == LAKE {
        draw_moss(ctx, tiles);
        draw_holes(ctx, theme(kind), tiles);
    }
    for l in landmarks(kind, tiles) {
        l.draw_yard(ctx, kind);
    }
    draw_ways(ctx, tiles);
    draw_block_shadows(ctx, kind, tiles);
    if let Some(open) = deck {
        draw_deck_shadow(ctx, open);
    }
    if base(kind) == LAKE {
        ambient::floor_light(ctx, &lanterns(tiles), "6,40,32");
    }
    if base(kind) == CHRISTMAS {
        let firs: Vec<usize> = (0..tiles.len()).filter(|&c| tiles[c] == Tile::Wall && wall_art(c) == 0).collect();
        ambient::floor_light(ctx, &firs, "22,14,70");
    }
}

/// The lake's three crates, a third each: its two paper lanterns, and a mossy
/// wooden crate kept in the cell of the red and white float, which `floor_things`
/// never strews.
pub(super) const LAKE_CRATES: [usize; 3] = [ART_CRATES, ART_CRATES + 1, ART_FLOOR + 2];
pub(super) const MOSSY: usize = ART_FLOOR + 2;

pub(super) fn lake_crate(c: usize) -> usize {
    LAKE_CRATES[cell_hash(c, 7) as usize % 3]
}

/// The cells of the lake's lit paper lanterns: its crates but the mossy ones.
/// Their light lies in the floor (`ambient::floor_light`).
pub(super) fn lanterns(tiles: &[Tile]) -> Vec<usize> {
    (0..tiles.len()).filter(|&c| tiles[c] == Tile::Crate && lake_crate(c) != MOSSY).collect()
}

pub(super) fn draw_block_shadows(ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile]) {
    if kind == PLAIN {
        return; // all flat there
    }
    if toy(kind) {
        return draw_toy_shadows(ctx, kind, tiles);
    }
    let built = landmarks(kind, tiles);
    ctx.begin_path();
    for l in &built {
        // one shadow for all of it, longer than a wall's
        let (x, y, n) = (l.x as f64, l.y as f64, l.n() as f64);
        add_block_shadow(ctx, x + n - 0.02, y + 0.02, y + n - 0.02, 0.42);
    }
    for (c, tile) in tiles.iter().enumerate() {
        let (tx, ty) = cell_grid(c);
        if built.iter().any(|l| l.covers(tx, ty)) {
            continue;
        }
        let (m, reach) = match tile {
            // a hole casts none
            Tile::Wall if base(kind) == LAKE => continue,
            Tile::Wall => (0.02, 0.3),
            Tile::Crate => (0.1, 0.24),
            Tile::Floor | Tile::Void | Tile::Stairs | Tile::Hole => continue,
        };
        add_block_shadow(ctx, tx as f64 + 1.0 - m, ty as f64 + m, ty as f64 + 1.0 - m, reach);
    }
    ctx.set_fill_style_str(if kind == MEADOW { GRASS_SHADOW } else { SHADOW });
    ctx.fill();
}

/// The shadows of the toy sets' blocks, which are round things as often as boxes:
/// a rounded patch under each, out to its right and a little below it.
pub(super) fn draw_toy_shadows(ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile]) {
    ctx.begin_path();
    for (c, tile) in tiles.iter().enumerate() {
        if *tile == Tile::Floor || *tile == Tile::Wall && base(kind) == LAKE {
            continue;
        }
        let (tx, ty) = cell_grid(c);
        let (l, t) = (OX + (tx as f64 + 0.1) * T, OY + (ty as f64 + 0.22) * T);
        // not over the edge of the board
        let (r, b) = ((l + 1.05 * T).min(OX + W as f64 * T), (t + 0.86 * T).min(OY + H as f64 * T));
        let round = 0.24 * T;
        ctx.move_to(l + round, t);
        for (x1, y1, x2, y2) in [(r, t, r, b), (r, b, l, b), (l, b, l, t), (l, t, r, t)] {
            let _ = ctx.arc_to(x1, y1, x2, y2, round);
        }
        ctx.close_path();
    }
    ctx.set_fill_style_str(TOY_SHADOW);
    ctx.fill();
}

/// The walls and crates of row `ty`; with `cols`, where their pictures are
/// kept, a column of cells at a time at its alpha (`Layers::paint_cols`).
pub(super) fn lay_row(ctx: &CanvasRenderingContext2d, layers: Option<&mut Layers>, kind: usize, ty: i32, blocks: &Blocks, zoom: f64, cols: Option<&[f64]>) {
    let tiles: &RowTiles = &blocks.row(ty);
    if tiles.iter().all(|&(t, _)| matches!(t, Tile::Floor | Tile::Void | Tile::Stairs | Tile::Hole)) {
        return;
    }
    match layers {
        Some(l) => l.paint_row(ctx, kind, ty, tiles, zoom, cols),
        None => draw_row(ctx, kind, ty, tiles),
    }
}

pub(super) fn draw_row(ctx: &CanvasRenderingContext2d, kind: usize, ty: i32, tiles: &RowTiles) {
    let th = theme(kind);
    for (tx, (tile, part)) in tiles.iter().enumerate() {
        let c = ty as usize * W as usize + tx;
        match (tile, part) {
            (_, Part::Slice(what, row)) => draw_slice(ctx, *what, *row, (tx as i32, ty)),
            // the rest of that slice's cells
            (_, Part::Taken) => {}
            (Tile::Wall, _) => draw_wall(ctx, th, kind, c),
            (Tile::Crate, _) => draw_crate(ctx, th, kind, c, 0.0),
            (Tile::Floor | Tile::Void | Tile::Stairs | Tile::Hole, _) => {}
        }
    }
}

// ---------------------------------------------------------------- shapes

/// A box on cells x0..x1 × y0..y1, raised `z` and `h` tall, with its top
/// and front faces in `fill`.
pub(super) fn block(ctx: &CanvasRenderingContext2d, (x0, y0, x1, y1): (f64, f64, f64, f64), z: f64, h: f64, fill: [&str; 2]) {
    let t = z + h;
    let (l, r) = (OX + x0 * T, OX + x1 * T);
    let (back, front) = (OY + y0 * T, OY + y1 * T);
    ctx.set_fill_style_str(fill[0]);
    ctx.fill_rect(l, back - t, r - l, front - back);
    ctx.set_fill_style_str(fill[1]);
    ctx.fill_rect(l, front - t, r - l, h);
    // one outline: the silhouette and the edge between the faces
    ctx.begin_path();
    ctx.rect(l, back - t, r - l, front - back + h);
    ctx.move_to(l, front - t);
    ctx.line_to(r, front - t);
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(LW);
    ctx.stroke();
}

/// A filled quad without outline, corners given in grid space and height.
pub(super) fn patch(ctx: &CanvasRenderingContext2d, pts: [(f64, f64, f64); 4], fill: &str) {
    poly(ctx, &pts.map(|(gx, gy, z)| pos3(gx, gy, z)));
    ctx.set_fill_style_str(fill);
    ctx.fill();
}

/// The shadow of something that moves, each filled on its own: as one path
/// they span the board, which browsers fill slowly.
pub(super) fn shadow(ctx: &CanvasRenderingContext2d, x: f64, y: f64, rx: f64, ry: f64) {
    oval(ctx, x, y, rx, ry, 0.0);
    ctx.set_fill_style_str(SHADOW);
    ctx.fill();
}

/// Adds a floor rectangle (in grid space) to the current path.
pub(super) fn add_rect(ctx: &CanvasRenderingContext2d, x0: f64, y0: f64, x1: f64, y1: f64) {
    ctx.rect(OX + x0 * T, OY + y0 * T, (x1 - x0) * T, (y1 - y0) * T);
}

/// Adds the shadow a box whose right side runs y0..y1 at x1 casts to its
/// right, `reach` tiles long.
pub(super) fn add_block_shadow(ctx: &CanvasRenderingContext2d, x1: f64, y0: f64, y1: f64, reach: f64) {
    let pts = [pos(x1, y0), pos(x1 + reach, y0 + reach * 0.6), pos(x1 + reach, y1), pos(x1, y1)];
    ctx.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] {
        ctx.line_to(p.0, p.1);
    }
    ctx.close_path();
}

// ---------------------------------------------------------------- arena

/// The board on its slab, with the floor pattern.
pub(super) fn draw_board(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize) {
    let (w, h) = (W as f64 * T, H as f64 * T);
    // a soft shadow lifts the board off the page's picture of the map
    ctx.save();
    ctx.set_shadow_color("rgba(30,22,14,0.5)");
    ctx.set_shadow_blur(26.0);
    ctx.set_shadow_offset_y(10.0);
    rect(ctx, th.side, OX, OY, w, h + SLAB);
    ctx.restore();

    ctx.begin_path();
    ctx.rect(OX, OY + h, w, SLAB);
    inked(ctx, th.side, LW);

    rect(ctx, th.floor[0], OX, OY, w, h);
    ctx.begin_path();
    for ty in 0..H {
        for tx in 0..W {
            if (tx + ty) % 2 == 1 {
                add_rect(ctx, tx as f64, ty as f64, tx as f64 + 1.0, ty as f64 + 1.0);
            }
        }
    }
    ctx.set_fill_style_str(th.floor[1]);
    ctx.fill();

    if toy(kind) {
        draw_toy_floor(ctx, th, kind);
    }
    match base(kind) {
        LAKE => draw_raft(ctx, th),
        DESERT => draw_sand(ctx, th),
        // two greens are enough to tell the cells of a toy meadow apart
        MEADOW | JUNGLE if toy(kind) => {}
        _ => draw_seams(ctx, th),
    }
    if kind != PLAIN {
        draw_decor(ctx, th, kind);
    }

    ctx.begin_path();
    ctx.rect(OX, OY, w, h);
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(LW);
    ctx.stroke();
}

/// What makes a toy set's floor: a few small, faint marks in some cells, blades in
/// grass, glints in ice, screws in iron, cracks in rock, sparkles in snow. Heroes,
/// bombs and the red of a coming blast must stand out on it. Drawn once, with the
/// ground.
pub(super) fn draw_toy_floor(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize) {
    let [light, dark] = th.strokes;
    ctx.set_line_cap("round");
    for c in 0..CELLS {
        let (tx, ty) = cell_grid(c);
        let (x0, y0) = pos(tx as f64, ty as f64);
        for k in 0..3 {
            let r = cell_hash(c * 3 + k, 101);
            let x = x0 + (0.14 + ((r >> 1) % 70) as f64 / 100.0) * T;
            let y = y0 + (0.18 + ((r >> 8) % 68) as f64 / 100.0) * T;
            match base(kind) {
                MEADOW | JUNGLE => {
                    ctx.set_global_alpha(0.3);
                    line(ctx, (x, y), (x - 2.0, y - 4.5), 1.6, dark);
                    line(ctx, (x + 1.0, y), (x + 3.0, y - 4.0), 1.6, dark);
                    ctx.set_global_alpha(0.55);
                    line(ctx, (x + 8.0, y + 3.0), (x + 9.5, y + 0.5), 1.6, light);
                }
                FROST if k == 0 => {
                    let long = 7.0 + ((r >> 15) % 7) as f64;
                    ctx.set_global_alpha(0.6);
                    line(ctx, (x, y), (x + long, y - long), 2.6, light);
                    line(ctx, (x + 6.0, y + 1.0), (x + 6.0 + long * 0.5, y + 1.0 - long * 0.5), 1.6, light);
                }
                FROST if k == 1 && r.is_multiple_of(3) => {
                    ctx.set_global_alpha(0.4);
                    line(ctx, (x, y), (x + 6.0, y + 3.0), 1.2, dark);
                    line(ctx, (x + 6.0, y + 3.0), (x + 9.0, y + 9.0), 1.2, dark);
                    line(ctx, (x + 6.0, y + 3.0), (x + 12.0, y), 1.2, dark);
                }
                LAVA if k == 0 && r.is_multiple_of(2) => {
                    ctx.set_global_alpha(0.4);
                    line(ctx, (x, y), (x + 5.0, y + 3.0), 1.6, dark);
                    line(ctx, (x + 5.0, y + 3.0), (x + 11.0, y + 1.0), 1.6, dark);
                }
                LAVA | DESERT => {
                    ctx.set_global_alpha(0.5);
                    blob(ctx, if k == 1 { dark } else { light }, x, y, 1.5, 1.2);
                }
                CHRISTMAS if k == 0 && r.is_multiple_of(3) => {
                    ctx.set_global_alpha(0.75);
                    star(ctx, x, y, 3.4, 4, light, 0.0);
                }
                CHRISTMAS => {
                    ctx.set_global_alpha(0.6);
                    blob(ctx, light, x, y, 1.7, 1.4);
                }
                _ => {}
            }
        }
        if !matches!(base(kind), FROST | LAKE | DESERT | MEADOW | JUNGLE) {
            // slabs: light along their far edges
            ctx.set_global_alpha(0.5);
            line(ctx, (x0 + 3.0, y0 + 2.2), (x0 + T - 3.0, y0 + 2.2), 1.4, light);
            line(ctx, (x0 + 2.2, y0 + 3.0), (x0 + 2.2, y0 + T - 3.0), 1.4, light);
        }
        if kind == BRUSH + WORKSHOP && (tx + ty) % 2 == 0 {
            ctx.set_global_alpha(0.45);
            for (dx, dy) in [(7.0, 7.0), (T - 7.0, 7.0), (7.0, T - 7.0), (T - 7.0, T - 7.0)] {
                blob(ctx, dark, x0 + dx, y0 + dy, 1.9, 1.9);
                blob(ctx, light, x0 + dx - 0.5, y0 + dy - 0.6, 0.8, 0.7);
            }
        }
    }
    ctx.set_global_alpha(1.0);
    ctx.set_line_cap("butt");
}

/// The lines between floor cells.
pub(super) fn draw_seams(ctx: &CanvasRenderingContext2d, th: &Theme) {
    let (w, h) = (W as f64 * T, H as f64 * T);
    ctx.begin_path();
    for k in 1..W {
        let x = OX + k as f64 * T;
        ctx.move_to(x, OY);
        ctx.line_to(x, OY + h);
    }
    for k in 1..H {
        let y = OY + k as f64 * T;
        ctx.move_to(OX, y);
        ctx.line_to(OX + w, y);
    }
    ctx.set_stroke_style_str(th.seam);
    ctx.set_line_width(1.0);
    ctx.stroke();
}

/// The lake's raft: bamboo poles lying across, two to a row, each lit along its
/// top and dark under it, with a knot now and then. No ropes: drawn across a row
/// they passed for sticks standing on the raft.
pub(super) fn draw_raft(ctx: &CanvasRenderingContext2d, th: &Theme) {
    let w = W as f64 * T;
    let half = T / 2.0;
    for k in 0..2 * H {
        let y = OY + k as f64 * half;
        rect(ctx, "rgba(200,255,220,0.11)", OX, y + 3.0, w, 3.0);
        rect(ctx, "rgba(4,14,8,0.45)", OX, y + half - 3.0, w, 3.0);
        let mut x = 30.0 + (cell_hash(k as usize, 29) % 90) as f64;
        while x < w - 20.0 {
            rect(ctx, th.seam, OX + x, y + 2.5, 2.0, half - 5.0);
            x += 120.0 + (cell_hash(x as usize ^ (k as usize * 977), 31) % 90) as f64;
        }
    }
}

/// Moss on the old raft: a few soft green patches in the gaps between its poles,
/// more often on the edge of a hole, where the water is, than out on the raft.
/// Never where a floor thing lies (`draw_decor`), nor on the holes themselves.
pub(super) fn draw_moss(ctx: &CanvasRenderingContext2d, tiles: &[Tile]) {
    let hole = |tx: i32, ty: i32| (0..W).contains(&tx) && (0..H).contains(&ty) && tiles[(ty * W + tx) as usize] == Tile::Wall;
    for c in 0..tiles.len() {
        let (tx, ty) = cell_grid(c);
        if hole(tx, ty) || cell_hash(c, 5).is_multiple_of(13) {
            continue;
        }
        // toward the hole beside it, if there is one
        let by = [(0, -1), (0, 1), (-1, 0), (1, 0)].into_iter().find(|&(dx, dy)| hole(tx + dx, ty + dy));
        let r = cell_hash(c, 83);
        if !r.is_multiple_of(if by.is_some() { 2 } else { 7 }) {
            continue;
        }
        let (x0, y0) = (OX + tx as f64 * T, OY + ty as f64 * T);
        let (cx, cy) = match by {
            Some((0, -1)) => (x0 + 12.0 + (r >> 4) as f64 % 24.0, y0 + 7.0),
            Some((0, 1)) => (x0 + 12.0 + (r >> 4) as f64 % 24.0, y0 + T - 6.0),
            Some((-1, _)) => (x0 + 9.0, y0 + T / 2.0 * ((r >> 4) % 2) as f64 + T / 4.0),
            Some(_) => (x0 + T - 9.0, y0 + T / 2.0 * ((r >> 4) % 2) as f64 + T / 4.0),
            None => (x0 + 10.0 + (r >> 4) as f64 % 28.0, y0 + T / 2.0 * ((r >> 6) % 2) as f64),
        };
        let size = 1.05 + ((r >> 9) % 5) as f64 * 0.12;
        for (k, (dx, dy, rx, ry)) in [(0.0, 0.0, 7.0, 4.0), (-6.0, 1.0, 5.0, 3.2), (6.5, 0.5, 5.5, 3.4), (2.0, -2.0, 4.0, 2.8)].into_iter().enumerate() {
            if k == 3 && r & 1 == 1 {
                continue;
            }
            blob(ctx, "rgba(88,138,50,0.95)", cx + dx * size, cy + dy * size, rx * size, ry * size);
        }
        for (dx, dy, rr) in [(-2.0, -1.0, 1.6), (3.0, -0.5, 1.3), (-6.0, 0.5, 1.1)] {
            blob(ctx, "rgba(168,214,96,0.9)", cx + dx * size, cy + dy * size, rr * size, rr * size);
        }
    }
}

/// The lake's walls: holes in the raft down to the water, one pool where holes
/// meet. The water is one clear lake under the whole board, light at its top left
/// and deeper at its bottom right (`th.wall`): pebbles show on its bottom, two
/// broad bands of sky lie across it, and the side of the raft's last pole shows
/// upside down in it. Under every edge the raft's shadow. The fish and the water
/// lilies come each frame (`ambient::water`). Crates were mirrored in it too, and
/// looked like boxes sunk in the lake.
pub(super) fn draw_holes(ctx: &CanvasRenderingContext2d, th: &Theme, tiles: &[Tile]) {
    let hole = |tx: i32, ty: i32| (0..W).contains(&tx) && (0..H).contains(&ty) && tiles[(ty * W + tx) as usize] == Tile::Wall;
    let cells: Vec<(usize, i32, i32)> = (0..tiles.len())
        .filter(|&c| tiles[c] == Tile::Wall)
        .map(|c| {
            let (tx, ty) = cell_grid(c);
            (c, tx, ty)
        })
        .collect();
    if cells.is_empty() {
        return;
    }
    let (w, h) = (W as f64 * T, H as f64 * T);
    ctx.save();
    ctx.begin_path();
    for &(_, tx, ty) in &cells {
        add_rect(ctx, tx as f64, ty as f64, tx as f64 + 1.0, ty as f64 + 1.0);
    }
    ctx.clip();
    let water = ctx.create_linear_gradient(OX, OY, OX + w, OY + h);
    for (i, c) in th.wall.iter().enumerate() {
        let _ = water.add_color_stop(i as f32 / 2.0, c);
    }
    ctx.set_fill_style_canvas_gradient(&water);
    ctx.fill_rect(OX, OY, w, h);
    // pebbles on the bottom, then the water over them again, thinly
    for &(c, tx, ty) in &cells {
        for k in 0..3 {
            let r = cell_hash(c * 3 + k, 67);
            let (x, y) = (OX + (tx as f64 + 0.15 + (r % 70) as f64 / 100.0) * T, OY + (ty as f64 + 0.3 + ((r >> 8) % 60) as f64 / 100.0) * T);
            let (rx, ry) = (4.0 + ((r >> 16) % 5) as f64, 3.0 + ((r >> 20) % 3) as f64);
            blob(ctx, ["#557f71", "#6f9a8a", "#466f63"][(r >> 24) as usize % 3], x, y, rx, ry);
            blob(ctx, "rgba(220,255,240,0.35)", x - rx * 0.25, y - ry * 0.35, rx * 0.45, ry * 0.35);
        }
    }
    ctx.set_global_alpha(0.28);
    ctx.set_fill_style_canvas_gradient(&water);
    ctx.fill_rect(OX, OY, w, h);
    ctx.set_global_alpha(1.0);
    let sky = ctx.create_linear_gradient(OX, OY, OX + h, OY + h);
    for (at, a) in [(0.14, 0.0), (0.22, 0.2), (0.3, 0.0), (0.55, 0.0), (0.63, 0.15), (0.71, 0.0)] {
        let _ = sky.add_color_stop(at, &format!("rgba(255,255,255,{a})"));
    }
    ctx.set_fill_style_canvas_gradient(&sky);
    ctx.fill_rect(OX, OY, w, h);
    // the mirror: the side of the raft's last pole, upside down under the water line
    const POLE: f64 = 6.0;
    for &(_, tx, ty) in &cells {
        if !hole(tx, ty - 1) {
            rect(ctx, "rgba(67,60,27,0.34)", OX + tx as f64 * T, OY + ty as f64 * T + POLE, T, POLE);
        }
    }
    // a glint or two on the water
    ctx.begin_path();
    for &(c, tx, ty) in &cells {
        let r = cell_hash(c, 53);
        let (x, y) = (OX + (tx as f64 + 0.2 + (r % 30) as f64 / 100.0) * T, OY + (ty as f64 + 0.55 + ((r >> 8) % 25) as f64 / 100.0) * T);
        ctx.move_to(x, y);
        ctx.quadratic_curve_to(x + 6.0, y - 2.5, x + 12.0, y);
    }
    ctx.set_stroke_style_str("rgba(255,255,255,0.5)");
    ctx.set_line_width(1.6);
    ctx.stroke();
    // a paper lantern at the water's edge: its light lies in the water below it,
    // a warm glow and broken streaks, shorter and fainter further down
    let lit = lanterns(tiles);
    for &(_, tx, ty) in cells.iter().filter(|&&(_, tx, ty)| ty > 0 && lit.contains(&(((ty - 1) * W + tx) as usize))) {
        let (x0, y0) = (OX + tx as f64 * T, OY + ty as f64 * T);
        let cx = x0 + T / 2.0;
        if let Ok(glow) = ctx.create_radial_gradient(cx, y0 + T * 0.3, 2.0, cx, y0 + T * 0.3, T * 0.62) {
            let _ = glow.add_color_stop(0.0, "rgba(255,212,140,0.6)");
            let _ = glow.add_color_stop(1.0, "rgba(255,200,120,0)");
            ctx.set_fill_style_canvas_gradient(&glow);
            ctx.fill_rect(x0, y0, T, T);
        }
        ctx.set_line_cap("round");
        for k in 0..5 {
            let r = cell_hash((ty * W + tx) as usize * 5 + k, 73);
            let y = y0 + POLE + 6.0 + k as f64 * 7.0;
            let half = T * (0.26 - k as f64 * 0.04);
            let shift = (r % 9) as f64 - 4.0;
            ctx.begin_path();
            ctx.move_to(cx - half + shift, y);
            ctx.line_to(cx + half + shift, y);
            ctx.set_stroke_style_str(&format!("rgba(255,222,160,{:.2})", 0.95 - k as f64 * 0.15));
            ctx.set_line_width(3.0 - k as f64 * 0.35);
            ctx.stroke();
        }
        ctx.set_line_cap("butt");
    }
    // the side of the raft's last pole along the far edge, its shadow on the water,
    // and a thinner shadow under the side edges
    for &(_, tx, ty) in &cells {
        let (x0, y0) = (OX + tx as f64 * T, OY + ty as f64 * T);
        if !hole(tx, ty - 1) {
            let shade = ctx.create_linear_gradient(0.0, y0 + POLE, 0.0, y0 + POLE + 11.0);
            let _ = shade.add_color_stop(0.0, "rgba(4,46,38,0.36)");
            let _ = shade.add_color_stop(1.0, "rgba(4,46,38,0)");
            ctx.set_fill_style_canvas_gradient(&shade);
            ctx.fill_rect(x0, y0 + POLE, T, 11.0);
            rect(ctx, th.seam, x0, y0, T, POLE);
            rect(ctx, INK, x0, y0 + POLE - 1.0, T, 1.2);
        }
        if !hole(tx - 1, ty) {
            rect(ctx, "rgba(4,46,38,0.28)", x0, y0, 4.0, T);
        }
        if !hole(tx + 1, ty) {
            rect(ctx, "rgba(4,46,38,0.16)", x0 + T - 3.0, y0, 3.0, T);
        }
    }
    ctx.restore();
    // the raft's cut edge round each pool, in ink
    ctx.begin_path();
    for &(_, tx, ty) in &cells {
        let (x0, y0) = (OX + tx as f64 * T, OY + ty as f64 * T);
        for (dx, dy, (ax, ay, bx, by)) in [(0, -1, (0.0, 0.0, T, 0.0)), (0, 1, (0.0, T, T, T)), (-1, 0, (0.0, 0.0, 0.0, T)), (1, 0, (T, 0.0, T, T))] {
            if !hole(tx + dx, ty + dy) {
                ctx.move_to(x0 + ax, y0 + ay);
                ctx.line_to(x0 + bx, y0 + by);
            }
        }
    }
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(2.2);
    ctx.stroke();
}

/// The desert's sand: faint ripples and a few pebbles.
pub(super) fn draw_sand(ctx: &CanvasRenderingContext2d, th: &Theme) {
    let spot = |c: usize| {
        let r = cell_hash(c, 41);
        let (tx, ty) = cell_grid(c);
        let at = pos(tx as f64 + 0.1 + (r % 25) as f64 / 100.0, ty as f64 + 0.25 + ((r >> 8) % 50) as f64 / 100.0);
        (r, at)
    };
    // one path for all the ripples: nothing in this loop may begin another
    ctx.begin_path();
    for (r, (x, y)) in (0..CELLS).map(spot) {
        if r.is_multiple_of(3) {
            for (dx, dy) in [(0.0, 0.0), (7.0, 6.0)] {
                ctx.move_to(x + dx, y + dy);
                ctx.quadratic_curve_to(x + dx + 7.0, y + dy - 4.0, x + dx + 14.0, y + dy);
                ctx.quadratic_curve_to(x + dx + 21.0, y + dy + 4.0, x + dx + 27.0, y + dy);
            }
        }
    }
    ctx.set_stroke_style_str(th.seam);
    ctx.set_line_width(1.3);
    ctx.stroke();
    for (r, (x, y)) in (0..CELLS).map(spot) {
        if !r.is_multiple_of(3) && r % 17 == 1 {
            for (dx, dy, s) in [(6.0, 0.0, 2.4), (12.0, 3.0, 1.6)] {
                blob(ctx, th.decor, x + dx, y + dy, s, s * 0.75);
            }
        }
    }
}

/// Grass tufts, snow glints or nail heads on some floor cells.
pub(super) fn draw_decor(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize) {
    for c in 0..CELLS {
        let r = cell_hash(c, 5);
        let (tx, ty) = cell_grid(c);
        let (gx, gy) = (tx as f64 + 0.3 + (r % 40) as f64 / 100.0, ty as f64 + 0.3 + ((r >> 8) % 40) as f64 / 100.0);
        let (x, y) = pos(gx, gy);
        if let Some(sheet) = art(kind) {
            // fewer on the pale floors of the lake and the desert
            let every = match base(kind) {
                JUNGLE => 7,
                MEADOW => 10,
                _ => 13,
            };
            if r.is_multiple_of(every) {
                let side = 24.0;
                let things = floor_things(kind);
                sprites::draw(ctx, sheet, ART_FLOOR + things[(r / every) as usize % things.len()], false, (x - side / 2.0, y - side / 2.0, side, side));
            }
            continue;
        }
        // the raft and the sand have their own details, painted with the floor
        if base(kind) == LAKE || base(kind) == DESERT {
            continue;
        }
        match (vector_kind(kind), r % 9) {
            (0, 0 | 1) => {
                ctx.begin_path();
                for (dx, tip) in [(-2.6, -3.2), (0.0, -0.4), (2.6, 2.6)] {
                    ctx.move_to(x + dx, y);
                    ctx.line_to(x + dx + tip * 0.4, y - 5.0);
                }
                ctx.set_stroke_style_str(th.decor);
                ctx.set_line_width(1.3);
                ctx.stroke();
            }
            (0, 2) => {
                for k in 0..4 {
                    let a = k as f64 * FRAC_PI_2 + 0.4;
                    blob(ctx, "#ffffff", x + a.cos() * 2.2, y + a.sin() * 1.8, 1.8, 1.5);
                }
                blob(ctx, GOLD, x, y, 1.3, 1.2);
            }
            (1, 0 | 1) => star(ctx, x, y, 3.0, 4, th.decor, 0.0),
            (1, 2) => {
                oval(ctx, x, y, 5.5, 3.5, 0.0);
                ctx.set_fill_style_str("#ffffff");
                ctx.fill();
                ctx.set_stroke_style_str(th.seam);
                ctx.set_line_width(1.0);
                ctx.stroke();
            }
            (2, 0 | 1) => {
                blob(ctx, th.decor, x - 3.5, y, 1.1, 1.0);
                blob(ctx, th.decor, x + 3.5, y, 1.1, 1.0);
            }
            (2, 2) => blob(ctx, "rgba(90,70,40,0.07)", x, y, 7.0, 4.5),
            (3, 0) => {
                // a glowing crack in the rock
                let flip = if r & 512 == 0 { 1.0 } else { -1.0 };
                ctx.begin_path();
                ctx.move_to(x - 7.0, y - 2.0 * flip);
                ctx.line_to(x - 2.0, y + 1.5 * flip);
                ctx.line_to(x + 2.0, y - 1.5 * flip);
                ctx.line_to(x + 7.0, y + 2.0 * flip);
                ctx.set_line_cap("round");
                ctx.set_stroke_style_str("#7a3a22");
                ctx.set_line_width(3.4);
                ctx.stroke();
                ctx.set_stroke_style_str(th.decor);
                ctx.set_line_width(1.6);
                ctx.stroke();
                ctx.set_line_cap("butt");
            }
            (3, 2) => {
                for (dx, dy, s) in [(-3.0, 0.0, 2.4), (2.0, -1.5, 1.8), (2.5, 2.0, 1.4)] {
                    oval(ctx, x + dx, y + dy, s, s * 0.8, 0.0);
                    inked(ctx, "#a59a90", 1.0);
                }
            }
            _ => {}
        }
    }
}

/// Which of a sheet's three walls stands on cell `c`: mostly the first, plain
/// one, some the second, a few the third.
pub(super) fn wall_art(c: usize) -> usize {
    [0, 0, 0, 1, 1, 2][cell_hash(c, 11) as usize % 6]
}

pub(super) fn draw_wall(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize, c: usize) {
    if base(kind) == LAKE {
        return; // a hole in the raft, painted with the floor (`draw_holes`)
    }
    let (tx, ty) = cell_grid(c);
    let (x0, y0) = (tx as f64 + 0.02, ty as f64 + 0.02);
    let (x1, y1) = (tx as f64 + 0.98, ty as f64 + 0.98);
    let r = cell_hash(c, 11);
    if let Some(sheet) = art(kind) {
        return art_block(ctx, sheet, look(sheet, wall_art(c), c), (x0, y0, x1, y1), WALL_H);
    }
    block(ctx, (x0, y0, x1, y1), 0.0, WALL_H, [th.wall[0], th.wall[1]]);
    let (xm, ym) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    match vector_kind(kind) {
        PLAIN => {}
        0 => {
            // leaves on the hedge
            let o = (r % 3) as f64 * 0.06;
            for (gx, z, a) in [(0.2 + o, 6.0, 0.4), (0.55 + o, 12.0, -0.3), (0.85 - o, 5.0, 0.2)] {
                let (x, y) = pos3(x0 + gx * (x1 - x0), y1, z);
                oval(ctx, x, y, 3.4, 2.0, a);
                ctx.set_fill_style_str(th.wall[2]);
                ctx.fill();
            }
            for (gx, gy) in [(0.25, 0.3), (0.7, 0.22), (0.35, 0.72), (0.78, 0.66)] {
                let (x, y) = pos3(x0 + gx * (x1 - x0), y0 + gy * (y1 - y0), WALL_H);
                ctx.begin_path();
                let _ = ctx.arc(x, y, 3.2, PI * 1.1, PI * 1.9);
                ctx.set_stroke_style_str(th.wall[2]);
                ctx.set_line_width(1.5);
                ctx.stroke();
            }
            if r.is_multiple_of(4) {
                let (x, y) = pos3(xm, ym, WALL_H);
                for k in 0..5 {
                    let a = k as f64 / 5.0 * TAU;
                    oval(ctx, x + a.cos() * 3.2, y + a.sin() * 3.2, 2.4, 2.0, a);
                    inked(ctx, "#ffffff", 1.0);
                }
                blob(ctx, GOLD, x, y, 2.0, 2.0);
            }
        }
        1 => {
            // glints on the ice
            let o = (r % 3) as f64 * 0.08;
            patch(ctx, [(x0 + 0.12 + o, y1, 3.0), (x0 + 0.24 + o, y1, 3.0), (x0 + 0.36 + o, y1, WALL_H - 3.0), (x0 + 0.24 + o, y1, WALL_H - 3.0)], "rgba(255,255,255,0.8)");
            patch(ctx, [(x0 + 0.32 + o, y1, 3.0), (x0 + 0.37 + o, y1, 3.0), (x0 + 0.47 + o, y1, 14.0), (x0 + 0.42 + o, y1, 14.0)], "rgba(255,255,255,0.7)");
            let (x, y) = pos3(x0 + 0.32, y0 + 0.3, WALL_H);
            oval(ctx, x, y, 8.0, 4.0, -0.6);
            ctx.set_fill_style_str("rgba(255,255,255,0.9)");
            ctx.fill();
            blob(ctx, "rgba(255,255,255,0.9)", x + 9.0, y - 4.0, 2.0, 2.0);
        }
        3 => {
            // basalt with a glowing crack down the front
            let o = (r % 3) as f64 * 0.1;
            let pts = [(0.22 + o, 2.0), (0.36 + o, 7.0), (0.27 + o, 11.5), (0.42 + o, WALL_H - 1.0)];
            ctx.begin_path();
            for (k, &(gx, z)) in pts.iter().enumerate() {
                let (x, y) = pos3(x0 + gx * (x1 - x0), y1, z);
                if k == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
            let (x, y) = pos3(x0 + (0.42 + o) * (x1 - x0), y0 + 0.62, WALL_H);
            ctx.line_to(x + 4.0, y - 3.0);
            ctx.line_to(x + 9.0, y - 1.0);
            ctx.set_line_cap("round");
            ctx.set_stroke_style_str(INK);
            ctx.set_line_width(3.6);
            ctx.stroke();
            ctx.set_stroke_style_str("#ff7a2c");
            ctx.set_line_width(1.8);
            ctx.stroke();
            ctx.set_line_cap("butt");
            // a lighter facet on the top
            patch(ctx, [(x0 + 0.1, y0 + 0.1, WALL_H), (x0 + 0.5, y0 + 0.1, WALL_H), (x0 + 0.3, y0 + 0.36, WALL_H), (x0 + 0.1, y0 + 0.4, WALL_H)], "rgba(255,255,255,0.22)");
            if r.is_multiple_of(3) {
                let (x, y) = pos3(x0 + 0.72, y0 + 0.3, WALL_H);
                blob(ctx, GOLD, x, y, 1.6, 1.4);
            }
        }
        _ => {
            // a little server rack: vents, slots and a light
            ctx.begin_path();
            for z in [7.0, 12.5] {
                let (a, b) = (pos3(x0 + 0.14, y1, z), pos3(x0 + 0.62, y1, z));
                ctx.move_to(a.0, a.1);
                ctx.line_to(b.0, b.1);
            }
            for k in 0..3 {
                let gy = y0 + 0.36 + k as f64 * 0.14;
                let (a, b) = (pos3(x0 + 0.3, gy, WALL_H), pos3(x1 - 0.3, gy, WALL_H));
                ctx.move_to(a.0, a.1);
                ctx.line_to(b.0, b.1);
            }
            ctx.set_stroke_style_str(th.wall[2]);
            ctx.set_line_width(2.0);
            ctx.stroke();
            let (x, y) = pos3(x0 + 0.82, y1, 9.5);
            let lit = !r.is_multiple_of(3);
            circle(ctx, x, y, 2.0);
            inked(ctx, if lit { "#7ccf5a" } else { "#e2a92a" }, 1.0);
            for (gx, gy) in [(0.12, 0.12), (0.88, 0.12), (0.88, 0.88), (0.12, 0.88)] {
                let (x, y) = pos3(x0 + gx * (x1 - x0), y0 + gy * (y1 - y0), WALL_H);
                blob(ctx, th.wall[2], x, y, 1.7, 1.7);
            }
        }
    }
}

/// A crate, `sink` (0..1) of the way into the floor.
pub(super) fn draw_crate(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize, c: usize, sink: f64) {
    let (tx, ty) = cell_grid(c);
    let (x0, y0, x1, y1) = (tx as f64 + 0.1, ty as f64 + 0.1, tx as f64 + 0.9, ty as f64 + 0.9);
    let h = CRATE_H * (1.0 - sink);
    if h < 1.0 {
        return;
    }
    if let Some(sheet) = art(kind) {
        let n = if base(kind) == LAKE { lake_crate(c) } else { ART_CRATES + cell_hash(c, 7) as usize % 2 };
        return art_block(ctx, sheet, look(sheet, n, c), (x0, y0, x1, y1), h);
    }
    block(ctx, (x0, y0, x1, y1), 0.0, h, [th.crate_[0], th.crate_[1]]);
    let (xm, ym) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    match vector_kind(kind) {
        PLAIN => {
            // a frame round the lid
            let (l, t) = pos3(x0 + 0.13, y0 + 0.13, h);
            ctx.set_stroke_style_str(th.trim);
            ctx.set_line_width(1.5);
            ctx.stroke_rect(l, t, (x1 - x0 - 0.26) * T, (y1 - y0 - 0.26) * T);
        }
        0 => {
            // planks: a seam across the front, two across the lid, a brace
            ctx.begin_path();
            for (a, b) in [
                (pos3(x0, y1, h / 2.0), pos3(x1, y1, h / 2.0)),
                (pos3(x0, y0 + 0.27, h), pos3(x1, y0 + 0.27, h)),
                (pos3(x0, y0 + 0.53, h), pos3(x1, y0 + 0.53, h)),
                (pos3(x0 + 0.08, y0 + 0.08, h), pos3(x1 - 0.08, y1 - 0.08, h)),
            ] {
                ctx.move_to(a.0, a.1);
                ctx.line_to(b.0, b.1);
            }
            ctx.set_stroke_style_str(th.trim);
            ctx.set_line_width(1.3);
            ctx.stroke();
        }
        1 => {
            // a ribbon round the gift, tied in a bow on top
            let w = 0.07;
            patch(ctx, [(x0, ym - w, h), (x1, ym - w, h), (x1, ym + w, h), (x0, ym + w, h)], th.trim);
            patch(ctx, [(xm - w, y0, h), (xm + w, y0, h), (xm + w, y1, h), (xm - w, y1, h)], th.trim);
            patch(ctx, [(xm - w, y1, 0.0), (xm + w, y1, 0.0), (xm + w, y1, h), (xm - w, y1, h)], th.trim);
            let (x, y) = pos3(xm, ym, h);
            oval(ctx, x - 4.5, y - 1.5, 4.5, 3.0, 0.5);
            inked(ctx, th.trim, 1.3);
            oval(ctx, x + 4.5, y - 1.5, 4.5, 3.0, -0.5);
            inked(ctx, th.trim, 1.3);
            circle(ctx, x, y, 2.2);
            inked(ctx, th.trim, 1.2);
        }
        3 => {
            // an ore crate: iron bands and glowing nuggets on the lid
            let w = 0.06;
            for gx in [x0 + 0.14, x1 - 0.14] {
                patch(ctx, [(gx - w, y0, h), (gx + w, y0, h), (gx + w, y1, h), (gx - w, y1, h)], th.trim);
                patch(ctx, [(gx - w, y1, 0.0), (gx + w, y1, 0.0), (gx + w, y1, h), (gx - w, y1, h)], th.trim);
            }
            for (gx, gy, color) in [(xm - 0.08, ym - 0.06, "#ff7a2c"), (xm + 0.12, ym + 0.08, GOLD)] {
                let (x, y) = pos3(gx, gy, h);
                star(ctx, x, y, 3.6, 4, color, 1.1);
            }
        }
        _ => {
            // tape along the lid and down the front, and a label
            let w = 0.09;
            patch(ctx, [(xm - w, y0, h), (xm + w, y0, h), (xm + w, y1, h), (xm - w, y1, h)], th.trim);
            patch(ctx, [(xm - w, y1, 0.0), (xm + w, y1, 0.0), (xm + w, y1, h), (xm - w, y1, h)], th.trim);
            if h > 10.0 {
                patch(ctx, [(x0 + 0.06, y1, h - 10.0), (x0 + 0.22, y1, h - 10.0), (x0 + 0.22, y1, h - 4.0), (x0 + 0.06, y1, h - 4.0)], "#fffaf0");
            }
        }
    }
}

pub(super) fn draw_break(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize, c: usize, t: f64) {
    if t < 0.5 {
        ctx.set_global_alpha(1.0 - t * 2.0);
        draw_crate(ctx, th, kind, c, t * 1.6);
        ctx.set_global_alpha(1.0);
    }
    let (gx, gy) = cell_center(c);
    let (cx, cy) = pos3(gx, gy, 10.0);
    if kind == FARM {
        draw_crops(ctx, c, t);
    }
    ctx.set_global_alpha((1.0 - t).clamp(0.0, 1.0));
    for i in 0..6 {
        let a = i as f64 / 6.0 * TAU + c as f64;
        let d = t * 30.0;
        let (x, y) = (cx + a.cos() * d, cy + a.sin() * d * 0.7 - t * 22.0 + t * t * 34.0);
        let s = 4.5 * (1.0 - t * 0.4);
        let rot = t * 6.0 + i as f64;
        let pts: Vec<(f64, f64)> = (0..4)
            .map(|k| {
                let b = rot + k as f64 * FRAC_PI_2;
                (x + b.cos() * s, y + b.sin() * s * 0.8)
            })
            .collect();
        poly(ctx, &pts);
        inked(ctx, th.crate_[i % 3], 1.8);
    }
    ctx.set_global_alpha(1.0);
}

