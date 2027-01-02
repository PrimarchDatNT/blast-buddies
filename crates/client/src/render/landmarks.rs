//! Landmarks: walls that fill a square of 2×2 or 3×3 cells, apart from all other walls,
//! are one building: the meadow's fountain, the farm's windmill, barn, house, sheepfold
//! and duck pond. To the rules they are walls like any other.
//!
//! A building is one picture (art-direction/cutout/farm_paint.py), no taller over its
//! cells than a wall, so that it hides no more behind it than walls do. Each row of the
//! board draws its own slice, kept with the row's other blocks; only what moves (sails,
//! water, animals) is drawn every frame, after the building's front row.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum What {
    Fountain,
    Mill,
    Barn,
    House,
    Fold,
    Pond,
}

/// The cells of the `Landmarks` sheet: the buildings in the order of `What`, then these.
const SAILS: usize = 6;
/// The fence in front of the sheep.
const FOLD_FRONT: usize = 7;

/// The cells of the `Critters` sheet; what grows in the crates comes after the animals.
const SHEEP: usize = 0;
const DUCK: usize = 1;
const HEN: usize = 2;
const CROPS: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Landmark {
    pub(super) what: What,
    /// Its top left cell.
    pub(super) x: i32,
    pub(super) y: i32,
}

/// What a cell of a row shows of a landmark.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Part {
    None,
    /// The left end of this row of it, counted from its back: all of the slice is
    /// drawn from here.
    Slice(What, u8),
    /// Another cell of that slice.
    Taken,
}

/// The blocks of a layer, and the landmarks some of its walls are.
pub(super) struct Blocks<'a> {
    tiles: &'a [Tile],
    pub(super) built: Vec<Landmark>,
}

impl What {
    /// How many cells it has each way.
    pub(super) fn n(self) -> i32 {
        if matches!(self, What::Fountain | What::Mill) { 3 } else { 2 }
    }
}

impl<'a> Blocks<'a> {
    /// Without the pictures of the landmarks, their cells are walls like the rest.
    pub(super) fn of(kind: usize, tiles: &'a [Tile]) -> Blocks<'a> {
        let built = if sprites::loaded(Sheet::Landmarks) { landmarks(kind, tiles) } else { Vec::new() };
        Blocks { tiles, built }
    }

    pub(super) fn row(&self, ty: i32) -> RowTiles {
        let from = (ty * W) as usize;
        std::array::from_fn(|tx| {
            let l = self.built.iter().find(|l| l.covers(tx as i32, ty));
            let part = l.map_or(Part::None, |l| if l.x == tx as i32 { Part::Slice(l.what, (ty - l.y) as u8) } else { Part::Taken });
            (self.tiles[from + tx], part)
        })
    }
}

/// The landmarks of a map of `kind`, from the back left on. The farm's smaller ones are
/// a barn, a house, a fold and a pond, and so on round.
pub(super) fn landmarks(kind: usize, tiles: &[Tile]) -> Vec<Landmark> {
    let mut built = Vec::new();
    if !matches!(base(kind), MEADOW | FARM) {
        return built;
    }
    let wall = |x: i32, y: i32| in_bounds(x, y) && tiles[idx(x, y)] == Tile::Wall;
    let mut small = [What::Barn, What::House, What::Fold, What::Pond].into_iter().cycle();
    for (x, y) in (0..CELLS).map(cell_grid) {
        // the top left corner of something
        if !wall(x, y) || wall(x - 1, y) || wall(x, y - 1) {
            continue;
        }
        let n = (x..).take_while(|&x| wall(x, y)).count() as i32;
        let whole = (0..n * n).all(|k| wall(x + k % n, y + k / n));
        let apart = (0..n).all(|k| !wall(x + k, y - 1) && !wall(x + k, y + n) && !wall(x - 1, y + k) && !wall(x + n, y + k));
        if !whole || !apart {
            continue;
        }
        let what = match (base(kind), n) {
            (MEADOW, 3) => What::Fountain,
            (FARM, 3) => What::Mill,
            (FARM, 2) => small.next().expect("they go round"),
            _ => continue,
        };
        built.push(Landmark { what, x, y });
    }
    built
}

/// Row `row` of a landmark, its left cell at (x, y).
pub(super) fn draw_slice(ctx: &CanvasRenderingContext2d, what: What, row: u8, (x, y): (i32, i32)) {
    let l = Landmark { what, x, y: y - row as i32 };
    let (left, top, side) = l.frame();
    let Some((img, sx, sy, cell)) = sprites::cell(Sheet::Landmarks, what as usize, false) else { return };
    let row = row as f64;
    // a little of the next row too, which is drawn over it: no seam between them
    let (from, to) = (row * T, if row as i32 + 1 == what.n() { side } else { (row + 1.0) * T + 1.5 });
    let k = cell / side;
    heroes::smooth(ctx, "high");
    let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &img, sx, sy + from * k, cell, (to - from) * k, left, top + from, side, to - from,
    );
}

/// Something that goes to and fro between two spots, resting at each: how far over it is
/// (0..1), which way it looks (1 or -1, in between while it turns) and how fast it goes (0..1).
fn to_and_fro(t: f64) -> (f64, f64, f64) {
    let t = t.rem_euclid(1.0);
    // over, rest, back, rest; it turns at the end of each rest
    let (leg, way) = if t < 0.5 { (t * 2.0, 1.0) } else { (t * 2.0 - 1.0, -1.0) };
    let go = (leg / 0.56).min(1.0);
    let over = crate::rig::smooth(go);
    let turn = 1.0 - 2.0 * ((leg - 0.94) / 0.06).clamp(0.0, 1.0);
    (if way > 0.0 { over } else { 1.0 - over }, way * turn, if go < 1.0 { (go * PI).sin() } else { 0.0 })
}

impl Landmark {
    pub(super) fn n(&self) -> i32 {
        self.what.n()
    }

    pub(super) fn covers(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.n()).contains(&x) && (self.y..self.y + self.n()).contains(&y)
    }

    /// Where its picture goes: left, top and side. It stands on the front edge of its
    /// cells and is a wall's height taller than they are deep.
    fn frame(&self) -> (f64, f64, f64) {
        let n = self.n() as f64;
        let side = n * T + WALL_H;
        let (x, y) = pos(self.x as f64 + n / 2.0, self.y as f64);
        (x - side / 2.0, y - WALL_H, side)
    }

    /// The ground round a landmark of nine cells, which lies in the floor: paving
    /// round the fountain, trodden earth round the mill.
    pub(super) fn draw_yard(&self, ctx: &CanvasRenderingContext2d, kind: usize) {
        if self.n() < 3 {
            return;
        }
        let (x0, y0) = pos(self.x as f64 - 1.0, self.y as f64 - 1.0);
        let side = 5.0 * T;
        let (edge, [light, dark], seam) = if base(kind) == FARM { ("#c08a4e", ["#e8c282", "#dfb572"], "#cc9f5e") } else { ("#d8a06a", ["#fbe6c4", "#f6d9b0"], "#e6bf8e") };
        rrect(ctx, x0 + 3.0, y0 + 3.0, side - 6.0, side - 6.0, 16.0);
        ctx.set_fill_style_str(dark);
        ctx.fill();
        ctx.save();
        ctx.clip();
        ctx.begin_path();
        // tiles of half a cell laid like bricks
        let h = T / 2.0;
        for row in 0..10 {
            for k in 0..6 {
                let x = x0 + (k as f64 * 2.0 - (row % 2) as f64) * h;
                if (row + k) % 2 == 0 {
                    ctx.rect(x, y0 + row as f64 * h, 2.0 * h, h);
                }
            }
        }
        ctx.set_fill_style_str(light);
        ctx.fill();
        ctx.begin_path();
        for row in 0..10 {
            let y = y0 + row as f64 * h;
            ctx.move_to(x0, y);
            ctx.line_to(x0 + side, y);
            for k in 0..6 {
                let x = x0 + (k as f64 * 2.0 - (row % 2) as f64) * h;
                ctx.move_to(x, y);
                ctx.line_to(x, y + h);
            }
        }
        ctx.set_stroke_style_str(seam);
        ctx.set_line_width(1.2);
        ctx.stroke();
        ctx.restore();
        rrect(ctx, x0 + 3.0, y0 + 3.0, side - 6.0, side - 6.0, 16.0);
        ctx.set_stroke_style_str(edge);
        ctx.set_line_width(3.0);
        ctx.stroke();
    }

    /// What moves on it: a few small pictures and strokes, no gradient and no clip.
    pub(super) fn draw_moving(&self, ctx: &CanvasRenderingContext2d, time: f64) {
        let (left, top, side) = self.frame();
        match self.what {
            What::Mill => {
                ctx.save();
                let _ = ctx.translate(left + side / 2.0, top + MILL_AXLE);
                let _ = ctx.rotate((time / 11_000.0).fract() * TAU);
                sprites::draw(ctx, Sheet::Landmarks, SAILS, false, (-side / 2.0, -side / 2.0, side, side));
                ctx.restore();
            }
            What::Fountain => fountain(ctx, (left, top), time),
            What::Fold => {
                // (who, from, to, how long there and back, where in it, size)
                let flock = [
                    (HEN, (36.0, 44.0), (80.0, 43.0), 9_000.0, 0.3, 18.0),
                    (SHEEP, (82.0, 69.0), (38.0, 66.0), 14_000.0, 0.1, 34.0),
                    (SHEEP, (34.0, 90.0), (78.0, 91.0), 17_000.0, 0.55, 34.0),
                ];
                for (who, a, b, long, at, size) in flock {
                    let (k, way, speed) = to_and_fro(time / long + at);
                    let way = if b.0 < a.0 { -way } else { way };
                    let (x, y) = (left + a.0 + (b.0 - a.0) * k, top + a.1 + (b.1 - a.1) * k);
                    // it hops a little as it goes, and grazes at rest
                    let hop = (time / 130.0).sin().abs() * 2.2 * speed;
                    let graze = if speed == 0.0 { (time / 420.0 + at * 9.0).sin().max(0.0) * 0.16 } else { 0.0 };
                    critter(ctx, who, (x, y), size, way, (hop, graze));
                }
                sprites::draw(ctx, Sheet::Landmarks, FOLD_FRONT, false, (left, top, side, side));
            }
            What::Pond => {
                // round the pond one behind the other, and a smaller one the other way
                for (k, (rx, ry, long, at, size)) in [(27.0, 15.0, 13_000.0, 0.0, 23.0), (27.0, 15.0, 13_000.0, 0.17, 18.0), (12.0, 6.0, -9_000.0, 0.5, 17.0)].into_iter().enumerate() {
                    let a = (time / long + at).fract() * TAU;
                    let (x, y) = (left + side / 2.0 + a.cos() * rx, top + POND_MIDDLE + a.sin() * ry);
                    let way = (-a.sin() * long.signum() * 5.0).clamp(-1.0, 1.0);
                    let bob = (time / 380.0 + k as f64 * 2.0).sin() * 0.9;
                    // the ring it makes on the water
                    oval(ctx, x - way * 2.0, y + 1.0, size * 0.52, size * 0.2, 0.0);
                    ctx.set_stroke_style_str("rgba(255,255,255,0.75)");
                    ctx.set_line_width(1.4);
                    ctx.stroke();
                    critter(ctx, DUCK, (x, y + 2.0), size, way, (bob + 0.9, 0.0));
                }
            }
            What::Barn | What::House => {}
        }
    }
}

/// How far under the top of its picture the mill's sails turn, and the pond's middle lies.
const MILL_AXLE: f64 = 62.0;
const POND_MIDDLE: f64 = 70.0;

/// An animal with its feet at (x, y), `size` wide, looking right for `way` 1 and left
/// for -1, `up` px off the ground and bowed by `bow`.
fn critter(ctx: &CanvasRenderingContext2d, who: usize, (x, y): (f64, f64), size: f64, way: f64, (up, bow): (f64, f64)) {
    if who != DUCK {
        shadow(ctx, x, y - 1.0, size * 0.42, size * 0.14);
    }
    ctx.save();
    let _ = ctx.translate(x, y - up);
    // never so thin that it is gone
    let _ = ctx.scale(if way < 0.0 { way.min(-0.15) } else { way.max(0.15) }, 1.0);
    let _ = ctx.rotate(bow);
    sprites::draw(ctx, Sheet::Critters, who, false, (-size / 2.0, -size, size, size));
    ctx.restore();
}

/// The fountain's water: a jet from its top, a curtain from bowl to bowl into the
/// basin, rings where it falls in. Lengths are from the picture's top left.
fn fountain(ctx: &CanvasRenderingContext2d, (left, top): (f64, f64), time: f64) {
    let cx = left + BASIN.0;
    // rings spreading over the basin
    for k in 0..3 {
        let t = (time / 2_400.0 + k as f64 / 3.0).fract();
        oval(ctx, cx, top + BASIN.1, BASIN.2 * (0.45 + 0.5 * t), BASIN.3 * (0.45 + 0.5 * t), 0.0);
        ctx.set_global_alpha(0.8 * (1.0 - t) * (t * 6.0).min(1.0));
        ctx.set_stroke_style_str("#ffffff");
        ctx.set_line_width(1.6);
        ctx.stroke();
    }
    ctx.set_global_alpha(1.0);
    // each fall goes from (x, y) in an arc out to (x, y)
    type Fall = ((f64, f64), (f64, f64), f64);
    let mut falls: Vec<Fall> = Vec::new();
    for k in 0..7 {
        // those at the back would run over the pillar
        let a = PI * (k as f64 / 6.0 * 1.16 - 0.08);
        falls.push(((BOWL.2 * 0.92 * a.cos(), BOWL.1 + BOWL.3 * 0.7 * a.sin()), (BASIN.2 * 0.56 * a.cos(), BASIN.1 + BASIN.3 * 0.58 * a.sin()), 5.0));
    }
    for k in 0..5 {
        let a = PI * k as f64 / 4.0;
        falls.push(((1.5 * a.cos(), SPOUT), (BOWL.2 * 0.66 * a.cos(), BOWL.1 + BOWL.3 * 0.4 * a.sin()), 11.0));
    }
    ctx.save();
    ctx.set_line_cap("round");
    ctx.begin_path();
    for &((x0, y0), (x1, y1), lift) in &falls {
        ctx.move_to(cx + x0, top + y0);
        ctx.quadratic_curve_to(cx + x0 * 0.3 + x1 * 0.7, top + y0 - lift, cx + x1, top + y1);
    }
    ctx.set_stroke_style_str("rgba(120,214,255,0.75)");
    ctx.set_line_width(4.2);
    ctx.stroke();
    // the white in it runs down
    let dash = js_sys::Array::of2(&5.0.into(), &6.0.into());
    let _ = ctx.set_line_dash(&dash);
    ctx.set_line_dash_offset(-(time / 26.0) % 11.0);
    ctx.set_stroke_style_str("rgba(255,255,255,0.95)");
    ctx.set_line_width(1.9);
    ctx.stroke();
    ctx.restore();
    // splashes where the falls of the lower bowl end
    for (k, &(_, (x, y), _)) in falls.iter().take(7).enumerate() {
        let t = (time / 620.0 + k as f64 * 0.37).fract();
        for (s, r) in [(-1.0, 1.5), (1.0, 1.2)] {
            let (px, py) = (cx + x + s * 5.0 * t, top + y - 9.0 * t * (1.0 - t) * 2.2);
            blob(ctx, "#ffffff", px, py, r * (1.0 - t * 0.6), r * (1.0 - t * 0.6));
        }
    }
}

/// The fountain's water line in its picture: the middle of the basin and how far it
/// reaches each way, the same for the lower bowl, and the height of the spout.
const BASIN: (f64, f64, f64, f64) = (81.5, 93.0, 57.0, 35.0);
const BOWL: (f64, f64, f64, f64) = (81.5, 47.0, 18.0, 9.0);
const SPOUT: f64 = 17.0;

/// What grows in the crate on cell `c` of the farm, as a cell of the `Critters` sheet.
pub(super) fn crop(c: usize) -> usize {
    let n = look(Sheet::Farm, ART_CRATES + cell_hash(c, 7) as usize % 2, c);
    CROPS + n % ART_ROW - ART_CRATES + 2 * (n / ART_ROW)
}

/// The crops of the crate blown up on cell `c`, `t` (0..1) of the way: thrown up, each
/// turning its own way, and down again.
pub(super) fn draw_crops(ctx: &CanvasRenderingContext2d, c: usize, t: f64) {
    let (x, y) = cell_center(c);
    let (x, y) = pos3(x, y, 12.0);
    let n = crop(c);
    ctx.save();
    ctx.set_global_alpha(((1.0 - t) * 3.0).min(1.0));
    for k in 0..4 {
        let r = cell_hash(c * 4 + k, 61);
        let out = (k as f64 - 1.5) * 15.0 + (r % 9) as f64 - 4.0;
        let high = 34.0 + (r >> 5) as f64 % 18.0;
        ctx.save();
        let _ = ctx.translate(x + out * t, y - high * 4.0 * t * (1.0 - t * 0.8));
        let _ = ctx.rotate((out / 15.0) * t * 2.6);
        sprites::draw(ctx, Sheet::Critters, n, false, (-10.0, -10.0, 20.0, 20.0));
        ctx.restore();
    }
    ctx.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::maps;

    fn built(slug: &str) -> Vec<Landmark> {
        let m = maps::MAPS.iter().find(|m| m.slug == slug).expect("the map");
        landmarks(theme_kind(m.theme), &m.build(&mut 1).tiles)
    }

    /// The farm has its mill in the very middle and a building of each kind round it.
    #[test]
    fn the_farm_has_its_buildings() {
        let farm = built("24-nong-trai");
        let at = |what: What| farm.iter().filter(|l| l.what == what).map(|l| (l.x, l.y)).collect::<Vec<_>>();
        assert_eq!(at(What::Mill), [(10, 6)]);
        assert_eq!((at(What::Barn), at(What::House)), (vec![(4, 3)], vec![(17, 3)]));
        assert_eq!((at(What::Fold), at(What::Pond)), (vec![(4, 10)], vec![(17, 10)]));
        assert_eq!(farm.len(), 5);
    }

    /// The fountain stands in the middle of the sunny meadow and of its toy copy, and no
    /// other map has a landmark.
    #[test]
    fn the_meadow_has_its_fountain() {
        let fountain = [Landmark { what: What::Fountain, x: 10, y: 6 }];
        for m in &maps::MAPS {
            let want: &[Landmark] = if matches!(m.slug, "01-dong-co-nang" | "15-dong-co-nang-net-co") { &fountain } else { &[] };
            if maps::base(m.theme) != maps::FARM {
                assert_eq!(built(m.slug), want, "{}", m.name);
            }
        }
    }

    /// A square with another wall against it is no building, nor is one with a gap.
    #[test]
    fn only_a_square_apart_is_a_landmark() {
        let mut tiles = vec![Tile::Floor; CELLS];
        for (x, y) in [(4, 4), (5, 4), (4, 5), (5, 5)] {
            tiles[idx(x, y)] = Tile::Wall;
        }
        assert_eq!(landmarks(FARM, &tiles), [Landmark { what: What::Barn, x: 4, y: 4 }]);
        assert!(landmarks(MEADOW, &tiles).is_empty() && landmarks(FROST, &tiles).is_empty());
        for beside in [(6, 5), (3, 4), (4, 3), (5, 6)] {
            let mut more = tiles.clone();
            more[idx(beside.0, beside.1)] = Tile::Wall;
            assert!(landmarks(FARM, &more).is_empty(), "{beside:?}");
        }
        tiles[idx(5, 5)] = Tile::Crate;
        assert!(landmarks(FARM, &tiles).is_empty());
    }

    /// Each row of a building draws one slice, from its left cell, and every other cell is
    /// its own.
    #[test]
    fn a_building_is_drawn_a_row_at_a_time() {
        let mut tiles = vec![Tile::Floor; CELLS];
        for k in 0..4 {
            tiles[idx(4 + k % 2, 4 + k / 2)] = Tile::Wall;
        }
        let blocks = Blocks { tiles: &tiles, built: landmarks(FARM, &tiles) };
        for (ty, row) in [(4, 0), (5, 1)] {
            let parts = blocks.row(ty).map(|(_, p)| p);
            assert_eq!((parts[4], parts[5]), (Part::Slice(What::Barn, row), Part::Taken));
            assert!(parts.iter().enumerate().all(|(x, p)| x == 4 || x == 5 || *p == Part::None));
        }
        assert!(blocks.row(6).iter().all(|(_, p)| *p == Part::None));
    }

    /// An animal never jumps: it stands where it stopped, and has turned before it sets off.
    #[test]
    fn animals_go_to_and_fro_without_a_jump() {
        let step = 1.0 / 2000.0;
        for k in 0..2000 {
            let (a, b) = (to_and_fro(k as f64 * step), to_and_fro((k + 1) as f64 * step));
            assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.05, "at {k}: {a:?} {b:?}");
            if a.2 > 0.0 {
                // it looks where it goes
                assert!((b.0 - a.0) * a.1 >= 0.0, "at {k}");
            }
        }
    }
}
