//! Blasts: the beams on the floor and each blast style's bolts, blades, drills or explosions.

use super::*;

// ---------------------------------------------------------------- flames

/// How big a burning cell's flame is: it flares up, then dies down.
pub(super) fn flame_scale(left: u8) -> f64 {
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
pub(super) struct Beam {
    pub(super) x: f64,
    pub(super) y: f64,
    /// Scales the width of every band.
    pub(super) w: f64,
    /// Whether a bomb went off here.
    pub(super) hub: bool,
    /// How far it reaches left and right, and up and down.
    pub(super) h: [f64; 2],
    pub(super) v: [f64; 2],
}

/// The burning cells; with `walls` only those on walls.
pub(super) fn beams(st: &State, time: f64, walls: bool) -> Vec<Beam> {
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
    pub(super) fn boxes(&self, width: f64, over: f64) -> impl Iterator<Item = (f64, f64, f64, f64)> {
        let (x, y, w) = (self.x, self.y, width * self.w);
        let [l, r] = self.h.map(|d| if d > 0.0 { d + over } else { 0.0 });
        let [u, d] = self.v.map(|d| if d > 0.0 { d + over } else { 0.0 });
        [(l + r > 0.0, (x - l, y - w, l + r, 2.0 * w)), (u + d > 0.0, (x - w, y - u, 2.0 * w, u + d))].into_iter().filter_map(|(on, b)| on.then_some(b))
    }

    /// The radius of the disc that rounds off a band `width` wide. Where a
    /// beam passes straight through, its box hides the disc: no disc.
    pub(super) fn disc(&self, width: f64) -> Option<f64> {
        let through = |[a, b]: [f64; 2]| a > 0.0 && b > 0.0;
        match (self.hub, through(self.h) || through(self.v)) {
            (true, _) => Some(width * self.w * 1.6),
            (false, false) => Some(width * self.w),
            (false, true) => None,
        }
    }
}

/// A band `width` wide as one path, for a see-through or glowing fill.
pub(super) fn beam_path(ctx: &CanvasRenderingContext2d, beams: &[Beam], width: f64) {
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
pub(super) fn fill_beams(ctx: &CanvasRenderingContext2d, beams: &[Beam], width: f64, color: &str) {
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

/// The look of a blast: its colour round the edge, in the body and near the
/// core, as "r,g,b". A blast is soft light with no edges: a wide halo, the body
/// and its brighter middle (both drawn small, in the glow layer, and stretched,
/// which blurs them), then a thin white-hot core that pulses, and forked
/// lightning out of the centre along every arm (`lightning`). It was six hard rainbow bands once. Each player picks one
/// in the menu; only their own screen changes.
pub struct BlastStyle {
    pub name: &'static str,
    pub(super) glow: &'static str,
    pub(super) body: &'static str,
    pub(super) inner: &'static str,
    /// What runs out along the arms over the laser.
    pub(super) fx: BlastFx,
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
/// style's blades, the green one's drills, the explosions' fire and smoke, and the
/// lightning of the spider's blow, and the spouts of the tortoise's with all its lava.
#[derive(Default)]
pub(super) struct Over {
    pub(super) cuts: Vec<Cut>,
    pub(super) drills: Vec<Drill>,
    pub(super) bursts: Vec<Burst>,
    pub(super) shocks: Vec<Shock>,
    pub(super) spouts: Vec<Shock>,
    pub(super) pools: Vec<Pool>,
}

pub const BLAST_STYLES: [BlastStyle; 4] = [
    BlastStyle { name: "Xanh điện", glow: "0,170,255", body: "40,215,255", inner: "190,246,255", fx: BlastFx::Bolts },
    BlastStyle { name: "Vết chém đỏ", glow: "255,20,50", body: "255,50,60", inner: "255,205,200", fx: BlastFx::Slash },
    BlastStyle { name: "Mũi khoan xanh", glow: "0,230,120", body: "60,255,160", inner: "205,255,225", fx: BlastFx::Drill },
    BlastStyle { name: "Nổ xung kích", glow: "255,110,20", body: "255,160,40", inner: "255,236,190", fx: BlastFx::Burst },
];

thread_local! {
    pub(super) static BLAST_STYLE: Cell<usize> = const { Cell::new(0) };
}

/// Which of `BLAST_STYLES` blasts are drawn in.
pub fn set_blast_style(n: usize) {
    BLAST_STYLE.with(|s| s.set(n % BLAST_STYLES.len()));
}

/// Half-widths, in tiles, of the halo, the body and its middle, and the core.
pub(super) const HALO_W: f64 = 0.4;
pub(super) const BODY_W: f64 = 0.21;
pub(super) const INNER_W: f64 = 0.11;
pub(super) const CORE_W: f64 = 0.055;
/// How long one shape of the lightning lasts, in ms: it jumps, as sparks do,
/// but not every frame.
pub(super) const ARC_MS: f64 = 70.0;

/// Blasts are beams of light lying on the floor (`BlastStyle`). With `walls`,
/// only the part crossing walls, drawn over them. Without the glow layer only
/// the core and the arcs are drawn. An air raid's bombs and the sandfin's blow go
/// off as explosions whatever the style (`bursts`), as the explosions style draws
/// every blast.
/// Gives back the blades, drills or explosions, to be drawn after everything
/// standing on the board (their glow is already in, under it).
pub(super) fn draw_flame_floor(ctx: &CanvasRenderingContext2d, layers: Option<&Layers>, st: &State, time: f64, zoom: f64, walls: bool) -> Over {
    let Some(apart) = split_foes(st) else { return draw_fire(ctx, layers, st, time, zoom, walls) };
    let over = draw_fire(ctx, layers, &apart.rest, time, zoom, walls);
    if walls {
        return over;
    }
    let Foes { shocks, spouts, mut pools, .. } = apart;
    if !shocks.is_empty() {
        if let Some(l) = layers {
            l.paint_glow(ctx, zoom, |g| shocks::draw_glow(g, &shocks, time));
        }
        shocks::draw_floor(ctx, &shocks, time);
    }
    pools.extend(lava::under(&spouts));
    if !pools.is_empty() {
        if let Some(l) = layers {
            l.paint_glow(ctx, zoom, |g| lava::draw_glow(g, &pools, &spouts));
        }
        lava::draw_floor(ctx, &pools, time);
    }
    Over { shocks, spouts, pools, ..over }
}

/// All of `draw_flame_floor` but the spider's and the tortoise's.
fn draw_fire(ctx: &CanvasRenderingContext2d, layers: Option<&Layers>, st: &State, time: f64, zoom: f64, walls: bool) -> Over {
    let style = &BLAST_STYLES[BLAST_STYLE.with(Cell::get)];
    let split = if style.fx == BlastFx::Burst { None } else { split_blown_fire(st) };
    let blown = match &split {
        Some((_, fire)) if !walls => bursts::bursts(fire),
        _ => Vec::new(),
    };
    let st = split.as_ref().map_or(st, |(rest, _)| rest);
    let beams = beams(st, time, walls);
    if beams.is_empty() {
        if blown.is_empty() {
            return Over::default();
        }
        if let Some(l) = layers {
            l.paint_glow(ctx, zoom, |g| bursts::draw_glow(g, &blown));
        }
        bursts::draw_floor(ctx, &blown, time);
        return Over { bursts: blown, ..Over::default() };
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
            if !blown.is_empty() {
                g.save();
                bursts::draw_glow(g, &blown);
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
    bursts::draw_floor(ctx, &blown, time);
    Over { cuts, drills, bursts: blown, ..Over::default() }
}

/// The blades' glow, in the glow layer: a few strengths, one blurred fill
/// each, not one per blade.
pub(super) fn blade_glow(g: &CanvasRenderingContext2d, cuts: &[Cut], style: &BlastStyle) {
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
pub(super) struct Cut {
    pub(super) shape: Vec<(f64, f64)>,
    pub(super) edge: Vec<(f64, f64)>,
    pub(super) front: (f64, f64),
    pub(super) tail: (f64, f64),
    pub(super) alpha: f64,
    pub(super) sparks: Vec<((f64, f64), (f64, f64))>,
    /// Where it cut the floor: centre and half its length.
    pub(super) slit: Option<(f64, f64, f64)>,
}

/// Ticks the cut at a blast's centre takes to fall from its top tip to the
/// floor, and to fade once it has landed (after holding a tick).
pub(super) const FALL_TICKS: f64 = 4.0;
pub(super) const FADE_TICKS: f64 = 8.0;
/// Ticks a blade takes to run from a blast's centre to the end of its arm;
/// the rest of the fire's life it fades there.
pub(super) const SWEEP_TICKS: f64 = 14.0;

/// How the blades look (picked from five, 2026-12-27): `BLADE_H` tall,
/// bulging `BLADE_BULGE` at the middle, a red body `BLADE_WIDE` across (all in
/// tiles), its top tipped `BLADE_LEAN` (radians, 25 degrees) the way it
/// bulges, its tips drawn out sharp by `BLADE_TAPER`; `BLADE_EDGE` is the width
/// of its hot edge and of that edge's white core (game pixels); `GHOSTS`
/// fainter copies trail a running one, `GHOST_GAP` tiles apart.
pub(super) const BLADE_H: f64 = 1.55;
pub(super) const BLADE_BULGE: f64 = 0.34;
pub(super) const BLADE_WIDE: f64 = 0.17;
pub(super) const BLADE_LEAN: f64 = 0.44;
pub(super) const BLADE_TAPER: f64 = 1.25;
pub(super) const BLADE_EDGE: (f64, f64) = (2.2, 1.0);
pub(super) const GHOSTS: usize = 2;
pub(super) const GHOST_GAP: f64 = 0.6;

/// A blade's shape, standing with its foot at the origin (x its bulge, y up
/// negative), onto the screen: its top tipped toward `side`.
pub(super) fn tipped(side: f64) -> [f64; 4] {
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
pub(super) fn slashes(st: &State) -> Vec<Cut> {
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
pub(super) fn blade(frame: [f64; 4], foot: (f64, f64), side: f64, size: f64, drawn: f64, alpha: f64, landed: f64, seed: usize) -> Cut {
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
pub(super) const DRILL_TICKS: f64 = 16.0;
/// How long one turn of a drill takes, in ms.
pub(super) const DRILL_TURN_MS: f64 = 150.0;
/// One twist of its strands along the arm, and how far they swing out from
/// it, in tiles.
pub(super) const DRILL_WAVE: f64 = 0.9;
pub(super) const DRILL_SWING: f64 = 0.2;

/// One drill boring along an arm, in game pixels: where it set out from, its
/// tip, the way it bores, how far it has turned (turns), how strongly it
/// shows, and sparks flying back off it.
pub(super) struct Drill {
    pub(super) from: (f64, f64),
    pub(super) tip: (f64, f64),
    pub(super) dir: (f64, f64),
    pub(super) turn: f64,
    pub(super) alpha: f64,
    pub(super) sparks: Vec<((f64, f64), (f64, f64))>,
}

impl Drill {
    /// Across the way it bores.
    pub(super) fn perp(&self) -> (f64, f64) {
        (-self.dir.1, self.dir.0)
    }

    /// How far it has bored from where it set out.
    pub(super) fn bored(&self) -> f64 {
        (self.tip.0 - self.from.0).hypot(self.tip.1 - self.from.1)
    }

    /// Where its glow sits: on the point up and down the screen, half a tile
    /// back from it sideways.
    pub(super) fn glow_at(&self) -> (f64, f64) {
        if self.dir.0 == 0.0 { self.tip } else { (self.tip.0 - self.dir.0 * T * 0.55, self.tip.1) }
    }
}

/// The drills of the blasts: from each centre, out along every arm that
/// burns, an energy drill bores to the arm's end, spinning, sparks flying back
/// off it, then fades there.
pub(super) fn drills(st: &State, time: f64) -> Vec<Drill> {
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
pub(super) fn drill_glow(g: &CanvasRenderingContext2d, drills: &[Drill], style: &BlastStyle) {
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
pub(super) fn draw_drills(ctx: &CanvasRenderingContext2d, drills: &[Drill], style: &BlastStyle) {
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
pub(super) fn draw_slashes(ctx: &CanvasRenderingContext2d, cuts: &[Cut], style: &BlastStyle) {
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
pub(super) struct Bolt {
    pub(super) pts: Vec<(f64, f64)>,
    pub(super) main: bool,
}

/// A small random number generator for the bolts' shapes, from a seed.
pub(super) struct Spark(pub(super) u32);

impl Spark {
    /// Between -1 and 1.
    pub(super) fn next(&mut self) -> f64 {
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
pub(super) fn jag(a: (f64, f64), b: (f64, f64), rough: f64, levels: u32, rng: &mut Spark) -> Vec<(f64, f64)> {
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
pub(super) fn lightning(st: &State, time: f64) -> Vec<Bolt> {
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
pub(super) fn in_band(pts: Vec<(f64, f64)>, centre: (f64, f64), dir: (f64, f64), umax: f64, lim: f64) -> Vec<(f64, f64)> {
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
pub(super) fn draw_flashes(ctx: &CanvasRenderingContext2d, st: &State, style: &BlastStyle, time: f64) {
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
pub(super) fn bolt_path(ctx: &CanvasRenderingContext2d, bolts: &[Bolt], main_only: bool) {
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
pub(super) fn draw_bolts(ctx: &CanvasRenderingContext2d, bolts: &[Bolt], style: &BlastStyle) {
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

