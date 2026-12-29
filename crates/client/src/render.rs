//! Canvas drawing of a game state, seen from above at a slant: the floor
//! is the simulation's square grid, and blocks, bombs and heroes stand up
//! from it showing their top and front. Vector shapes with ink outlines, and
//! generated art (sprites.rs) where there is some.
//!
//! Coordinates are game pixels (GAME_W × GAME_H); `draw` scales them to the
//! canvas, whose backing store follows its on-screen size.

use std::cell::{Cell, RefCell};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

use bb_sim::monsters::{
    FROST_CHARGE, SPIKE_TICKS, SPRAY_CHARGE, STOMP_TICKS, ZAP_CHARGE, ZAP_SHOW, frost_cells, spike_at, spray_cells, spray_lanes, stomp_cells,
    zap_cells, zap_lanes,
};
use bb_sim::airdrop::GIFT_WARN;
use bb_sim::raid::{Path, RAID_FALL, RAID_WARN};
use bb_sim::{
    Act, BOSS_LIVES, BOSS_OWNER, BOSS_ROUND_TICKS, CELLS, COUNTDOWN_TICKS, Dir, FLAME_CENTER, FLAME_H, FLAME_TICKS, FLAME_V, H, Item, Kind, Mode, Monster, Phase, Player,
    ROUND_TICKS, Raid, State, THROW_TICKS, TICK_HZ, TILE, TRAP_TICKS, Tile, W,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

use crate::ambient;
use crate::bursts::{self, Burst};
use crate::bombs::{Look, draw_bomb};
use crate::heroes::{self, Arms, Eyes, Moment, Pose};
use crate::item_art;
use crate::monsters;
use crate::gifts;
use crate::plane_art::PLANES;
use crate::planes;
use crate::sprites::{self, Sheet};
use crate::style::*;

/// Size of a floor tile.
pub(crate) const T: f64 = 48.0;
pub const HUD: f64 = 72.0;
/// Space between the board and the edges of the picture.
const MARGIN: f64 = 30.0;
/// Screen position of the board's top-left corner.
pub(crate) const OX: f64 = MARGIN;
pub(crate) const OY: f64 = HUD + MARGIN;
pub const GAME_W: u32 = (2.0 * MARGIN) as u32 + W as u32 * T as u32;
pub const GAME_H: u32 = (HUD + 2.0 * MARGIN) as u32 + H as u32 * T as u32;
/// Thickness of the slab the board sits on.
const SLAB: f64 = 10.0;
const WALL_H: f64 = 19.0;
const CRATE_H: f64 = 15.0;
/// How far below a hero's centre its feet are drawn.
const FEET: f64 = 2.0;
/// Outline width of the scenery.
const LW: f64 = 2.6;
const SHADOW: &str = "rgba(42,37,33,0.2)";
/// The toy blocks' shadows.
const TOY_SHADOW: &str = "rgba(30,24,60,0.26)";
/// How far below the cell's centre a bomb rests, so it sits in its cell.
const BOMB_DROP: f64 = 4.0;

const BREAK_MS: f64 = 420.0;
const DEATH_MS: f64 = 1700.0;
/// The ghost leaves the body from this long after a death, and is all there
/// `GHOST_IN` later. How solid our own ghost is, and the others'.
const GHOST_AT: f64 = 250.0;
const GHOST_IN: f64 = 700.0;
const GHOST_MINE: f64 = 0.68;
const GHOST_OTHERS: f64 = 0.46;
const PLACE_MS: f64 = 320.0;
/// How long a hero shows its kick, and its throw.
const KICK_MS: f64 = 260.0;
const THROW_MS: f64 = 340.0;
const SPARKLE_MS: f64 = 380.0;
/// How long the puffs and the streak of a jump are seen.
const BLINK_MS: f64 = 420.0;
/// How long a bomb the boss throws takes to fall.
const DROP_MS: f64 = 380.0;
const DROP_HEIGHT: f64 = 260.0;

pub struct View<'a> {
    pub st: &'a State,
    pub me: Option<usize>,
    pub names: &'a [String],
    /// Per-player offsets in tiles that smooth out prediction corrections.
    pub offsets: &'a [(f64, f64)],
    pub time: f64,
    pub ping: Option<f64>,
    pub hint: Option<&'a str>,
}

/// An offscreen canvas the size of the game's.
pub struct Layer {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    /// Set when the browser hands the canvas back empty, after its graphics
    /// process died.
    wiped: Rc<Cell<bool>>,
}

impl Layer {
    fn new(doc: &web_sys::Document) -> Option<Layer> {
        let canvas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
        let ctx = canvas.get_context("2d").ok()??.dyn_into().ok()?;
        let wiped = Rc::new(Cell::new(false));
        let flag = wiped.clone();
        let on_restored = Closure::<dyn Fn()>::new(move || flag.set(true)).into_js_value();
        canvas.add_event_listener_with_callback("contextrestored", on_restored.unchecked_ref()).ok()?;
        Some(Layer { canvas, ctx, wiped })
    }

    /// Makes it w × h pixels and empty, ready for `begin`.
    fn reset(&self, w: u32, h: u32) {
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }
        let _ = self.ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        self.ctx.clear_rect(0.0, 0.0, w as f64, h as f64);
    }

    /// Lays it onto `ctx`, each of its pixels `scale` wide there, its top at
    /// pixel row `y`.
    fn paint(&self, ctx: &CanvasRenderingContext2d, y: f64, scale: f64) {
        let (w, h) = (self.canvas.width() as f64 * scale, self.canvas.height() as f64 * scale);
        ctx.save();
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        // the best quality, left on by the art, is slow over a whole canvas
        heroes::smooth(ctx, "low");
        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&self.canvas, 0.0, y, w, h);
        ctx.restore();
    }
}

fn canvas_size(ctx: &CanvasRenderingContext2d) -> (u32, u32) {
    ctx.canvas().map_or((0, 0), |c| (c.width(), c.height()))
}

/// The tiles of one row.
type RowTiles = [Tile; W as usize];

/// What the picture of a row depends on: theme, whether its art has loaded,
/// canvas width and tiles.
type RowKey = (usize, bool, u32, RowTiles);

/// How far a row's picture reaches above and below its cells: the height of
/// a wall and the moss hanging over it.
const ROW_ABOVE: f64 = WALL_H + 13.0;
const ROW_BELOW: f64 = 13.0;

/// How many pixels of the game one pixel of a glow covers. Blurring at full
/// size cost more than the rest of a frame, and a blur hides the difference.
pub(crate) const GLOW_SCALE: f64 = 4.0;

/// Offscreen canvases. Most keep the scenery and are redrawn only when it
/// changes: drawing the walls and crates anew took most of a frame.
pub struct Layers {
    ground: Layer,
    /// Theme, whether its art has loaded and pixel size, as last drawn.
    ground_key: Option<(usize, bool, u32, u32)>,
    /// The ground with the shadows of the walls and crates on it.
    floor: Layer,
    /// Theme, pixel size and tiles, as last drawn.
    floor_key: Option<(usize, u32, u32, Vec<Tile>)>,
    /// The walls and crates of each row: whoever walks between two rows is
    /// drawn between their pictures.
    rows: Vec<(Layer, Option<RowKey>)>,
    /// Scratch space for the glow of a blast, drawn anew every frame.
    glow: Layer,
}

impl Layers {
    pub fn new(doc: &web_sys::Document) -> Option<Layers> {
        let rows = (0..H).map(|_| Some((Layer::new(doc)?, None))).collect::<Option<_>>()?;
        Some(Layers {
            ground: Layer::new(doc)?,
            ground_key: None,
            floor: Layer::new(doc)?,
            floor_key: None,
            rows,
            glow: Layer::new(doc)?,
        })
    }

    /// Lays the backdrop, the board and the shadows of its blocks onto `ctx`,
    /// redrawing only what changed.
    fn paint_floor(&mut self, ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile], zoom: f64) {
        let (w, h) = canvas_size(ctx);
        let key = (kind, art(kind).is_some(), w, h);
        let bare = self.ground.wiped.take() || self.ground_key != Some(key);
        if bare {
            self.ground.reset(w, h);
            draw_ground(&self.ground.ctx, kind, zoom);
            self.ground_key = Some(key);
        }
        let drawn = self.floor_key.as_ref().is_some_and(|(k, fw, fh, t)| (*k, *fw, *fh) == (kind, w, h) && t == tiles);
        if self.floor.wiped.take() || bare || !drawn {
            self.floor.reset(w, h);
            self.ground.paint(&self.floor.ctx, 0.0, 1.0);
            begin(&self.floor.ctx, zoom);
            draw_on_floor(&self.floor.ctx, kind, tiles);
            self.floor_key = Some((kind, w, h, tiles.to_vec()));
        }
        self.floor.paint(ctx, 0.0, 1.0);
    }

    /// Lays a glow onto `ctx`: what `draw` draws, at a fraction of the size.
    fn paint_glow(&self, ctx: &CanvasRenderingContext2d, zoom: f64, draw: impl FnOnce(&CanvasRenderingContext2d)) {
        let glow = &self.glow;
        let (w, h) = canvas_size(ctx);
        glow.reset((w as f64 / GLOW_SCALE).ceil() as u32, (h as f64 / GLOW_SCALE).ceil() as u32);
        begin(&glow.ctx, zoom / GLOW_SCALE);
        draw(&glow.ctx);
        glow.paint(ctx, 0.0, GLOW_SCALE);
    }

    /// Lays the walls and crates of row `ty` onto `ctx`, redrawing them only
    /// when one of them or the canvas size changed.
    fn paint_row(&mut self, ctx: &CanvasRenderingContext2d, kind: usize, ty: i32, tiles: &RowTiles, zoom: f64) {
        let (layer, drawn) = &mut self.rows[ty as usize];
        let (w, _) = canvas_size(ctx);
        // whole pixels, so the picture lands exactly where it was drawn
        let top = ((OY + ty as f64 * T - ROW_ABOVE) * zoom).floor();
        let key = (kind, art(kind).is_some(), w, *tiles);
        if layer.wiped.take() || *drawn != Some(key) {
            layer.reset(w, ((T + ROW_ABOVE + ROW_BELOW) * zoom).ceil() as u32 + 1);
            begin(&layer.ctx, zoom);
            let _ = layer.ctx.set_transform(zoom, 0.0, 0.0, zoom, 0.0, -top);
            draw_row(&layer.ctx, kind, ty, tiles);
            *drawn = Some(key);
        }
        layer.paint(ctx, top, 1.0);
    }
}

fn draw_ground(ctx: &CanvasRenderingContext2d, kind: usize, zoom: f64) {
    begin(ctx, zoom);
    draw_board(ctx, theme(kind), kind);
}

/// The board and the shadows of its blocks, on a clear canvas: the page's
/// picture of the map shows round the board.
fn floor(ctx: &CanvasRenderingContext2d, layers: Option<&mut Layers>, kind: usize, tiles: &[Tile], zoom: f64) {
    let (w, h) = canvas_size(ctx);
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, w as f64, h as f64);
    match layers {
        Some(l) => l.paint_floor(ctx, kind, tiles, zoom),
        None => {
            draw_ground(ctx, kind, zoom);
            draw_on_floor(ctx, kind, tiles);
        }
    }
}

/// What lies in the floor itself: the lake's holes, then the shadows of the blocks.
fn draw_on_floor(ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile]) {
    if base(kind) == LAKE {
        draw_moss(ctx, tiles);
        draw_holes(ctx, theme(kind), tiles);
    }
    draw_block_shadows(ctx, kind, tiles);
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
const LAKE_CRATES: [usize; 3] = [ART_CRATES, ART_CRATES + 1, ART_FLOOR + 2];
const MOSSY: usize = ART_FLOOR + 2;

fn lake_crate(c: usize) -> usize {
    LAKE_CRATES[cell_hash(c, 7) as usize % 3]
}

/// The cells of the lake's lit paper lanterns: its crates but the mossy ones.
/// Their light lies in the floor (`ambient::floor_light`).
fn lanterns(tiles: &[Tile]) -> Vec<usize> {
    (0..tiles.len()).filter(|&c| tiles[c] == Tile::Crate && lake_crate(c) != MOSSY).collect()
}

fn draw_block_shadows(ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile]) {
    if toy(kind) {
        return draw_toy_shadows(ctx, kind, tiles);
    }
    ctx.begin_path();
    for (c, tile) in tiles.iter().enumerate() {
        let (tx, ty) = cell_grid(c);
        let (m, reach) = match tile {
            // a hole casts none
            Tile::Wall if base(kind) == LAKE => continue,
            Tile::Wall => (0.02, 0.3),
            Tile::Crate => (0.1, 0.24),
            Tile::Floor => continue,
        };
        add_block_shadow(ctx, tx as f64 + 1.0 - m, ty as f64 + m, ty as f64 + 1.0 - m, reach);
    }
    ctx.set_fill_style_str(SHADOW);
    ctx.fill();
}

/// The shadows of the toy sets' blocks, which are round things as often as boxes:
/// a rounded patch under each, out to its right and a little below it.
fn draw_toy_shadows(ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile]) {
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

/// The walls and crates of row `ty`.
fn lay_row(ctx: &CanvasRenderingContext2d, layers: Option<&mut Layers>, kind: usize, ty: i32, tiles: &[Tile], zoom: f64) {
    let from = (ty * W) as usize;
    let tiles: &RowTiles = &std::array::from_fn(|tx| tiles[from + tx]);
    if tiles.iter().all(|&t| t == Tile::Floor) {
        return;
    }
    match layers {
        Some(l) => l.paint_row(ctx, kind, ty, tiles, zoom),
        None => draw_row(ctx, kind, ty, tiles),
    }
}

fn draw_row(ctx: &CanvasRenderingContext2d, kind: usize, ty: i32, tiles: &RowTiles) {
    let th = theme(kind);
    for (tx, tile) in tiles.iter().enumerate() {
        let c = ty as usize * W as usize + tx;
        match tile {
            Tile::Wall => draw_wall(ctx, th, kind, c),
            Tile::Crate => draw_crate(ctx, th, kind, c, 0.0),
            Tile::Floor => {}
        }
    }
}

pub fn units_to_tiles(u: i32) -> f64 {
    u as f64 / TILE as f64
}

/// The screen point of a floor point in grid space.
pub(crate) fn pos(gx: f64, gy: f64) -> (f64, f64) {
    (OX + gx * T, OY + gy * T)
}

/// A point `z` px above the floor.
fn pos3(gx: f64, gy: f64, z: f64) -> (f64, f64) {
    let (x, y) = pos(gx, gy);
    (x, y - z)
}

pub(crate) fn cell_grid(c: usize) -> (i32, i32) {
    (c as i32 % W, c as i32 / W)
}

fn cell_center(c: usize) -> (f64, f64) {
    let (tx, ty) = cell_grid(c);
    (tx as f64 + 0.5, ty as f64 + 0.5)
}

/// A stable pseudo-random number per cell, for variations.
pub(crate) fn cell_hash(c: usize, salt: u32) -> u32 {
    let mut h = (c as u32).wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

// ---------------------------------------------------------------- effects

struct Death {
    player: usize,
    hero: usize,
    gx: f64,
    gy: f64,
    start: f64,
}

/// Animations the simulation has no state for (a crate breaking, a hero
/// fading out), started by comparing each frame's state with the last.
#[derive(Default)]
pub struct Fx {
    tick: u32,
    tiles: Vec<Tile>,
    items: Vec<Option<Item>>,
    alive: Vec<bool>,
    bombs: Vec<u32>,
    breaks: Vec<(usize, f64)>,
    deaths: Vec<Death>,
    placed: Vec<f64>,
    /// When each player last kicked a bomb, and last threw one.
    kicked: Vec<f64>,
    thrown: Vec<f64>,
    /// Where each player stood and how many jumps it had, last frame.
    stood: Vec<(f64, f64, u8)>,
    /// Jumps lately made: from where, to where, and when.
    blinks: Vec<((f64, f64), (f64, f64), f64)>,
    /// Bombs last frame: id, rolling, in the air.
    moves: Vec<(u32, bool, bool)>,
    sparkles: Vec<(f64, f64, f64)>,
    /// Bombs the boss threw and when they appeared.
    drops: Vec<(u32, f64)>,
}

impl Fx {
    pub fn update(&mut self, st: &State, now: f64) {
        let fresh = self.tiles.len() != st.tiles.len() || st.tick < self.tick || self.alive.len() != st.players.len();
        if fresh {
            self.breaks.clear();
            self.deaths.clear();
            self.sparkles.clear();
            self.drops.clear();
            self.blinks.clear();
            self.placed = vec![f64::MIN; st.players.len()];
            self.kicked = vec![f64::MIN; st.players.len()];
            self.thrown = vec![f64::MIN; st.players.len()];
        } else {
            for c in 0..CELLS {
                if self.tiles[c] == Tile::Crate && st.tiles[c] == Tile::Floor {
                    self.breaks.push((c, now));
                }
                if self.items[c].is_some() && st.items[c].is_none() && st.flames[c] == 0 {
                    let (gx, gy) = cell_center(c);
                    self.sparkles.push((gx, gy, now));
                }
            }
            for (p, &(gx, gy, had)) in st.players.iter().zip(&self.stood) {
                let to = (units_to_tiles(p.x), units_to_tiles(p.y));
                if p.alive && p.blinks < had && (to.0 - gx).abs() + (to.1 - gy).abs() > 1.0 {
                    self.blinks.push(((gx, gy), to, now));
                }
            }
            for (i, p) in st.players.iter().enumerate() {
                if self.alive[i] && !p.alive {
                    let (gx, gy) = (units_to_tiles(p.x), units_to_tiles(p.y));
                    self.deaths.push(Death { player: i, hero: p.hero as usize, gx, gy, start: now });
                }
            }
            for b in &st.bombs {
                if self.bombs.contains(&b.id) {
                    continue;
                }
                if b.owner == BOSS_OWNER {
                    self.drops.push((b.id, now));
                } else if let Some(t) = self.placed.get_mut(b.owner as usize) {
                    *t = now;
                }
            }
            for b in &st.bombs {
                let (rolled, flew) = self.moves.iter().find(|m| m.0 == b.id).map_or((false, false), |m| (m.1, m.2));
                if let Some(d) = b.slide.filter(|_| !rolled) {
                    // whoever stands behind it facing that way
                    let (dx, dy) = d.delta();
                    let from = (b.tx as i32 - dx, b.ty as i32 - dy);
                    if let Some(i) = nearest_facing(st, from, d) {
                        self.kicked[i] = now;
                    }
                }
                if b.fly > 0 && !flew && b.owner != BOSS_OWNER {
                    let (fx, fy) = (b.from.0 as i32, b.from.1 as i32);
                    let (dx, dy) = ((b.tx as i32 - fx).signum(), (b.ty as i32 - fy).signum());
                    let d = Dir::ALL.into_iter().find(|d| d.delta() == (dx, dy)).unwrap_or(Dir::Down);
                    if let Some(i) = nearest_facing(st, (fx, fy), d) {
                        self.thrown[i] = now;
                    }
                }
            }
        }
        self.tick = st.tick;
        self.tiles.clone_from(&st.tiles);
        self.items.clone_from(&st.items);
        self.alive = st.players.iter().map(|p| p.alive).collect();
        self.stood = st.players.iter().map(|p| (units_to_tiles(p.x), units_to_tiles(p.y), p.blinks)).collect();
        self.blinks.retain(|b| now - b.2 < BLINK_MS);
        self.bombs = st.bombs.iter().map(|b| b.id).collect();
        self.moves = st.bombs.iter().map(|b| (b.id, b.slide.is_some(), b.fly > 0)).collect();
        self.breaks.retain(|b| now - b.1 < BREAK_MS);
        self.deaths.retain(|d| now - d.start < DEATH_MS && !st.players.get(d.player).is_some_and(|p| p.alive));
        self.sparkles.retain(|s| now - s.2 < SPARKLE_MS);
        self.drops.retain(|d| now - d.1 < DROP_MS);
    }

    /// How far (1 → 0) bomb `id` still has to fall.
    fn falling(&self, id: u32, now: f64) -> f64 {
        self.drops.iter().find(|d| d.0 == id).map_or(0.0, |d| (1.0 - (now - d.1) / DROP_MS).clamp(0.0, 1.0))
    }
}

// ---------------------------------------------------------------- themes

struct Theme {
    /// Checkerboard floor colours.
    floor: [&'static str; 2],
    /// Light and dark of what is drawn on a toy set's floor (`draw_toy_floor`).
    strokes: [&'static str; 2],
    seam: &'static str,
    /// The front of the slab.
    side: &'static str,
    /// Top and front faces, and a darker shade for details.
    wall: [&'static str; 3],
    crate_: [&'static str; 3],
    /// Planks, ribbon or tape on the crates.
    trim: &'static str,
    decor: &'static str,
}

/// In the order of `THEMES` in crates/sim/build.rs: meadow, frost, workshop,
/// lava, jungle, lake, desert, christmas. The first seven are the sets the maps
/// were made with (only the toy sets draw `strokes`); Christmas Eve has a toy
/// set only.
const THEMES: [Theme; 8] = [
    Theme {
        floor: ["#c0ea8c", "#b1e077"],
        strokes: ["#ecdf8a", "#4f8a62"],
        seam: "#98ce64",
        side: "#ae7e42",
        wall: ["#8ed74b", "#5fa637", "#418624"],
        crate_: ["#febf49", "#e49524", "#b06f24"],
        trim: "#8e571c",
        decor: "#53982d",
    },
    Theme {
        floor: ["#afd5fe", "#9cc6f9"],
        strokes: ["#fbfaf0", "#6f86c8"],
        seam: "#83b0ed",
        side: "#6f9ada",
        wall: ["#a1ccff", "#5da4f6", "#3780e0"],
        crate_: ["#b891ff", "#9264f2", "#7244d9"],
        trim: "#ee1f10",
        decor: "#ffffff",
    },
    // grey concrete, black and yellow iron pillars, grey electric cabinets,
    // dark yellow wooden crates and orange boxes: the shards of a crate are of both
    Theme {
        floor: ["#c6c8ca", "#bbbec1"],
        strokes: ["#b9c9c4", "#4a4a78"],
        seam: "#a4a8ac",
        side: "#6c7075",
        wall: ["#45464b", "#2c2d31", "#1c1d20"],
        crate_: ["#d69e22", "#e8781a", "#8a5a1e"],
        trim: "#f3d9a4",
        decor: "#8f9396",
    },
    Theme {
        floor: ["#f7bf82", "#ecae69"],
        strokes: ["#e0a890", "#4c3560"],
        seam: "#d78d4e",
        side: "#864026",
        wall: ["#7c759e", "#534e75", "#373356"],
        crate_: ["#f6a72f", "#c27a23", "#9a5912"],
        trim: "#563321",
        decor: "#e63f0e",
    },
    Theme {
        floor: ["#86bf5e", "#78b152"],
        strokes: ["#d8d488", "#2f6458"],
        seam: "#649c42",
        side: "#7a5a34",
        wall: ["#a9b39a", "#7c886f", "#4f5b46"],
        crate_: ["#f2c14e", "#cf9330", "#8f5f1e"],
        trim: "#7a4a1c",
        decor: "#3f7d2f",
    },
    // a raft of bamboo poles on a lake: the slab's front is water, and the walls
    // are holes in the raft down to it, emerald from light to deep
    Theme {
        // the deep green of a jungle lagoon at night
        floor: ["#3c4a37", "#374432"],
        strokes: ["#8f9a62", "#1c3440"],
        seam: "#24301f",
        side: "#168f77",
        wall: ["#a4f6de", "#52d8b8", "#1ca58c"],
        // white paper, warm light and dark wood: the shards of a lantern or a crate
        crate_: ["#f6f1e2", "#f2c98a", "#5a3a22"],
        trim: "#6e4519",
        decor: "#7a6038",
    },
    Theme {
        floor: ["#ecd49c", "#e6cc92"],
        strokes: ["#ffecb0", "#a8686a"],
        seam: "#cca96a",
        side: "#b07a45",
        wall: ["#d99a62", "#b4713f", "#86502c"],
        crate_: ["#d9774a", "#b4552f", "#83391d"],
        trim: "#f3d9a4",
        decor: "#b3925a",
    },
    // snow at dusk, violet where the frost's ice is pale blue
    Theme {
        floor: ["#b9c4f6", "#acb8f0"],
        strokes: ["#ffffff", "#7a86d4"],
        seam: "#8f9ce2",
        side: "#5a62b8",
        wall: ["#6fb054", "#2f7d45", "#17523f"],
        // gingerbread, a present's red and the icing
        crate_: ["#c07a3e", "#f8413c", "#fff4e4"],
        trim: "#ffc648",
        decor: "#ffffff",
    },
];

/// The toy sets of the first seven themes (art-direction/cutout/toy_paint.py), themes
/// BRUSH + 0 to BRUSH + 6: bright floors of their own, and the colours of their crates.
const TOY_THEMES: [Theme; 7] = [
    Theme {
        floor: ["#94de4c", "#86d440"],
        strokes: ["#d2f98c", "#3f9e2c"],
        seam: "#6cbc34",
        side: "#a8703c",
        wall: ["#8ed74b", "#5fa637", "#418624"],
        crate_: ["#f0a83c", "#f8413c", "#fff0d2"],
        trim: "#8e571c",
        decor: "#53982d",
    },
    Theme {
        floor: ["#abe8ff", "#9ae0fc"],
        strokes: ["#ffffff", "#58b2ea"],
        seam: "#74c8f0",
        side: "#3f8fd8",
        wall: ["#a1ccff", "#5da4f6", "#3780e0"],
        crate_: ["#ff9526", "#d98a45", "#eef8ff"],
        trim: "#ee1f10",
        decor: "#ffffff",
    },
    Theme {
        floor: ["#c6cddb", "#b9c1d1"],
        strokes: ["#f2f5fb", "#7f8aa6"],
        seam: "#98a3ba",
        side: "#5f7096",
        wall: ["#45464b", "#2c2d31", "#1c1d20"],
        crate_: ["#ffc62e", "#f8413c", "#7a4208"],
        trim: "#f3d9a4",
        decor: "#8f9396",
    },
    Theme {
        floor: ["#d99a80", "#cf8d73"],
        strokes: ["#f8c8ac", "#94523f"],
        seam: "#b0705a",
        side: "#6e3a4a",
        wall: ["#7c759e", "#534e75", "#373356"],
        crate_: ["#d98a45", "#25c6bd", "#ffd02a"],
        trim: "#563321",
        decor: "#e63f0e",
    },
    Theme {
        floor: ["#6fca50", "#62be46"],
        strokes: ["#b4f07c", "#2c8a38"],
        seam: "#48a03a",
        side: "#8a5a30",
        wall: ["#a9b39a", "#7c886f", "#4f5b46"],
        crate_: ["#86d92e", "#f0a83c", "#b4bccb"],
        trim: "#7a4a1c",
        decor: "#3f7d2f",
    },
    // a raft on a lake, like the lake's own: green bamboo, with lanterns lit on it
    Theme {
        floor: ["#5d6f42", "#55663c"],
        strokes: ["#a8b872", "#2a3f34"],
        seam: "#33442c",
        side: "#168f77",
        wall: ["#a4f6de", "#52d8b8", "#1ca58c"],
        crate_: ["#fff0b8", "#f8413c", "#25c6bd"],
        trim: "#6e4519",
        decor: "#7a6038",
    },
    Theme {
        floor: ["#fcdc94", "#f6d286"],
        strokes: ["#fff4c4", "#cf9650"],
        seam: "#e2b466",
        side: "#b87a40",
        wall: ["#d99a62", "#b4713f", "#86502c"],
        crate_: ["#d98a45", "#e07a45", "#25c6bd"],
        trim: "#f3d9a4",
        decor: "#d9a45c",
    },
];
const MEADOW: usize = bb_sim::maps::MEADOW as usize;
const FROST: usize = bb_sim::maps::FROST as usize;
const WORKSHOP: usize = bb_sim::maps::WORKSHOP as usize;
const LAVA: usize = bb_sim::maps::LAVA as usize;
const JUNGLE: usize = bb_sim::maps::JUNGLE as usize;
const LAKE: usize = bb_sim::maps::LAKE as usize;
const DESERT: usize = bb_sim::maps::DESERT as usize;
const CHRISTMAS: usize = bb_sim::maps::CHRISTMAS as usize;
/// A theme's toy set is the theme plus BRUSH (they were painted with a brush once,
/// and the maps' files still name them `<theme>-brush`).
const BRUSH: usize = bb_sim::maps::BRUSH as usize;

/// The theme whose rules and layout `kind` has: itself, or for a toy set the
/// theme it is of.
fn base(kind: usize) -> usize {
    if kind >= BRUSH { kind - BRUSH } else { kind }
}

/// Whether `kind` is a toy set: one of the seven, or Christmas Eve.
fn toy(kind: usize) -> bool {
    kind >= BRUSH || kind == CHRISTMAS
}

fn theme(kind: usize) -> &'static Theme {
    if kind >= BRUSH { &TOY_THEMES[kind - BRUSH] } else { &THEMES[kind] }
}

/// The kind of a game's `theme`, the meadow for one this client does not know.
fn theme_kind(theme: u8) -> usize {
    let kind = theme as usize;
    if kind < BRUSH + TOY_THEMES.len() { kind } else { MEADOW }
}

/// The generated blocks and floor things of a theme: every theme has them now.
/// All such sheets are alike: three walls, two crates, then four things on the
/// floor.
fn tile_sheet(kind: usize) -> Option<Sheet> {
    use Sheet::*;
    const CLASSIC: [Sheet; 8] = [Meadow, Frost, Workshop, Lava, Jungle, Lake, Desert, Christmas];
    const TOYS: [Sheet; 7] = [MeadowBrush, FrostBrush, WorkshopBrush, LavaBrush, JungleBrush, LakeBrush, DesertBrush];
    if kind >= BRUSH { TOYS.get(kind - BRUSH).copied() } else { CLASSIC.get(kind).copied() }
}

/// `tile_sheet`, once it has loaded.
fn art(kind: usize) -> Option<Sheet> {
    tile_sheet(kind).filter(|&s| sprites::loaded(s))
}

/// Cells in a row of a tile sheet. A toy set has a second row: the same things in
/// other colours, half of the blocks each (`look`).
const ART_ROW: usize = 9;
const ART_CRATES: usize = 3;
const ART_FLOOR: usize = 5;

/// Which of the four floor things are strewn about. Not the lake's third (once a
/// red and white float, which at a glance passed for a bomb or a power-up; its
/// cell holds the lake's mossy crate now, `LAKE_CRATES`), nor the
/// desert's little cactus, which looks like the walls' and yet is walked over;
/// nor the frost's ice crystal and the volcano's crystal and ember, which pass
/// for a gem to pick up or for fire, nor the frost's round heap of snow, a white
/// disc like a ball or a hole, nor Christmas Eve's star cookie, a prize by its looks.
fn floor_things(kind: usize) -> &'static [usize] {
    match base(kind) {
        LAKE => &[0, 1, 3],
        DESERT => &[1, 2, 3],
        CHRISTMAS => &[0, 1, 3],
        FROST => &[1, 2],
        LAVA => &[1, 2],
        _ => &[0, 1, 2, 3],
    }
}

/// The cell of a tile sheet that block `n` on cell `c` is drawn from.
pub(crate) fn look(sheet: Sheet, n: usize, c: usize) -> usize {
    sprites::or_below(sheet, n, ART_ROW, cell_hash(c, 83) & 8 != 0)
}

/// A generated block over cells x0..x1 × y0..y1, `h` tall, like `block`.
fn art_block(ctx: &CanvasRenderingContext2d, sheet: Sheet, n: usize, (x0, y0, x1, y1): (f64, f64, f64, f64), h: f64) {
    let (l, top, w, tall) = (OX + x0 * T, OY + y0 * T - h, (x1 - x0) * T, (y1 - y0) * T + h);
    // its body is the middle 3/4 of the cell; moss and vines hang over
    sprites::draw(ctx, sheet, n, false, (l - w / 6.0, top - tall / 6.0, w * 4.0 / 3.0, tall * 4.0 / 3.0));
}

/// The theme whose vector shapes stand in for `kind`: without their art the
/// meadow, the jungle, the lake and the desert are the meadow's vector blocks in
/// their own colours.
fn vector_kind(kind: usize) -> usize {
    if tile_sheet(kind).is_some() { 0 } else { base(kind) }
}

// ---------------------------------------------------------------- shapes

/// A box on cells x0..x1 × y0..y1, raised `z` and `h` tall, with its top
/// and front faces in `fill`.
fn block(ctx: &CanvasRenderingContext2d, (x0, y0, x1, y1): (f64, f64, f64, f64), z: f64, h: f64, fill: [&str; 2]) {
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
fn patch(ctx: &CanvasRenderingContext2d, pts: [(f64, f64, f64); 4], fill: &str) {
    poly(ctx, &pts.map(|(gx, gy, z)| pos3(gx, gy, z)));
    ctx.set_fill_style_str(fill);
    ctx.fill();
}

/// The shadow of something that moves, each filled on its own: as one path
/// they span the board, which browsers fill slowly.
fn shadow(ctx: &CanvasRenderingContext2d, x: f64, y: f64, rx: f64, ry: f64) {
    oval(ctx, x, y, rx, ry, 0.0);
    ctx.set_fill_style_str(SHADOW);
    ctx.fill();
}

/// Adds a floor rectangle (in grid space) to the current path.
fn add_rect(ctx: &CanvasRenderingContext2d, x0: f64, y0: f64, x1: f64, y1: f64) {
    ctx.rect(OX + x0 * T, OY + y0 * T, (x1 - x0) * T, (y1 - y0) * T);
}

/// Adds the shadow a box whose right side runs y0..y1 at x1 casts to its
/// right, `reach` tiles long.
fn add_block_shadow(ctx: &CanvasRenderingContext2d, x1: f64, y0: f64, y1: f64, reach: f64) {
    let pts = [pos(x1, y0), pos(x1 + reach, y0 + reach * 0.6), pos(x1 + reach, y1), pos(x1, y1)];
    ctx.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] {
        ctx.line_to(p.0, p.1);
    }
    ctx.close_path();
}

fn is_team_game(st: &State) -> bool {
    st.players.iter().enumerate().any(|(i, p)| st.players[..i].iter().any(|q| q.team == p.team))
}

fn player_color(st: &State, i: usize, teams: bool) -> &'static str {
    if teams { TEAM_COLORS[st.players[i].team as usize % 4] } else { PLAYER_COLORS[i % 8] }
}

fn player_grid(v: &View, i: usize) -> (f64, f64) {
    let p = &v.st.players[i];
    let o = v.offsets.get(i).copied().unwrap_or((0.0, 0.0));
    (units_to_tiles(p.x) + o.0, units_to_tiles(p.y) + o.1)
}

// ---------------------------------------------------------------- items

thread_local! {
    /// The power-up icon sheet, once the page has loaded it.
    static ITEM_ART: RefCell<Option<HtmlImageElement>> = const { RefCell::new(None) };
}

/// How large a power-up on the floor is drawn, in game px.
const ITEM_SIZE: f64 = 44.0;

/// Switches the power-up icons from vectors to the generated art in `img`.
pub fn set_item_art(img: HtmlImageElement) {
    ITEM_ART.with(|a| *a.borrow_mut() = Some(img));
}

fn item_fill(item: Item) -> &'static str {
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
    }
}

/// A little rainbow arch on two clouds, the picture of a blast's reach.
fn rainbow_glyph(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64) {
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
fn item_icon(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64, side: f64) -> bool {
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
fn item_glyph(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64, s: f64) {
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

/// The warning before an air raid: a flashing banner, and arrows where the plane
/// will come in.
fn draw_raid_warning(ctx: &CanvasRenderingContext2d, st: &State, r: Raid, time: f64) {
    let blink = (time / 180.0) as i64 % 2 == 0;
    banner(ctx, st, "MÁY BAY DỘI BOM!", if blink { "#e23e28" } else { RED_D }, |x, y| warning_sign(ctx, x, y, 17.0 * 0.55));
    arrows_in(ctx, r.path(), "#ff5a3c", time);
}

/// The same for the plane that brings gifts, in glad colours.
fn draw_gift_warning(ctx: &CanvasRenderingContext2d, st: &State, path: Path, time: f64) {
    let blink = (time / 260.0) as i64 % 2 == 0;
    banner(ctx, st, "MÁY BAY THẢ QUÀ!", if blink { "#23a455" } else { "#1b8546" }, |x, y| present(ctx, x, y, 9.0));
    arrows_in(ctx, path, "#b8f04a", time);
}

/// A pill above the board, with `sign` painted around the point it is given.
fn banner(ctx: &CanvasRenderingContext2d, st: &State, text: &str, fill: &str, sign: impl Fn(f64, f64)) {
    let cy = HUD + MARGIN / 2.0 + if st.mode == Mode::Boss { 28.0 } else { 0.0 };
    let size = 17.0;
    let w = text_width(ctx, text, size, 800) + 34.0 + size;
    let h = size + 14.0;
    let x = GAME_W as f64 / 2.0 - w / 2.0;
    card(ctx, (x, cy - h / 2.0, w, h), h / 2.0, fill, 2.5);
    sign(x + 12.0 + size * 0.55, cy);
    ink_text(ctx, text, (x + 22.0 + size, cy + 0.5), size, 800, PAPER, "left");
}

/// Arrows chasing in over the cells where a plane will come in, the way it will fly.
fn arrows_in(ctx: &CanvasRenderingContext2d, path: Path, fill: &str, time: f64) {
    let ahead = if path.back { -1.0 } else { 1.0 };
    let (dx, dy) = if path.vertical { (0.0, ahead) } else { (ahead, 0.0) };
    let chase = time / 140.0 % 3.0;
    for k in 0..3 {
        let (tx, ty) = path.cell(k);
        let (x, y) = pos(tx as f64 + 0.5, ty as f64 + 0.5);
        let on = 1.0 - ((chase - k as f64).rem_euclid(3.0) / 3.0);
        let s = T * 0.26;
        // a chevron pointing (dx, dy)
        let (px, py) = (-dy, dx);
        let pts = [(x - dx * s + px * s, y - dy * s + py * s), (x + dx * s * 0.6, y + dy * s * 0.6), (x - dx * s - px * s, y - dy * s - py * s)];
        ctx.set_global_alpha(0.35 + 0.65 * on);
        ctx.set_line_cap("round");
        ctx.set_line_join("round");
        for (width, color) in [(9.0, INK), (5.0, fill)] {
            ctx.begin_path();
            ctx.move_to(pts[0].0, pts[0].1);
            ctx.line_to(pts[1].0, pts[1].1);
            ctx.line_to(pts[2].0, pts[2].1);
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(width);
            ctx.stroke();
        }
    }
    ctx.set_global_alpha(1.0);
}

/// A wrapped present, `s` from its middle to its side.
fn present(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64) {
    for k in [-1.0, 1.0] {
        oval(ctx, x + k * s * 0.45, y - s * 0.85, s * 0.45, s * 0.28, k * 0.5);
        inked(ctx, GOLD, 1.5);
    }
    rrect(ctx, x - s, y - s * 0.6, s * 2.0, s * 1.6, 2.5);
    inked(ctx, "#ff5a4a", 1.8);
    rect(ctx, GOLD, x - s * 0.22, y - s * 0.5, s * 0.44, s * 1.4);
}

/// A yellow warning triangle with an exclamation mark, `s` from its middle to
/// its top.
fn warning_sign(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64) {
    poly(ctx, &[(x, y - s), (x + s * 1.1, y + s * 0.85), (x - s * 1.1, y + s * 0.85)]);
    ctx.set_fill_style_str(GOLD);
    ctx.fill();
    ctx.set_stroke_style_str(INK);
    ctx.set_line_width(2.0);
    ctx.set_line_join("round");
    ctx.stroke();
    ink_text(ctx, "!", (x, y + s * 0.2), s * 1.3, 800, INK, "center");
}

/// Height of a plane above the floor, in px.
pub(crate) const PLANE_Z: f64 = 74.0;

/// The plane of an air raid and the bombs falling from it.
fn draw_raid(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    let Some(r) = st.raid else { return };
    let at = |k: f64| {
        let i = if r.back { r.steps() as f64 - 1.0 - k } else { k };
        if r.vertical { (r.line as f64 + 0.5, i + 0.5) } else { (i + 0.5, r.line as f64 + 0.5) }
    };
    for k in (0..r.steps()).step_by(2) {
        let lands = Raid::lands(k);
        if r.t + RAID_FALL >= lands && r.t < lands {
            let f = 1.0 - (lands - r.t) as f64 / RAID_FALL as f64;
            let (gx, gy) = at(k as f64);
            let (x, y) = pos(gx, gy);
            oval(ctx, x, y + BOMB_DROP, 6.0 + 5.0 * f, 3.0 + 2.5 * f, 0.0);
            ctx.set_fill_style_str(SHADOW);
            ctx.fill();
            draw_bomb(ctx, Look::Aerial, x, y + BOMB_DROP - PLANE_Z * (1.0 - f * f), 9.0, time, true, k as f64);
        }
    }
    let s = r.plane();
    if s < -3.0 || s > r.steps() as f64 + 3.0 {
        return;
    }
    let n = planes::flying(st);
    planes::over_board(ctx, r.path(), s, time, |ctx, shadow| if shadow { planes::draw_shadow(ctx, n) } else { planes::draw_plane(ctx, n, time) });
}

/// Peak height of a thrown bomb, in px.
const THROW_Z: f64 = 70.0;

/// Where a bomb is drawn: its floor point in grid space, rolling or in
/// flight, and how high a thrown one is.
fn bomb_spot(b: &bb_sim::Bomb) -> (f64, f64, f64) {
    let (dx, dy) = b.slide.map_or((0, 0), |d| d.delta());
    let k = b.off as f64 / TILE as f64;
    let (gx, gy) = (b.tx as f64 + 0.5 + dx as f64 * k, b.ty as f64 + 0.5 + dy as f64 * k);
    if b.fly == 0 {
        return (gx, gy, 0.0);
    }
    let f = 1.0 - b.fly as f64 / THROW_TICKS as f64;
    let (fx, fy) = (b.from.0 as f64 + 0.5, b.from.1 as f64 + 0.5);
    (fx + (gx - fx) * f, fy + (gy - fy) * f, THROW_Z * 4.0 * f * (1.0 - f))
}

/// The antenna on a remote bomb whose centre is (x, cy), its light blinking.
fn antenna(ctx: &CanvasRenderingContext2d, x: f64, cy: f64, r: f64, time: f64) {
    let tip = (x - r * 0.95, cy - r * 1.65);
    ctx.set_line_cap("round");
    line(ctx, (x - r * 0.5, cy - r * 0.8), tip, 2.4, INK);
    circle(ctx, tip.0, tip.1, 3.0);
    inked(ctx, if (time / 250.0) as i64 % 2 == 0 { "#ff3b30" } else { "#7a1d16" }, 1.2);
}

/// Wind lines trailing a rolling bomb.
fn draw_streaks(ctx: &CanvasRenderingContext2d, x: f64, y: f64, d: Dir, time: f64) {
    let (dx, dy) = d.delta();
    let (ux, uy) = (-(dx as f64), -(dy as f64));
    let (nx, ny) = (-uy, ux);
    ctx.set_line_cap("round");
    for (k, side) in [-1.0, 0.0, 1.0].into_iter().enumerate() {
        let wob = (time / 40.0 + k as f64 * 2.1).sin() * 2.0;
        let start = 15.0 + wob + if side == 0.0 { 3.0 } else { 0.0 };
        let len = if side == 0.0 { 13.0 } else { 9.0 };
        let (ox, oy) = (x + nx * side * 7.0, y + ny * side * 7.0);
        line(ctx, (ox + ux * start, oy + uy * start), (ox + ux * (start + len), oy + uy * (start + len)), 2.6, PAPER);
    }
}

/// A power-up on the floor: its icon alone, nearly as large as the cell.
pub(crate) fn draw_item(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64) {
    if !item_icon(ctx, item, x, y, ITEM_SIZE) {
        draw_badge(ctx, item, x, y, 15.0);
    }
}

/// A power-up's vector icon on a badge with a hard ink shadow, for want of the art.
fn draw_badge(ctx: &CanvasRenderingContext2d, item: Item, x: f64, y: f64, r: f64) {
    circle(ctx, x, y + 2.5, r);
    ctx.set_fill_style_str(INK);
    ctx.fill();
    circle(ctx, x, y, r);
    inked(ctx, item_fill(item), LW);
    item_glyph(ctx, item, x, y, r * 0.64);
}

/// The shield around a hero: a turning dashed ring of light with two
/// sparkles, unlike the soap bubble of a trapped one.
fn shield_ring(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, time: f64) {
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
fn bubble(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, t: f64) {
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

// ---------------------------------------------------------------- arena

/// The board on its slab, with the floor pattern.
fn draw_board(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize) {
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
    draw_decor(ctx, th, kind);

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
fn draw_toy_floor(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize) {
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
fn draw_seams(ctx: &CanvasRenderingContext2d, th: &Theme) {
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
fn draw_raft(ctx: &CanvasRenderingContext2d, th: &Theme) {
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
fn draw_moss(ctx: &CanvasRenderingContext2d, tiles: &[Tile]) {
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
fn draw_holes(ctx: &CanvasRenderingContext2d, th: &Theme, tiles: &[Tile]) {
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
fn draw_sand(ctx: &CanvasRenderingContext2d, th: &Theme) {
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
fn draw_decor(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize) {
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
fn wall_art(c: usize) -> usize {
    [0, 0, 0, 1, 1, 2][cell_hash(c, 11) as usize % 6]
}

fn draw_wall(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize, c: usize) {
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
fn draw_crate(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize, c: usize, sink: f64) {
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

fn draw_break(ctx: &CanvasRenderingContext2d, th: &Theme, kind: usize, c: usize, t: f64) {
    if t < 0.5 {
        ctx.set_global_alpha(1.0 - t * 2.0);
        draw_crate(ctx, th, kind, c, t * 1.6);
        ctx.set_global_alpha(1.0);
    }
    let (gx, gy) = cell_center(c);
    let (cx, cy) = pos3(gx, gy, 10.0);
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

// ---------------------------------------------------------------- flames

/// How big a burning cell's flame is: it flares up, then dies down.
fn flame_scale(left: u8) -> f64 {
    let age = FLAME_TICKS.saturating_sub(left) as f64;
    0.35 + 0.65 * (age / 4.0).min(1.0).min(left as f64 / 8.0)
}

pub(crate) fn burning(st: &State, tx: i32, ty: i32, bits: u8) -> bool {
    (0..W).contains(&tx) && (0..H).contains(&ty) && {
        let c = (ty * W + tx) as usize;
        st.flames[c] > 0 && st.flame_shape[c] & (bits | FLAME_CENTER) != 0
    }
}

/// One burning cell, in tiles.
struct Beam {
    x: f64,
    y: f64,
    /// Scales the width of every band.
    w: f64,
    /// Whether a bomb went off here.
    hub: bool,
    /// How far it reaches left and right, and up and down.
    h: [f64; 2],
    v: [f64; 2],
}

/// The burning cells; with `walls` only those on walls.
fn beams(st: &State, time: f64, walls: bool) -> Vec<Beam> {
    let mut beams = Vec::new();
    for c in 0..CELLS {
        let left = st.flames[c];
        if left == 0 || walls && st.tiles[c] != Tile::Wall {
            continue;
        }
        let (tx, ty) = cell_grid(c);
        let shape = st.flame_shape[c];
        let lane = |bits: u8, dx: i32, dy: i32| {
            let open = shape & (bits | FLAME_CENTER) != 0;
            [-1, 1].map(|s| if open && burning(st, tx + s * dx, ty + s * dy, bits) { 0.5 } else { 0.0 })
        };
        beams.push(Beam {
            x: tx as f64 + 0.5,
            y: ty as f64 + 0.5,
            w: flame_scale(left) * (1.0 + (time / 70.0 + c as f64 * 1.7).sin() * 0.05),
            hub: shape & FLAME_CENTER != 0,
            h: lane(FLAME_H, 1, 0),
            v: lane(FLAME_V, 0, 1),
        });
    }
    beams
}

impl Beam {
    /// The boxes of a band `width` wide, reaching `over` past the cell so the
    /// next cell's joins without a seam.
    fn boxes(&self, width: f64, over: f64) -> impl Iterator<Item = (f64, f64, f64, f64)> {
        let (x, y, w) = (self.x, self.y, width * self.w);
        let [l, r] = self.h.map(|d| if d > 0.0 { d + over } else { 0.0 });
        let [u, d] = self.v.map(|d| if d > 0.0 { d + over } else { 0.0 });
        [(l + r > 0.0, (x - l, y - w, l + r, 2.0 * w)), (u + d > 0.0, (x - w, y - u, 2.0 * w, u + d))].into_iter().filter_map(|(on, b)| on.then_some(b))
    }

    /// The radius of the disc that rounds off a band `width` wide. Where a
    /// beam passes straight through, its box hides the disc: no disc.
    fn disc(&self, width: f64) -> Option<f64> {
        let through = |[a, b]: [f64; 2]| a > 0.0 && b > 0.0;
        match (self.hub, through(self.h) || through(self.v)) {
            (true, _) => Some(width * self.w * 1.6),
            (false, false) => Some(width * self.w),
            (false, true) => None,
        }
    }
}

/// A band `width` wide as one path, for a see-through or glowing fill.
fn beam_path(ctx: &CanvasRenderingContext2d, beams: &[Beam], width: f64) {
    ctx.begin_path();
    for b in beams {
        for (x, y, w, h) in b.boxes(width, 0.0) {
            ctx.rect(x, y, w, h);
        }
        if let Some(r) = b.disc(width) {
            ctx.move_to(b.x + r, b.y);
            let _ = ctx.arc(b.x, b.y, r, 0.0, TAU);
        }
    }
}

/// Fills a band `width` wide with an opaque colour, box by box: browsers draw
/// many plain shapes much faster than one path that spans the board.
fn fill_beams(ctx: &CanvasRenderingContext2d, beams: &[Beam], width: f64, color: &str) {
    ctx.set_fill_style_str(color);
    for (x, y, w, h) in beams.iter().flat_map(|b| b.boxes(width, 0.02)) {
        ctx.fill_rect(x, y, w, h);
    }
    for (b, r) in beams.iter().filter_map(|b| Some((b, b.disc(width)?))) {
        ctx.begin_path();
        let _ = ctx.arc(b.x, b.y, r, 0.0, TAU);
        ctx.fill();
    }
}

/// The colours of the range power-up's rainbow, outside in.
const RAINBOW: [&str; 6] = ["#ff2d55", "#ff8a1f", "#ffe02e", "#2ee86b", "#1fb2ff", "#9b5cff"];
/// The look of a blast: its colour round the edge, in the body and near the
/// core, as "r,g,b". A blast is soft light with no edges: a wide halo, the body
/// and its brighter middle (both drawn small, in the glow layer, and stretched,
/// which blurs them), then a thin white-hot core that pulses, and forked
/// lightning out of the centre along every arm (`lightning`). It was six hard rainbow bands once. Each player picks one
/// in the menu; only their own screen changes.
pub struct BlastStyle {
    pub name: &'static str,
    glow: &'static str,
    body: &'static str,
    inner: &'static str,
    /// What runs out along the arms over the laser.
    fx: BlastFx,
}

/// What a blast style puts on its laser: lightning on it at full width, or
/// over a thin glowing scar crescent slashes (`slashes`) or drills (`drills`);
/// or no laser, a small explosion in every burning cell (`bursts`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlastFx {
    Bolts,
    Slash,
    Drill,
    Burst,
}

/// What stands over the board after everything else is drawn: the red
/// style's blades, the green one's drills, the explosions' fire and smoke.
#[derive(Default)]
struct Over {
    cuts: Vec<Cut>,
    drills: Vec<Drill>,
    bursts: Vec<Burst>,
}

pub const BLAST_STYLES: [BlastStyle; 4] = [
    BlastStyle { name: "Xanh điện", glow: "0,170,255", body: "40,215,255", inner: "190,246,255", fx: BlastFx::Bolts },
    BlastStyle { name: "Vết chém đỏ", glow: "255,20,50", body: "255,50,60", inner: "255,205,200", fx: BlastFx::Slash },
    BlastStyle { name: "Mũi khoan xanh", glow: "0,230,120", body: "60,255,160", inner: "205,255,225", fx: BlastFx::Drill },
    BlastStyle { name: "Nổ xung kích", glow: "255,110,20", body: "255,160,40", inner: "255,236,190", fx: BlastFx::Burst },
];

thread_local! {
    static BLAST_STYLE: Cell<usize> = const { Cell::new(0) };
}

/// Which of `BLAST_STYLES` blasts are drawn in.
pub fn set_blast_style(n: usize) {
    BLAST_STYLE.with(|s| s.set(n % BLAST_STYLES.len()));
}

/// Half-widths, in tiles, of the halo, the body and its middle, and the core.
const HALO_W: f64 = 0.4;
const BODY_W: f64 = 0.21;
const INNER_W: f64 = 0.11;
const CORE_W: f64 = 0.055;
/// How long one shape of the lightning lasts, in ms: it jumps, as sparks do,
/// but not every frame.
const ARC_MS: f64 = 70.0;

thread_local! {
    /// The last air raid seen, and the tick it was announced at: its fire burns
    /// and the screen shakes a moment after it is over.
    static LAST_RAID: Cell<Option<(Raid, u32)>> = const { Cell::new(None) };
}

/// The air raid under way or just over, and the ticks since it was announced.
fn recent_raid(st: &State) -> Option<(Raid, u32)> {
    if let Some(r) = st.raid {
        LAST_RAID.with(|l| l.set(Some((r, st.tick.saturating_sub(r.t as u32)))));
        return Some((r, r.t as u32));
    }
    let (r, start) = LAST_RAID.with(Cell::get)?;
    let t = st.tick.checked_sub(start)?;
    (t <= Raid::lands(r.steps() - 1) as u32 + FLAME_TICKS as u32).then_some((r, t))
}

/// The fire of an air raid apart from the rest, as two copies of `st`: the
/// rest, and the raid's alone.
fn split_raid_fire(st: &State) -> Option<(State, State)> {
    let (r, _) = recent_raid(st)?;
    let mut raid = [false; CELLS];
    for (x, y, _, _) in r.targets() {
        raid[(y * W + x) as usize] = true;
    }
    if !(0..CELLS).any(|c| raid[c] && st.flames[c] > 0) {
        return None;
    }
    let (mut rest, mut fire) = (st.clone(), st.clone());
    for (c, &hit) in raid.iter().enumerate() {
        if hit {
            rest.flames[c] = 0;
        } else {
            fire.flames[c] = 0;
        }
    }
    Some((rest, fire))
}

/// Ticks the screen shakes after each of a raid's bombs goes off.
const SHAKE_TICKS: f64 = 14.0;
/// How far it shakes at most, in CSS px.
pub const SHAKE_PX: f64 = 6.0;

/// How far to shift the screen while an air raid's bombs go off: each one
/// jolts it, and it settles in SHAKE_TICKS.
pub fn raid_shake(st: &State, time: f64) -> (f64, f64) {
    let Some((r, t)) = recent_raid(st) else { return (0.0, 0.0) };
    let k: f64 = (0..r.steps())
        .step_by(2)
        .map(|step| t as f64 - Raid::lands(step) as f64)
        .filter(|age| (0.0..SHAKE_TICKS).contains(age))
        .map(|age| (1.0 - age / SHAKE_TICKS).powi(2))
        .sum();
    let a = SHAKE_PX * k.min(1.0);
    (a * (time / 23.0).sin(), a * 0.7 * (time / 31.0 + 1.3).sin())
}

/// Blasts are beams of light lying on the floor (`BlastStyle`). With `walls`,
/// only the part crossing walls, drawn over them. Without the glow layer only
/// the core and the arcs are drawn. An air raid's bombs go off as explosions
/// whatever the style (`bursts`), as the explosions style draws every blast.
/// Gives back the blades, drills or explosions, to be drawn after everything
/// standing on the board (their glow is already in, under it).
fn draw_flame_floor(ctx: &CanvasRenderingContext2d, layers: Option<&Layers>, st: &State, time: f64, zoom: f64, walls: bool) -> Over {
    let style = &BLAST_STYLES[BLAST_STYLE.with(Cell::get)];
    let split = if style.fx == BlastFx::Burst { None } else { split_raid_fire(st) };
    let raid_bursts = match &split {
        Some((_, fire)) if !walls => bursts::bursts(fire),
        _ => Vec::new(),
    };
    let st = split.as_ref().map_or(st, |(rest, _)| rest);
    let beams = beams(st, time, walls);
    if beams.is_empty() {
        if raid_bursts.is_empty() {
            return Over::default();
        }
        if let Some(l) = layers {
            l.paint_glow(ctx, zoom, |g| bursts::draw_glow(g, &raid_bursts));
        }
        bursts::draw_floor(ctx, &raid_bursts, time);
        return Over { bursts: raid_bursts, ..Over::default() };
    }
    if style.fx == BlastFx::Burst {
        // no laser: the explosions stand over the walls anyway
        if walls {
            return Over::default();
        }
        let bursts = bursts::bursts(st);
        if let Some(l) = layers {
            l.paint_glow(ctx, zoom, |g| bursts::draw_glow(g, &bursts));
        }
        bursts::draw_floor(ctx, &bursts, time);
        return Over { bursts, ..Over::default() };
    }
    let fx = if walls { None } else { Some(style.fx) };
    let bolts = if fx == Some(BlastFx::Bolts) { lightning(st, time) } else { Vec::new() };
    let cuts = if fx == Some(BlastFx::Slash) { slashes(st) } else { Vec::new() };
    let drills = if fx == Some(BlastFx::Drill) { drills(st, time) } else { Vec::new() };
    // under slashes and drills the beam is only a scar, a thin line marking the fire
    let k = if style.fx == BlastFx::Bolts { 1.0 } else { 0.45 };
    let (halo_w, body_w, inner_w, core_w) = (HALO_W * k, BODY_W * k, INNER_W * k, CORE_W * k);
    if let Some(l) = layers {
        l.paint_glow(ctx, zoom, |g| {
            if !raid_bursts.is_empty() {
                g.save();
                bursts::draw_glow(g, &raid_bursts);
                g.restore();
            }
            blade_glow(g, &cuts, style);
            drill_glow(g, &drills, style);
            // the bolts' own glow first, in game pixels
            bolt_path(g, &bolts, true);
            g.set_shadow_color(&format!("rgba({},1)", style.glow));
            // a narrow halo only: a wide one blurred the bolts
            g.set_shadow_blur(8.0 / GLOW_SCALE);
            g.set_stroke_style_str(&format!("rgba({},0.8)", style.body));
            g.set_line_width(3.5);
            g.stroke();
            let _ = g.transform(T, 0.0, 0.0, T, OX, OY);
            g.set_shadow_color(&format!("rgba({},0.95)", style.glow));
            g.set_shadow_blur(22.0 / GLOW_SCALE);
            beam_path(g, &beams, halo_w);
            g.set_fill_style_str(&format!("rgba({},0.5)", style.glow));
            g.fill();
            g.set_shadow_blur(0.0);
            beam_path(g, &beams, body_w);
            g.set_fill_style_str(&format!("rgba({},0.95)", style.body));
            g.fill();
            beam_path(g, &beams, inner_w);
            g.set_fill_style_str(&format!("rgb({})", style.inner));
            g.fill();
        });
    }
    ctx.save();
    let _ = ctx.transform(T, 0.0, 0.0, T, OX, OY);
    let pulse = 1.0 + (time / 45.0).sin() * 0.25;
    fill_beams(ctx, &beams, core_w * 1.5 * pulse, "rgba(255,255,255,0.55)");
    fill_beams(ctx, &beams, core_w * pulse, "#ffffff");
    ctx.restore();
    draw_bolts(ctx, &bolts, style);
    if !walls {
        draw_flashes(ctx, st, style, time);
    }
    bursts::draw_floor(ctx, &raid_bursts, time);
    Over { cuts, drills, bursts: raid_bursts }
}

/// The blades' glow, in the glow layer: a few strengths, one blurred fill
/// each, not one per blade.
fn blade_glow(g: &CanvasRenderingContext2d, cuts: &[Cut], style: &BlastStyle) {
    if cuts.is_empty() {
        return;
    }
    g.set_shadow_color(&format!("rgba({},1)", style.glow));
    g.set_shadow_blur(18.0 / GLOW_SCALE);
    for band in 1..=3 {
        let (lo, hi) = ((band - 1) as f64 / 3.0, band as f64 / 3.0);
        g.begin_path();
        let mut any = false;
        for cut in cuts.iter().filter(|c| c.alpha > lo && c.alpha <= hi) {
            let (first, rest) = cut.shape.split_first().expect("a blade has points");
            g.move_to(first.0, first.1);
            for &(x, y) in rest {
                g.line_to(x, y);
            }
            g.close_path();
            any = true;
        }
        if any {
            g.set_fill_style_str(&format!("rgba({},{:.2})", style.body, 0.9 * hi));
            g.fill();
        }
    }
    // a red halo along each blade's edge, thin blades had almost none
    g.begin_path();
    for cut in cuts.iter().filter(|c| c.alpha > 0.5) {
        if let Some((first, rest)) = cut.edge.split_first() {
            g.move_to(first.0, first.1);
            for &(x, y) in rest {
                g.line_to(x, y);
            }
        }
    }
    g.set_stroke_style_str(&format!("rgba({},0.85)", style.body));
    g.set_line_width(6.0);
    g.set_line_cap("round");
    g.stroke();
    g.set_shadow_blur(0.0);
}

/// One blade, in game pixels: its outline, the white-hot line along its
/// bulging edge, two points across it for its shading (hot edge to cool
/// inside), how strongly it shows, and sparks flying off it.
struct Cut {
    shape: Vec<(f64, f64)>,
    edge: Vec<(f64, f64)>,
    front: (f64, f64),
    tail: (f64, f64),
    alpha: f64,
    sparks: Vec<((f64, f64), (f64, f64))>,
    /// Where it cut the floor: centre and half its length.
    slit: Option<(f64, f64, f64)>,
}

/// Ticks the cut at a blast's centre takes to fall from its top tip to the
/// floor, and to fade once it has landed (after holding a tick).
const FALL_TICKS: f64 = 4.0;
const FADE_TICKS: f64 = 8.0;
/// Ticks a blade takes to run from a blast's centre to the end of its arm;
/// the rest of the fire's life it fades there.
const SWEEP_TICKS: f64 = 14.0;

/// How the blades look (picked from five, 2026-12-27): `BLADE_H` tall,
/// bulging `BLADE_BULGE` at the middle, a red body `BLADE_WIDE` across (all in
/// tiles), its top tipped `BLADE_LEAN` (radians, 25 degrees) the way it
/// bulges, its tips drawn out sharp by `BLADE_TAPER`; `BLADE_EDGE` is the width
/// of its hot edge and of that edge's white core (game pixels); `GHOSTS`
/// fainter copies trail a running one, `GHOST_GAP` tiles apart.
const BLADE_H: f64 = 1.55;
const BLADE_BULGE: f64 = 0.34;
const BLADE_WIDE: f64 = 0.17;
const BLADE_LEAN: f64 = 0.44;
const BLADE_TAPER: f64 = 1.25;
const BLADE_EDGE: (f64, f64) = (2.2, 1.0);
const GHOSTS: usize = 2;
const GHOST_GAP: f64 = 0.6;

/// A blade's shape, standing with its foot at the origin (x its bulge, y up
/// negative), onto the screen: its top tipped toward `side`.
fn tipped(side: f64) -> [f64; 4] {
    let (sin, cos) = (BLADE_LEAN * side).sin_cos();
    [cos, -sin, sin, cos]
}

/// The blades of the blasts, crescents white-hot along their bulging edge.
/// Where a blast goes off a cut falls from above, two blades back to back,
/// sparks splashing where they land; then out along every arm that burns one
/// blade runs from the centre to the arm's end, bulging the way it runs and
/// leaning that way, fainter ones trailing it, sparks grinding off the floor
/// behind its foot. Up and down the screen a standing blade would be seen
/// edge on, a bare line: there it lies across the fire instead, bulging the
/// way it runs, flattened as the camera sees the floor.
fn slashes(st: &State) -> Vec<Cut> {
    let mut out = Vec::new();
    for c in (0..CELLS).filter(|&c| st.flames[c] > 0 && st.flame_shape[c] & FLAME_CENTER != 0) {
        let (tx, ty) = cell_grid(c);
        let centre = pos(tx as f64 + 0.5, ty as f64 + 0.5);
        let age = FLAME_TICKS.saturating_sub(st.flames[c]) as f64;
        let alpha = if age <= FALL_TICKS + 1.0 { 1.0 } else { 1.0 - (age - FALL_TICKS - 1.0) / FADE_TICKS };
        if alpha > 0.0 {
            let fall = (age / FALL_TICKS).min(1.0);
            let drawn = 1.0 - (1.0 - fall) * (1.0 - fall);
            for (k, side) in [1.0, -1.0].into_iter().enumerate() {
                out.push(blade(tipped(side), (centre.0, centre.1 + T * 0.12), side, 1.2, drawn, alpha, age - FALL_TICKS, c * 2 + k));
            }
        }
        let p = (age / SWEEP_TICKS).min(1.0);
        let fade = if age < SWEEP_TICKS { 1.0 } else { 1.0 - (age - SWEEP_TICKS) / (FLAME_TICKS as f64 - SWEEP_TICKS) };
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let bits = if dx != 0 { FLAME_H } else { FLAME_V };
            let mut reach = 0;
            while burning(st, tx + dx * (reach + 1), ty + dy * (reach + 1), bits) {
                reach += 1;
            }
            if reach == 0 {
                continue;
            }
            let (fx, fy) = (dx as f64, dy as f64);
            // up and down: lying across the fire, its middle on it
            let (side, frame, shift) = if dx != 0 { (fx, tipped(fx), 0.0) } else { (1.0, [0.0, -0.8, fy * 0.6, 0.0], -T * BLADE_H * 0.4) };
            let u = p * (reach as f64 + 0.3) * T;
            let ghosts = if p < 1.0 { GHOSTS + 1 } else { 1 };
            for g in 0..ghosts {
                let ug = u - g as f64 * GHOST_GAP * T;
                if ug < T * 0.4 {
                    continue; // still in the cut at the centre
                }
                let foot = (centre.0 + fx * ug + shift, centre.1 + fy * ug + T * 0.12);
                let strength = fade * 0.4_f64.powi(g as i32);
                let mut cut = blade(frame, foot, side, 1.0, 1.0, strength, -1.0, 0);
                if g == 0 && p < 1.0 {
                    cut.sparks = (0..4)
                        .map(|k| {
                            let r = cell_hash(c * 8 + d as usize * 2 + k, age as u32);
                            let back = T * (0.05 + (r % 30) as f64 / 100.0);
                            let len = T * (0.2 + ((r >> 8) % 25) as f64 / 100.0);
                            let rise = 0.35 + ((r >> 16) % 50) as f64 / 100.0;
                            let at = (foot.0 - shift - fx * back, foot.1 - fy * back);
                            (at, (at.0 - fx * len + if dx == 0 { side * len * 0.4 } else { 0.0 }, at.1 - fy * len - len * rise))
                        })
                        .collect();
                }
                out.push(cut);
            }
        }
    }
    out
}

/// One blade with its foot on `foot`, in game pixels: a crescent `size`
/// times the usual, standing and bulging to `side` (1 right, -1 left)
/// and then put on the screen by `frame` (x and y to screen x, x and y to
/// screen y), drawn from its top tip `drawn` (0 to 1) of the way down;
/// `landed` ticks after it reached the floor (if not negative), it cuts the
/// floor there and sparks splash up.
#[allow(clippy::too_many_arguments)]
fn blade(frame: [f64; 4], foot: (f64, f64), side: f64, size: f64, drawn: f64, alpha: f64, landed: f64, seed: usize) -> Cut {
    // drawn standing with its foot at the origin, then put on the screen
    let h = T * BLADE_H * size;
    let bulge = T * BLADE_BULGE * size;
    let (top, ctl) = ((0.0, -h), (side * bulge * 2.0, -h / 2.0));
    let at = |t: f64| {
        let m = 1.0 - t;
        (2.0 * m * t * ctl.0 + m * m * top.0, m * m * top.1 + 2.0 * m * t * ctl.1)
    };
    let out = |t: f64| {
        let (dx, dy) = (2.0 * (1.0 - t) * (ctl.0 - top.0) - 2.0 * t * ctl.0, 2.0 * (1.0 - t) * (ctl.1 - top.1) - 2.0 * t * ctl.1);
        let l = dx.hypot(dy).max(1e-6);
        (dy / l * side, -dx / l * side)
    };
    let place = |(x, y): (f64, f64)| (foot.0 + frame[0] * x + frame[1] * y, foot.1 + frame[2] * x + frame[3] * y);
    let n = 16;
    let wide = T * BLADE_WIDE * size * drawn.sqrt();
    let mut outer = Vec::with_capacity(n + 1);
    let mut inner = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let u = i as f64 / n as f64;
        let t = drawn * u;
        let (p, o) = (at(t), out(t));
        // thickest past the middle, the tips drawn out sharp
        let w = wide * (PI * u.powf(1.3)).sin().powf(BLADE_TAPER);
        outer.push(place(p));
        inner.push(place((p.0 - o.0 * w, p.1 - o.1 * w)));
    }
    let edge = outer[1..n].to_vec();
    let mid = (n * 3) / 5;
    let (o, i) = (outer[mid], inner[mid]);
    let front = (o.0 + (o.0 - i.0) * 0.3, o.1 + (o.1 - i.1) * 0.3);
    let tail = (o.0 + (i.0 - o.0) * 1.6, o.1 + (i.1 - o.1) * 1.6);
    inner.reverse();
    outer.extend(inner);
    let sparks = if (0.0..5.0).contains(&landed) {
        let q = landed / 5.0;
        (0..5)
            .map(|k| {
                let r = cell_hash(seed * 8 + k, 7);
                let a = PI * (1.05 + 0.9 * (r % 100) as f64 / 100.0);
                let (ux, uy) = (a.cos(), a.sin());
                let r0 = T * (0.08 + 0.55 * q) * (0.7 + (r >> 8) as f64 % 60.0 / 100.0);
                let l = T * (0.08 + 0.25 * (1.0 - q));
                ((foot.0 + ux * r0, foot.1 + uy * r0), (foot.0 + ux * (r0 + l), foot.1 + uy * (r0 + l)))
            })
            .collect()
    } else {
        Vec::new()
    };
    // the cut it leaves in the floor, opening as it lands and closing again
    let slit = (landed >= 0.0).then(|| (foot.0, foot.1, T * 0.34 * size * (1.0 - landed / 10.0).clamp(0.3, 1.0)));
    Cut { shape: outer, edge, front, tail, alpha, sparks, slit }
}

/// Ticks a drill takes to bore from a blast's centre to the end of its arm;
/// the rest of the fire's life it fades there.
const DRILL_TICKS: f64 = 16.0;
/// How long one turn of a drill takes, in ms.
const DRILL_TURN_MS: f64 = 150.0;
/// One twist of its strands along the arm, and how far they swing out from
/// it, in tiles.
const DRILL_WAVE: f64 = 0.9;
const DRILL_SWING: f64 = 0.2;

/// One drill boring along an arm, in game pixels: where it set out from, its
/// tip, the way it bores, how far it has turned (turns), how strongly it
/// shows, and sparks flying back off it.
struct Drill {
    from: (f64, f64),
    tip: (f64, f64),
    dir: (f64, f64),
    turn: f64,
    alpha: f64,
    sparks: Vec<((f64, f64), (f64, f64))>,
}

impl Drill {
    /// Across the way it bores.
    fn perp(&self) -> (f64, f64) {
        (-self.dir.1, self.dir.0)
    }

    /// How far it has bored from where it set out.
    fn bored(&self) -> f64 {
        (self.tip.0 - self.from.0).hypot(self.tip.1 - self.from.1)
    }

    /// Where its glow sits: on the point up and down the screen, half a tile
    /// back from it sideways.
    fn glow_at(&self) -> (f64, f64) {
        if self.dir.0 == 0.0 { self.tip } else { (self.tip.0 - self.dir.0 * T * 0.55, self.tip.1) }
    }
}

/// The drills of the blasts: from each centre, out along every arm that
/// burns, an energy drill bores to the arm's end, spinning, sparks flying back
/// off it, then fades there.
fn drills(st: &State, time: f64) -> Vec<Drill> {
    let mut out = Vec::new();
    for c in (0..CELLS).filter(|&c| st.flames[c] > 0 && st.flame_shape[c] & FLAME_CENTER != 0) {
        let (tx, ty) = cell_grid(c);
        let (cx, cy) = pos(tx as f64 + 0.5, ty as f64 + 0.5);
        let from = (cx, cy - T * 0.08);
        let age = FLAME_TICKS.saturating_sub(st.flames[c]) as f64;
        let p = (age / DRILL_TICKS).min(1.0);
        let fade = if age < DRILL_TICKS { 1.0 } else { 1.0 - (age - DRILL_TICKS) / (FLAME_TICKS as f64 - DRILL_TICKS) };
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let bits = if dx != 0 { FLAME_H } else { FLAME_V };
            let mut reach = 0;
            while burning(st, tx + dx * (reach + 1), ty + dy * (reach + 1), bits) {
                reach += 1;
            }
            if reach == 0 {
                continue;
            }
            let dir = (dx as f64, dy as f64);
            let u = (p * (reach as f64 + 0.25) * T).max(T * 0.4);
            let tip = (from.0 + dir.0 * u, from.1 + dir.1 * u);
            let perp = (-dir.1, dir.0);
            let sparks = if p < 1.0 {
                (0..6)
                    .map(|k| {
                        let r = cell_hash(c * 8 + d as usize * 2 + k, age as u32);
                        let side = if r & 1 == 0 { 1.0 } else { -1.0 };
                        let back = T * (0.1 + (r >> 4) as f64 % 40.0 / 100.0);
                        let spread = T * (0.15 + (r >> 9) as f64 % 30.0 / 100.0) * side;
                        let len = T * (0.12 + (r >> 14) as f64 % 18.0 / 100.0);
                        let at = (tip.0 - dir.0 * back + perp.0 * spread, tip.1 - dir.1 * back + perp.1 * spread - T * 0.05);
                        let away = (-dir.0 * 0.6 + perp.0 * side, -dir.1 * 0.6 + perp.1 * side - 0.5);
                        (at, (at.0 + away.0 * len, at.1 + away.1 * len))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            out.push(Drill { from, tip, dir, turn: time / DRILL_TURN_MS + c as f64 * 0.37, alpha: fade, sparks });
        }
    }
    out
}

/// The drills' glow, in the glow layer: a soft light round each point and
/// along the stretch it has bored.
fn drill_glow(g: &CanvasRenderingContext2d, drills: &[Drill], style: &BlastStyle) {
    let lit: Vec<&Drill> = drills.iter().filter(|d| d.alpha > 0.3).collect();
    if lit.is_empty() {
        return;
    }
    g.set_shadow_color(&format!("rgba({},1)", style.glow));
    g.set_shadow_blur(16.0 / GLOW_SCALE);
    g.set_fill_style_str(&format!("rgba({},0.8)", style.body));
    g.begin_path();
    for d in &lit {
        let (x, y) = d.glow_at();
        let r = T * 0.425;
        g.move_to(x + r, y);
        let _ = g.ellipse(x, y, r, r * if d.dir.0 == 0.0 { 0.9 } else { 0.75 }, 0.0, 0.0, TAU);
    }
    g.fill();
    g.begin_path();
    for d in &lit {
        g.move_to(d.from.0, d.from.1);
        g.line_to(d.tip.0, d.tip.1);
    }
    g.set_stroke_style_str(&format!("rgba({},0.7)", style.body));
    g.set_line_width(T * 0.41);
    g.stroke();
    g.set_shadow_blur(0.0);
}

/// The drills in sharp: two strands twisting round the bored stretch,
/// closing in on a small bright point at the front, turning as it goes, and
/// the sparks as short streaks.
fn draw_drills(ctx: &CanvasRenderingContext2d, drills: &[Drill], style: &BlastStyle) {
    if drills.is_empty() {
        return;
    }
    let body = format!("rgb({})", style.body);
    let hot = format!("rgb({})", style.inner);
    ctx.save();
    ctx.set_line_cap("round");
    ctx.set_line_join("round");
    for d in drills {
        let alpha = d.alpha.clamp(0.0, 1.0);
        let perp = d.perp();
        let len = d.bored();
        let start = T * 0.3;
        if len > start {
            for strand in 0..2 {
                ctx.begin_path();
                let mut s = start;
                while s <= len {
                    let swing = T * DRILL_SWING * ((len - s) / (T * 0.5)).min(1.0) * ((s - start) / (T * 0.3)).min(1.0);
                    let off = swing * (TAU * (s / (T * DRILL_WAVE) - d.turn) + strand as f64 * PI).sin();
                    let (x, y) = (d.from.0 + d.dir.0 * s + perp.0 * off, d.from.1 + d.dir.1 * s + perp.1 * off);
                    if s == start {
                        ctx.move_to(x, y);
                    } else {
                        ctx.line_to(x, y);
                    }
                    s += 3.0;
                }
                ctx.set_global_alpha(alpha * if strand == 0 { 1.0 } else { 0.55 });
                ctx.set_stroke_style_str(&body);
                ctx.set_line_width(3.4);
                ctx.stroke();
                ctx.set_stroke_style_str(&hot);
                ctx.set_line_width(1.3);
                ctx.stroke();
            }
            ctx.set_global_alpha(alpha);
            // the bright point it ends in
            let (l, r) = (T * 0.42, T * 0.13);
            let back = (d.tip.0 - d.dir.0 * l, d.tip.1 - d.dir.1 * l);
            poly(ctx, &[(back.0 + perp.0 * r, back.1 + perp.1 * r), d.tip, (back.0 - perp.0 * r, back.1 - perp.1 * r)]);
            ctx.set_fill_style_str(&hot);
            ctx.fill();
            star(ctx, d.tip.0, d.tip.1, 4.0, 4, "#ffffff", 0.0);
        }
        if !d.sparks.is_empty() {
            ctx.set_global_alpha(alpha);
            ctx.begin_path();
            for &((x0, y0), (x1, y1)) in &d.sparks {
                ctx.move_to(x0, y0);
                ctx.line_to(x1, y1);
            }
            ctx.set_stroke_style_str(&format!("rgba({},0.9)", style.body));
            ctx.set_line_width(2.0);
            ctx.stroke();
            ctx.set_stroke_style_str(&hot);
            ctx.set_line_width(1.0);
            ctx.stroke();
        }
    }
    ctx.restore();
}

/// The slashes in sharp: red crescents, a white-hot line along each front, and
/// the sparks as short white and red streaks.
fn draw_slashes(ctx: &CanvasRenderingContext2d, cuts: &[Cut], style: &BlastStyle) {
    if cuts.is_empty() {
        return;
    }
    let (hot, body, cool) = (format!("rgb({})", style.inner), format!("rgb({})", style.body), format!("rgba({},0.55)", style.glow));
    let (slit, spark) = (format!("rgba({},0.85)", style.body), format!("rgba({},0.9)", style.glow));
    ctx.save();
    ctx.set_line_cap("round");
    for cut in cuts {
        ctx.set_global_alpha(cut.alpha.clamp(0.0, 1.0));
        if let Some((x, y, r)) = cut.slit {
            oval(ctx, x, y, r, r * 0.22, 0.0);
            ctx.set_fill_style_str(&slit);
            ctx.fill();
            oval(ctx, x, y, r * 0.8, r * 0.07, 0.0);
            ctx.set_fill_style_str("#ffffff");
            ctx.fill();
        }
        // hot at the front, cooling to deep red at the trailing tips
        let shade = ctx.create_linear_gradient(cut.front.0, cut.front.1, cut.tail.0, cut.tail.1);
        let _ = shade.add_color_stop(0.0, &hot);
        let _ = shade.add_color_stop(0.35, &body);
        let _ = shade.add_color_stop(1.0, &cool);
        poly(ctx, &cut.shape);
        ctx.set_fill_style_canvas_gradient(&shade);
        ctx.fill();
        ctx.begin_path();
        for (i, &(x, y)) in cut.edge.iter().enumerate() {
            if i == 0 {
                ctx.move_to(x, y);
            } else {
                ctx.line_to(x, y);
            }
        }
        ctx.set_stroke_style_str(&hot);
        ctx.set_line_width(BLADE_EDGE.0);
        ctx.stroke();
        ctx.set_stroke_style_str("#ffffff");
        ctx.set_line_width(BLADE_EDGE.1);
        ctx.stroke();
        if !cut.sparks.is_empty() {
            ctx.begin_path();
            for &((x0, y0), (x1, y1)) in &cut.sparks {
                ctx.move_to(x0, y0);
                ctx.line_to(x1, y1);
            }
            ctx.set_stroke_style_str(&spark);
            ctx.set_line_width(2.4);
            ctx.stroke();
            ctx.set_stroke_style_str("rgba(255,240,235,0.95)");
            ctx.set_line_width(1.0);
            ctx.stroke();
        }
    }
    ctx.restore();
}

/// One forked line of lightning, in game pixels, and whether it is a main
/// bolt (thicker) or a branch.
struct Bolt {
    pts: Vec<(f64, f64)>,
    main: bool,
}

/// A small random number generator for the bolts' shapes, from a seed.
struct Spark(u32);

impl Spark {
    /// Between -1 and 1.
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 20001) as f64 / 10000.0 - 1.0
    }
}

/// A jagged line from `a` to `b`: the middle of every piece pushed aside, again
/// and again, each time less (`rough` of the piece's length at first, or of a
/// tile and a half if longer: a long bolt must not stray far off its beam, the
/// cells that burn).
fn jag(a: (f64, f64), b: (f64, f64), rough: f64, levels: u32, rng: &mut Spark) -> Vec<(f64, f64)> {
    let mut pts = vec![a, b];
    let mut push = rough;
    for _ in 0..levels {
        let mut next = Vec::with_capacity(pts.len() * 2);
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let (dx, dy) = (x1 - x0, y1 - y0);
            let len = dx.hypot(dy).max(1e-6);
            let off = rng.next() * push * len.min(T * 1.5);
            next.push(w[0]);
            next.push(((x0 + x1) / 2.0 - dy / len * off, (y0 + y1) / 2.0 + dx / len * off));
        }
        next.push(*pts.last().unwrap_or(&b));
        pts = next;
        push *= 0.6;
    }
    pts
}

/// Lightning out of every blast's centre: along each arm a forked bolt as far as
/// the arm burns, with branches splitting off it and twigs off those, and a few
/// loose sparks round it, all of it within the beam's glow and a tenth more
/// (`in_band`). A new shape every `ARC_MS`; weaker as the blast dies down.
fn lightning(st: &State, time: f64) -> Vec<Bolt> {
    let frame = (time / ARC_MS) as u32;
    let mut out = Vec::new();
    for c in (0..CELLS).filter(|&c| st.flames[c] > 0 && st.flame_shape[c] & FLAME_CENTER != 0) {
        let (tx, ty) = cell_grid(c);
        let mut rng = Spark(cell_hash(c, frame.wrapping_mul(2_654_435_761)) | 1);
        let strength = flame_scale(st.flames[c]);
        let centre = pos(tx as f64 + 0.5, ty as f64 + 0.5);
        // no further from the beam's middle than its glow reaches, and a tenth
        let lim = HALO_W * 1.1 * T * strength;
        let mut arms = Vec::new();
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let bits = if dx != 0 { FLAME_H } else { FLAME_V };
            let mut reach = 0;
            while burning(st, tx + dx * (reach + 1), ty + dy * (reach + 1), bits) {
                reach += 1;
            }
            let dir = (dx as f64, dy as f64);
            let umax = reach as f64 * T + lim;
            arms.push((dir, reach, umax));
            let len = (reach as f64 + 0.35) * T * (0.75 + 0.25 * strength);
            let end = (centre.0 + dir.0 * len, centre.1 + dir.1 * len);
            let main = jag(centre, end, 0.3, 6, &mut rng);
            // branches off the main bolt, slanting forward, and twigs off them
            let forks = 1 + reach.min(4) as usize + (rng.next() > 0.3) as usize;
            for _ in 0..forks {
                let i = 3 + ((rng.next() + 1.0) / 2.0 * (main.len() - 5) as f64) as usize;
                let from = main[i.min(main.len() - 1)];
                let side = if rng.next() > 0.0 { 1.0 } else { -1.0 };
                let a = dir.1.atan2(dir.0) + side * (0.45 + 0.5 * (rng.next() + 1.0) / 2.0);
                let l = T * (0.6 + 1.0 * (rng.next() + 1.0) / 2.0) * strength;
                let to = (from.0 + a.cos() * l, from.1 + a.sin() * l);
                let branch = jag(from, to, 0.4, 3, &mut rng);
                if rng.next() > 0.2 {
                    let j = branch.len() / 2;
                    let a2 = a + side * 0.6 * (rng.next() + 1.0);
                    let l2 = l * 0.45;
                    let tip = (branch[j].0 + a2.cos() * l2, branch[j].1 + a2.sin() * l2);
                    let twig = jag(branch[j], tip, 0.45, 2, &mut rng);
                    out.push(Bolt { pts: in_band(twig, centre, dir, umax, lim), main: false });
                }
                out.push(Bolt { pts: in_band(branch, centre, dir, umax, lim), main: false });
            }
            out.push(Bolt { pts: in_band(main, centre, dir, umax, lim), main: true });
        }
        // loose sparks crackling on the beams near the centre
        for _ in 0..3 {
            let (dir, reach, umax) = arms[((rng.next() + 1.0) * 2.0) as usize % 4];
            let u = T * (0.5 + (reach.min(2) as f64) * 0.5 * (rng.next() + 1.0) / 2.0);
            let v = rng.next() * lim * 0.6;
            let from = (centre.0 + dir.0 * u - dir.1 * v, centre.1 + dir.1 * u + dir.0 * v);
            let to = (from.0 + rng.next() * T * 0.35, from.1 + rng.next() * T * 0.35);
            out.push(Bolt { pts: in_band(jag(from, to, 0.5, 2, &mut rng), centre, dir, umax, lim), main: false });
        }
    }
    out
}

/// A bolt made to fit the beam of an arm going `dir` from `centre`: squeezed
/// across, its shape kept, till no point is more than `lim` off the beam's
/// middle, and cut short at `umax` along it.
fn in_band(pts: Vec<(f64, f64)>, centre: (f64, f64), dir: (f64, f64), umax: f64, lim: f64) -> Vec<(f64, f64)> {
    let local = |(x, y): (f64, f64)| {
        let (rx, ry) = (x - centre.0, y - centre.1);
        (rx * dir.0 + ry * dir.1, -rx * dir.1 + ry * dir.0)
    };
    let widest = pts.iter().map(|&p| local(p).1.abs()).fold(0.0, f64::max);
    let k = if widest > lim { lim / widest } else { 1.0 };
    pts.into_iter()
        .map(|p| {
            let (u, v) = local(p);
            let (u, v) = (u.min(umax), v * k);
            (centre.0 + u * dir.0 - v * dir.1, centre.1 + u * dir.1 + v * dir.0)
        })
        .collect()
}

/// A white-hot flash where each blast is lighting up from, flaring with the
/// lightning's shapes and fading as the blast dies down.
fn draw_flashes(ctx: &CanvasRenderingContext2d, st: &State, style: &BlastStyle, time: f64) {
    let frame = (time / ARC_MS) as u32;
    for c in (0..CELLS).filter(|&c| st.flames[c] > 0 && st.flame_shape[c] & FLAME_CENTER != 0) {
        let (tx, ty) = cell_grid(c);
        let (x, y) = pos(tx as f64 + 0.5, ty as f64 + 0.5);
        let flare = 0.85 + 0.15 * (cell_hash(c, frame) % 100) as f64 / 100.0;
        let r = T * 0.62 * flame_scale(st.flames[c]) * flare;
        let Ok(g) = ctx.create_radial_gradient(x, y, 0.0, x, y, r) else { continue };
        let _ = g.add_color_stop(0.0, "rgba(255,255,255,1)");
        let _ = g.add_color_stop(0.3, "rgba(255,255,255,0.9)");
        let _ = g.add_color_stop(0.55, &format!("rgba({},0.55)", style.body));
        let _ = g.add_color_stop(1.0, &format!("rgba({},0)", style.glow));
        ctx.set_fill_style_canvas_gradient(&g);
        ctx.fill_rect(x - r, y - r, 2.0 * r, 2.0 * r);
    }
}

/// The bolts as one path: only the main ones, or all of them.
fn bolt_path(ctx: &CanvasRenderingContext2d, bolts: &[Bolt], main_only: bool) {
    ctx.begin_path();
    for b in bolts.iter().filter(|b| b.main || !main_only) {
        if let Some(&(x, y)) = b.pts.first() {
            ctx.move_to(x, y);
            for &(x, y) in &b.pts[1..] {
                ctx.line_to(x, y);
            }
        }
    }
}

/// The bolts in sharp: a thin coloured line with a white-hot one inside it, the
/// main bolts thicker than their branches, corners pointed (mitred), not round.
fn draw_bolts(ctx: &CanvasRenderingContext2d, bolts: &[Bolt], style: &BlastStyle) {
    if bolts.is_empty() {
        return;
    }
    ctx.save();
    ctx.set_line_join("miter");
    ctx.set_miter_limit(6.0);
    ctx.set_line_cap("butt");
    bolt_path(ctx, bolts, false);
    ctx.set_stroke_style_str(&format!("rgba({},0.9)", style.glow));
    ctx.set_line_width(1.9);
    ctx.stroke();
    ctx.set_stroke_style_str("#ffffff");
    ctx.set_line_width(0.9);
    ctx.stroke();
    bolt_path(ctx, bolts, true);
    ctx.set_stroke_style_str(&format!("rgba({},0.95)", style.glow));
    ctx.set_line_width(3.2);
    ctx.stroke();
    ctx.set_stroke_style_str("#ffffff");
    ctx.set_line_width(1.6);
    ctx.stroke();
    ctx.restore();
}

// ---------------------------------------------------------------- frame

fn begin(ctx: &CanvasRenderingContext2d, zoom: f64) {
    let _ = ctx.set_transform(zoom, 0.0, 0.0, zoom, 0.0, 0.0);
    ctx.set_line_join("round");
    ctx.set_line_cap("butt");
    ctx.set_global_alpha(1.0);
}

#[derive(Clone, Copy)]
enum Obj {
    /// The walls and crates of a row.
    Row(i32),
    Break(usize, f64),
    Item(usize),
    /// An ice spike on a cell, ticks since it came out.
    Spike(usize, u16),
    Bomb(usize),
    Death(usize),
    Player(usize),
    Monster(usize),
}

/// Where a hero standing at grid (gx, gy) has its feet on screen.
fn feet(gx: f64, gy: f64) -> (f64, f64) {
    let (x, y) = pos(gx, gy);
    (x, y + FEET)
}

pub fn draw(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, v: &View, fx: &Fx, zoom: f64) {
    let st = v.st;
    let kind = theme_kind(st.theme);
    let th = theme(kind);
    let teams = is_team_game(st);
    floor(ctx, layers.as_deref_mut(), kind, &st.tiles, zoom);
    begin(ctx, zoom);
    if base(kind) == LAKE {
        let below_lanterns: Vec<usize> = lanterns(&st.tiles).into_iter().map(|c| c + W as usize).filter(|&c| c < CELLS && st.tiles[c] == Tile::Wall).collect();
        ambient::water(ctx, &st.tiles, art(kind), &below_lanterns, v.time, |ctx| mirror_players(ctx, v, fx));
    }

    for b in &st.bombs {
        let (gx, gy, z) = bomb_spot(b);
        let (x, y) = pos(gx, gy);
        let k = 1.0 - z / THROW_Z * 0.4;
        shadow(ctx, x + 2.0, y + BOMB_DROP, 11.0 * k, 5.5 * k);
    }
    for (c, item) in st.items.iter().enumerate() {
        if item.is_some() {
            let (gx, gy) = cell_center(c);
            let (x, y) = pos(gx, gy);
            shadow(ctx, x, y + 14.0, 14.0, 5.0);
        }
    }
    for (i, p) in st.players.iter().enumerate() {
        if p.alive {
            let (gx, gy) = player_grid(v, i);
            let (x, y) = feet(gx, gy);
            shadow(ctx, x, y, 12.0, 5.5);
        }
    }
    for m in &st.monsters {
        let (gx, gy) = (units_to_tiles(m.x), units_to_tiles(m.y));
        if m.big() {
            let k = 1.0 - monsters::hover(m, v.time) / monsters::LAND_HEIGHT * 0.7;
            let (x, y) = pos(gx, gy + 0.55);
            shadow(ctx, x, y, 54.0 * k, 18.0 * k);
        } else if matches!(m.act, Act::Roam) {
            let (x, y) = feet(gx, gy);
            let k = if m.kind == Kind::Bee { 0.6 } else { 1.0 };
            shadow(ctx, x, y, 14.0 * k, 6.0 * k);
        }
    }
    for (i, p) in st.players.iter().enumerate() {
        if p.alive {
            let (gx, gy) = player_grid(v, i);
            let (x, y) = feet(gx, gy);
            oval(ctx, x, y, 15.0, 7.0, 0.0);
            ctx.set_stroke_style_str(player_color(st, i, teams));
            ctx.set_line_width(3.2);
            ctx.stroke();
        }
    }
    let over = draw_flame_floor(ctx, layers.as_deref(), st, v.time, zoom, false);
    draw_warnings(ctx, st, v.time);
    gifts::draw_floor(ctx, st, v.time);
    draw_homecomings(ctx, v);

    // everything standing up, from the back row forward
    let mut objs: Vec<(f64, u8, Obj)> = Vec::new();
    for ty in 0..H {
        objs.push((ty as f64 + 0.5, 0, Obj::Row(ty)));
    }
    for (c, item) in st.items.iter().enumerate() {
        if item.is_some() {
            objs.push((cell_center(c).1, 1, Obj::Item(c)));
        }
    }
    for &(c, t) in &fx.breaks {
        objs.push((cell_center(c).1, 0, Obj::Break(c, t)));
    }
    for (k, b) in st.bombs.iter().enumerate() {
        objs.push((bomb_spot(b).1, 2, Obj::Bomb(k)));
    }
    for (k, d) in fx.deaths.iter().enumerate() {
        objs.push((d.gy, 4, Obj::Death(k)));
    }
    for (i, p) in st.players.iter().enumerate() {
        if p.alive {
            objs.push((player_grid(v, i).1, 5, Obj::Player(i)));
        }
    }
    for (k, m) in st.monsters.iter().enumerate() {
        objs.push((monster_feet(m).1, 5, Obj::Monster(k)));
        if let Act::Frost { t, .. } = m.act {
            for (c, r) in frost_cells(st, m) {
                if let Some(age) = t.checked_sub(spike_at(r)).filter(|&age| age < SPIKE_TICKS) {
                    objs.push((cell_center(c).1, 3, Obj::Spike(c, age)));
                }
            }
        }
    }
    objs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for &(_, _, obj) in &objs {
        match obj {
            Obj::Row(ty) => lay_row(ctx, layers.as_deref_mut(), kind, ty, &st.tiles, zoom),
            Obj::Break(c, t) => draw_break(ctx, th, kind, c, ((v.time - t) / BREAK_MS).clamp(0.0, 1.0)),
            Obj::Item(c) => {
                if let Some(item) = st.items[c] {
                    let (gx, gy) = cell_center(c);
                    let bob = (v.time / 260.0 + c as f64 * 0.7).sin() * 2.0;
                    // high enough that a block in the row below does not hide its foot
                    let (x, y) = pos3(gx, gy, 14.0 + bob);
                    draw_item(ctx, item, x, y);
                }
            }
            Obj::Spike(c, age) => {
                let (gx, gy) = cell_center(c);
                let (x, y) = pos(gx, gy);
                ice_spikes(ctx, x, y + T * 0.34, spike_height(age));
            }
            Obj::Bomb(k) => {
                let b = &st.bombs[k];
                let (gx, gy, z) = bomb_spot(b);
                let (x, y) = pos3(gx, gy, z);
                if let Some(d) = b.slide {
                    draw_streaks(ctx, x, y + BOMB_DROP - 12.0, d, v.time);
                }
                let hurry = b.fuse < 45;
                let r = 12.0 * (1.0 + (v.time / if hurry { 60.0 } else { 150.0 }).sin() * if hurry { 0.08 } else { 0.04 });
                let look = if b.owner == BOSS_OWNER { Look::Lava } else { Look::Skin(st.players[b.owner as usize].skin) };
                let fall = fx.falling(b.id, v.time);
                if fall > 0.0 {
                    // a target ring where it will land
                    oval(ctx, x, y + BOMB_DROP - 2.0, 15.0 * (1.2 - fall * 0.5), 7.0 * (1.2 - fall * 0.5), 0.0);
                    ctx.set_stroke_style_str(RED_D);
                    ctx.set_line_width(2.5);
                    ctx.stroke();
                }
                let by = y + BOMB_DROP - fall * fall * DROP_HEIGHT;
                draw_bomb(ctx, look, x, by, r, v.time, hurry, b.id as f64);
                if b.remote {
                    antenna(ctx, x, by - r - 1.0, r, v.time);
                }
            }
            Obj::Death(k) => draw_death(ctx, &fx.deaths[k], v.time),
            Obj::Player(i) => draw_player(ctx, v, fx, i),
            Obj::Monster(k) => {
                let m = &st.monsters[k];
                let (x, y) = monster_feet(m);
                monsters::draw_monster(ctx, m, monsters::boss_of(st.theme), x, y, v.time);
            }
        }
    }
    draw_flame_floor(ctx, layers.as_deref(), st, v.time, zoom, true);
    // blades fall from above and drills fly: over the rows behind them too
    let style = &BLAST_STYLES[BLAST_STYLE.with(Cell::get)];
    draw_slashes(ctx, &over.cuts, style);
    draw_drills(ctx, &over.drills, style);
    bursts::draw_over(ctx, &over.bursts);
    draw_boss_moves(ctx, st, v.time);
    draw_raid(ctx, st, v.time);
    gifts::draw_over(ctx, st, v.time);
    draw_ghosts(ctx, v, fx);
    for b in &fx.blinks {
        draw_blink(ctx, b.0, b.1, (v.time - b.2) / BLINK_MS);
    }
    for s in &fx.sparkles {
        let t = (v.time - s.2) / SPARKLE_MS;
        let (x, y) = pos3(s.0, s.1, 6.0);
        let r = 6.0 + t * 18.0;
        ctx.set_global_alpha(1.0 - t);
        for k in 0..6 {
            let a = k as f64 / 6.0 * TAU + t;
            star(ctx, x + a.cos() * r, y + a.sin() * r * 0.8, 3.5, 4, if k % 2 == 0 { GOLD } else { PAPER }, 1.0);
        }
        ctx.set_global_alpha(1.0);
    }
    match base(kind) {
        LAKE => ambient::fireflies(ctx, v.time),
        CHRISTMAS => ambient::snowfall(ctx, v.time),
        _ => {}
    }
    // the HUD goes over bubbles and ghosts that rise past the top row
    draw_hud(ctx, v, teams);
    draw_boss_status(ctx, v);
    if let Some(r) = st.raid.filter(|r| r.t < RAID_WARN) {
        draw_raid_warning(ctx, st, r, v.time);
    }
    if let Some(a) = st.airdrop.as_ref().filter(|a| a.t < GIFT_WARN) {
        draw_gift_warning(ctx, st, a.path, v.time);
    }
    draw_labels(ctx, v, fx, teams);
    draw_overlay(ctx, v, teams);
}

/// Where a monster's feet are on screen: the boss stands along the front
/// of its 2×2 cells.
fn monster_feet(m: &Monster) -> (f64, f64) {
    let (gx, gy) = (units_to_tiles(m.x), units_to_tiles(m.y));
    if m.big() { pos(gx, gy + 0.9) } else { feet(gx, gy) }
}

fn add_cell(ctx: &CanvasRenderingContext2d, c: usize, inset: f64) {
    let (tx, ty) = cell_grid(c);
    add_rect(ctx, tx as f64 + inset, ty as f64 + inset, tx as f64 + 1.0 - inset, ty as f64 + 1.0 - inset);
}

/// Marks on the floor for what the boss is about to do: the cells a stomp
/// will burn, the lane it will slide along, the spot it lands on.
fn draw_warnings(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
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

/// The beetle's lightning just after it strikes and the hippo's jet, over the
/// board.
fn draw_boss_moves(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
    for m in st.monsters.iter().filter(|m| m.big()) {
        match m.act {
            Act::Zap { t, .. } if t >= ZAP_CHARGE => {
                let fade = 1.0 - (t - ZAP_CHARGE) as f64 / ZAP_SHOW as f64;
                ctx.set_global_alpha(fade.clamp(0.0, 1.0));
                // a new zigzag every few frames: it flickers
                let seed = (time / 60.0) as u32;
                let lanes = zap_lanes(st, m);
                // thick and bright: it has to show over the rainbow fire it leaves
                for (color, width) in [(INK, 11.0), ("#ffd23a", 7.0), ("#fffbe0", 2.8)] {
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
fn bolt(ctx: &CanvasRenderingContext2d, ((x0, y0), (x1, y1)): ((i32, i32), (i32, i32)), seed: u32, color: &str, width: f64) {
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

/// A line on screen, from its first point to its last.
type Span = ((f64, f64), (f64, f64));

/// The hippo's jet along lanes from their start to their end on screen; side
/// by side lanes run together into one wide jet.
fn jet(ctx: &CanvasRenderingContext2d, lanes: &[Span], time: f64) {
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
fn spike_height(age: u16) -> f64 {
    let out = (age + 1) as f64 / 3.0;
    let left = (SPIKE_TICKS - age) as f64 / 4.0;
    out.min(left).min(1.0)
}

/// Three ice spikes standing on (x, y), `k` (0..1) of their full height.
fn ice_spikes(ctx: &CanvasRenderingContext2d, x: f64, y: f64, k: f64) {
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
fn ice_block(ctx: &CanvasRenderingContext2d, x: f64, y: f64) {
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
fn land_mark(ctx: &CanvasRenderingContext2d, (ax, ay): (i32, i32), pulse: f64) {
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

/// A countdown on the home cell of each player about to come back.
fn draw_homecomings(ctx: &CanvasRenderingContext2d, v: &View) {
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

/// Boss mode: the boss's health bar, or how many monsters are left, in the
/// strip above the board.
fn draw_boss_status(ctx: &CanvasRenderingContext2d, v: &View) {
    let st = v.st;
    if st.mode != Mode::Boss {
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
        monsters::icon(ctx, Kind::Boss, look, x + 18.0, cy + 3.0, 34.0, v.time);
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

/// Length of a round in this mode.
fn round_ticks(st: &State) -> u32 {
    if st.mode == Mode::Boss { BOSS_ROUND_TICKS } else { ROUND_TICKS }
}

/// A heart for lives in the HUD.
fn heart(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64, full: bool) {
    ctx.begin_path();
    ctx.move_to(x, y + r);
    ctx.bezier_curve_to(x - r * 1.6, y - r * 0.2, x - r * 0.9, y - r * 1.5, x, y - r * 0.55);
    ctx.bezier_curve_to(x + r * 0.9, y - r * 1.5, x + r * 1.6, y - r * 0.2, x, y + r);
    ctx.close_path();
    inked(ctx, if full { "#e8493a" } else { PAPER }, 1.3);
}

/// The free player facing `d` nearest to cell `at`, if one is within a cell
/// of it: who just kicked or threw a bomb from there.
fn nearest_facing(st: &State, at: (i32, i32), d: Dir) -> Option<usize> {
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

fn player_pose(v: &View, fx: &Fx, i: usize) -> Pose {
    let st = v.st;
    let p = &st.players[i];
    let won = matches!(st.phase, Phase::Over { winner: Some(w), .. } if w == p.team);
    // a draw is not a loss; a boss round ends without a winner when it is lost
    let lost = matches!(st.phase, Phase::Over { winner, .. }
        if winner.is_some_and(|w| w != p.team) || (winner.is_none() && st.mode == Mode::Boss));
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
    pose
}

/// The lake mirrors the players walking by: one standing just above a hole
/// shows in it upside down from its feet, faint. Clipped to the few holes
/// below each player, not to the whole lake.
fn mirror_players(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx) {
    let st = v.st;
    let hole = |x: i32, y: i32| (0..W).contains(&x) && (0..H).contains(&y) && st.tiles[(y * W + x) as usize] == Tile::Wall;
    for (i, p) in st.players.iter().enumerate() {
        if !p.alive {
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
        heroes::draw_hero(ctx, p.hero as usize, x, y, 1.0, &player_pose(v, fx, i));
        ctx.restore();
    }
}

/// A jump: a ring of stars where it began and where it ended, and between them
/// a streak that fades from the start on. `t` runs from 0 to 1.
fn draw_blink(ctx: &CanvasRenderingContext2d, from: (f64, f64), to: (f64, f64), t: f64) {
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
fn cursed(p: &Player) -> bool {
    p.alive && p.trapped == 0 && p.slow.max(p.dizzy) > 0
}

/// Over the head of a player under a curse: the skull, nodding, and the way
/// its keys go: a snail's two dots for slow, two arrows for turned round.
fn draw_curse(ctx: &CanvasRenderingContext2d, p: &Player, x: f64, y: f64, time: f64) {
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

fn draw_player(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, i: usize) {
    let st = v.st;
    let p = &st.players[i];
    let (gx, gy) = player_grid(v, i);
    let (x, y) = feet(gx, gy);
    let pose = player_pose(v, fx, i);
    if p.invuln > 0 && (st.tick / 4).is_multiple_of(2) {
        ctx.set_global_alpha(0.45);
    }
    heroes::draw_hero(ctx, p.hero as usize, x, y, 1.0, &pose);
    ctx.set_global_alpha(1.0);
    if p.frozen > 0 {
        // it rattles when about to break
        let shake = if p.frozen < 24 { (v.time / 25.0).sin() * 1.8 } else { 0.0 };
        ice_block(ctx, x + shake, y);
    }
    if p.shield > 0 && p.trapped == 0 {
        shield_ring(ctx, x, y - pose.lift - 22.0, 27.0, v.time);
        if p.shield > 1 {
            shield_ring(ctx, x, y - pose.lift - 22.0, 34.0, -v.time);
        }
    }
    if cursed(p) {
        // under the name when there is no room above the head
        let above = y - pose.lift - 66.0;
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

fn draw_death(ctx: &CanvasRenderingContext2d, d: &Death, now: f64) {
    let t = now - d.start;
    let (x, y) = feet(d.gx, d.gy);
    let pose = Pose { eyes: Eyes::Dizzy, blink: false, time: now, ..Pose::default() };
    if t < 650.0 {
        heroes::draw_hero(ctx, d.hero, x, y, 1.0, &Pose { tilt: (t / 90.0).sin() * 0.18, ..pose });
    } else {
        ctx.set_global_alpha(((DEATH_MS - t) / (DEATH_MS - 1150.0)).clamp(0.0, 1.0));
        heroes::draw_hero(ctx, d.hero, x, y, 1.0, &Pose { squash: 0.32, eyes: Eyes::Shut, ..pose });
        ctx.set_global_alpha(1.0);
    }
}

/// How far player `i`'s ghost has come out of its body (0..1).
fn ghost_out(v: &View, fx: &Fx, i: usize) -> f64 {
    fx.deaths.iter().find(|d| d.player == i).map_or(1.0, |d| ((v.time - d.start - GHOST_AT) / GHOST_IN).clamp(0.0, 1.0))
}

/// The dead, flying over everything on the board: faint, our own less so.
fn draw_ghosts(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx) {
    let mut dead: Vec<usize> = (0..v.st.players.len()).filter(|&i| !v.st.players[i].alive).collect();
    dead.sort_by_key(|&i| (v.me == Some(i), v.st.players[i].y));
    for i in dead {
        let p = &v.st.players[i];
        let (gx, gy) = player_grid(v, i);
        let (x, y) = feet(gx, gy);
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

const LABEL_SIZE: f64 = 10.0;

/// Name pills above the heroes, last so nothing covers them. Pills that
/// would overlap move a row up or down, the ghosts' out of the way of the
/// living's; our own goes on top.
fn draw_labels(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, teams: bool) {
    let st = v.st;
    let h = LABEL_SIZE + 9.0;
    let step = h + 3.0;
    let mut order: Vec<usize> = (0..st.players.len()).collect();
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
        let lift = if !p.alive { -10.0 } else if p.trapped > 0 || cursed(p) { -26.0 } else { 0.0 };
        // under the hero when there is no room above it
        let above = fy - 70.0 + lift;
        let base = if above >= HUD + 14.0 { above } else { fy + 16.0 };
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

fn draw_label(ctx: &CanvasRenderingContext2d, v: &View, i: usize, teams: bool, cx: f64, y: f64) {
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
fn short_name(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_string();
    }
    let number = name.rsplit(' ').next().filter(|n| n.len() + 2 <= max && n.bytes().all(|b| b.is_ascii_digit())).unwrap_or("");
    let head: String = name.chars().take(max.saturating_sub(1 + number.len())).collect();
    format!("{}…{number}", head.trim_end())
}

fn draw_hud(ctx: &CanvasRenderingContext2d, v: &View, teams: bool) {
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
        if st.mode == Mode::Boss {
            for k in 0..BOSS_LIVES {
                let hx = px + ps / 2.0 + (k as f64 - (BOSS_LIVES as f64 - 1.0) / 2.0) * 10.0;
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
            ];
            let has: Vec<(Item, u8)> = has.into_iter().filter(|h| h.1 > 0).collect();
            // closer together when there are too many beside the player's dot
            let gap = ((room - 21.0) / (has.len() as f64 - 1.0).max(1.0)).min(15.0);
            for (k, (item, count)) in has.iter().rev().enumerate() {
                let hx = x + w - 11.0 - k as f64 * gap;
                if !item_icon(ctx, *item, hx, y + 13.0, 16.0) {
                    circle(ctx, hx, y + 13.0, 7.0);
                    inked(ctx, item_fill(*item), 1.3);
                    item_glyph(ctx, *item, hx, y + 13.0, 4.6);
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
    card(ctx, (kx, ky, clock_w, kh), 10.0, if hurry { RED } else { PAPER }, 3.0);
    let clock = format!("{}:{:02}", secs / 60, secs % 60);
    let clock_y = if v.ping.is_some() { ky + 18.0 } else { ky + kh / 2.0 + 1.0 };
    ink_text(ctx, &clock, (kx + clock_w / 2.0, clock_y), 21.0, 800, if hurry { RED_D } else { INK }, "center");
    if let Some(ms) = v.ping {
        ink_text(ctx, &format!("{ms:.0} ms"), (kx + clock_w / 2.0, ky + 37.0), 10.0, 600, MUTED, "center");
    }
}

fn draw_overlay(ctx: &CanvasRenderingContext2d, v: &View, teams: bool) {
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
                let note = if st.mode == Mode::Boss { "Cùng nhau dọn quái, rồi hạ boss!" } else { "Sẵn sàng!" };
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
            let boss = st.mode == Mode::Boss;
            let title = match winner {
                Some(_) if boss => "HẠ BOSS RỒI!".to_string(),
                None if boss && st.time_left == 0 => "HẾT GIỜ!".to_string(),
                None if boss => "THUA RỒI…".to_string(),
                None => "HOÀ!".to_string(),
                Some(w) if mine == Some(w) => "THẮNG RỒI!".to_string(),
                Some(w) if teams => format!("Đội {} thắng", TEAM_NAMES[w as usize % 4]),
                Some(w) => {
                    let who = st.players.iter().position(|p| p.team == w).and_then(|i| v.names.get(i));
                    format!("{} thắng", who.map(String::as_str).unwrap_or("?"))
                }
            };
            let fill = match winner {
                Some(_) if boss => GREEN,
                None if boss => RED,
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

/// The screen behind the menus: a quiet board with the heroes walking by.
pub fn draw_idle(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, time: f64, zoom: f64) {
    let kind = ((time / 9000.0) as usize) % THEMES.len();
    // walls on every other cell of every other row
    let tiles: Vec<Tile> = (0..CELLS).map(cell_grid).map(|(tx, ty)| if tx % 2 == 1 && ty % 2 == 1 { Tile::Wall } else { Tile::Floor }).collect();
    floor(ctx, layers.as_deref_mut(), kind, &tiles, zoom);
    begin(ctx, zoom);

    let row = H as f64 / 2.0;
    let mut objs: Vec<(f64, Option<usize>, i32)> = (0..H).map(|ty| (ty as f64 + 0.5, None, ty)).collect();
    let span = W as f64 - 0.6;
    let walkers: Vec<(usize, f64)> = (0..heroes::HERO_COLORS.len()).map(|h| (h, 0.3 + (time / 700.0 + h as f64 * span / heroes::HERO_COLORS.len() as f64) % span)).collect();
    for &(_, gx) in &walkers {
        let (x, y) = feet(gx, row);
        shadow(ctx, x, y, 12.0, 5.5);
    }
    for h in 0..walkers.len() {
        objs.push((row, Some(h), 0));
    }
    objs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, hero, ty) in objs {
        match hero {
            None => lay_row(ctx, layers.as_deref_mut(), kind, ty, &tiles, zoom),
            Some(h) => {
                let gx = walkers[h].1;
                let (x, y) = feet(gx, row);
                let fade = ((gx - 0.3) / 0.6).min((span + 0.3 - gx) / 0.6).clamp(0.0, 1.0);
                ctx.set_global_alpha(fade);
                let pose = Pose { flip: true, side: true, walk: Some((time / 470.0 + h as f64 * 0.3) % 1.0), time, ..Pose::default() };
                heroes::draw_hero(ctx, h, x, y, 1.0, &pose);
                ctx.set_global_alpha(1.0);
            }
        }
    }
}

const SHEET_CELL: (f64, f64) = (64.0, 84.0);
const SHEET_COLUMNS: [&str; 18] = [
    "trước", "bước 1", "bước 2", "chớp mắt", "nghiêng", "sải", "đổi chân", "sau", "bước 1", "bước 2", "bị nhốt", "thắng", "đặt bom", "choáng",
    "đá bom", "ném bom", "đóng băng", "thua",
];
/// Size of the hero sheet in CSS pixels.
pub const HERO_SHEET: (f64, f64) =
    (SHEET_CELL.0 * SHEET_COLUMNS.len() as f64 + 20.0, SHEET_CELL.1 * heroes::HERO_COLORS.len() as f64 + 30.0);

/// Every hero in every pose, for checking the art.
pub fn draw_hero_sheet(ctx: &CanvasRenderingContext2d, scale: f64, time: f64) {
    let _ = ctx.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    rect(ctx, BG, 0.0, 0.0, HERO_SHEET.0, HERO_SHEET.1);
    let (cw, ch) = SHEET_CELL;
    for (col, label) in SHEET_COLUMNS.iter().enumerate() {
        ink_text(ctx, label, (20.0 + (col as f64 + 0.5) * cw, 14.0), 10.0, 600, MUTED, "center");
    }
    for hero in 0..heroes::HERO_COLORS.len() {
        for col in 0..SHEET_COLUMNS.len() {
            let (x, y) = (20.0 + (col as f64 + 0.5) * cw, 30.0 + (hero as f64 + 1.0) * ch - 12.0);
            if (hero + col) % 2 == 0 {
                rect(ctx, GRID, x - cw / 2.0, y - ch + 12.0, cw, ch);
            }
            blob(ctx, SHADOW, x, y, 12.0, 5.5);
            let base = Pose { time, ..Pose::default() };
            // a blink comes every 3.4 s, at its own time for each hero
            let blink = 3400.0 * 9.0 - hero as f64 * 911.0 + 40.0;
            let pose = match col {
                0 => Pose { blink: false, ..base },
                1 | 2 => Pose { walk: Some(if col == 1 { 0.0 } else { 0.5 }), ..base },
                3 => Pose { time: blink, ..base },
                4 => Pose { side: true, ..base },
                5 | 6 => Pose { side: true, walk: Some(if col == 5 { 0.0 } else { 0.25 }), ..base },
                7 => Pose { back: true, ..base },
                8 | 9 => Pose { back: true, walk: Some(if col == 8 { 0.0 } else { 0.5 }), ..base },
                10 => Pose { arms: Arms::Up, eyes: Eyes::Wide, ..base },
                11 => Pose { arms: Arms::Up, eyes: Eyes::Happy, ..base },
                12 => Pose { arms: Arms::Forward, ..base },
                13 => Pose { eyes: Eyes::Dizzy, ..base },
                14 => Pose { side: true, moment: Moment::Kick, ..base },
                15 => Pose { moment: Moment::Throw, ..base },
                16 => Pose { eyes: Eyes::Wide, moment: Moment::Frozen, ..base },
                _ => Pose { moment: Moment::Sad, ..base },
            };
            heroes::draw_hero(ctx, hero, x, y, 1.0, &pose);
        }
    }
}

/// A hero portrait for the page's menus, on a canvas of its own.
pub fn draw_portrait(ctx: &CanvasRenderingContext2d, hero: usize, size: f64, scale: f64) {
    let _ = ctx.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, size, size);
    heroes::portrait(ctx, hero, size / 2.0, size / 2.0, size);
}

/// A bomb for the page's menus, on a canvas of its own.
pub fn draw_bomb_portrait(ctx: &CanvasRenderingContext2d, skin: usize, size: f64, scale: f64) {
    let _ = ctx.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, size, size);
    ctx.set_line_join("round");
    draw_bomb(ctx, Look::Skin(skin as u8), size / 2.0, size * 0.95, size * 0.3, 0.0, false, 0.0);
}

const BEAST_CELL: (f64, f64) = (135.0, 80.0);
const BOSS_ROW: f64 = 165.0;
const BEAST_COLUMNS: [&str; 8] = ["trước", "bước", "nghiêng", "bước", "sau", "trúng đòn", "tan 30%", "tan 70%"];
const BOSS_COLUMNS: [[&str; 8]; 5] = [
    ["trước", "bước", "nghiêng", "sau", "dậm (gồng)", "phun bom", "xoay mai", "gầm"],
    ["đang rơi", "choáng", "trúng đòn", "giận", "chết 25%", "chết 55%", "chết 80%", ""],
    ["gồng băng", "phóng băng", "rình", "rình phải", "lấy đà", "bay", "bay phải", "sắp đáp"],
    ["đào xuống", "dưới đất", "trồi lên", "vừa trồi", "tích điện", "phồng má", "phun nước", "quẫy cát"],
    ["bước 1", "bước 2", "sải", "đổi chân", "đi lên 1", "đi lên 2", "dậm chạm đất", "trúng bom"],
];
const BEAST_KINDS: [Kind; 5] = [Kind::Slime, Kind::Shroom, Kind::Bee, Kind::Beetle, Kind::Twister];
/// Size of the monster sheet in CSS pixels.
pub const MONSTER_SHEET: (f64, f64) = (
    BEAST_CELL.0 * 8.0 + 20.0,
    30.0 + BEAST_CELL.1 * BEAST_KINDS.len() as f64 + (monsters::BOSSES.len() * BOSS_COLUMNS.len()) as f64 * (BOSS_ROW + 20.0),
);

fn sample(kind: Kind, facing: Dir, act: Act) -> Monster {
    Monster { id: 3, kind, x: 0, y: 0, facing, moving: false, walk: 0, hp: 9, max_hp: 9, hurt: 0, act, step_left: 0, timer: 0, calls: 0 }
}

/// Every monster in every pose, for checking the art.
pub fn draw_monster_sheet(ctx: &CanvasRenderingContext2d, scale: f64, time: f64) {
    let _ = ctx.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    ctx.set_line_join("round");
    rect(ctx, BG, 0.0, 0.0, MONSTER_SHEET.0, MONSTER_SHEET.1);
    let (cw, ch) = BEAST_CELL;
    for (col, label) in BEAST_COLUMNS.iter().enumerate() {
        ink_text(ctx, label, (20.0 + (col as f64 + 0.5) * cw, 14.0), 10.0, 600, MUTED, "center");
    }
    for (row, &kind) in BEAST_KINDS.iter().enumerate() {
        for col in 0..8 {
            let (x, y) = (20.0 + (col as f64 + 0.5) * cw, 30.0 + (row as f64 + 1.0) * ch - 12.0);
            if (row + col) % 2 == 0 {
                rect(ctx, GRID, x - cw / 2.0, y - ch + 12.0, cw, ch);
            }
            let dying = bb_sim::monsters::DYING_TICKS as f64;
            let mut m = sample(kind, Dir::Down, Act::Roam);
            match col {
                1 | 3 => {
                    m.moving = true;
                    m.walk = 6;
                    if col == 3 {
                        m.facing = Dir::Left;
                    }
                }
                2 => m.facing = Dir::Left,
                4 => m.facing = Dir::Up,
                5 => {
                    m.hurt = 8;
                    m.hp = 1;
                }
                6 => m.act = Act::Dying((dying * 0.7) as u16),
                7 => m.act = Act::Dying((dying * 0.3) as u16),
                _ => {}
            }
            blob(ctx, SHADOW, x, y, 14.0, 6.0);
            monsters::draw_monster(ctx, &m, monsters::BOSSES[0], x, y, time);
        }
    }
    let top = 30.0 + ch * BEAST_KINDS.len() as f64;
    let dying = bb_sim::monsters::BOSS_DYING_TICKS as f64;
    for n in 0..monsters::BOSSES.len() * BOSS_COLUMNS.len() {
        let (look, row) = (monsters::BOSSES[n / BOSS_COLUMNS.len()], n % BOSS_COLUMNS.len());
        let y0 = top + n as f64 * (BOSS_ROW + 20.0);
        for (col, label) in BOSS_COLUMNS[row].iter().enumerate() {
            let x = 20.0 + (col as f64 + 0.5) * cw;
            if label.is_empty() {
                ink_text(ctx, look.name, (x, y0 + 20.0 + BOSS_ROW / 2.0), 13.0, 800, INK, "center");
                continue;
            }
            ink_text(ctx, label, (x, y0 + 10.0), 10.0, 600, MUTED, "center");
            if (row + col) % 2 == 0 {
                rect(ctx, GRID, x - cw / 2.0, y0 + 20.0, cw, BOSS_ROW);
            }
            let y = y0 + 20.0 + BOSS_ROW - 18.0;
            let mut m = sample(Kind::Boss, Dir::Down, Act::Roam);
            match (row, col) {
                (0, 1) => {
                    m.moving = true;
                    m.walk = 6;
                }
                (0, 2) => m.facing = Dir::Left,
                (0, 3) => m.facing = Dir::Up,
                (0, 4) => m.act = Act::Stomp(6),
                (0, 5) => m.act = Act::Erupt(4),
                // the leopard has no shell to slide in
                (0, 6) if look.name != monsters::boss_of(bb_sim::maps::JUNGLE).name => m.act = Act::Slide,
                (0, 7) => m.act = Act::Roar(10),
                (1, 0) => m.act = Act::Land(bb_sim::monsters::LAND_TICKS / 5),
                (1, 1) => m.act = Act::Dazed(30),
                (1, 2) => m.hurt = 8,
                (1, 3) => m.hp = 2,
                (1, 4) => m.act = Act::Dying((dying * 0.75) as u16),
                (1, 5) => m.act = Act::Dying((dying * 0.45) as u16),
                (1, 6) => m.act = Act::Dying((dying * 0.2) as u16),
                (2, 0) => m.act = Act::Frost { t: FROST_CHARGE / 2, range: 6 },
                (2, 1) => m.act = Act::Frost { t: FROST_CHARGE, range: 6 },
                (2, 2..) => {
                    let t = [60, 60, 29, 20, 20, 3][col - 2];
                    m.facing = if col == 3 || col == 6 { Dir::Right } else { Dir::Left };
                    m.act = Act::Pounce { t, to: (0, 0), left: 0 };
                }
                (3, 0) => m.act = Act::Dig(bb_sim::monsters::DIG_TICKS / 3),
                (3, 1) => {
                    m.act = Act::Tunnel(100);
                    m.moving = true;
                }
                (3, 2) => m.act = Act::Rise { t: 4, to: (0, 0) },
                (3, 3) => m.act = Act::Dazed(bb_sim::monsters::DAZED_TICKS - 4),
                (3, 4) => m.act = Act::Zap { t: ZAP_CHARGE - 4, at: [None; 4] },
                (3, 5) => m.act = Act::Spray { t: 10, dir: Dir::Down },
                (3, 6) => {
                    m.facing = Dir::Left;
                    m.act = Act::Spray { t: SPRAY_CHARGE + 4, dir: Dir::Left };
                }
                (3, 7) => m.act = Act::Swirl(30),
                (4, 0..=5) => {
                    m.moving = true;
                    m.walk = [0, 12, 0, 6, 0, 12][col];
                    m.facing = [Dir::Down, Dir::Down, Dir::Left, Dir::Left, Dir::Up, Dir::Up][col];
                }
                (4, 6) => m.act = Act::Stomp(4),
                (4, 7) => m.hurt = bb_sim::monsters::BOSS_HURT_TICKS - 4,
                _ => {}
            }
            blob(ctx, SHADOW, x, y - 18.0, 54.0, 18.0);
            monsters::draw_monster(ctx, &m, look, x, y, time);
        }
    }
}

const PLANE_CELL: (f64, f64) = (176.0, 185.0);
const PLANE_COLUMNS: usize = 5;
/// Size of the plane sheet in CSS pixels.
pub const PLANE_SHEET: (f64, f64) =
    (PLANE_CELL.0 * PLANE_COLUMNS as f64, PLANE_CELL.1 * PLANES.len().div_ceil(PLANE_COLUMNS) as f64);

/// Every air raid plane over its shadow, for checking the art.
pub fn draw_plane_sheet(ctx: &CanvasRenderingContext2d, scale: f64, time: f64) {
    let _ = ctx.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    ctx.set_line_join("round");
    rect(ctx, GREEN, 0.0, 0.0, PLANE_SHEET.0, PLANE_SHEET.1);
    let (cw, ch) = PLANE_CELL;
    for (n, plane) in PLANES.iter().enumerate() {
        let (x, y) = (((n % PLANE_COLUMNS) as f64 + 0.5) * cw, ((n / PLANE_COLUMNS) as f64 + 0.44) * ch);
        ctx.save();
        let _ = ctx.translate(x + 6.0, y + 16.0);
        planes::draw_shadow(ctx, n);
        let _ = ctx.translate(-6.0, -16.0);
        planes::draw_plane(ctx, n, time);
        ctx.restore();
        ink_text(ctx, &format!("{}. {}", n + 1, plane.name), (x, y + ch * 0.44), 11.0, 700, INK, "center");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However the bolts jump, none strays past the beam's glow and a tenth.
    #[test]
    fn blades_stay_on_the_cross() {
        let mut st = bb_sim::new_game(bb_sim::maps::first(Mode::Battle), 7, &[bb_sim::PlayerSpec { team: 0, hero: 0, skin: 0 }]);
        st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
        let (bx, by, r) = (11i32, 7i32, 4i32);
        let (cx, cy) = pos(bx as f64 + 0.5, by as f64 + 0.5);
        let rf = r as f64;
        let mut seen = 0;
        for age in 0..FLAME_TICKS {
            let mut burn = |x: i32, y: i32, shape: u8| {
                let c = (y * W + x) as usize;
                st.flames[c] = FLAME_TICKS - age;
                st.flame_shape[c] |= shape;
            };
            burn(bx, by, FLAME_CENTER);
            for k in 1..=r {
                burn(bx - k, by, FLAME_H);
                burn(bx + k, by, FLAME_H);
                burn(bx, by - k, FLAME_V);
                burn(bx, by + k, FLAME_V);
            }
            for cut in slashes(&st) {
                for &(x, y) in cut.shape.iter().chain(cut.sparks.iter().flat_map(|(a, b)| [a, b])) {
                    let (dx, dy) = (x - cx, y - cy);
                    // standing on a sideways arm, or lying across an up and down one
                    let side_arm = dx.abs() <= (rf + 1.2) * T && (-2.0 * T..=0.6 * T).contains(&dy);
                    let up_down = dx.abs() <= 0.7 * T && dy.abs() <= (rf + 1.0) * T;
                    assert!(side_arm || up_down, "age {age}: ({dx:.1}, {dy:.1}) is off the cross");
                    seen += 1;
                }
            }
        }
        assert!(seen > 1000, "hardly any blades: {seen} points");
    }

    #[test]
    fn drills_bore_each_arm_to_its_end() {
        let mut st = bb_sim::new_game(bb_sim::maps::first(Mode::Battle), 7, &[bb_sim::PlayerSpec { team: 0, hero: 0, skin: 0 }]);
        st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
        let (bx, by) = (11i32, 7i32);
        // arms of different lengths: left, right, up, down
        let arms = [((-1, 0), 2), ((1, 0), 4), ((0, -1), 3), ((0, 1), 1)];
        let (cx, cy) = pos(bx as f64 + 0.5, by as f64 + 0.5);
        for age in 0..FLAME_TICKS {
            let mut burn = |x: i32, y: i32, shape: u8| {
                let c = (y * W + x) as usize;
                st.flames[c] = FLAME_TICKS - age;
                st.flame_shape[c] |= shape;
            };
            burn(bx, by, FLAME_CENTER);
            for ((dx, dy), n) in arms {
                for k in 1..=n {
                    burn(bx + dx * k, by + dy * k, if dx != 0 { FLAME_H } else { FLAME_V });
                }
            }
            // another blast's fire running up and down just past the left arm
            burn(bx - 3, by, FLAME_V);
            let drills = drills(&st, 1000.0);
            assert_eq!(drills.len(), 4, "age {age}");
            for d in &drills {
                let n = arms.iter().find(|&&((dx, dy), _)| (dx as f64, dy as f64) == d.dir).map(|a| a.1).unwrap() as f64;
                let (ax, ay) = (d.tip.0 - cx, d.tip.1 - cy);
                let (along, across) = (ax * d.dir.0 + ay * d.dir.1, (ax * d.dir.1 - ay * d.dir.0).abs());
                assert!(across < T * 0.1 && along <= (n + 0.5) * T, "age {age}: tip {along:.0} along, {across:.0} across, arm {n}");
                // there in about a quarter of a second
                if age >= 16 {
                    assert!(along >= (n + 0.1) * T, "age {age}: stopped at {along:.0}, short of the arm's end ({n})");
                    assert!(d.sparks.is_empty(), "age {age}: sparks once it has stopped");
                }
                for &(x, y) in d.sparks.iter().flat_map(|(a, b)| [a, b]) {
                    let (sx, sy) = (x - cx, y - cy);
                    let (along, across) = (sx * d.dir.0 + sy * d.dir.1, (sx * d.dir.1 - sy * d.dir.0).abs());
                    assert!(across <= T && (-T * 0.5..=(n + 0.5) * T).contains(&along), "age {age}: spark at {along:.0} along, {across:.0} across, arm {n}");
                }
            }
        }
    }

    #[test]
    fn lightning_stays_on_the_beams() {
        let mut st = bb_sim::new_game(bb_sim::maps::first(Mode::Battle), 7, &[bb_sim::PlayerSpec { team: 0, hero: 0, skin: 0 }]);
        st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
        let (bx, by, r) = (11i32, 7i32, 4i32);
        let mut burn = |x: i32, y: i32, shape: u8| {
            let c = (y * W + x) as usize;
            st.flames[c] = FLAME_TICKS - 8;
            st.flame_shape[c] |= shape;
        };
        burn(bx, by, FLAME_CENTER);
        for k in 1..=r {
            burn(bx - k, by, FLAME_H);
            burn(bx + k, by, FLAME_H);
            burn(bx, by - k, FLAME_V);
            burn(bx, by + k, FLAME_V);
        }
        let (cx, cy) = pos(bx as f64 + 0.5, by as f64 + 0.5);
        let lim = HALO_W * 1.1 * T + 1e-6;
        let reach = r as f64 * T + HALO_W * 1.1 * T + 1e-6;
        for frame in 0..200 {
            for b in lightning(&st, frame as f64 * ARC_MS) {
                for &(x, y) in &b.pts {
                    let (dx, dy) = (x - cx, y - cy);
                    let on = (dy.abs() <= lim && dx.abs() <= reach) || (dx.abs() <= lim && dy.abs() <= reach);
                    assert!(on, "frame {frame}: ({dx:.1}, {dy:.1}) is off the cross");
                }
            }
        }
    }

    #[test]
    fn cut_names_still_tell_bots_apart() {
        assert_eq!(short_name("Bot Chuột 2", 11), "Bot Chuột 2");
        assert_eq!(short_name("Bot Chuột 2", 10), "Bot Chuộ…2");
        assert_eq!(short_name("Bot Bò 3", 7), "Bot B…3");
        assert_eq!(short_name("Bot Bò 3", 3), "B…3");
        assert_eq!(short_name("Nguyễn Văn An", 7), "Nguyễn…");
        assert_eq!(short_name("An 123456789", 7), "An 123…");
    }

    /// A disc is left out only where the boxes cover it.
    #[test]
    fn beams_without_a_disc_are_still_round() {
        for shape in 0..16 {
            let arm = |bit: usize| if shape >> bit & 1 == 1 { 0.5 } else { 0.0 };
            // as wide as a beam gets: the widest band of a wobbling flame
            let b = Beam { x: 3.5, y: 2.5, w: 1.05, hub: false, h: [arm(0), arm(1)], v: [arm(2), arm(3)] };
            for width in [HALO_W, BODY_W, INNER_W, CORE_W * 1.5 * 1.25] {
                if b.disc(width).is_some() {
                    continue;
                }
                let r = width * b.w;
                for k in 0..64 {
                    let a = k as f64 / 64.0 * TAU;
                    let (x, y) = (b.x + r * a.cos(), b.y + r * a.sin());
                    let inside = b.boxes(width, 0.0).any(|(bx, by, w, h)| x > bx - 1e-9 && x < bx + w + 1e-9 && y > by - 1e-9 && y < by + h + 1e-9);
                    assert!(inside, "arms {shape:04b}, band {width}, angle {a:.2}");
                }
            }
        }
    }

    fn raid_game() -> State {
        bb_sim::new_game(bb_sim::maps::first(Mode::Battle), 7, &[bb_sim::PlayerSpec { team: 0, hero: 0, skin: 0 }])
    }

    /// The plane's fire is drawn on its own, as explosions; the rest of the
    /// fire stays as it was.
    #[test]
    fn a_raids_fire_is_split_off_the_rest() {
        let mut st = raid_game();
        st.tick = 1000;
        let r = Raid { vertical: false, line: 6, back: false, t: Raid::lands(4) };
        st.raid = Some(r);
        let (hit, other) = ((6 * W + 4) as usize, (2 * W + 2) as usize);
        assert!(r.targets().iter().any(|t| (t.1 * W + t.0) as usize == hit) && !r.targets().iter().any(|t| (t.1 * W + t.0) as usize == other));
        assert!(split_raid_fire(&st).is_none(), "nothing burns yet");
        st.flames[hit] = FLAME_TICKS;
        st.flames[other] = FLAME_TICKS;
        let (rest, fire) = split_raid_fire(&st).expect("the raid's fire burns");
        assert_eq!((rest.flames[hit], rest.flames[other]), (0, FLAME_TICKS));
        assert_eq!((fire.flames[hit], fire.flames[other]), (FLAME_TICKS, 0));
        // its last cells burn on after it is over
        let start = st.tick - r.t as u32;
        st.raid = None;
        st.tick = start + Raid::lands(r.steps() - 1) as u32 + 10;
        let (rest, fire) = split_raid_fire(&st).expect("the raid's fire still burns");
        assert_eq!((rest.flames[hit], fire.flames[hit]), (0, FLAME_TICKS));
    }

    /// Each bomb jolts the screen, never further than SHAKE_PX, and it is
    /// still once they are all off, also after the raid is over.
    #[test]
    fn a_raids_bombs_shake_the_screen_and_it_settles() {
        let mut st = raid_game();
        let peak = 23.0 * FRAC_PI_2; // sin = 1
        st.tick = 1000;
        let mut r = Raid { vertical: true, line: 3, back: true, t: Raid::lands(0) - 1 };
        st.raid = Some(r);
        assert_eq!(raid_shake(&st, peak), (0.0, 0.0), "no bomb has gone off yet");
        for t in Raid::lands(0)..=Raid::lands(r.steps() - 1) {
            r.t = t;
            st.raid = Some(r);
            st.tick = 1000 + (t - (Raid::lands(0) - 1)) as u32;
            let (dx, dy) = raid_shake(&st, peak);
            assert!(dx.abs() <= SHAKE_PX + 1e-9 && dy.abs() <= SHAKE_PX, "{t}: {dx} {dy}");
        }
        r.t = Raid::lands(0);
        st.raid = Some(r);
        st.tick = 2000;
        assert!((raid_shake(&st, peak).0 - SHAKE_PX).abs() < 1e-9, "a bomb that just went off shakes it fully");
        // over: the last bomb still settles, then it is still
        let start = st.tick - r.t as u32;
        st.raid = None;
        let last = Raid::lands(r.steps() - 1) as u32;
        let even_last = Raid::lands((r.steps() - 1) / 2 * 2) as u32;
        st.tick = start + even_last + 2;
        assert!(raid_shake(&st, peak).0 > 0.0, "the last bomb shakes it after the raid is over");
        st.tick = start + last + SHAKE_TICKS as u32;
        assert_eq!(raid_shake(&st, peak), (0.0, 0.0));
    }

    /// Every theme and every toy set has a sheet of its own; a toy set keeps its
    /// theme's rules on a floor of its own, and the sets the maps were made with
    /// are not toys.
    #[test]
    fn toy_sets_have_their_own_sheets_and_floors() {
        let sheets: Vec<usize> = (0..BRUSH + TOY_THEMES.len()).map(|k| tile_sheet(k).expect("a sheet") as usize).collect();
        for (k, s) in sheets.iter().enumerate() {
            assert!(!sheets[..k].contains(s), "kind {k} shares a sheet");
        }
        for k in 0..TOY_THEMES.len() {
            assert_eq!(base(BRUSH + k), k);
            assert!(toy(BRUSH + k) && !toy(k));
            assert_ne!(theme(BRUSH + k).floor, theme(k).floor);
        }
        assert!(toy(CHRISTMAS));
        for m in bb_sim::maps::MAPS.iter() {
            assert_eq!(theme_kind(m.theme), m.theme as usize, "{} has a theme this client draws", m.name);
        }
    }
}
