//! Air raids and gift drops: warnings, the plane, its fire as explosions; the sandfin's blow,
//! that goes off the same way, the spider's, that is electric (`shocks`), and the tortoise's,
//! that throws up lava (`lava`); the screen shake.

use bb_sim::{Boss, FLAME_LAVA};

use super::*;

/// The warning before an air raid: a flashing banner, and arrows where the plane
/// will come in.
pub(super) fn draw_raid_warning(ctx: &CanvasRenderingContext2d, st: &State, r: Raid, time: f64) {
    let blink = (time / 180.0) as i64 % 2 == 0;
    banner(ctx, st, "MÁY BAY DỘI BOM!", if blink { "#e23e28" } else { RED_D }, |x, y| warning_sign(ctx, x, y, 17.0 * 0.55));
    arrows_in(ctx, r.path(), "#ff5a3c", time);
}

/// The same for the plane that brings gifts, in glad colours.
pub(super) fn draw_gift_warning(ctx: &CanvasRenderingContext2d, st: &State, path: Path, time: f64) {
    let blink = (time / 260.0) as i64 % 2 == 0;
    banner(ctx, st, "MÁY BAY THẢ QUÀ!", if blink { "#23a455" } else { "#1b8546" }, |x, y| present(ctx, x, y, 9.0));
    arrows_in(ctx, path, "#b8f04a", time);
}

/// A pill above the board, with `sign` painted around the point it is given.
pub(super) fn banner(ctx: &CanvasRenderingContext2d, st: &State, text: &str, fill: &str, sign: impl Fn(f64, f64)) {
    let cy = HUD + MARGIN / 2.0 + if st.waves().is_some() { 28.0 } else { 0.0 };
    let size = 17.0;
    let w = text_width(ctx, text, size, 800) + 34.0 + size;
    let h = size + 14.0;
    let x = GAME_W as f64 / 2.0 - w / 2.0;
    card(ctx, (x, cy - h / 2.0, w, h), h / 2.0, fill, 2.5);
    sign(x + 12.0 + size * 0.55, cy);
    ink_text(ctx, text, (x + 22.0 + size, cy + 0.5), size, 800, PAPER, "left");
}

/// Arrows chasing in over the cells where a plane will come in, the way it will fly.
pub(super) fn arrows_in(ctx: &CanvasRenderingContext2d, path: Path, fill: &str, time: f64) {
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
pub(super) fn present(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64) {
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
pub(super) fn warning_sign(ctx: &CanvasRenderingContext2d, x: f64, y: f64, s: f64) {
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
pub(super) fn draw_raid(ctx: &CanvasRenderingContext2d, st: &State, time: f64) {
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

thread_local! {
    /// The last air raid seen, and the tick it was announced at: its fire burns
    /// and the screen shakes a moment after it is over.
    pub(super) static LAST_RAID: Cell<Option<(Raid, u32)>> = const { Cell::new(None) };
}

/// The air raid under way or just over, and the ticks since it was announced.
pub(super) fn recent_raid(st: &State) -> Option<(Raid, u32)> {
    if let Some(r) = st.raid {
        LAST_RAID.with(|l| l.set(Some((r, st.tick.saturating_sub(r.t as u32)))));
        return Some((r, r.t as u32));
    }
    let (r, start) = LAST_RAID.with(Cell::get)?;
    let t = st.tick.checked_sub(start)?;
    (t <= Raid::lands(r.steps() - 1) as u32 + FLAME_TICKS as u32).then_some((r, t))
}

/// Where the sandfin brings its hands down, the spider its scythes or the tortoise its feet,
/// or just did; or where the tortoise has run into a wall, which burns nothing.
#[derive(Clone)]
struct Blow {
    boss: Boss,
    /// The tick they strike.
    lands: u32,
    /// The cells that go off, and how many cells out from it each is: 0 right beside it.
    cells: Vec<(usize, i32)>,
}

thread_local! {
    static LAST_BLOW: RefCell<Option<Blow>> = const { RefCell::new(None) };
}

/// Keeps an eye on the boss's hands: for every frame, with the board as it is.
pub fn watch_blows(st: &State) {
    let kind = Boss::of(st.theme);
    let boss = st.monsters.iter().find(|m| m.big() && matches!(kind, Boss::Sandfin | Boss::Spider | Boss::Turtle));
    LAST_BLOW.with_borrow_mut(|last| match boss.map(|m| (m, m.act)) {
        Some((m, Act::Stomp(left))) => {
            let (ax, ay) = m.anchor();
            let out = |c: usize| {
                let (x, y) = cell_grid(c);
                (ax - 1 - x).max(x - ax - 2).max(ay - 1 - y).max(y - ay - 2)
            };
            *last = Some(Blow { boss: kind, lands: st.tick + left as u32, cells: stomp_cells(st, m).into_iter().map(|(c, _)| (c, out(c))).collect() });
        }
        // in its shell: the next thing it does is to hit a wall, unless it dies
        Some((_, Act::Slide)) => *last = Some(Blow { boss: kind, lands: st.tick + 1, cells: Vec::new() }),
        Some((_, Act::Dying(_))) if last.as_ref().is_some_and(|b| b.cells.is_empty()) => *last = None,
        // cut short, or another round
        _ => drop(last.take_if(|b| st.tick < b.lands)),
    });
}

/// The blow that fell while its fire burns, and the ticks since. There is no boss in the tunnels.
fn recent_blow(st: &State) -> Option<(Blow, u32)> {
    let blow = LAST_BLOW.with_borrow(Clone::clone)?;
    let t = st.tick.checked_sub(blow.lands)?;
    (t <= FLAME_TICKS as u32 && st.monsters.iter().any(|m| m.big())).then_some((blow, t))
}

/// The fire of an air raid and of the sandfin's blow apart from the rest, as two
/// copies of `st`: the rest, and theirs alone. The blow's goes off from its hands outward.
pub(super) fn split_blown_fire(st: &State) -> Option<(State, State)> {
    let (raid, blow) = (recent_raid(st), recent_blow(st).filter(|(b, _)| b.boss == Boss::Sandfin));
    if raid.is_none() && blow.is_none() {
        return None;
    }
    let (mut blown, mut hands) = ([false; CELLS], Vec::new());
    for (x, y, _, _) in raid.iter().flat_map(|(r, _)| r.targets()) {
        blown[(y * W + x) as usize] = true;
    }
    for (c, out) in blow.into_iter().flat_map(|(b, _)| b.cells) {
        blown[c] = true;
        hands.extend((out == 0).then_some(c));
    }
    if !(0..CELLS).any(|c| blown[c] && st.flames[c] > 0) {
        return None;
    }
    let (mut rest, mut fire) = (st.clone(), st.clone());
    for c in hands {
        fire.flame_shape[c] |= FLAME_CENTER;
    }
    for (c, &hit) in blown.iter().enumerate() {
        if hit {
            rest.flames[c] = 0;
        } else {
            fire.flames[c] = 0;
        }
    }
    Some((rest, fire))
}

/// What bosses set on fire that is no blast, whatever the style of the blasts is.
pub(super) struct Foes {
    /// A copy of the board without it.
    pub(super) rest: State,
    /// The cells of the spider's blow, and of the tortoise's.
    pub(super) shocks: Vec<Shock>,
    pub(super) spouts: Vec<Shock>,
    /// The lava behind the tortoise.
    pub(super) pools: Vec<Pool>,
}

/// The fire of the spider's blow, and all of the tortoise's, apart from the rest.
pub(super) fn split_foes(st: &State) -> Option<Foes> {
    let blow = recent_blow(st).filter(|(b, _)| matches!(b.boss, Boss::Spider | Boss::Turtle));
    let burns = |c: usize| st.flames[c] > 0 && st.flame_shape[c] & FLAME_LAVA == 0;
    let hit: Vec<Shock> = blow.iter().flat_map(|(b, t)| b.cells.iter().filter(|&&(c, _)| burns(c)).map(|&(c, out)| Shock::new(c, out, *t as f64, st.flames[c] as f64))).collect();
    let pools = lava::trail(st);
    if hit.is_empty() && pools.is_empty() {
        return None;
    }
    let mut rest = st.clone();
    for s in &hit {
        rest.flames[s.cell] = 0;
    }
    for (left, shape) in rest.flames.iter_mut().zip(&st.flame_shape) {
        if shape & FLAME_LAVA != 0 {
            *left = 0;
        }
    }
    let (shocks, spouts) = if blow.is_some_and(|(b, _)| b.boss == Boss::Spider) { (hit, Vec::new()) } else { (Vec::new(), hit) };
    Some(Foes { rest, shocks, spouts, pools })
}

/// Ticks the screen shakes after each of a raid's bombs goes off, and after a
/// boss's blow, which is one and has to be felt.
pub(super) const SHAKE_TICKS: f64 = 14.0;
pub(super) const BLOW_SHAKE_TICKS: f64 = 28.0;
/// How far it shakes at most, in CSS px.
pub const SHAKE_PX: f64 = 6.0;

/// How far to shift the screen while an air raid's bombs go off and as the
/// blow of a boss falls: each jolts it, and it settles.
pub fn screen_shake(st: &State, time: f64) -> (f64, f64) {
    let jolt = |age: f64, ticks: f64| if (0.0..ticks).contains(&age) { (1.0 - age / ticks).powi(2) } else { 0.0 };
    let bombs: f64 = recent_raid(st).map_or(0.0, |(r, t)| (0..r.steps()).step_by(2).map(|step| jolt(t as f64 - Raid::lands(step) as f64, SHAKE_TICKS)).sum());
    let blow = recent_blow(st).map_or(0.0, |(_, t)| jolt(t as f64, BLOW_SHAKE_TICKS));
    let a = SHAKE_PX * (bombs + blow).min(1.0);
    (a * (time / 23.0).sin(), a * 0.7 * (time / 31.0 + 1.3).sin())
}

