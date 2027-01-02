//! Pictures for the menus and the console: the idle board, portraits, sheets of heroes, monsters and planes.

use super::*;

/// The screen behind the menus: a quiet board with the heroes walking by.
pub fn draw_idle(ctx: &CanvasRenderingContext2d, mut layers: Option<&mut Layers>, time: f64, zoom: f64) {
    let kind = ((time / 9000.0) as usize) % THEMES.len();
    // walls on every other cell of every other row
    let tiles: Vec<Tile> = (0..CELLS).map(cell_grid).map(|(tx, ty)| if tx % 2 == 1 && ty % 2 == 1 { Tile::Wall } else { Tile::Floor }).collect();
    floor(ctx, layers.as_deref_mut(), kind, &tiles, None, zoom);
    begin(ctx, zoom);
    let scenery = Blocks::of(kind, &tiles);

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
            None => lay_row(ctx, layers.as_deref_mut(), kind, ty, &scenery, zoom, None),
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

pub(super) const SHEET_CELL: (f64, f64) = (64.0, 84.0);
pub(super) const SHEET_COLUMNS: [&str; 18] = [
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
    let look = Look::Skin(skin as u8);
    // an orb's light needs room round the ball
    let (y, r) = if look.orb().is_some() { (0.86, 0.24) } else { (0.95, 0.3) };
    draw_bomb(ctx, look, size / 2.0, size * y, size * r, 0.0, false, 0.0);
}

pub(super) const BEAST_CELL: (f64, f64) = (135.0, 80.0);
pub(super) const BOSS_ROW: f64 = 165.0;
pub(super) const BEAST_COLUMNS: [&str; 8] = ["trước", "bước", "nghiêng", "bước", "sau", "trúng đòn", "tan 30%", "tan 70%"];
pub(super) const BOSS_COLUMNS: [[&str; 8]; 5] = [
    ["trước", "bước", "nghiêng", "sau", "dậm (gồng)", "phun bom", "xoay mai", "gầm"],
    ["đang rơi", "choáng", "trúng đòn", "giận", "chết 25%", "chết 55%", "chết 80%", ""],
    ["gồng băng", "phóng băng", "rình", "rình phải", "lấy đà", "bay", "bay phải", "sắp đáp"],
    ["đào xuống", "dưới đất", "trồi lên", "vừa trồi", "", "phồng má", "phun nước", "bão cát"],
    ["bước 1", "bước 2", "sải", "đổi chân", "đi lên 1", "đi lên 2", "dậm chạm đất", "trúng bom"],
];
/// What a boss that is a body in motion (`beasts`) is shown at, in as many cells: its
/// name for the cell, which way it faces, and what it does.
const BODY_CELLS: [(&str, Dir, Act); 40] = {
    use bb_sim::monsters::{BOSS_DYING_TICKS as DEATH, DAZED_TICKS, DIG_TICKS, ROAR_TICKS, STORM_TICKS};
    use Dir::{Down, Left, Right, Up};
    [
        ("trước", Down, Act::Roam),
        ("trái", Left, Act::Roam),
        ("phải", Right, Act::Roam),
        ("sau", Up, Act::Roam),
        ("dậm (gồng)", Down, Act::Stomp(STOMP_TICKS / 3)),
        ("dậm chạm đất", Down, Act::Stomp(1)),
        ("gồng, trái", Left, Act::Stomp(STOMP_TICKS / 3)),
        ("chạm đất, trái", Left, Act::Stomp(1)),
        ("lấy hơi", Down, Act::Roar(ROAR_TICKS - 4)),
        ("gầm", Down, Act::Roar(ROAR_TICKS / 2)),
        ("gầm, trái", Left, Act::Roar(ROAR_TICKS / 2)),
        ("gầm, sau", Up, Act::Roar(ROAR_TICKS / 2)),
        ("thu mình", Down, Act::Dig(DIG_TICKS - 8)),
        ("cắm đầu", Down, Act::Dig(DIG_TICKS / 2)),
        ("cắm đầu, trái", Left, Act::Dig(DIG_TICKS / 2)),
        ("chìm dần", Left, Act::Dig(DIG_TICKS / 3)),
        ("dưới cát", Down, Act::Tunnel(100)),
        ("dưới cát, trái", Left, Act::Tunnel(100)),
        ("dưới cát, phải", Right, Act::Tunnel(100)),
        ("dưới cát, sau", Up, Act::Tunnel(100)),
        ("sắp trồi", Down, Act::Rise { t: 30, to: (0, 0) }),
        ("trồi lên", Down, Act::Rise { t: 4, to: (0, 0) }),
        ("trồi lên, trái", Left, Act::Rise { t: 4, to: (0, 0) }),
        ("trồi lên, sau", Up, Act::Rise { t: 4, to: (0, 0) }),
        ("bão cát", Down, Act::Storm(STORM_TICKS / 2)),
        ("bão cát", Left, Act::Storm(STORM_TICKS / 2)),
        ("bão cát", Right, Act::Storm(STORM_TICKS / 2)),
        ("bão cát", Up, Act::Storm(STORM_TICKS / 2)),
        ("choáng", Down, Act::Dazed(DAZED_TICKS / 2)),
        ("choáng, trái", Left, Act::Dazed(DAZED_TICKS / 2)),
        ("choáng, phải", Right, Act::Dazed(DAZED_TICKS / 2)),
        ("choáng, sau", Up, Act::Dazed(DAZED_TICKS / 2)),
        ("chết 25%", Down, Act::Dying(DEATH / 4 * 3)),
        ("chết 50%", Down, Act::Dying(DEATH / 2)),
        ("chết 60%", Down, Act::Dying(DEATH / 5 * 2)),
        ("chết 80%", Down, Act::Dying(DEATH / 5)),
        ("giận", Down, Act::Roam),
        ("giận, trái", Left, Act::Roam),
        ("trúng đòn", Down, Act::Roam),
        ("trúng đòn, sau", Up, Act::Roam),
    ]
};
/// The same for the spider of the workshop.
const SPIDER_CELLS: [(&str, Dir, Act); 40] = {
    use bb_sim::monsters::{BOSS_DYING_TICKS as DEATH, DAZED_TICKS, LAND_TICKS, ROAR_TICKS, ZAP_SHOW};
    use Dir::{Down, Left, Right, Up};
    const fn zap(t: u16) -> Act {
        Act::Zap { t, at: [None; 4] }
    }
    [
        ("trước", Down, Act::Roam),
        ("trái", Left, Act::Roam),
        ("phải", Right, Act::Roam),
        ("sau", Up, Act::Roam),
        ("dậm (gồng)", Down, Act::Stomp(STOMP_TICKS / 3)),
        ("dậm chạm đất", Down, Act::Stomp(1)),
        ("gồng, trái", Left, Act::Stomp(STOMP_TICKS / 3)),
        ("chạm đất, trái", Left, Act::Stomp(1)),
        ("lấy hơi", Down, Act::Roar(ROAR_TICKS - 4)),
        ("gầm", Down, Act::Roar(ROAR_TICKS / 2)),
        ("gầm, trái", Left, Act::Roar(ROAR_TICKS / 2)),
        ("gầm, sau", Up, Act::Roar(ROAR_TICKS / 2)),
        ("tích điện", Down, zap(ZAP_CHARGE - 2)),
        ("tích điện, trái", Left, zap(ZAP_CHARGE - 2)),
        ("tích điện, phải", Right, zap(ZAP_CHARGE - 2)),
        ("tích điện, sau", Up, zap(ZAP_CHARGE - 2)),
        ("sét nổ", Down, zap(ZAP_CHARGE + ZAP_SHOW / 2)),
        ("sét nổ, trái", Left, zap(ZAP_CHARGE + ZAP_SHOW / 2)),
        ("sét nổ, phải", Right, zap(ZAP_CHARGE + ZAP_SHOW / 2)),
        ("sét nổ, sau", Up, zap(ZAP_CHARGE + ZAP_SHOW / 2)),
        ("đu tơ", Down, Act::Land(LAND_TICKS / 6)),
        ("sắp đáp", Down, Act::Land(4)),
        ("sắp đáp, trái", Left, Act::Land(4)),
        ("sắp đáp, sau", Up, Act::Land(4)),
        ("gồng, phải", Right, Act::Stomp(STOMP_TICKS / 3)),
        ("gồng, sau", Up, Act::Stomp(STOMP_TICKS / 3)),
        ("chạm đất, phải", Right, Act::Stomp(1)),
        ("chạm đất, sau", Up, Act::Stomp(1)),
        ("choáng", Down, Act::Dazed(DAZED_TICKS / 2)),
        ("giăng tơ", Down, Act::Weave(20)),
        ("giăng tơ, trái", Left, Act::Weave(20)),
        ("giăng tơ, sau", Up, Act::Weave(20)),
        ("chết 25%", Down, Act::Dying(DEATH / 4 * 3)),
        ("chết 60%", Down, Act::Dying(DEATH / 5 * 2)),
        ("chết 60%, trái", Left, Act::Dying(DEATH / 5 * 2)),
        ("chết 80%", Up, Act::Dying(DEATH / 5)),
        ("giận", Down, Act::Roam),
        ("giận, trái", Left, Act::Roam),
        ("trúng đòn", Down, Act::Roam),
        ("giận, sau", Up, Act::Roam),
    ]
};
/// The same of the tortoise.
const FORTRESS_CELLS: [(&str, Dir, Act); 40] = {
    use bb_sim::monsters::{BOSS_DYING_TICKS as DEATH, DAZED_TICKS, LAND_TICKS, ROAR_TICKS, SPIN_TICKS};
    use Dir::{Down, Left, Right, Up};
    [
        ("trước", Down, Act::Roam),
        ("trái", Left, Act::Roam),
        ("phải", Right, Act::Roam),
        ("sau", Up, Act::Roam),
        ("dậm (gồng)", Down, Act::Stomp(STOMP_TICKS / 3)),
        ("dậm chạm đất", Down, Act::Stomp(1)),
        ("gồng, trái", Left, Act::Stomp(STOMP_TICKS / 3)),
        ("chạm đất, trái", Left, Act::Stomp(1)),
        ("lấy hơi", Down, Act::Roar(ROAR_TICKS - 4)),
        ("gầm", Down, Act::Roar(ROAR_TICKS / 2)),
        ("gầm, trái", Left, Act::Roar(ROAR_TICKS / 2)),
        ("gầm, sau", Up, Act::Roar(ROAR_TICKS / 2)),
        ("ngắm cối", Down, Act::Erupt(34)),
        ("ngắm cối, trái", Left, Act::Erupt(34)),
        ("ngắm cối, phải", Right, Act::Erupt(34)),
        ("ngắm cối, sau", Up, Act::Erupt(34)),
        ("rụt mai", Down, Act::Spin(SPIN_TICKS - 6)),
        ("rụt mai, trái", Left, Act::Spin(SPIN_TICKS - 6)),
        ("lướt", Down, Act::Slide),
        ("lướt, trái", Left, Act::Slide),
        ("rơi xuống", Down, Act::Land(LAND_TICKS / 6)),
        ("sắp đáp", Down, Act::Land(4)),
        ("sắp đáp, trái", Left, Act::Land(4)),
        ("sắp đáp, sau", Up, Act::Land(4)),
        ("gồng, phải", Right, Act::Stomp(STOMP_TICKS / 3)),
        ("gồng, sau", Up, Act::Stomp(STOMP_TICKS / 3)),
        ("chạm đất, phải", Right, Act::Stomp(1)),
        ("chạm đất, sau", Up, Act::Stomp(1)),
        ("choáng", Down, Act::Dazed(DAZED_TICKS / 2)),
        ("choáng, trái", Left, Act::Dazed(DAZED_TICKS / 2)),
        ("choáng, phải", Right, Act::Dazed(DAZED_TICKS / 2)),
        ("choáng, sau", Up, Act::Dazed(DAZED_TICKS / 2)),
        ("chết 25%", Down, Act::Dying(DEATH / 4 * 3)),
        ("chết 60%", Down, Act::Dying(DEATH / 5 * 2)),
        ("chết 60%, trái", Left, Act::Dying(DEATH / 5 * 2)),
        ("chết 80%", Up, Act::Dying(DEATH / 5)),
        ("giận", Down, Act::Roam),
        ("giận, trái", Left, Act::Roam),
        ("trúng đòn", Down, Act::Roam),
        ("giận, sau", Up, Act::Roam),
    ]
};
pub(super) const BEAST_KINDS: [Kind; 5] = [Kind::Slime, Kind::Shroom, Kind::Bee, Kind::Beetle, Kind::Twister];
/// Size of the monster sheet in CSS pixels.
pub const MONSTER_SHEET: (f64, f64) = (
    BEAST_CELL.0 * 8.0 + 20.0,
    30.0 + BEAST_CELL.1 * BEAST_KINDS.len() as f64 + (monsters::BOSSES.len() * BOSS_COLUMNS.len()) as f64 * (BOSS_ROW + 20.0),
);

pub(super) fn sample(kind: Kind, facing: Dir, act: Act) -> Monster {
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
        let moves = look.sheet.is_none();
        for (col, label) in BOSS_COLUMNS[row].iter().enumerate() {
            let x = 20.0 + (col as f64 + 0.5) * cw;
            let (posed, facing, act) = match look.kind {
                bb_sim::Boss::Spider => SPIDER_CELLS,
                bb_sim::Boss::Turtle => FORTRESS_CELLS,
                _ => BODY_CELLS,
            }[row * 8 + col];
            let label = if moves { &posed } else { label };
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
                _ if moves => {
                    (m.facing, m.act) = (facing, act);
                    match row * 8 + col {
                        36 | 37 => m.hp = 2,
                        39 if look.kind != bb_sim::Boss::Sandfin => m.hp = 2,
                        38 | 39 => m.hurt = bb_sim::monsters::BOSS_HURT_TICKS - 4,
                        _ => {}
                    }
                }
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
                (3, 5) => m.act = Act::Spray { t: 10, dir: Dir::Down },
                (3, 6) => {
                    m.facing = Dir::Left;
                    m.act = Act::Spray { t: SPRAY_CHARGE + 4, dir: Dir::Left };
                }
                (3, 7) => m.act = Act::Storm(100),
                (4, 0..=5) => {
                    m.moving = true;
                    m.walk = [0, 12, 0, 6, 0, 12][col];
                    m.facing = [Dir::Down, Dir::Down, Dir::Left, Dir::Left, Dir::Up, Dir::Up][col];
                }
                (4, 6) => m.act = Act::Stomp(4),
                (4, 7) => m.hurt = bb_sim::monsters::BOSS_HURT_TICKS - 4,
                _ => {}
            }
            match crate::bosses::posed(look.kind, &m) {
                Some(body) => beasts::shade(ctx, &*body, beasts::over((x, y)), SHADOW),
                None => blob(ctx, SHADOW, x, y - 18.0, 54.0, 18.0),
            }
            if !beasts::draw(ctx, &m, look, &Fx::default(), (x, y), time) {
                monsters::draw_monster(ctx, &m, look, x, y, time);
            }
        }
    }
}

pub(super) const PLANE_CELL: (f64, f64) = (176.0, 185.0);
pub(super) const PLANE_COLUMNS: usize = 5;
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

