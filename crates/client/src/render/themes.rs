//! Each theme's colours and generated sheets, classic and toy.

use super::*;

// ---------------------------------------------------------------- themes

pub(super) struct Theme {
    /// Checkerboard floor colours.
    pub(super) floor: [&'static str; 2],
    /// Light and dark of what is drawn on a toy set's floor (`draw_toy_floor`).
    pub(super) strokes: [&'static str; 2],
    pub(super) seam: &'static str,
    /// The front of the slab.
    pub(super) side: &'static str,
    /// Top and front faces, and a darker shade for details.
    pub(super) wall: [&'static str; 3],
    pub(super) crate_: [&'static str; 3],
    /// Planks, ribbon or tape on the crates.
    pub(super) trim: &'static str,
    pub(super) decor: &'static str,
}

/// In the order of `THEMES` in crates/sim/build.rs: meadow, frost, workshop,
/// lava, jungle, lake, desert, christmas. The first seven are the sets the maps
/// were made with (only the toy sets draw `strokes`); Christmas Eve has a toy
/// set only.
pub(super) const THEMES: [Theme; 8] = [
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
pub(super) const TOY_THEMES: [Theme; 7] = [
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
/// The practice ground: a flat checkerboard, plain walls and plain crates, all
/// drawn as vectors.
const PLAIN_THEME: Theme = Theme {
    floor: ["#eef1f6", "#dce2ec"],
    strokes: ["#eef1f6", "#dce2ec"],
    seam: "#c8d0dd",
    side: "#8f9bb0",
    wall: ["#8492ab", "#5f6d88", "#4a566e"],
    crate_: ["#f2bd6b", "#d9973f", "#b5762a"],
    trim: "#a96d25",
    decor: "#c8d0dd",
};
/// The farm: grass a little deeper than the meadow's, and brown beds of crops.
const FARM_THEME: Theme = Theme {
    floor: ["#aee06c", "#a0d55e"],
    strokes: ["#d8f0a0", "#4f8a3a"],
    seam: "#8ac44e",
    side: "#8f5c30",
    wall: ["#6cc247", "#3f9a38", "#23702c"],
    crate_: ["#e09a52", "#a8662c", "#6b3d1c"],
    trim: "#6b3d1c",
    decor: "#4c9a30",
};
pub(super) const MEADOW: usize = bb_sim::maps::MEADOW as usize;
pub(super) const FROST: usize = bb_sim::maps::FROST as usize;
pub(super) const WORKSHOP: usize = bb_sim::maps::WORKSHOP as usize;
pub(super) const LAVA: usize = bb_sim::maps::LAVA as usize;
pub(super) const JUNGLE: usize = bb_sim::maps::JUNGLE as usize;
pub(super) const LAKE: usize = bb_sim::maps::LAKE as usize;
pub(super) const DESERT: usize = bb_sim::maps::DESERT as usize;
pub(super) const CHRISTMAS: usize = bb_sim::maps::CHRISTMAS as usize;
/// A theme's toy set is the theme plus BRUSH (they were painted with a brush once,
/// and the maps' files still name them `<theme>-brush`).
pub(super) const BRUSH: usize = bb_sim::maps::BRUSH as usize;
pub(super) const PLAIN: usize = bb_sim::maps::PLAIN as usize;
pub(super) const FARM: usize = bb_sim::maps::FARM as usize;

/// The theme whose rules and layout `kind` has: itself, or for a toy set the
/// theme it is of.
pub(super) fn base(kind: usize) -> usize {
    bb_sim::maps::base(kind as u8) as usize
}

/// Whether `kind` is a toy set: one of the seven, or Christmas Eve.
pub(super) fn toy(kind: usize) -> bool {
    (BRUSH..PLAIN).contains(&kind) || kind == CHRISTMAS
}

pub(super) fn theme(kind: usize) -> &'static Theme {
    match kind {
        PLAIN => &PLAIN_THEME,
        FARM => &FARM_THEME,
        BRUSH.. => &TOY_THEMES[kind - BRUSH],
        _ => &THEMES[kind],
    }
}

/// The kind of a game's `theme`, the meadow for one this client does not know.
pub(super) fn theme_kind(theme: u8) -> usize {
    let kind = theme as usize;
    if kind <= FARM { kind } else { MEADOW }
}

/// The generated blocks and floor things of a theme: every theme but the plain
/// one has them now.
/// All such sheets are alike: three walls, two crates, then four things on the
/// floor.
pub(super) fn tile_sheet(kind: usize) -> Option<Sheet> {
    use Sheet::*;
    const CLASSIC: [Sheet; 8] = [Meadow, Frost, Workshop, Lava, Jungle, Lake, Desert, Christmas];
    const TOYS: [Sheet; 7] = [MeadowBrush, FrostBrush, WorkshopBrush, LavaBrush, JungleBrush, LakeBrush, DesertBrush];
    match kind {
        PLAIN => None,
        FARM => Some(Farm),
        BRUSH.. => Some(TOYS[kind - BRUSH]),
        _ => Some(CLASSIC[kind]),
    }
}

/// `tile_sheet`, once it has loaded.
pub(super) fn art(kind: usize) -> Option<Sheet> {
    tile_sheet(kind).filter(|&s| sprites::loaded(s))
}

/// Cells in a row of a tile sheet. A toy set has a second row: the same things in
/// other colours, half of the blocks each (`look`). The farm's has other crops there.
pub(super) const ART_ROW: usize = 9;
pub(super) const ART_CRATES: usize = 3;
pub(super) const ART_FLOOR: usize = 5;

/// Which of the four floor things are strewn about. Not the lake's third (once a
/// red and white float, which at a glance passed for a bomb or a power-up; its
/// cell holds the lake's mossy crate now, `LAKE_CRATES`), nor the
/// desert's little cactus, which looks like the walls' and yet is walked over;
/// nor the frost's ice crystal and the volcano's crystal and ember, which pass
/// for a gem to pick up or for fire, nor the frost's round heap of snow, a white
/// disc like a ball or a hole, nor Christmas Eve's star cookie, a prize by its looks.
pub(super) fn floor_things(kind: usize) -> &'static [usize] {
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
pub(super) fn art_block(ctx: &CanvasRenderingContext2d, sheet: Sheet, n: usize, (x0, y0, x1, y1): (f64, f64, f64, f64), h: f64) {
    let (l, top, w, tall) = (OX + x0 * T, OY + y0 * T - h, (x1 - x0) * T, (y1 - y0) * T + h);
    // its body is the middle 3/4 of the cell; moss and vines hang over
    sprites::draw(ctx, sheet, n, false, (l - w / 6.0, top - tall / 6.0, w * 4.0 / 3.0, tall * 4.0 / 3.0));
}

/// The theme whose vector shapes stand in for `kind`: without their art the
/// meadow, the jungle, the lake and the desert are the meadow's vector blocks in
/// their own colours.
pub(super) fn vector_kind(kind: usize) -> usize {
    if tile_sheet(kind).is_some() { 0 } else { base(kind) }
}

