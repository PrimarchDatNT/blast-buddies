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
    Act, BOSS_OWNER, CELLS, COUNTDOWN_TICKS, Dir, FLAME_CENTER, FLAME_H, FLAME_TICKS, FLAME_V, H, Item, Kind, Monster, Phase, Player,
    Raid, State, THROW_TICKS, TICK_HZ, TILE, TRAP_TICKS, Tile, W, Mount, MountKind, in_bounds, idx,
};
use bb_sim::Layer as Level;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

use crate::ambient;
use crate::bursts::{self, Burst};
use crate::bombs::{Look, draw_bomb};
use crate::heroes::{self, Arms, Eyes, Moment, Pose};
use crate::item_art;
use crate::modes;
use crate::monsters;
use crate::gifts;
use crate::plane_art::PLANES;
use crate::mun;
use crate::planes;
use crate::sprites::{self, Sheet};
use crate::style::*;

mod fx;
mod themes;
mod board;
mod items;
mod raid;
mod blasts;
mod boss;
mod players;
mod hud;
mod sheets;
mod layers;
mod beasts;
mod burrow;
mod muns;
mod wake;
mod landmarks;
mod lava;
mod shocks;
mod webs;

pub(crate) use fx::*;
pub(crate) use themes::*;
use board::*;
pub(crate) use items::*;
pub(crate) use raid::*;
pub(crate) use blasts::*;
use boss::*;
use players::*;
use hud::*;
pub(crate) use sheets::*;
use layers::*;
use burrow::*;
use landmarks::*;
use lava::Pool;
use shocks::Shock;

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
/// The shadows of the meadow's blocks: green, as grey ones made its grass look dull.
const GRASS_SHADOW: &str = "rgba(28,92,30,0.3)";
/// The toy blocks' shadows.
const TOY_SHADOW: &str = "rgba(30,24,60,0.26)";
/// How far below the cell's centre a bomb rests, so it sits in its cell.
const BOMB_DROP: f64 = 4.0;

const BREAK_MS: f64 = 420.0;
const DEATH_MS: f64 = 1700.0;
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

impl Layer {
    /// As `paint` at scale 1, a column of cells at a time, each at its own
    /// alpha (`alphas`, one a column of the board); none at 0.
    fn paint_cols(&self, ctx: &CanvasRenderingContext2d, y: f64, zoom: f64, alphas: &[f64]) {
        let (w, h) = (self.canvas.width() as f64, self.canvas.height() as f64);
        // whole pixels, the same for both runs a boundary is between
        let edge = |x: i32| match x {
            0 => 0.0,
            W => w,
            _ => (pos(x as f64, 0.0).0 * zoom).floor().min(w),
        };
        ctx.save();
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        heroes::smooth(ctx, "low");
        let mut x = 0;
        while x < W {
            let alpha = alphas[x as usize];
            let from = x;
            while x < W && alphas[x as usize] == alpha {
                x += 1;
            }
            let (a, b) = (edge(from), edge(x));
            if b > a && alpha > 0.0 {
                ctx.set_global_alpha(alpha);
                let _ = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(&self.canvas, a, 0.0, b - a, h, a, y, b - a, h);
            }
        }
        ctx.restore();
    }
}

fn canvas_size(ctx: &CanvasRenderingContext2d) -> (u32, u32) {
    ctx.canvas().map_or((0, 0), |c| (c.width(), c.height()))
}

/// The tiles of one row, and what each shows of a landmark.
type RowTiles = [(Tile, Part); W as usize];

/// What the picture of a row depends on: theme, whether its art has loaded,
/// canvas width and tiles.
type RowKey = (usize, bool, u32, RowTiles);

/// What the floor's picture depends on: theme, pixel size, the ground's tiles
/// and the cells an upper floor covers.
type FloorKey = (usize, u32, u32, Vec<Tile>, Option<Vec<bool>>);

/// A picture kept, and what it was drawn from.
type Cached<K> = (Layer, Option<K>);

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
    /// Theme, pixel size, tiles and the cells the upper floor covers, as
    /// last drawn.
    floor_key: Option<FloorKey>,
    /// The walls and crates of each row of each layer (`Level::slot` × H):
    /// whoever walks between two rows is drawn between their pictures. The
    /// ground's are made at once, the other layers' when first needed.
    rows: Vec<Option<Cached<RowKey>>>,
    /// The layer being drawn: what rows are of, and how high (`height`).
    pub(super) at: Level,
    /// The upper floor's rows of boards, made when first needed.
    decks: Vec<Option<Cached<(u32, DeckKey)>>>,
    /// Scratch space for the glow of a blast, drawn anew every frame.
    glow: Layer,
}

impl Layers {
    pub fn new(doc: &web_sys::Document) -> Option<Layers> {
        let mut rows = (0..H).map(|_| Layer::new(doc).map(|l| Some((l, None)))).collect::<Option<Vec<_>>>()?;
        rows.resize_with(bb_sim::LAYERS * H as usize, || None);
        Some(Layers {
            ground: Layer::new(doc)?,
            ground_key: None,
            floor: Layer::new(doc)?,
            floor_key: None,
            rows,
            at: Level::Ground,
            decks: (0..H).map(|_| None).collect(),
            glow: Layer::new(doc)?,
        })
    }

    /// Lays the backdrop, the board and the shadows of its blocks onto `ctx`,
    /// redrawing only what changed.
    fn paint_floor(&mut self, ctx: &CanvasRenderingContext2d, kind: usize, tiles: &[Tile], deck: Option<&[bool]>, zoom: f64) {
        let (w, h) = canvas_size(ctx);
        let key = (kind, art(kind).is_some(), w, h);
        let bare = self.ground.wiped.take() || self.ground_key != Some(key);
        if bare {
            self.ground.reset(w, h);
            draw_ground(&self.ground.ctx, kind, zoom);
            self.ground_key = Some(key);
        }
        let drawn = self.floor_key.as_ref().is_some_and(|(k, fw, fh, t, d)| (*k, *fw, *fh) == (kind, w, h) && t == tiles && d.as_deref() == deck);
        if self.floor.wiped.take() || bare || !drawn {
            self.floor.reset(w, h);
            self.ground.paint(&self.floor.ctx, 0.0, 1.0);
            begin(&self.floor.ctx, zoom);
            draw_on_floor(&self.floor.ctx, kind, tiles, deck);
            self.floor_key = Some((kind, w, h, tiles.to_vec(), deck.map(<[bool]>::to_vec)));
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
        glow.paint(ctx, -(height(self.at) * zoom).round(), GLOW_SCALE);
    }

    /// Lays the walls and crates of row `ty` of the layer `at` onto `ctx`,
    /// lifted to its height, redrawing them only when one of them or the
    /// canvas size changed; with `cols`, a column of cells at a time, each at
    /// its alpha.
    fn paint_row(&mut self, ctx: &CanvasRenderingContext2d, kind: usize, ty: i32, tiles: &RowTiles, zoom: f64, cols: Option<&[f64]>) {
        let slot = self.at.slot() * H as usize + ty as usize;
        if self.rows[slot].is_none() {
            self.rows[slot] = web_sys::window().and_then(|w| w.document()).and_then(|d| Layer::new(&d)).map(|l| (l, None));
        }
        let lift = (height(self.at) * zoom).round();
        let Some((layer, drawn)) = &mut self.rows[slot] else {
            return draw_row(ctx, kind, ty, tiles);
        };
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
        match cols {
            Some(a) => layer.paint_cols(ctx, top - lift, zoom, a),
            None => layer.paint(ctx, top - lift, 1.0),
        }
    }

    /// Lays row `ty` of the upper floor's boards onto `ctx`, drawn again only
    /// when the floor round it or the canvas width changed, see-through over
    /// the heroes on the ground (`Deck::alphas`).
    fn paint_deck(&mut self, ctx: &CanvasRenderingContext2d, deck: &Deck, ty: i32, zoom: f64) {
        let slot = ty as usize;
        if self.decks[slot].is_none() {
            self.decks[slot] = web_sys::window().and_then(|w| w.document()).and_then(|d| Layer::new(&d)).map(|l| (l, None));
        }
        let Some((layer, drawn)) = &mut self.decks[slot] else {
            return deck.draw_row(ctx, ty, Some(&deck.fade));
        };
        let (w, _) = canvas_size(ctx);
        // its back edge's outline above, its fronts below
        let pad = 4.0;
        let top = ((OY + ty as f64 * T - UPPER_Z - pad) * zoom).floor();
        let key = (w, deck.key(ty));
        if layer.wiped.take() || *drawn != Some(key) {
            layer.reset(w, ((T + UPPER_Z + 2.0 * pad) * zoom).ceil() as u32 + 1);
            begin(&layer.ctx, zoom);
            let _ = layer.ctx.set_transform(zoom, 0.0, 0.0, zoom, 0.0, -top);
            deck.draw_row(&layer.ctx, ty, None);
            *drawn = Some(key);
        }
        layer.paint_cols(ctx, top, zoom, &deck.alphas(ty));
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
    /// What moves on a landmark.
    Landmark(usize),
    /// A row of the upper floor's boards.
    Deck(i32),
    Break(usize, f64),
    Item(usize),
    /// An ice spike on a cell, ticks since it came out.
    Spike(usize, u16),
    Bomb(usize),
    Death(usize),
    Player(usize),
    /// The fin over a hero digging under the ground, and the wake behind it.
    Fin(usize),
    Wake(usize),
    /// The rings of a splash, and its crown.
    Rings(usize),
    /// The half of it in front of the hero, or behind.
    Crown(usize, bool),
    Monster(usize),
    /// What a boss under the sand leaves on it.
    Furrow(usize),
}

/// Where a hero standing at grid (gx, gy) has its feet on screen.
fn feet(gx: f64, gy: f64) -> (f64, f64) {
    let (x, y) = pos(gx, gy);
    (x, y + FEET)
}

pub fn draw(ctx: &CanvasRenderingContext2d, layers: Option<&mut Layers>, v: &View, fx: &Fx, zoom: f64) {
    draw_world(ctx, layers, v, fx, zoom);
    draw_over(ctx, v, fx);
}

/// The board and what is on it alone, without the HUD: a picture of a map.
pub fn draw_scene(ctx: &CanvasRenderingContext2d, v: &View, zoom: f64) {
    draw_world(ctx, None, v, &Fx::default(), zoom);
}

/// The layers of the world, from the ground up, and what flies over them.
fn draw_world(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, v: &View, fx: &Fx, zoom: f64) {
    let st = v.st;
    let kind = theme_kind(st.theme);
    // the ground's cells: the other layers are drawn on their own
    let ground = &st.tiles[..CELLS];
    let deck = Deck::of(v);
    floor(ctx, layers.as_deref_mut(), kind, ground, deck.as_ref().map(|d| &d.open[..]), zoom);
    begin(ctx, zoom);
    if base(kind) == LAKE {
        let below_lanterns: Vec<usize> = lanterns(ground).into_iter().map(|c| c + W as usize).filter(|&c| c < CELLS && st.tiles[c] == Tile::Wall).collect();
        ambient::water(ctx, ground, art(kind), &below_lanterns, v.time, |ctx| mirror_players(ctx, v, fx));
    }
    // a map of the ground only is drawn from its state as it is
    let ground_st;
    let ground_view;
    let gv = if st.levels == Level::Ground.bit() {
        v
    } else {
        ground_st = layer_view(st, Level::Ground);
        ground_view = view_of(v, &ground_st);
        &ground_view
    };
    draw_level(ctx, layers.as_deref_mut(), gv, fx, zoom, Level::Ground, deck.as_ref());
    if let Some(d) = &deck {
        draw_upper(ctx, layers.as_deref_mut(), v, fx, zoom, d);
    }
    draw_boss_moves(ctx, st, v.time);
    webs::draw_flying(ctx, st);
    draw_raid(ctx, st, v.time);
    gifts::draw_over(ctx, st, v.time);
    draw_ghosts(ctx, v, fx);
    draw_sparks(ctx, v, fx, Level::Ground);
    match base(kind) {
        LAKE => ambient::fireflies(ctx, v.time),
        CHRISTMAS => ambient::snowfall(ctx, v.time),
        _ => {}
    }
    draw_sky(ctx, v);
    draw_under(ctx, layers, v, fx, zoom);
}

/// What is told about the round over the world: the HUD goes over bubbles and
/// ghosts that rise past the top row.
fn draw_over(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx) {
    let st = v.st;
    let teams = is_team_game(st);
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

/// One layer of the world, from `v`, which shows that layer's cells where
/// the ground's are (`layer_view`): the shadows on its floor and the beams of
/// its blasts, then everything standing on it from the back row forward, then
/// what stands over all of that. Only the heroes on `level` are drawn. On the
/// ground the rows of the upper floor (`deck`) go between the ground's, which
/// they cover, and what stands over everything is kept off them; upstairs its
/// walls and crates are see-through where a hero stands under them.
fn draw_level(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, v: &View, fx: &Fx, zoom: f64, level: Level, deck: Option<&Deck>) {
    let st = v.st;
    let kind = theme_kind(st.theme);
    let th = theme(kind);
    let teams = is_team_game(st);
    let tiles = &st.tiles[..CELLS];
    let on = |p: &Player| p.alive && p.layer == level && !p.burrowing();
    for b in &st.bombs {
        let (gx, gy, z) = bomb_spot(b);
        let (x, y) = pos(gx, gy);
        let k = 1.0 - z / THROW_Z * 0.4;
        shadow(ctx, x + 2.0, y + BOMB_DROP, 11.0 * k, 5.5 * k);
    }
    for (c, item) in st.items[..CELLS].iter().enumerate() {
        if item.is_some() {
            let (gx, gy) = cell_center(c);
            let (x, y) = pos(gx, gy);
            shadow(ctx, x, y + 14.0, 14.0, 5.0);
        }
    }
    for (i, p) in st.players.iter().enumerate() {
        if on(p) {
            let (gx, gy) = player_grid(v, i);
            let (x, y) = feet(gx, gy);
            if p.mount.is_some_and(|m| m.kind == MountKind::Plane) {
                // the plane's own shadow, a little away from it
                planes::draw_ridden(ctx, plane_of(p), (x + 4.0, y + 2.0), heading(p.facing), RIDE_PLANE * 0.9, true, v.time);
                continue;
            }
            shadow(ctx, x, y, 12.0, 5.5);
        }
    }
    for m in &st.monsters {
        let (gx, gy) = (units_to_tiles(m.x), units_to_tiles(m.y));
        if m.big() {
            if let Some(b) = fx.beast(m.id) {
                b.draw_shadow(ctx, m, SHADOW);
                continue;
            }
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
        if on(p) {
            let (gx, gy) = player_grid(v, i);
            let (x, y) = feet(gx, gy);
            // wider under Mun, who would sit on it
            let (rx, ry) = if fx.mun(i).is_some() { (21.0, 9.0) } else { (15.0, 7.0) };
            oval(ctx, x, y, rx, ry, 0.0);
            ctx.set_stroke_style_str(player_color(st, i, teams));
            ctx.set_line_width(3.2);
            ctx.stroke();
        }
    }
    let over = draw_flame_floor(ctx, layers.as_deref(), st, v.time, zoom, false);
    if level == Level::Ground {
        webs::draw_floor(ctx, st, v.time);
        draw_warnings(ctx, st, v.time);
        gifts::draw_floor(ctx, st, v.time);
        draw_homecomings(ctx, v);
    }

    // everything standing up, from the back row forward
    let scenery = Blocks::of(kind, tiles);
    let mut objs: Vec<(f64, u8, Obj)> = Vec::new();
    for ty in 0..H {
        objs.push((ty as f64 + 0.5, 0, Obj::Row(ty)));
    }
    for (k, l) in scenery.built.iter().enumerate() {
        // right after the front row of it
        objs.push(((l.y + l.n()) as f64 - 0.5, 0, Obj::Landmark(k)));
    }
    let boards = deck.filter(|_| level == Level::Ground);
    if let Some(d) = boards {
        // in front of all that stands in the row under it
        for ty in d.rows() {
            objs.push((ty as f64 + 1.0, 0, Obj::Deck(ty)));
        }
    }
    for (c, item) in st.items[..CELLS].iter().enumerate() {
        if item.is_some() {
            objs.push((cell_center(c).1, 1, Obj::Item(c)));
        }
    }
    for &(c, t) in fx.breaks.iter().filter(|b| Level::of(b.0) == level) {
        objs.push((cell_center(c % CELLS).1, 0, Obj::Break(c % CELLS, t)));
    }
    for (k, b) in st.bombs.iter().enumerate() {
        objs.push((bomb_spot(b).1, 2, Obj::Bomb(k)));
    }
    for (k, d) in fx.deaths.iter().enumerate() {
        if d.layer == level {
            objs.push((d.gy, 4, Obj::Death(k)));
        }
    }
    let block = |c: usize| blocks(kind, tiles[c]);
    for (i, p) in st.players.iter().enumerate() {
        if on(p) {
            let (gx, gy) = player_grid(v, i);
            let open = boards.map(|d| &d.open[..]);
            objs.push((hero_order(gy, p.flying(), (gx as i32, gy as i32), open), 5, Obj::Player(i)));
        } else if level != Level::Upper && buried(p) {
            let (gx, gy) = player_grid(v, i);
            objs.push((fin_order((gx, gy), block, boards.map(|d| &d.open[..])), 5, Obj::Fin(i)));
        }
    }
    if level != Level::Upper {
        let over = |at: (f64, f64)| water_order(at, boards.map(|d| &d.open[..]));
        for (i, s) in fx.swims.iter().enumerate() {
            if let Some(s) = s {
                objs.push((s.places().map(over).fold(0.0, f64::max), 0, Obj::Wake(i)));
            }
        }
        for (k, s) in fx.splashes.iter().enumerate() {
            objs.push((over(s.at), 0, Obj::Rings(k)));
            // round the hero, who is drawn at 5
            for (at, front) in [(4, false), (6, true)] {
                objs.push((over(s.at).max(s.at.1), at, Obj::Crown(k, front)));
            }
        }
    }
    if level == Level::Ground {
        let over = |at: (f64, f64)| sand_order(at, tiles, boards.map(|d| &d.open[..]));
        for (k, b) in fx.beasts.iter().enumerate() {
            objs.push((b.places().map(over).fold(0.0, f64::max), 0, Obj::Furrow(k)));
        }
    }
    for (k, m) in st.monsters.iter().enumerate() {
        objs.push((units_to_tiles(m.y) + if m.big() { 0.9 } else { 0.0 }, 5, Obj::Monster(k)));
        if let Act::Frost { t, .. } = m.act {
            for (c, r) in frost_cells(st, m) {
                if let Some(age) = t.checked_sub(spike_at(r)).filter(|&age| age < SPIKE_TICKS) {
                    objs.push((cell_center(c).1, 3, Obj::Spike(c, age)));
                }
            }
        }
    }
    objs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let fin = |i: usize| fin_out(st.players[i].dug) * fin_clear(player_grid(v, i), block);
    for &(_, _, obj) in &objs {
        match obj {
            Obj::Row(ty) => {
                let cols = deck.map(|d| if level == Level::Ground { d.over_ground(ty) } else { d.over_blocks(ty, tiles) });
                lay_row(ctx, layers.as_deref_mut(), kind, ty, &scenery, zoom, cols.as_ref().map(|c| &c[..]));
            }
            Obj::Landmark(k) => scenery.built[k].draw_moving(ctx, v.time),
            Obj::Deck(ty) => match (boards, layers.as_deref_mut()) {
                (Some(d), Some(l)) => l.paint_deck(ctx, d, ty, zoom),
                (Some(d), None) => d.draw_row(ctx, ty, Some(&d.fade)),
                _ => {}
            },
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
            Obj::Death(k) => draw_death(ctx, fx, &fx.deaths[k], v.time),
            Obj::Player(i) => match fx.dive(i, false, v.time) {
                Some(k) => draw_sinking(ctx, v, fx, i, 1.0 - k),
                None => draw_player(ctx, v, fx, i),
            },
            Obj::Fin(i) => match fx.dive(i, true, v.time) {
                Some(k) => draw_sinking(ctx, v, fx, i, k),
                None => draw_fin(ctx, v, fx, i, fin(i)),
            },
            Obj::Wake(i) => {
                if let (Some(Some(s)), Some(p)) = (fx.swims.get(i), st.players.get(i)) {
                    wake::draw_wake(ctx, &wake::WATER, s, if buried(p) { fin(i) } else { 0.0 }, v.time);
                }
            }
            Obj::Rings(k) => wake::draw_rings(ctx, &wake::WATER, &fx.splashes[k], v.time),
            Obj::Crown(k, front) => wake::draw_crown(ctx, &wake::WATER, &fx.splashes[k], front, v.time),
            Obj::Monster(k) => {
                let m = &st.monsters[k];
                let look = monsters::boss_of(st.theme);
                let (x, y) = monster_feet(m);
                if !(m.big() && beasts::draw(ctx, m, look, fx, (x, y), v.time)) {
                    monsters::draw_monster(ctx, m, look, x, y, v.time);
                }
            }
            Obj::Furrow(k) => fx.beasts[k].draw_furrow(ctx, v.time),
        }
    }
    // kept off the upper floor, when there is something to keep off it
    let burning_walls = st.flames[..CELLS].iter().zip(tiles).any(|(&f, &t)| f > 0 && t == Tile::Wall);
    let clip = boards.filter(|_| burning_walls || !over.cuts.is_empty() || !over.drills.is_empty() || !over.bursts.is_empty() || !over.shocks.is_empty() || !over.pools.is_empty());
    if let Some(d) = clip {
        ctx.save();
        d.clip_off(ctx);
    }
    draw_flame_floor(ctx, layers.as_deref(), st, v.time, zoom, true);
    // blades fall from above and drills fly: over the rows behind them too
    let style = &BLAST_STYLES[BLAST_STYLE.with(Cell::get)];
    draw_slashes(ctx, &over.cuts, style);
    draw_drills(ctx, &over.drills, style);
    bursts::draw_over(ctx, &over.bursts);
    shocks::draw_over(ctx, &over.shocks, v.time);
    lava::draw_over(ctx, &over.pools, &over.spouts, v.time);
    if clip.is_some() {
        ctx.restore();
    }
}

/// The jumps made and the items picked up on `level`.
fn draw_sparks(ctx: &CanvasRenderingContext2d, v: &View, fx: &Fx, level: Level) {
    for j in fx.blinks.iter().filter(|j| j.layer == level) {
        let t = (v.time - j.start) / BLINK_MS;
        if fx.mun(j.player).is_some() {
            mun::draw_melt(ctx, feet(j.from.0, j.from.1), feet(j.to.0, j.to.1), T, t);
        } else {
            draw_blink(ctx, j.from, j.to, t);
        }
    }
    for s in fx.sparkles.iter().filter(|s| s.3 == level) {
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
}

/// Where a monster's feet are on screen: the boss stands along the front
/// of its 2×2 cells.
fn monster_feet(m: &Monster) -> (f64, f64) {
    let (gx, gy) = (units_to_tiles(m.x), units_to_tiles(m.y));
    if m.big() { pos(gx, gy + 0.9) } else { feet(gx, gy) }
}

/// Where a hero whose feet are in row `gy` comes in the draw order of its
/// level. One up in the air goes over the blocks of the row in front of it
/// too, unless the upper floor (`open`, the cells it covers) is over it or
/// over a cell in front of it or beside: the floor stays over it.
fn hero_order(gy: f64, flying: bool, (tx, ty): (i32, i32), open: Option<&[bool]>) -> f64 {
    let covered = |x: i32, y: i32| in_bounds(x, y) && open.is_some_and(|o| o[idx(x, y)]);
    let roofed = (ty..=ty + 1).any(|y| (tx - 1..=tx + 1).any(|x| covered(x, y)));
    gy + if flying && !roofed { 1.5 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bb_sim::Mode;

    /// A flier is drawn after the row in front of it, but not after an upper
    /// floor over it or just in front of it.
    #[test]
    fn a_flier_stays_under_the_upper_floor() {
        let mut open = vec![false; CELLS];
        open[idx(5, 6)] = true;
        let gy = 5.5;
        assert_eq!(hero_order(gy, false, (8, 5), Some(&open)), gy, "on foot");
        assert_eq!(hero_order(gy, true, (8, 5), None), gy + 1.5, "no upper floor");
        assert_eq!(hero_order(gy, true, (8, 5), Some(&open)), gy + 1.5, "the floor is away from it");
        for x in 4..=6 {
            assert_eq!(hero_order(gy, true, (x, 5), Some(&open)), gy, "the floor is in front of it, from column {x}");
        }
        assert_eq!(hero_order(6.5, true, (5, 6), Some(&open)), 6.5, "under the floor");
        assert_eq!(hero_order(gy, true, (5, 4), Some(&open)), gy + 1.5, "the floor two rows ahead");
    }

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
        assert!(split_blown_fire(&st).is_none(), "nothing burns yet");
        st.flames[hit] = FLAME_TICKS;
        st.flames[other] = FLAME_TICKS;
        let (rest, fire) = split_blown_fire(&st).expect("the raid's fire burns");
        assert_eq!((rest.flames[hit], rest.flames[other]), (0, FLAME_TICKS));
        assert_eq!((fire.flames[hit], fire.flames[other]), (FLAME_TICKS, 0));
        // its last cells burn on after it is over
        let start = st.tick - r.t as u32;
        st.raid = None;
        st.tick = start + Raid::lands(r.steps() - 1) as u32 + 10;
        let (rest, fire) = split_blown_fire(&st).expect("the raid's fire still burns");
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
        assert_eq!(screen_shake(&st, peak), (0.0, 0.0), "no bomb has gone off yet");
        for t in Raid::lands(0)..=Raid::lands(r.steps() - 1) {
            r.t = t;
            st.raid = Some(r);
            st.tick = 1000 + (t - (Raid::lands(0) - 1)) as u32;
            let (dx, dy) = screen_shake(&st, peak);
            assert!(dx.abs() <= SHAKE_PX + 1e-9 && dy.abs() <= SHAKE_PX, "{t}: {dx} {dy}");
        }
        r.t = Raid::lands(0);
        st.raid = Some(r);
        st.tick = 2000;
        assert!((screen_shake(&st, peak).0 - SHAKE_PX).abs() < 1e-9, "a bomb that just went off shakes it fully");
        // over: the last bomb still settles, then it is still
        let start = st.tick - r.t as u32;
        st.raid = None;
        let last = Raid::lands(r.steps() - 1) as u32;
        let even_last = Raid::lands((r.steps() - 1) / 2 * 2) as u32;
        st.tick = start + even_last + 2;
        assert!(screen_shake(&st, peak).0 > 0.0, "the last bomb shakes it after the raid is over");
        st.tick = start + last + SHAKE_TICKS as u32;
        assert_eq!(screen_shake(&st, peak), (0.0, 0.0));
    }

    /// A round against the boss of `theme`, about to bring its hands down, played by the
    /// rules until they have; and that it was watched all along.
    fn blow(theme: u8, cut_short: bool) -> State {
        let mut st = bb_sim::new_game(bb_sim::maps::first(Mode::Boss), 7, &[bb_sim::PlayerSpec { team: 0, hero: 0, skin: 0 }]);
        while matches!(st.phase, Phase::Countdown(_)) {
            bb_sim::step(&mut st, &[]);
        }
        st.theme = theme;
        st.tiles[..CELLS].fill(Tile::Floor);
        st.monsters.truncate(1);
        let m = &mut st.monsters[0];
        (m.kind, m.act, m.x, m.y, m.hp, m.max_hp) = (Kind::Boss, Act::Stomp(8), 7 * TILE, 6 * TILE, 9, 9);
        for left in (0..8).rev() {
            watch_blows(&st);
            assert_eq!(screen_shake(&st, 23.0 * FRAC_PI_2), (0.0, 0.0), "{left} ticks before");
            assert!(split_blown_fire(&st).is_none());
            if cut_short && left == 3 {
                st.monsters[0].act = Act::Dying(100);
            }
            bb_sim::step(&mut st, &[]);
        }
        watch_blows(&st);
        st
    }

    /// As the sandfin's hands come down its fire goes off as explosions, the first ones right
    /// beside it, and the screen shakes and settles. The tunnels have none of it.
    #[test]
    fn the_sandfins_blow_goes_off_like_a_raid() {
        let peak = 23.0 * FRAC_PI_2;
        let mut st = blow(bb_sim::maps::DESERT, false);
        assert!(st.flames.iter().any(|&f| f > 0), "the rules have it strike on this very tick");
        let (rest, fire) = split_blown_fire(&st).expect("its fire burns");
        assert!(rest.flames.iter().all(|&f| f == 0));
        let hubs: Vec<(i32, i32)> = (0..CELLS).filter(|&c| fire.flames[c] > 0 && fire.flame_shape[c] & FLAME_CENTER != 0).map(cell_grid).collect();
        assert_eq!(hubs.len(), 8, "two on each side of it: {hubs:?}");
        let (ax, ay) = st.monsters[0].anchor();
        assert!(hubs.iter().all(|&(x, y)| (ax - 1..ax + 3).contains(&x) && (ay - 1..ay + 3).contains(&y)));
        assert!((screen_shake(&st, peak).0 - SHAKE_PX).abs() < 1e-9, "fully as it strikes");
        let tunnels = layer_view(&st, Level::Under);
        assert!(split_blown_fire(&tunnels).is_none());
        let mut last = SHAKE_PX;
        for t in 1..=BLOW_SHAKE_TICKS as u32 {
            st.tick += 1;
            let now = screen_shake(&st, peak).0;
            assert!(now < last, "{t} ticks after: {now:.2} after {last:.2}");
            last = now;
        }
        assert_eq!(last, 0.0);
    }

    /// Under the spider's scythes the floor goes off as electricity, with the players' own
    /// blasts left as they are, and the screen shakes as much.
    #[test]
    fn the_spiders_blow_is_electric() {
        let peak = 23.0 * FRAC_PI_2;
        let mut st = blow(bb_sim::maps::WORKSHOP, false);
        let bomb = idx(1, 1);
        st.flames[bomb] = FLAME_TICKS;
        let hit = stomp_cells(&st, &st.monsters[0]).len();
        let Foes { rest, shocks, spouts, pools } = split_foes(&st).expect("its fire burns");
        assert!(split_blown_fire(&st).is_none() && spouts.is_empty() && pools.is_empty(), "no explosions of a raid, no lava");
        assert_eq!((shocks.len(), (0..CELLS).filter(|&c| rest.flames[c] > 0).collect::<Vec<_>>()), (hit, vec![bomb]));
        assert!(shocks.iter().all(|s| st.flames[s.cell] > 0));
        assert!((screen_shake(&st, peak).0 - SHAKE_PX).abs() < 1e-9, "fully as it strikes");
        assert!(split_foes(&layer_view(&st, Level::Under)).is_none());
        assert!(split_foes(&blow(bb_sim::maps::DESERT, false)).is_none(), "the sandfin's are explosions");
        let mut st = blow(bb_sim::maps::WORKSHOP, false);
        for _ in 0..BLOW_SHAKE_TICKS as u32 + 4 {
            bb_sim::step(&mut st, &[]);
            watch_blows(&st);
        }
        assert!(split_foes(&st).is_none() && screen_shake(&st, peak) == (0.0, 0.0), "over with its fire");
    }

    /// Under the tortoise's feet the cells throw up lava; where it slides it leaves lava, which
    /// is no blast either, and the screen shakes as it runs into the wall, but not if it dies.
    #[test]
    fn the_tortoise_is_all_lava() {
        let peak = 23.0 * FRAC_PI_2;
        let mut st = blow(bb_sim::maps::LAVA, false);
        let bomb = idx(1, 1);
        st.flames[bomb] = FLAME_TICKS;
        let hit = stomp_cells(&st, &st.monsters[0]).len();
        let Foes { rest, shocks, spouts, pools } = split_foes(&st).expect("its fire burns");
        assert!(split_blown_fire(&st).is_none() && shocks.is_empty() && pools.is_empty());
        assert_eq!((spouts.len(), (0..CELLS).filter(|&c| rest.flames[c] > 0).collect::<Vec<_>>()), (hit, vec![bomb]));
        assert!((screen_shake(&st, peak).0 - SHAKE_PX).abs() < 1e-9, "fully as it strikes");

        let slid = |dies: bool| {
            let mut st = blow(bb_sim::maps::LAVA, true);
            (st.monsters[0].act, st.monsters[0].facing) = (Act::Slide, Dir::Left);
            st.monsters[0].step_left = 0;
            let mut ticks = 0;
            while st.monsters[0].act == Act::Slide {
                watch_blows(&st);
                assert_eq!(screen_shake(&st, peak), (0.0, 0.0), "not on its way");
                bb_sim::step(&mut st, &[]);
                ticks += 1;
                if dies && ticks == 12 {
                    st.monsters[0].act = Act::Dying(100);
                }
            }
            watch_blows(&st);
            st
        };
        let st = slid(false);
        assert!(screen_shake(&st, peak).0 > SHAKE_PX * 0.8, "as it hits the wall");
        let foes = split_foes(&st).expect("its trail burns");
        assert!(foes.pools.len() >= 4 && foes.spouts.is_empty() && foes.rest.flames.iter().all(|&f| f == 0));
        assert_eq!(screen_shake(&slid(true), peak), (0.0, 0.0), "dead on its way it hits nothing");
    }

    /// Killed with its hands in the air it strikes nothing, and the other bosses stomp as they did.
    #[test]
    fn no_other_blow_shakes_the_screen() {
        for (theme, cut_short) in [(bb_sim::maps::DESERT, true), (bb_sim::maps::WORKSHOP, true), (bb_sim::maps::MEADOW, false)] {
            let mut st = blow(theme, cut_short);
            for _ in 0..10 {
                assert_eq!(screen_shake(&st, 23.0 * FRAC_PI_2), (0.0, 0.0));
                assert!(split_blown_fire(&st).is_none() && split_foes(&st).is_none());
                bb_sim::step(&mut st, &[]);
                watch_blows(&st);
            }
        }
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
