//! The heroes as flat vector chibis with ink outlines.
//!
//! A hero is drawn around its feet at (0, 0), about 52 px tall at scale 1:
//! facing the viewer, walking left (side) or walking away (back), and
//! mirrored for walking right. Each has a real profile and back view, legs
//! and arms that swing, squash and stretch on every step, a head, tail and
//! ears that trail the body, big eyes, and a shade on the lower right of
//! each body part. A few have a gait of their own: the penguin waddles, the
//! robot walks stiffly, the bunny bounces, the capybara ambles.
//!
//! Once the page hands over the generated hero sheet (web/assets/heroes.webp,
//! see hero_art.rs), heroes are drawn from it instead: one front view each,
//! moved by the same hop, squash, lean and waddle.

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};

use bb_sim::HEROES;
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

use crate::hero_art::{self, Art};
use crate::mun::{self, MUN};
use crate::style::{GOLD, INK, circle, inked, oval, poly, rrect, star};

type Ctx = CanvasRenderingContext2d;

thread_local! {
    /// The hero sheet, once the page has loaded it.
    static ART: RefCell<Option<HtmlImageElement>> = const { RefCell::new(None) };
}

/// Switches the heroes from vectors to the generated art in `img`.
pub fn set_art(img: HtmlImageElement) {
    ART.with(|a| *a.borrow_mut() = Some(img));
}

/// The generated picture of a hero in `state`: its sheet and its place there.
fn picture(hero: usize, state: usize) -> Option<(HtmlImageElement, Art)> {
    let art = hero_art::ART.get(hero)?;
    ART.with(|a| a.borrow().clone()).map(|img| (img, art[state]))
}

/// Scaling a big picture down looks soft with the default filter.
pub(crate) fn smooth(ctx: &Ctx, quality: &str) {
    let _ = js_sys::Reflect::set(ctx, &"imageSmoothingQuality".into(), &quality.into());
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Eyes {
    Open,
    Happy,
    Shut,
    Dizzy,
    Wide,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arms {
    Side,
    Up,
    Forward,
}

/// A short action or a mood with a picture of its own.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Moment {
    #[default]
    None,
    /// Just kicked a bomb the way it faces.
    Kick,
    /// Just threw a bomb with the glove.
    Throw,
    /// Shivering in a block of ice.
    Frozen,
    /// Its side lost the round.
    Sad,
}

#[derive(Clone, Copy)]
pub struct Pose {
    /// Seen from behind.
    pub back: bool,
    /// Walking sideways: seen in profile, facing left unless mirrored.
    pub side: bool,
    /// Mirrored left to right.
    pub flip: bool,
    /// Position in the walk cycle (0..1), `None` when standing.
    pub walk: Option<f64>,
    pub arms: Arms,
    pub eyes: Eyes,
    /// Whether open eyes blink now and then.
    pub blink: bool,
    /// Height above the ground (jumps, floating), in px.
    pub lift: f64,
    /// Lean around the feet, in radians.
    pub tilt: f64,
    /// Height factor: 1 standing, small when flattened.
    pub squash: f64,
    /// Clock in ms, for idle motion.
    pub time: f64,
    pub moment: Moment,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            back: false,
            side: false,
            flip: false,
            walk: None,
            arms: Arms::Side,
            eyes: Eyes::Open,
            blink: true,
            lift: 0.0,
            tilt: 0.0,
            squash: 1.0,
            time: 0.0,
            moment: Moment::None,
        }
    }
}

/// Main outfit colour of each hero, for the menus and the HUD.
pub const HERO_COLORS: [&str; HEROES.len()] = [
    "#f6c433", "#ec7726", "#3a4670", "#5f8fd6", "#b89cf0", "#6c9fe8", "#7fd0aa", "#bf8a4c", "#ff9d2e", "#e6b32e", "#e0473a", "#3f7fc9", "#4b8a5a", "#e84a26", "#7d8ea3", "#0b9e6a", "#8f5630",
    "#128c96",
];

/// Who each hero is, under its name on its card.
pub const HERO_LINES: [&str; HEROES.len()] = [
    "Ếch áo mưa", "Cáo khăn len", "Cánh cụt mê nhạc", "Robot ăng-ten", "Mèo ngôi sao", "Chuột chũi thợ mỏ", "Thỏ áo nỉ", "Capybara đội cam",
    "Hổ áo gi-lê", "Báo băng đô", "Bò đeo chuông", "Gấu mũ len", "Chuột thợ máy", "Rồng sừng vàng", "Hải mã thuyền trưởng", "Vịt đeo giỏ", "Chồn cao bồi",
    "Mèo đen chất lỏng",
];

/// A teardrop: a circle drawn out to a point (flames, sweat).
pub fn teardrop(ctx: &CanvasRenderingContext2d, (cx, cy): (f64, f64), r: f64, (ax, ay): (f64, f64)) {
    let (dx, dy) = (ax - cx, ay - cy);
    let d = dx.hypot(dy).max(r * 1.01);
    let base = dy.atan2(dx);
    let phi = (r / d).acos();
    ctx.begin_path();
    ctx.move_to(ax, ay);
    let _ = ctx.arc(cx, cy, r, base + phi, base - phi + TAU);
    ctx.close_path();
}

/// Outline width in screen pixels.
const LW: f64 = 2.4;
/// The side of a cell of the board at scale 1, which Mun is measured in.
const CELL: f64 = crate::render::T;
const BLUSH: &str = "rgba(240,110,100,0.4)";
/// Cheeks on green skin, where a see-through red turns brown.
const FROG_BLUSH: &str = "#f4a3a0";
const TONGUE: &str = "#f2899a";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Facing {
    Front,
    Side,
    Back,
}

/// One frame of motion, worked out from the pose and the clock.
struct Motion {
    walking: bool,
    /// How far the body rises, px.
    bob: f64,
    /// How far the head drops behind the body's rise, px (follow-through).
    nod: f64,
    /// Arm swing, radians.
    swing: f64,
    /// Leg angle in the side view, radians.
    stride: f64,
    /// Foot lifts: left (or near) and right (or far).
    lift: [f64; 2],
    /// Squash at each footfall, 0 when none.
    squash: f64,
    /// Sway of tails, ears and scarf ends, about -1..1, trailing the body.
    wag: f64,
    /// Side to side, -1..1, once per step pair (the penguin's waddle).
    rock: f64,
}

impl Motion {
    fn new(pose: &Pose, seed: f64) -> Motion {
        match pose.walk {
            Some(p) => {
                let a = p * TAU;
                let s = a.sin();
                Motion {
                    walking: true,
                    bob: s.abs() * 2.6,
                    nod: (a * 2.0 - 0.9).cos() * 0.9,
                    swing: -s * 0.8,
                    stride: s * 0.62,
                    lift: [s.max(0.0) * 3.6, (-s).max(0.0) * 3.6],
                    squash: (1.0 - s.abs()).powi(3) * 0.08,
                    wag: (a - 0.8).sin(),
                    rock: s,
                }
            }
            None => {
                let t = pose.time / 1000.0 + seed;
                let breathe = (t * 2.2).sin();
                Motion {
                    walking: false,
                    bob: (breathe + 1.0) * 0.5,
                    nod: (t * 2.2 - 0.6).sin() * 0.4,
                    swing: breathe * 0.05,
                    stride: 0.0,
                    lift: [0.0, 0.0],
                    squash: 0.0,
                    wag: (t * 1.7).sin() * 0.6,
                    rock: 0.0,
                }
            }
        }
    }
}

/// Drawing in a hero's local space.
struct Ink<'a> {
    c: &'a Ctx,
    lw: f64,
    /// 1, or -1 when mirrored: keeps the shade and the eye glints on the
    /// same side of the screen either way.
    sx: f64,
}

impl Ink<'_> {
    /// Fills the path `shape` builds, darkens its lower right with `shade`
    /// and outlines it.
    fn shaded(&self, shape: &dyn Fn(&Ctx), fill: &str, shade: &str) {
        let c = self.c;
        shape(c);
        c.set_fill_style_str(shade);
        c.fill();
        c.save();
        c.clip();
        let _ = c.translate(-2.4 * self.sx, -2.2);
        shape(c);
        c.set_fill_style_str(fill);
        c.fill();
        c.restore();
        shape(c);
        c.set_stroke_style_str(INK);
        c.set_line_width(self.lw);
        c.stroke();
    }

    fn oval(&self, x: f64, y: f64, rx: f64, ry: f64, fill: &str, shade: &str) {
        self.shaded(&|c| oval(c, x, y, rx, ry, 0.0), fill, shade);
    }

    /// An outlined ellipse in one colour.
    fn plain(&self, x: f64, y: f64, rx: f64, ry: f64, fill: &str) {
        oval(self.c, x, y, rx, ry, 0.0);
        inked(self.c, fill, self.lw);
    }

    /// A filled ellipse without outline.
    fn flat(&self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, fill: &str) {
        oval(self.c, x, y, rx, ry, rot);
        self.c.set_fill_style_str(fill);
        self.c.fill();
    }

    /// A rounded stroke with an ink outline: an arm or a leg.
    fn limb(&self, (x0, y0): (f64, f64), (x1, y1): (f64, f64), r: f64, fill: &str) {
        let c = self.c;
        c.begin_path();
        c.move_to(x0, y0);
        c.line_to(x1, y1);
        c.set_line_cap("round");
        c.set_stroke_style_str(INK);
        c.set_line_width(2.0 * r + 2.0 * self.lw);
        c.stroke();
        c.set_stroke_style_str(fill);
        c.set_line_width(2.0 * r);
        c.stroke();
    }

    fn curve(&self, (x0, y0): (f64, f64), (cx, cy): (f64, f64), (x1, y1): (f64, f64), width: f64, color: &str) {
        let c = self.c;
        c.begin_path();
        c.move_to(x0, y0);
        c.quadratic_curve_to(cx, cy, x1, y1);
        c.set_line_cap("round");
        c.set_stroke_style_str(color);
        c.set_line_width(width);
        c.stroke();
    }

    /// A big cartoon eye; `r` is the pupil's half height.
    fn eye(&self, x: f64, y: f64, r: f64, eyes: Eyes) {
        let g = self.sx;
        match eyes {
            Eyes::Open => {
                self.flat(x, y, r * 0.78, r, 0.0, INK);
                self.flat(x + r * 0.3 * g, y - r * 0.4, r * 0.36, r * 0.36, 0.0, "#ffffff");
                self.flat(x - r * 0.28 * g, y + r * 0.45, r * 0.17, r * 0.17, 0.0, "#ffffff");
            }
            Eyes::Happy => self.curve((x - r * 0.95, y + r * 0.35), (x, y - r * 1.25), (x + r * 0.95, y + r * 0.35), 1.9, INK),
            Eyes::Shut => self.curve((x - r * 0.95, y), (x, y + r * 0.6), (x + r * 0.95, y), 1.8, INK),
            Eyes::Dizzy => {
                let d = r * 0.75;
                self.curve((x - d, y - d), (x, y), (x + d, y + d), 1.7, INK);
                self.curve((x - d, y + d), (x, y), (x + d, y - d), 1.7, INK);
            }
            Eyes::Wide => {
                circle(self.c, x, y, r * 1.1);
                inked(self.c, "#ffffff", self.lw * 0.7);
                self.flat(x, y + r * 0.1, r * 0.42, r * 0.48, 0.0, INK);
                self.flat(x + r * 0.15 * g, y - r * 0.12, r * 0.14, r * 0.14, 0.0, "#ffffff");
            }
        }
    }

    /// An arm hanging from `shoulder` at `angle` from straight down
    /// (positive towards +x), with a round hand.
    fn arm(&self, (sx, sy): (f64, f64), angle: f64, len: f64, sleeve: &str, hand: &str) {
        let end = (sx + angle.sin() * len, sy + angle.cos() * len);
        self.limb((sx, sy), end, 2.9, sleeve);
        circle(self.c, end.0, end.1, 2.6);
        inked(self.c, hand, self.lw);
    }

    /// A thick curve with an ink outline: a tail, a headphone band.
    fn rope(&self, a: (f64, f64), ctrl: (f64, f64), b: (f64, f64), width: f64, color: &str) {
        self.curve(a, ctrl, b, width + 2.0 * self.lw, INK);
        self.curve(a, ctrl, b, width, color);
    }

    /// A flipper or a mitten: an arm without a separate hand.
    fn flipper(&self, (sx, sy): (f64, f64), angle: f64, len: f64, color: &str) {
        let end = (sx + angle.sin() * len, sy + angle.cos() * len);
        self.limb((sx, sy), end, 3.0, color);
    }

    /// A pointed ear from base corner `a` up to `tip` and down to `b`,
    /// with an optional inner colour and a dark tip.
    fn ear(&self, a: (f64, f64), tip: (f64, f64), b: (f64, f64), (fill, shade): (&str, &str), inner: Option<&str>, tip_color: Option<&str>) {
        let pts = [a, tip, b];
        let shape = |c: &Ctx| poly(c, &pts);
        self.shaded(&shape, fill, shade);
        let c = self.c;
        if let Some(color) = inner {
            let (cx, cy) = ((a.0 + b.0 + tip.0) / 3.0, (a.1 + b.1 + tip.1) / 3.0);
            let towards = |p: (f64, f64), k: f64| (cx + (p.0 - cx) * k, cy + (p.1 - cy) * k + 1.0);
            poly(c, &[towards(a, 0.55), towards(tip, 0.6), towards(b, 0.55)]);
            c.set_fill_style_str(color);
            c.fill();
        }
        if let Some(color) = tip_color {
            self.inside(&shape, &|c| oval(c, tip.0, tip.1, 4.6, 4.6, 0.0), color);
        }
    }

    /// Fills `patch` clipped to `shape` (a muzzle on a head), then outlines
    /// `shape` again.
    fn inside(&self, shape: &dyn Fn(&Ctx), patch: &dyn Fn(&Ctx), color: &str) {
        let c = self.c;
        c.save();
        shape(c);
        c.clip();
        patch(c);
        c.set_fill_style_str(color);
        c.fill();
        c.restore();
        shape(c);
        c.set_stroke_style_str(INK);
        c.set_line_width(self.lw);
        c.stroke();
    }

    /// A small mouth centred at (x, y), `w` wide on each side; `cat` draws
    /// the w-shaped resting mouth.
    fn mouth(&self, x: f64, y: f64, w: f64, eyes: Eyes, cat: bool) {
        let c = self.c;
        match eyes {
            Eyes::Happy => {
                c.begin_path();
                c.move_to(x - w * 1.2, y - 0.5);
                c.quadratic_curve_to(x, y + w * 2.6, x + w * 1.2, y - 0.5);
                c.close_path();
                c.set_fill_style_str(INK);
                c.fill();
                self.flat(x, y + w * 1.1, w * 0.55, w * 0.35, 0.0, TONGUE);
            }
            Eyes::Wide | Eyes::Dizzy => self.flat(x, y + 1.0, w * 0.5, w * 0.6, 0.0, INK),
            _ if cat => {
                self.curve((x - w, y), (x - w * 0.5, y + w * 0.75), (x, y), 1.3, INK);
                self.curve((x, y), (x + w * 0.5, y + w * 0.75), (x + w, y), 1.3, INK);
            }
            _ => self.curve((x - w, y), (x, y + w * 0.9), (x + w, y), 1.4, INK),
        }
    }

    /// A heavy upper lid over an open eye, for a sleepy look.
    fn lid(&self, x: f64, y: f64, r: f64, color: &str) {
        let c = self.c;
        c.begin_path();
        c.move_to(x - 1.05 * r, y - 0.15 * r);
        c.quadratic_curve_to(x, y + 0.2 * r, x + 1.05 * r, y - 0.15 * r);
        c.line_to(x + 1.05 * r, y - 1.4 * r);
        c.line_to(x - 1.05 * r, y - 1.4 * r);
        c.close_path();
        c.set_fill_style_str(color);
        c.fill();
        self.curve((x - 1.05 * r, y - 0.15 * r), (x, y + 0.2 * r), (x + 1.05 * r, y - 0.15 * r), 1.5, INK);
    }

    /// A leg from `hip` to a foot on the ground, `reach` px along x and
    /// `lift` px up; side views point the foot forward (-x).
    fn leg(&self, hip: (f64, f64), reach: f64, lift: f64, color: &str, side: bool) {
        let foot = (hip.0 + reach, -1.8 - lift);
        self.limb(hip, (foot.0, foot.1 - 1.0), 2.7, color);
        if side {
            self.plain(foot.0 - 1.8, foot.1, 4.9, 2.4, color);
        } else {
            self.plain(foot.0 + reach.signum() * 0.6, foot.1, 4.6, 2.6, color);
        }
    }
}

/// Builds a path on the context: a body part's outline.
type PathFn = dyn Fn(&Ctx);

/// The legs, body and arms most heroes share.
struct Torso<'a> {
    leg: &'a str,
    leg_far: &'a str,
    /// Where the legs start; low for short-legged heroes.
    hip: f64,
    body: &'a str,
    body_d: &'a str,
    /// Half width and half height of the body, centred `body_y` up.
    size: (f64, f64),
    body_y: f64,
    sleeve: &'a str,
    sleeve_far: &'a str,
    /// Hand colours, near and far; flippers when `None`.
    hand: Option<(&'a str, &'a str)>,
    /// Shoulder distance from the middle (front view) and height.
    shoulder: (f64, f64),
    arm_len: f64,
    /// A rounded box instead of an egg (the robot).
    boxy: bool,
}

/// Draws a torso in the right order for the facing. `chest` draws on the
/// body, given its shape for clipping, before the near arm covers it.
fn torso(ink: &Ink, f: Facing, m: &Motion, arms: Arms, t: &Torso, by: f64, chest: &dyn Fn(Facing, &PathFn)) {
    let side = f == Facing::Side;
    let (al, ar) = arm_angles(f, arms, m);
    let (sx, sy) = t.shoulder;
    let arm = |x: f64, angle: f64, far: bool| {
        let sleeve = if far { t.sleeve_far } else { t.sleeve };
        match t.hand {
            Some((near, back)) => ink.arm((x, sy + by), angle, t.arm_len, sleeve, if far { back } else { near }),
            None => ink.flipper((x, sy + by), angle, t.arm_len, sleeve),
        }
    };
    if side {
        ink.leg((2.0, t.hip + by), m.stride * 8.0, m.lift[1], t.leg_far, true);
        arm(2.0, ar, true);
        ink.leg((-1.5, t.hip + by), -m.stride * 8.0, m.lift[0], t.leg, true);
    } else {
        ink.leg((-4.8, t.hip + by), -1.1, m.lift[0], t.leg, false);
        ink.leg((4.8, t.hip + by), 1.1, m.lift[1], t.leg, false);
    }
    let (rx, ry) = if side { (t.size.0 * 0.9, t.size.1) } else { t.size };
    let (cx, cy) = (if side { 0.5 } else { 0.0 }, t.body_y + by);
    let boxy = t.boxy;
    let body = move |c: &Ctx| {
        if boxy {
            rrect(c, cx - rx, cy - ry, 2.0 * rx, 2.0 * ry, 5.0);
        } else {
            oval(c, cx, cy, rx, ry, 0.0);
        }
    };
    ink.shaded(&body, t.body, t.body_d);
    chest(f, &body);
    if side {
        arm(-1.5, al, false);
    } else {
        arm(-sx, al, false);
        arm(sx, ar, false);
    }
}

/// Arm angles (left or near, right or far) for the pose.
fn arm_angles(f: Facing, arms: Arms, m: &Motion) -> (f64, f64) {
    match (f, arms) {
        (Facing::Side, Arms::Up) => (-2.7, -2.4),
        (Facing::Side, Arms::Forward) => (-1.4, -1.2),
        (Facing::Side, Arms::Side) => (0.2 + m.swing, 0.2 - m.swing),
        (_, Arms::Up) => (-2.55, 2.55),
        (Facing::Front, Arms::Forward) => (0.5, -0.5),
        (_, _) => (-0.34 + m.swing * 0.3, 0.34 + m.swing * 0.3),
    }
}

/// Draws hero `hero` with its feet at (x, y), `k` times its usual size.
pub fn draw_hero(ctx: &Ctx, hero: usize, x: f64, y: f64, k: f64, pose: &Pose) {
    let hero = hero % HERO_COLORS.len();
    if hero == MUN {
        return mun::draw_still(ctx, x, y, CELL * k, pose);
    }
    let facing = if pose.back {
        Facing::Back
    } else if pose.side {
        Facing::Side
    } else {
        Facing::Front
    };
    let mut m = Motion::new(pose, hero as f64 * 1.7);
    match hero {
        // the robot walks stiffly, the bunny bounces, the capybara ambles
        3 => {
            m.squash = 0.0;
            m.nod *= 0.3;
        }
        6 => m.bob *= 1.5,
        7 => m.swing *= 0.6,
        _ => {}
    }
    let state = art_state(pose, hero);
    if let Some((img, art)) = picture(hero, state) {
        let legs = (state == hero_art::SIDE_BODY).then(|| {
            let row = &hero_art::ART[hero];
            (row[hero_art::SIDE_LEGS], row[hero_art::SIDE_LEGS_FAR])
        });
        draw_art(ctx, &img, (&art, legs), (x, y), k, pose, &m);
        return;
    }
    let mut eyes = pose.eyes;
    if blinking(pose, hero) {
        eyes = Eyes::Shut;
    }
    ctx.save();
    let _ = ctx.translate(x, y - pose.lift * k);
    if pose.tilt != 0.0 {
        let _ = ctx.rotate(pose.tilt);
    }
    let wide = 1.0 + (1.0 - pose.squash) * 0.7;
    let sx = (1.0 + m.squash * 0.8) * wide * k;
    let _ = ctx.scale(if pose.flip { -sx } else { sx }, (1.0 - m.squash) * pose.squash * k);
    if facing == Facing::Side && m.walking {
        // lean into the walk
        let _ = ctx.rotate(-0.07);
    } else if hero == 2 && m.walking {
        // the penguin waddles
        let _ = ctx.rotate(m.rock * 0.1);
    }
    ctx.set_line_join("round");
    let ink = Ink { c: ctx, lw: LW / k, sx: if pose.flip { -1.0 } else { 1.0 } };
    let hy = match hero {
        0 => frog(&ink, facing, &m, pose.arms, eyes),
        1 => fox(&ink, facing, &m, pose.arms, eyes),
        2 => penguin(&ink, facing, &m, pose.arms, eyes),
        3 => robot(&ink, facing, &m, pose.arms, eyes),
        // the maps' bot heroes have no vectors of their own
        4 | 8.. => cat(&ink, facing, &m, pose.arms, eyes),
        5 => mole(&ink, facing, &m, pose.arms, eyes),
        6 => bunny(&ink, facing, &m, pose.arms, eyes),
        _ => capybara(&ink, facing, &m, pose.arms, eyes),
    };
    if eyes == Eyes::Dizzy {
        for i in 0..3 {
            let a = pose.time / 170.0 + i as f64 * TAU / 3.0;
            star(ctx, a.cos() * 13.0, hy - 17.0 + a.sin() * 4.5, 3.4, 5, GOLD, ink.lw);
        }
    }
    if eyes == Eyes::Wide && facing != Facing::Back {
        teardrop(ctx, (13.5, hy - 5.0), 2.4, (13.5, hy - 11.0));
        inked(ctx, "#cfe6fb", ink.lw * 0.8);
    }
    ctx.restore();
}

/// Whether open eyes are shut in a blink now: a moment every few seconds,
/// at a different time for each hero.
fn blinking(pose: &Pose, hero: usize) -> bool {
    pose.blink && pose.eyes == Eyes::Open && (pose.time + hero as f64 * 911.0).rem_euclid(3400.0) < 130.0
}

/// The frames of a walk toward the camera and away, a quarter of a cycle
/// (two steps) each: a step on each foot with the standing picture between.
/// Side on there are no frames: the legs swing (`draw_art`).
const WALK_FRONT: [usize; 4] = [hero_art::WALK_FRONT_A, hero_art::FRONT, hero_art::WALK_FRONT_B, hero_art::FRONT];
const WALK_BACK: [usize; 4] = [hero_art::WALK_BACK_A, hero_art::BACK, hero_art::WALK_BACK_B, hero_art::BACK];

/// How far a leg swings forward and back from straight down, radians, and
/// how high the swinging foot lifts at most, as a share of the leg.
const LEG_SWING: f64 = 0.65;
const FOOT_LIFT: f64 = 0.28;

/// Which of a hero's pictures shows `pose`.
fn art_state(pose: &Pose, hero: usize) -> usize {
    match pose.moment {
        Moment::Kick if pose.side => return hero_art::KICK_SIDE,
        // kicking up or down: a foot lifted
        Moment::Kick if pose.back => return hero_art::WALK_BACK_A,
        Moment::Kick => return hero_art::WALK_FRONT_A,
        Moment::Throw => return hero_art::THROW,
        Moment::Frozen => return hero_art::FROZEN,
        Moment::Sad => return hero_art::SAD,
        Moment::None => {}
    }
    match (pose.eyes, pose.arms) {
        (Eyes::Dizzy | Eyes::Shut, _) => return hero_art::DIZZY,
        (Eyes::Wide, Arms::Up) => return hero_art::TRAPPED,
        (Eyes::Happy, Arms::Up) => return hero_art::CHEER,
        (_, Arms::Forward) => return hero_art::PLACE,
        _ => {}
    }
    match pose.walk {
        Some(_) if pose.back => WALK_BACK[walk_frame(pose)],
        // its legs are drawn swinging under it
        Some(_) if pose.side => hero_art::SIDE_BODY,
        Some(_) => WALK_FRONT[walk_frame(pose)],
        None if pose.back => hero_art::BACK,
        // standing side on: feet together, not caught in mid-stride
        None if pose.side => hero_art::SIDE_STAND,
        None if blinking(pose, hero) => hero_art::BLINK,
        None => hero_art::FRONT,
    }
}

/// Which of the four frames of a walk up or down the screen shows: each
/// centred on its quarter, the steps on the footfalls, when the body is lowest.
fn walk_frame(pose: &Pose) -> usize {
    (pose.walk.unwrap_or(0.0) * 4.0 + 0.5) as usize % 4
}

/// The legs of a hero walking side on, at `p` in the cycle: how far each has
/// swung forward (radians; near leg, far leg), how high each foot is lifted
/// (as a share of the leg) and how far the hip drops so the feet stay on the
/// ground (as a share of the leg). The legs swing in turn; the one swinging
/// forward lifts its foot, most as it passes the other.
fn leg_swing(p: f64) -> ([f64; 2], [f64; 2], f64) {
    let a = p * TAU;
    let near = LEG_SWING * a.sin();
    let lift = FOOT_LIFT * a.cos();
    ([near, -near], [lift.max(0.0), (-lift).max(0.0)], 1.0 - near.cos())
}

/// Draws a hero's picture `a` from its sheet with its feet at (x, y). A walk
/// up or down the screen is its frames, one after another, with the body
/// rising on the passing steps, a little squash at each footfall and a slight
/// sway. Side on `a` is the body without its legs and `legs` the legs, near
/// and far (in shade): they swing from the hip under it.
fn draw_art(ctx: &Ctx, img: &HtmlImageElement, (a, legs): (&Art, Option<(Art, Art)>), (x, y): (f64, f64), k: f64, pose: &Pose, m: &Motion) {
    let s = hero_art::SCALE;
    ctx.save();
    let _ = ctx.translate(x, y - pose.lift * k);
    if pose.tilt != 0.0 {
        let _ = ctx.rotate(pose.tilt);
    }
    if m.walking {
        let lean = if pose.side { -0.04 } else { 0.0 };
        let _ = ctx.rotate(m.rock * 0.03 + lean);
    }
    // the frames show the steps: only half the squash the still pictures
    // had, and none on swinging legs
    let squash = if legs.is_some() { 0.0 } else { m.squash * 0.5 };
    let wide = 1.0 + (1.0 - pose.squash) * 0.7;
    let sx = (1.0 + squash * 0.8) * wide * k;
    let sy = (1.0 - squash) * pose.squash * k;
    let _ = ctx.scale(if pose.flip { -sx } else { sx }, sy);
    smooth(ctx, "high");
    let draw = |p: &Art, bob: f64| {
        let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            img,
            p.x,
            p.y,
            p.w,
            p.h,
            -a.ax * s,
            -a.ay * s - bob,
            p.w * s,
            p.h * s,
        );
    };
    let mut bob = m.bob;
    if let Some((near, far)) = legs {
        // the far leg first, then the near one, then the body over their tops
        let leg = (a.ay - near.top) * s;
        let (swing, lift, drop) = leg_swing(pose.walk.unwrap_or(0.0));
        bob = -drop * leg;
        let hip = ((near.ax - a.ax) * s, (near.top - a.ay) * s - bob);
        for (pic, turn, up) in [(&far, swing[1], lift[1]), (&near, swing[0], lift[0])] {
            ctx.save();
            let _ = ctx.translate(hip.0, hip.1 - up * leg);
            // the picture faces left: turning clockwise swings the foot forward
            let _ = ctx.rotate(turn);
            let _ = ctx.translate(-hip.0, -hip.1);
            draw(pic, bob);
            ctx.restore();
        }
    }
    draw(a, bob);
    // dizzy stars and a sweat drop around the top of the head
    let top = -(a.ay - a.top) * s - bob;
    let lw = LW / k;
    if pose.eyes == Eyes::Dizzy {
        for i in 0..3 {
            let t = pose.time / 170.0 + i as f64 * TAU / 3.0;
            star(ctx, t.cos() * 16.0, top + t.sin() * 4.5, 5.2, 5, GOLD, lw * 0.6);
        }
    }
    if pose.eyes == Eyes::Wide && !pose.back {
        teardrop(ctx, (17.0, top + 16.0), 2.4, (17.0, top + 10.0));
        inked(ctx, "#cfe6fb", lw * 0.8);
    }
    ctx.restore();
}

// ---------------------------------------------------------------- Ộp

/// Ộp, a frog in a yellow raincoat. Returns the head's centre height.
fn frog(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const SKIN: &str = "#6fc248";
    const SKIN_D: &str = "#4c9a2e";
    const JAW: &str = "#d6f0b6";
    const COAT: &str = "#f6c433";
    const COAT_D: &str = "#d89a12";
    const SEAM: &str = "#b5800c";
    let by = -m.bob;
    let hy = -32.0 + by + m.nod;
    let side = f == Facing::Side;
    let (al, ar) = arm_angles(f, arms, m);
    let w = if side { 0.86 } else { 1.0 };
    let coat = move |c: &Ctx| {
        c.begin_path();
        c.move_to(-8.5 * w, -23.0 + by);
        c.quadratic_curve_to(-11.0 * w, -15.0 + by, -12.5 * w, -7.0 + by);
        c.quadratic_curve_to(0.0, -4.0 + by, 12.5 * w, -7.0 + by);
        c.quadratic_curve_to(11.0 * w, -15.0 + by, 8.5 * w, -23.0 + by);
        c.quadratic_curve_to(0.0, -27.0 + by, -8.5 * w, -23.0 + by);
        c.close_path();
    };

    if side {
        ink.leg((2.0, -8.0 + by), m.stride * 8.0, m.lift[1], SKIN_D, true);
        ink.arm((2.0, -21.0 + by), ar, 8.5, COAT_D, SKIN_D);
        ink.leg((-1.5, -8.0 + by), -m.stride * 8.0, m.lift[0], SKIN, true);
    } else {
        ink.leg((-5.0, -8.0 + by), -1.2, m.lift[0], SKIN, false);
        ink.leg((5.0, -8.0 + by), 1.2, m.lift[1], SKIN, false);
    }
    ink.shaded(&coat, COAT, COAT_D);
    match f {
        Facing::Front => {
            ink.curve((1.0, -24.5 + by), (1.6, -15.0 + by), (1.2, -5.2 + by), 1.5, SEAM);
            for y in [-18.0, -12.5] {
                circle(ink.c, -2.4, y + by, 1.2);
                ink.c.set_fill_style_str(INK);
                ink.c.fill();
            }
        }
        Facing::Side => {
            ink.curve((-6.6, -23.5 + by), (-9.0, -15.0 + by), (-9.6, -5.6 + by), 1.5, SEAM);
            circle(ink.c, -6.0, -16.5 + by, 1.2);
            ink.c.set_fill_style_str(INK);
            ink.c.fill();
        }
        Facing::Back => ink.curve((0.0, -21.0 + by), (0.4, -13.0 + by), (0.0, -5.0 + by), 1.3, SEAM),
    }
    if side {
        ink.arm((-1.5, -21.0 + by), al, 8.5, COAT, SKIN);
    } else {
        ink.arm((-8.0, -21.0 + by), al, 8.5, COAT, SKIN);
        ink.arm((8.0, -21.0 + by), ar, 8.5, COAT, SKIN);
    }

    match f {
        Facing::Front => {
            ink.oval(0.0, hy + 10.0, 11.5, 4.5, COAT, COAT_D);
            ink.oval(0.0, hy, 15.5, 11.0, SKIN, SKIN_D);
            ink.flat(0.0, hy + 5.6, 10.5, 4.2, 0.0, JAW);
            for ex in [-7.8, 7.8] {
                ink.oval(ex, hy - 8.0, 6.6, 6.2, SKIN, SKIN_D);
                ink.flat(ex, hy - 8.4, 4.6, 4.6, 0.0, "#ffffff");
                ink.eye(ex, hy - 8.4, 3.0, eyes);
            }
            for nx in [-2.2, 2.2] {
                ink.flat(nx, hy - 1.0, 0.8, 0.7, 0.0, INK);
            }
            frog_mouth(ink, (-7.5, hy + 2.5), (0.0, hy + 7.5), (7.5, hy + 2.5), eyes);
            ink.flat(-11.0, hy + 3.2, 3.0, 1.7, 0.0, FROG_BLUSH);
            ink.flat(11.0, hy + 3.2, 3.0, 1.7, 0.0, FROG_BLUSH);
        }
        Facing::Side => {
            ink.oval(3.5, hy + 9.5, 9.0, 4.2, COAT, COAT_D);
            ink.oval(3.0, hy - 9.0, 5.6, 5.4, SKIN_D, SKIN_D);
            ink.oval(-1.5, hy, 14.5, 10.8, SKIN, SKIN_D);
            ink.flat(-4.5, hy + 5.6, 9.5, 4.0, 0.0, JAW);
            ink.oval(-5.5, hy - 8.2, 6.4, 6.0, SKIN, SKIN_D);
            ink.flat(-6.0, hy - 8.5, 4.4, 4.4, 0.0, "#ffffff");
            ink.eye(-7.0, hy - 8.5, 2.9, eyes);
            ink.flat(-14.0, hy - 2.0, 0.8, 0.7, 0.0, INK);
            frog_mouth(ink, (-15.3, hy + 2.2), (-9.0, hy + 6.5), (-2.5, hy + 4.5), eyes);
            ink.flat(-4.0, hy + 3.4, 2.8, 1.7, 0.0, FROG_BLUSH);
        }
        Facing::Back => {
            let hood = move |c: &Ctx| {
                c.begin_path();
                c.move_to(-9.0, hy + 7.0);
                c.quadratic_curve_to(0.0, hy + 3.0, 9.0, hy + 7.0);
                c.quadratic_curve_to(8.0, hy + 19.0, 0.0, hy + 20.0);
                c.quadratic_curve_to(-8.0, hy + 19.0, -9.0, hy + 7.0);
                c.close_path();
            };
            ink.shaded(&hood, COAT, COAT_D);
            ink.curve((-5.5, hy + 9.0), (0.0, hy + 7.0), (5.5, hy + 9.0), 1.3, SEAM);
            ink.oval(0.0, hy, 15.5, 11.0, SKIN, SKIN_D);
            for (x, y, r) in [(-4.0, hy + 1.5, 2.2), (5.0, hy - 2.0, 1.8), (1.0, hy + 5.5, 1.5)] {
                ink.flat(x, y, r, r * 0.75, 0.0, SKIN_D);
            }
            for ex in [-7.8, 7.8] {
                ink.oval(ex, hy - 8.0, 6.6, 6.2, SKIN, SKIN_D);
            }
        }
    }
    hy
}

/// A wide frog mouth along a curve from `a` through `ctrl` to `b`.
fn frog_mouth(ink: &Ink, a: (f64, f64), ctrl: (f64, f64), b: (f64, f64), eyes: Eyes) {
    let c = ink.c;
    match eyes {
        Eyes::Happy => {
            c.begin_path();
            c.move_to(a.0, a.1);
            c.quadratic_curve_to(ctrl.0, ctrl.1 + 6.0, b.0, b.1);
            c.quadratic_curve_to(ctrl.0, ctrl.1 - 3.0, a.0, a.1);
            c.close_path();
            c.set_fill_style_str(INK);
            c.fill();
            ink.flat(ctrl.0, ctrl.1 + 0.6, 2.8, 1.5, 0.0, TONGUE);
        }
        Eyes::Wide | Eyes::Dizzy => {
            let (x, y) = ((a.0 + b.0) / 2.0, ctrl.1 - 2.0);
            ink.flat(x, y, 2.2, 2.6, 0.0, INK);
        }
        _ => ink.curve(a, ctrl, b, 1.6, INK),
    }
}

// ---------------------------------------------------------------- Lửa

/// Lửa, a fox with a red scarf. Returns the head's centre height.
fn fox(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const FUR: &str = "#ec7726";
    const FUR_D: &str = "#c45514";
    const CREAM: &str = "#fbefdc";
    const DARK: &str = "#4a3426";
    const DARK_D: &str = "#2f2119";
    const SCARF: &str = "#de4b35";
    const SCARF_D: &str = "#ae3127";
    let by = -m.bob;
    let hy = -34.0 + by + m.nod;
    let side = f == Facing::Side;
    let (al, ar) = arm_angles(f, arms, m);
    let flutter = if m.walking { 2.0 + m.wag * 1.5 } else { m.wag * 0.6 };

    let tail = |cx: f64, cy: f64, rot: f64| {
        let shape = move |c: &Ctx| oval(c, cx, cy, 6.3, 12.5, rot);
        ink.shaded(&shape, FUR, FUR_D);
        let c = ink.c;
        c.save();
        shape(c);
        c.clip();
        let d = 12.5 * 0.8;
        ink.flat(cx + rot.sin() * d, cy - rot.cos() * d, 7.0, 5.0, rot, CREAM);
        c.restore();
        shape(c);
        c.set_stroke_style_str(INK);
        c.set_line_width(ink.lw);
        c.stroke();
    };

    match f {
        Facing::Front => tail(12.5, -15.0 + by, 0.55 + m.wag * 0.15),
        Facing::Side => tail(11.5, -13.0 + by, 1.0 + m.wag * 0.25),
        Facing::Back => {}
    }
    if side {
        ink.leg((2.0, -8.0 + by), m.stride * 8.0, m.lift[1], DARK_D, true);
        ink.arm((2.0, -20.0 + by), ar, 8.0, FUR_D, DARK_D);
        ink.leg((-1.5, -8.0 + by), -m.stride * 8.0, m.lift[0], DARK, true);
    } else {
        ink.leg((-4.5, -8.0 + by), -1.0, m.lift[0], DARK, false);
        ink.leg((4.5, -8.0 + by), 1.0, m.lift[1], DARK, false);
    }
    let bx = if side { 0.5 } else { 0.0 };
    ink.oval(bx, -15.0 + by, if side { 9.2 } else { 10.0 }, 9.8, FUR, FUR_D);
    match f {
        Facing::Front => ink.flat(0.0, -13.5 + by, 6.0, 6.8, 0.0, CREAM),
        Facing::Side => ink.flat(-4.3, -13.8 + by, 4.2, 6.6, 0.0, CREAM),
        Facing::Back => {}
    }
    if side {
        ink.arm((-1.5, -20.0 + by), al, 8.0, FUR, DARK);
    } else {
        ink.arm((-8.0, -20.0 + by), al, 8.0, FUR, DARK);
        ink.arm((8.0, -20.0 + by), ar, 8.0, FUR, DARK);
    }
    if f == Facing::Back {
        tail(3.0, -11.0 + by, -0.35 + m.wag * 0.3);
    }

    // the scarf: its loose end first, then the band over it
    let end: [(f64, f64); 4] = match f {
        Facing::Front => [(3.0, -22.5), (8.5, -22.5), (9.5 + flutter, -13.0), (4.5 + flutter * 0.6, -14.0)],
        Facing::Side => [(4.0, -24.0), (8.0, -25.0), (14.0 + flutter * 1.6, -21.0 + m.wag), (12.0 + flutter * 1.6, -17.5 + m.wag)],
        Facing::Back => [(-2.0, -23.0), (2.5, -23.0), (3.0 + flutter, -13.0), (-1.5 + flutter, -13.5)],
    };
    let end = end.map(|(x, y)| (x, y + by));
    ink.shaded(&|c| poly(c, &end), SCARF, SCARF_D);
    let (sw, sx0) = if side { (17.0, -8.5) } else { (19.0, -9.5) };
    ink.shaded(&|c| rrect(c, sx0, -26.5 + by, sw, 6.0, 3.0), SCARF, SCARF_D);

    // ears, behind the head
    let twitch = m.wag * 0.7;
    match f {
        Facing::Side => {
            ink.ear((6.0, hy - 9.0), (10.5 + twitch, hy - 21.0), (12.5, hy - 5.0), (FUR_D, FUR_D), None, Some(DARK));
            ink.ear((-1.0, hy - 9.5), (4.0 + twitch, hy - 22.5), (9.0, hy - 7.0), (FUR, FUR_D), Some(CREAM), Some(DARK));
        }
        _ => {
            let inner = (f == Facing::Front).then_some(CREAM);
            ink.ear((-14.0, hy - 3.0), (-11.5 - twitch * 0.5, hy - 21.0), (-3.5, hy - 11.0), (FUR, FUR_D), inner, Some(DARK));
            ink.ear((3.5, hy - 11.0), (11.5 + twitch * 0.5, hy - 21.0), (14.0, hy - 3.0), (FUR, FUR_D), inner, Some(DARK));
        }
    }

    // the head, with white cheeks and muzzle clipped to it
    let head = move |c: &Ctx| {
        c.begin_path();
        if side {
            c.move_to(2.0, hy - 12.0);
            c.quadratic_curve_to(-8.0, hy - 12.0, -9.5, hy - 3.5);
            c.quadratic_curve_to(-13.0, hy - 0.5, -18.0, hy + 3.0);
            c.quadratic_curve_to(-19.5, hy + 6.5, -14.0, hy + 7.2);
            c.quadratic_curve_to(-7.0, hy + 11.0, 2.0, hy + 10.0);
            c.line_to(11.5, hy + 8.0);
            c.quadratic_curve_to(13.5, hy - 1.0, 10.0, hy - 7.0);
            c.quadratic_curve_to(7.0, hy - 12.0, 2.0, hy - 12.0);
        } else {
            c.move_to(0.0, hy - 12.5);
            c.quadratic_curve_to(-12.0, hy - 12.0, -14.0, hy - 2.0);
            c.line_to(-17.0, hy + 5.0);
            c.quadratic_curve_to(-10.0, hy + 11.0, 0.0, hy + 11.0);
            c.quadratic_curve_to(10.0, hy + 11.0, 17.0, hy + 5.0);
            c.line_to(14.0, hy - 2.0);
            c.quadratic_curve_to(12.0, hy - 12.0, 0.0, hy - 12.5);
        }
        c.close_path();
    };
    ink.shaded(&head, FUR, FUR_D);
    if f == Facing::Back {
        return hy;
    }
    let c = ink.c;
    c.save();
    head(c);
    c.clip();
    c.begin_path();
    if side {
        c.move_to(-20.0, hy + 3.6);
        c.quadratic_curve_to(-10.0, hy + 1.0, -3.0, hy + 3.5);
        c.quadratic_curve_to(4.0, hy + 6.0, 12.0, hy + 8.0);
        c.line_to(12.0, hy + 14.0);
        c.line_to(-20.0, hy + 14.0);
    } else {
        c.move_to(-17.5, hy + 3.5);
        c.quadratic_curve_to(-8.0, hy - 1.5, 0.0, hy + 2.0);
        c.quadratic_curve_to(8.0, hy - 1.5, 17.5, hy + 3.5);
        c.line_to(17.5, hy + 14.0);
        c.line_to(-17.5, hy + 14.0);
    }
    c.close_path();
    c.set_fill_style_str(CREAM);
    c.fill();
    c.restore();
    head(c);
    c.set_stroke_style_str(INK);
    c.set_line_width(ink.lw);
    c.stroke();

    if side {
        ink.eye(-5.5, hy - 2.6, 3.0, eyes);
        ink.flat(-18.0, hy + 3.4, 2.1, 1.8, 0.0, INK);
        match eyes {
            Eyes::Happy => {
                c.begin_path();
                c.move_to(-16.5, hy + 6.2);
                c.quadratic_curve_to(-12.0, hy + 12.5, -8.0, hy + 6.8);
                c.close_path();
                c.set_fill_style_str(INK);
                c.fill();
            }
            Eyes::Wide | Eyes::Dizzy => ink.flat(-13.5, hy + 7.4, 1.6, 1.9, 0.0, INK),
            _ => ink.curve((-16.0, hy + 6.6), (-13.0, hy + 7.8), (-10.5, hy + 6.9), 1.3, INK),
        }
        ink.flat(-4.0, hy + 4.2, 3.0, 1.8, 0.0, BLUSH);
    } else {
        ink.eye(-5.6, hy - 2.2, 3.1, eyes);
        ink.eye(5.6, hy - 2.2, 3.1, eyes);
        poly(c, &[(-2.3, hy + 2.0), (2.3, hy + 2.0), (0.0, hy + 4.5)]);
        inked(c, INK, ink.lw * 0.5);
        match eyes {
            Eyes::Happy => {
                c.begin_path();
                c.move_to(-3.6, hy + 5.4);
                c.quadratic_curve_to(0.0, hy + 11.5, 3.6, hy + 5.4);
                c.close_path();
                c.set_fill_style_str(INK);
                c.fill();
                ink.flat(0.0, hy + 7.6, 1.8, 1.1, 0.0, TONGUE);
            }
            Eyes::Wide | Eyes::Dizzy => ink.flat(0.0, hy + 7.0, 1.7, 2.0, 0.0, INK),
            _ => {
                ink.curve((-2.8, hy + 5.4), (-1.4, hy + 7.2), (0.0, hy + 5.6), 1.3, INK);
                ink.curve((0.0, hy + 5.6), (1.4, hy + 7.2), (2.8, hy + 5.4), 1.3, INK);
            }
        }
        ink.flat(-10.0, hy + 3.8, 3.0, 1.8, 0.0, BLUSH);
        ink.flat(10.0, hy + 3.8, 3.0, 1.8, 0.0, BLUSH);
    }
    hy
}

/// Adds a circle to the current path without joining it to the last one.
fn add_circle(c: &Ctx, x: f64, y: f64, r: f64) {
    c.move_to(x + r, y);
    let _ = c.arc(x, y, r, 0.0, TAU);
}

// ---------------------------------------------------------------- Bông

/// Bông, a penguin with headphones. Returns the head's centre height.
fn penguin(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const NAVY: &str = "#3a4670";
    const NAVY_D: &str = "#252e56";
    const WHITE: &str = "#fbf7f0";
    const BEAK: &str = "#f08a2a";
    const BEAK_D: &str = "#c8631a";
    const PHONES: &str = "#3fb5ae";
    const PHONES_D: &str = "#288c86";
    let by = -m.bob;
    let hy = -31.0 + by + m.nod;
    let t = Torso {
        leg: BEAK,
        leg_far: BEAK_D,
        hip: -4.0,
        body: NAVY,
        body_d: NAVY_D,
        size: (10.5, 10.5),
        body_y: -14.0,
        sleeve: NAVY,
        sleeve_far: NAVY_D,
        hand: None,
        shoulder: (9.0, -20.0),
        arm_len: 9.0,
        boxy: false,
    };
    torso(ink, f, m, arms, &t, by, &|f, _| match f {
        Facing::Front => ink.flat(0.0, -12.5 + by, 7.2, 8.2, 0.0, WHITE),
        Facing::Side => ink.flat(-4.6, -12.8 + by, 4.8, 7.8, 0.0, WHITE),
        Facing::Back => ink.shaded(&|c| poly(c, &[(-3.2, -6.0 + by), (3.2, -6.0 + by), (0.0, -1.8 + by)]), NAVY, NAVY_D),
    });
    let side = f == Facing::Side;
    let head = move |c: &Ctx| oval(c, if side { 1.0 } else { 0.0 }, hy, if side { 13.2 } else { 14.0 }, 12.5, 0.0);
    ink.shaded(&head, NAVY, NAVY_D);
    let beak = |upper: [(f64, f64); 3], lower: [(f64, f64); 3], gap: (f64, f64)| {
        if matches!(eyes, Eyes::Happy | Eyes::Wide) {
            ink.flat(gap.0, gap.1, 2.6, 1.8, 0.0, INK);
            ink.shaded(&|c| poly(c, &lower), BEAK, BEAK_D);
        }
        ink.shaded(&|c| poly(c, &upper), BEAK, BEAK_D);
    };
    let band = |c: &Ctx| {
        c.begin_path();
        let _ = c.arc(0.0, hy, 16.0, PI + 0.3, TAU - 0.3);
    };
    match f {
        Facing::Front => {
            ink.inside(
                &head,
                &|c| {
                    c.begin_path();
                    add_circle(c, -4.5, hy + 1.5, 6.8);
                    add_circle(c, 4.5, hy + 1.5, 6.8);
                    c.move_to(9.5, hy + 6.5);
                    let _ = c.ellipse(0.0, hy + 6.5, 9.5, 5.5, 0.0, 0.0, TAU);
                },
                WHITE,
            );
            ink.eye(-4.6, hy + 0.3, 2.9, eyes);
            ink.eye(4.6, hy + 0.3, 2.9, eyes);
            beak([(-3.6, hy + 4.0), (3.6, hy + 4.0), (0.0, hy + 8.0)], [(-2.6, hy + 7.6), (2.6, hy + 7.6), (0.0, hy + 10.2)], (0.0, hy + 7.4));
            ink.flat(-9.5, hy + 4.2, 2.8, 1.7, 0.0, BLUSH);
            ink.flat(9.5, hy + 4.2, 2.8, 1.7, 0.0, BLUSH);
        }
        Facing::Side => {
            ink.inside(
                &head,
                &|c| {
                    c.begin_path();
                    add_circle(c, -5.0, hy + 1.8, 7.2);
                    c.move_to(1.0, hy + 6.5);
                    let _ = c.ellipse(-6.0, hy + 6.5, 7.0, 5.0, 0.0, 0.0, TAU);
                },
                WHITE,
            );
            ink.eye(-6.4, hy + 0.2, 2.8, eyes);
            beak([(-10.5, hy + 2.4), (-18.5, hy + 5.0), (-10.5, hy + 6.8)], [(-11.0, hy + 6.6), (-16.5, hy + 8.4), (-11.0, hy + 9.4)], (-12.5, hy + 7.2));
            ink.flat(-3.5, hy + 5.0, 2.6, 1.6, 0.0, BLUSH);
        }
        Facing::Back => {}
    }
    if side {
        ink.rope((2.5, hy - 4.5), (3.6, hy - 11.0), (1.2, hy - 14.8), 2.6, PHONES);
        ink.shaded(&|c| rrect(c, -1.0, hy - 5.5, 7.0, 11.0, 3.2), PHONES, PHONES_D);
        ink.flat(2.5, hy, 1.6, 2.6, 0.0, PHONES_D);
    } else {
        band(ink.c);
        ink.c.set_stroke_style_str(INK);
        ink.c.set_line_width(2.6 + 2.0 * ink.lw);
        ink.c.stroke();
        ink.c.set_stroke_style_str(PHONES);
        ink.c.set_line_width(2.6);
        ink.c.stroke();
        for x in [-19.0, 13.0] {
            ink.shaded(&|c| rrect(c, x, hy - 5.0, 6.0, 10.5, 2.8), PHONES, PHONES_D);
        }
    }
    hy
}

// ---------------------------------------------------------------- Bíp

/// Bíp, a little robot with a screen for a face. Returns the head's centre
/// height.
fn robot(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const PLATE: &str = "#b8c6da";
    const PLATE_D: &str = "#8e9fb9";
    const SUIT: &str = "#5f8fd6";
    const SUIT_D: &str = "#416db5";
    const JOINT: &str = "#a2b4cc";
    const JOINT_D: &str = "#7a8ca8";
    const SCREEN: &str = "#252a33";
    const CYAN: &str = "#8ff0e8";
    const LIGHT: &str = "#7ccf5a";
    let by = -m.bob;
    let hy = -32.0 + by + m.nod;
    let side = f == Facing::Side;
    let t = Torso {
        leg: JOINT,
        leg_far: JOINT_D,
        hip: -8.0,
        body: SUIT,
        body_d: SUIT_D,
        size: (9.5, 7.5),
        body_y: -14.5,
        sleeve: JOINT,
        sleeve_far: JOINT_D,
        hand: Some((PLATE, PLATE_D)),
        shoulder: (9.5, -19.0),
        arm_len: 8.0,
        boxy: true,
    };
    torso(ink, f, m, arms, &t, by, &|f, _| match f {
        Facing::Front => {
            circle(ink.c, 0.0, -16.5 + by, 2.3);
            inked(ink.c, GOLD, ink.lw * 0.6);
            ink.curve((-4.0, -11.2 + by), (0.0, -11.2 + by), (4.0, -11.2 + by), 1.5, SUIT_D);
        }
        Facing::Side => {
            ink.curve((-3.0, -17.0 + by), (0.0, -17.0 + by), (3.0, -17.0 + by), 1.4, SUIT_D);
            ink.curve((-3.0, -13.5 + by), (0.0, -13.5 + by), (3.0, -13.5 + by), 1.4, SUIT_D);
        }
        Facing::Back => {
            ink.shaded(&|c| rrect(c, -5.0, -19.5 + by, 10.0, 9.0, 2.0), PLATE, PLATE_D);
            ink.flat(2.2, -17.0 + by, 1.2, 1.2, 0.0, LIGHT);
        }
    });
    // antenna on a spring
    let ax = if side { 1.0 } else { 0.0 };
    let wob = m.wag * 1.8;
    ink.curve((ax, hy - 11.0), (ax + wob * 0.2, hy - 15.0), (ax + wob, hy - 19.0), 1.8, INK);
    circle(ink.c, ax + wob, hy - 20.5, 2.8);
    inked(ink.c, "#de4b35", ink.lw);
    // a screen eye: pills when open, lines otherwise, all glowing
    let screen_eye = |x: f64, y: f64, rx: f64| match eyes {
        Eyes::Open => {
            ink.flat(x, y, rx, 2.8, 0.0, CYAN);
            ink.flat(x + 0.5 * ink.sx, y - 1.2, 0.6, 0.6, 0.0, "#ffffff");
        }
        Eyes::Happy => ink.curve((x - 2.4, y + 1.0), (x, y - 2.6), (x + 2.4, y + 1.0), 1.8, CYAN),
        Eyes::Shut => ink.curve((x - 2.4, y), (x, y + 1.0), (x + 2.4, y), 1.8, CYAN),
        Eyes::Dizzy => {
            ink.curve((x - 2.0, y - 2.0), (x, y), (x + 2.0, y + 2.0), 1.6, CYAN);
            ink.curve((x - 2.0, y + 2.0), (x, y), (x + 2.0, y - 2.0), 1.6, CYAN);
        }
        Eyes::Wide => {
            circle(ink.c, x, y, 2.9);
            ink.c.set_stroke_style_str(CYAN);
            ink.c.set_line_width(1.4);
            ink.c.stroke();
            ink.flat(x, y, 1.0, 1.0, 0.0, CYAN);
        }
    };
    let screen_mouth = |x: f64, y: f64, w: f64| match eyes {
        Eyes::Happy => {
            let c = ink.c;
            c.begin_path();
            c.move_to(x - w, y - 0.5);
            c.quadratic_curve_to(x, y + w * 2.0, x + w, y - 0.5);
            c.close_path();
            c.set_fill_style_str(CYAN);
            c.fill();
        }
        Eyes::Wide | Eyes::Dizzy => {
            circle(ink.c, x, y + 0.8, w * 0.5);
            ink.c.set_stroke_style_str(CYAN);
            ink.c.set_line_width(1.3);
            ink.c.stroke();
        }
        _ => ink.curve((x - w, y), (x, y + w * 0.8), (x + w, y), 1.4, CYAN),
    };
    match f {
        Facing::Side => {
            ink.shaded(&|c| rrect(c, -12.5, hy - 12.0, 26.0, 23.0, 8.0), PLATE, PLATE_D);
            circle(ink.c, 3.0, hy + 0.5, 4.6);
            inked(ink.c, JOINT, ink.lw);
            ink.flat(3.0, hy + 0.5, 2.0, 2.0, 0.0, JOINT_D);
            rrect(ink.c, -14.0, hy - 7.5, 8.5, 14.5, 3.5);
            inked(ink.c, SCREEN, ink.lw);
            screen_eye(-10.2, hy - 1.4, 1.3);
            screen_mouth(-10.0, hy + 3.4, 1.6);
        }
        _ => {
            for x in [-15.6, 15.6] {
                circle(ink.c, x, hy, 3.3);
                inked(ink.c, JOINT, ink.lw);
            }
            ink.shaded(&|c| rrect(c, -15.0, hy - 12.0, 30.0, 23.0, 8.0), PLATE, PLATE_D);
            if f == Facing::Front {
                rrect(ink.c, -10.5, hy - 7.5, 21.0, 14.5, 4.5);
                inked(ink.c, SCREEN, ink.lw);
                ink.flat(-7.2, hy - 4.6, 1.6, 0.9, -0.6, "rgba(255,255,255,0.35)");
                screen_eye(-4.6, hy - 1.4, 1.8);
                screen_eye(4.6, hy - 1.4, 1.8);
                screen_mouth(0.0, hy + 3.2, 2.4);
            } else {
                for k in 0..3 {
                    let y = hy - 4.0 + k as f64 * 3.4;
                    ink.curve((-5.5, y), (0.0, y), (5.5, y), 1.6, PLATE_D);
                }
            }
        }
    }
    hy
}

// ---------------------------------------------------------------- Sao

/// Sao, a cat in a star T-shirt with a star clip. Returns the head's
/// centre height.
fn cat(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const FUR: &str = "#b89cf0";
    const FUR_D: &str = "#9273d8";
    const PINK: &str = "#f093ad";
    const SHIRT: &str = "#eef0f6";
    const SHIRT_D: &str = "#c8cde0";
    let by = -m.bob;
    let hy = -32.0 + by + m.nod;
    let side = f == Facing::Side;
    let sway = m.wag * if m.walking { 2.6 } else { 1.6 };
    match f {
        Facing::Front => ink.rope((7.5, -8.0 + by), (20.0, -10.0 + by), (15.0 + sway, -24.0 + by), 3.4, FUR),
        Facing::Side => ink.rope((6.0, -9.0 + by), (18.0, -6.0 + by), (16.5 + sway, -22.0 + by), 3.4, FUR),
        Facing::Back => {}
    }
    let t = Torso {
        leg: FUR,
        leg_far: FUR_D,
        hip: -8.0,
        body: SHIRT,
        body_d: SHIRT_D,
        size: (10.0, 9.5),
        body_y: -14.5,
        sleeve: SHIRT,
        sleeve_far: SHIRT_D,
        hand: Some((FUR, FUR_D)),
        shoulder: (8.5, -20.0),
        arm_len: 8.0,
        boxy: false,
    };
    torso(ink, f, m, arms, &t, by, &|f, _| match f {
        Facing::Front => star(ink.c, 0.0, -14.0 + by, 3.8, 5, GOLD, ink.lw * 0.7),
        Facing::Side => star(ink.c, -4.5, -14.0 + by, 3.0, 5, GOLD, ink.lw * 0.7),
        Facing::Back => {}
    });
    if f == Facing::Back {
        ink.rope((0.0, -7.0 + by), (-10.0, -12.0 + by), (-6.0 + sway, -25.0 + by), 3.4, FUR);
    }
    let twitch = m.wag * 0.6;
    let inner = (f == Facing::Front).then_some(PINK);
    match f {
        Facing::Side => {
            ink.ear((2.5, hy - 10.0), (7.5 + twitch, hy - 19.5), (11.5, hy - 5.5), (FUR_D, FUR_D), None, None);
            ink.ear((-4.5, hy - 9.0), (-1.0 + twitch, hy - 20.0), (6.0, hy - 10.5), (FUR, FUR_D), Some(PINK), None);
        }
        _ => {
            ink.ear((-14.0, hy - 3.0), (-12.0 - twitch * 0.5, hy - 18.5), (-4.0, hy - 11.0), (FUR, FUR_D), inner, None);
            ink.ear((4.0, hy - 11.0), (12.0 + twitch * 0.5, hy - 18.5), (14.0, hy - 3.0), (FUR, FUR_D), inner, None);
        }
    }
    if side {
        ink.oval(-0.5, hy, 13.8, 12.5, FUR, FUR_D);
        ink.eye(-6.2, hy - 1.2, 3.0, eyes);
        ink.flat(-13.6, hy + 1.8, 1.6, 1.2, 0.0, PINK);
        ink.mouth(-11.5, hy + 4.2, 1.6, eyes, false);
        ink.curve((-9.0, hy + 3.0), (-13.0, hy + 2.0), (-17.5, hy + 1.6), 1.0, INK);
        ink.curve((-9.0, hy + 4.6), (-13.0, hy + 5.0), (-17.5, hy + 6.2), 1.0, INK);
        ink.flat(-4.0, hy + 4.2, 2.8, 1.7, 0.0, BLUSH);
        star(ink.c, 3.0, hy - 11.0, 4.4, 5, GOLD, ink.lw);
    } else {
        ink.oval(0.0, hy, 15.0, 12.8, FUR, FUR_D);
        if f == Facing::Front {
            ink.eye(-5.3, hy - 1.0, 3.1, eyes);
            ink.eye(5.3, hy - 1.0, 3.1, eyes);
            poly(ink.c, &[(-1.8, hy + 2.0), (1.8, hy + 2.0), (0.0, hy + 3.7)]);
            ink.c.set_fill_style_str(PINK);
            ink.c.fill();
            ink.mouth(0.0, hy + 4.2, 2.4, eyes, true);
            for s in [-1.0, 1.0] {
                ink.curve((s * 8.0, hy + 2.8), (s * 12.0, hy + 2.0), (s * 16.0, hy + 1.4), 1.0, INK);
                ink.curve((s * 8.0, hy + 4.8), (s * 12.0, hy + 5.2), (s * 16.0, hy + 6.2), 1.0, INK);
            }
            ink.flat(-9.8, hy + 4.4, 2.8, 1.7, 0.0, BLUSH);
            ink.flat(9.8, hy + 4.4, 2.8, 1.7, 0.0, BLUSH);
            star(ink.c, 8.0, hy - 9.5, 4.6, 5, GOLD, ink.lw);
        } else {
            for (x, y, rx, ry) in [(0.0, hy - 7.0, 1.6, 3.4), (-4.6, hy - 6.0, 1.3, 2.7), (4.6, hy - 6.0, 1.3, 2.7)] {
                ink.flat(x, y, rx, ry, 0.0, FUR_D);
            }
            star(ink.c, -8.0, hy - 9.5, 4.6, 5, GOLD, ink.lw);
        }
    }
    hy
}

// ---------------------------------------------------------------- Đào

/// Đào, a mole in overalls and a hard hat with a lamp. Returns the head's
/// centre height.
fn mole(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const FUR: &str = "#8a5636";
    const FUR_D: &str = "#673d22";
    const PAW: &str = "#f0a890";
    const PAW_D: &str = "#d2856e";
    const NOSE: &str = "#ee8592";
    const NOSE_D: &str = "#cc6273";
    const JEANS: &str = "#6c9fe8";
    const JEANS_D: &str = "#4a7bcb";
    const STRAP: &str = "#4a6cae";
    const HAT: &str = "#f6c433";
    const HAT_D: &str = "#d69912";
    const LAMP: &str = "#fff6c8";
    const CHEEK: &str = "#e8958a";
    let by = -m.bob;
    let hy = -31.0 + by + m.nod;
    let side = f == Facing::Side;
    let t = Torso {
        leg: FUR,
        leg_far: FUR_D,
        hip: -8.0,
        body: FUR,
        body_d: FUR_D,
        size: (10.5, 10.0),
        body_y: -14.5,
        sleeve: FUR,
        sleeve_far: FUR_D,
        hand: Some((PAW, PAW_D)),
        shoulder: (9.0, -20.0),
        arm_len: 8.0,
        boxy: false,
    };
    torso(ink, f, m, arms, &t, by, &|f, body| {
        // overalls: legs of the jeans up to the waist, then bib and straps
        ink.inside(body, &|c| c.rect(-14.0, -15.5 + by, 28.0, 12.0), JEANS);
        match f {
            Facing::Front => {
                ink.curve((-7.0, -22.5 + by), (-5.5, -20.5 + by), (-4.0, -18.5 + by), 1.8, STRAP);
                ink.curve((7.0, -22.5 + by), (5.5, -20.5 + by), (4.0, -18.5 + by), 1.8, STRAP);
                rrect(ink.c, -5.0, -19.5 + by, 10.0, 6.0, 1.6);
                inked(ink.c, JEANS, ink.lw * 0.7);
                ink.flat(-3.6, -18.2 + by, 1.0, 1.0, 0.0, GOLD);
                ink.flat(3.6, -18.2 + by, 1.0, 1.0, 0.0, GOLD);
                ink.curve((-2.5, -15.8 + by), (0.0, -15.2 + by), (2.5, -15.8 + by), 1.1, JEANS_D);
            }
            Facing::Side => {
                ink.curve((-0.5, -23.5 + by), (-3.0, -21.0 + by), (-5.0, -18.5 + by), 1.8, STRAP);
                rrect(ink.c, -8.0, -19.5 + by, 5.5, 6.0, 1.6);
                inked(ink.c, JEANS, ink.lw * 0.7);
            }
            Facing::Back => {
                ink.curve((-6.5, -23.0 + by), (-1.0, -19.0 + by), (4.5, -15.5 + by), 1.8, STRAP);
                ink.curve((6.5, -23.0 + by), (1.0, -19.0 + by), (-4.5, -15.5 + by), 1.8, STRAP);
            }
        }
    });
    let hat = |cx: f64, brim: (f64, f64), lamp: Option<(f64, f64)>| {
        let dome = move |c: &Ctx| {
            c.begin_path();
            c.move_to(cx - 13.5, hy - 3.0);
            let _ = c.arc(cx, hy - 3.0, 13.5, PI, TAU);
            c.close_path();
        };
        ink.shaded(&dome, HAT, HAT_D);
        if lamp.is_none() {
            ink.curve((cx, hy - 16.0), (cx + 0.5, hy - 10.0), (cx, hy - 4.5), 1.6, HAT_D);
        }
        ink.shaded(&|c| rrect(c, brim.0, hy - 5.0, brim.1, 4.5, 2.25), HAT, HAT_D);
        if let Some((lx, ly)) = lamp {
            ink.flat(lx, ly, 5.0, 5.0, 0.0, "rgba(255,240,170,0.55)");
            circle(ink.c, lx, ly, 3.3);
            inked(ink.c, LAMP, ink.lw);
        }
    };
    if side {
        ink.oval(-0.5, hy + 1.0, 14.0, 12.5, FUR, FUR_D);
        ink.oval(-11.5, hy + 4.2, 6.5, 4.4, FUR, FUR_D);
        ink.oval(-17.2, hy + 3.6, 2.8, 2.3, NOSE, NOSE_D);
        ink.eye(-5.8, hy - 0.4, 2.1, eyes);
        ink.mouth(-12.0, hy + 8.2, 1.6, eyes, false);
        ink.flat(-3.5, hy + 5.0, 2.6, 1.6, 0.0, CHEEK);
        hat(-0.5, (-18.5, 32.0), Some((-10.5, hy - 8.5)));
    } else {
        ink.oval(0.0, hy + 1.0, 15.0, 12.5, FUR, FUR_D);
        if f == Facing::Front {
            ink.eye(-5.3, hy + 1.0, 2.1, eyes);
            ink.eye(5.3, hy + 1.0, 2.1, eyes);
            ink.oval(0.0, hy + 4.6, 4.6, 3.2, NOSE, NOSE_D);
            ink.flat(-1.4, hy + 3.6, 1.2, 0.8, 0.0, "#ffffff");
            ink.mouth(0.0, hy + 8.6, 1.8, eyes, false);
            ink.flat(-9.6, hy + 4.6, 2.8, 1.7, 0.0, CHEEK);
            ink.flat(9.6, hy + 4.6, 2.8, 1.7, 0.0, CHEEK);
            hat(0.0, (-17.0, 34.0), Some((0.0, hy - 10.0)));
        } else {
            hat(0.0, (-17.0, 34.0), None);
        }
    }
    hy
}

// ---------------------------------------------------------------- Mochi

/// Mochi, a bunny in a hoodie. Returns the head's centre height.
fn bunny(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const FUR: &str = "#f8f1f4";
    const FUR_D: &str = "#dbcbd5";
    const PINK: &str = "#f093ad";
    const HOOD: &str = "#7fd0aa";
    const HOOD_D: &str = "#53ad85";
    const POCKET: &str = "#68c299";
    let by = -m.bob;
    let hy = -31.0 + by + m.nod;
    let side = f == Facing::Side;
    let t = Torso {
        leg: FUR,
        leg_far: FUR_D,
        hip: -8.0,
        body: HOOD,
        body_d: HOOD_D,
        size: (10.5, 10.0),
        body_y: -14.5,
        sleeve: HOOD,
        sleeve_far: HOOD_D,
        hand: Some((FUR, FUR_D)),
        shoulder: (8.5, -20.0),
        arm_len: 8.0,
        boxy: false,
    };
    torso(ink, f, m, arms, &t, by, &|f, _| match f {
        Facing::Front => {
            rrect(ink.c, -5.5, -13.0 + by, 11.0, 5.5, 2.2);
            inked(ink.c, POCKET, ink.lw * 0.6);
            ink.curve((-2.5, -21.5 + by), (-2.9, -19.0 + by), (-3.0, -16.0 + by), 1.1, INK);
            ink.curve((2.5, -21.5 + by), (2.9, -19.0 + by), (3.0, -16.0 + by), 1.1, INK);
        }
        Facing::Side => {
            rrect(ink.c, -9.0, -13.0 + by, 6.0, 5.5, 2.2);
            inked(ink.c, POCKET, ink.lw * 0.6);
        }
        Facing::Back => {}
    });
    match f {
        Facing::Side => ink.oval(9.0, -10.5 + by, 4.2, 4.0, FUR, FUR_D),
        Facing::Back => {
            let hood = move |c: &Ctx| {
                c.begin_path();
                c.move_to(-9.0, hy + 8.0);
                c.quadratic_curve_to(0.0, hy + 4.0, 9.0, hy + 8.0);
                c.quadratic_curve_to(8.0, hy + 19.0, 0.0, hy + 20.0);
                c.quadratic_curve_to(-8.0, hy + 19.0, -9.0, hy + 8.0);
                c.close_path();
            };
            ink.shaded(&hood, HOOD, HOOD_D);
            ink.curve((-5.5, hy + 10.0), (0.0, hy + 8.0), (5.5, hy + 10.0), 1.3, HOOD_D);
            ink.oval(0.0, -8.5 + by, 4.3, 4.0, FUR, FUR_D);
        }
        Facing::Front => {}
    }
    match f {
        Facing::Front => ink.oval(0.0, hy + 10.5, 9.5, 3.5, HOOD, HOOD_D),
        Facing::Side => ink.oval(3.0, hy + 10.0, 8.0, 3.4, HOOD, HOOD_D),
        Facing::Back => {}
    }
    // long ears that trail the motion
    let wig = m.wag * 0.08;
    let ear = |x: f64, y: f64, rot: f64, fill: &str, shade: &str, inner: bool| {
        ink.shaded(&|c| oval(c, x, y, 4.4, 11.0, rot), fill, shade);
        if inner {
            ink.flat(x + rot.sin() * 0.8, y + 1.0, 2.0, 7.4, rot, PINK);
        }
    };
    match f {
        Facing::Side => {
            ear(4.0, hy - 17.5, 0.38 + wig * 1.3, FUR_D, FUR_D, false);
            ear(-0.5, hy - 18.5, 0.26 + wig * 1.5, FUR, FUR_D, true);
        }
        _ => {
            let inner = f == Facing::Front;
            ear(-6.0, hy - 18.5, -0.18 - wig, FUR, FUR_D, inner);
            ear(6.0, hy - 18.5, 0.18 + wig, FUR, FUR_D, inner);
        }
    }
    if side {
        ink.oval(-0.5, hy, 13.5, 12.3, FUR, FUR_D);
        ink.eye(-6.0, hy - 1.0, 3.0, eyes);
        ink.flat(-13.6, hy + 2.0, 1.5, 1.2, 0.0, PINK);
        ink.mouth(-11.5, hy + 4.4, 1.6, eyes, false);
        ink.flat(-3.8, hy + 4.0, 2.8, 1.7, 0.0, BLUSH);
    } else {
        ink.oval(0.0, hy, 14.5, 12.5, FUR, FUR_D);
        if f == Facing::Front {
            ink.eye(-5.0, hy - 0.5, 3.1, eyes);
            ink.eye(5.0, hy - 0.5, 3.1, eyes);
            ink.flat(0.0, hy + 3.0, 1.9, 1.4, 0.0, PINK);
            ink.mouth(0.0, hy + 4.6, 2.0, eyes, true);
            ink.flat(-9.5, hy + 3.8, 2.8, 1.7, 0.0, BLUSH);
            ink.flat(9.5, hy + 3.8, 2.8, 1.7, 0.0, BLUSH);
        }
    }
    hy
}

// ---------------------------------------------------------------- Cam

/// Cam, a calm capybara with an orange balanced on its head. Returns the
/// head's centre height.
fn capybara(ink: &Ink, f: Facing, m: &Motion, arms: Arms, eyes: Eyes) -> f64 {
    const FUR: &str = "#bf8a4c";
    const FUR_D: &str = "#976431";
    const BELLY: &str = "#dcae72";
    const SNOUT: &str = "#9c6b37";
    const SNOUT_D: &str = "#84582b";
    const EAR: &str = "#8f5f2e";
    const PAW: &str = "#7a5434";
    const PAW_D: &str = "#5a3c24";
    const ORANGE: &str = "#f08a3a";
    const ORANGE_D: &str = "#cc6517";
    const LEAF: &str = "#5fae3c";
    const LEAF_D: &str = "#437f29";
    const CHEEK: &str = "#e9958a";
    let by = -m.bob;
    let hy = -31.0 + by + m.nod;
    let side = f == Facing::Side;
    let t = Torso {
        leg: FUR,
        leg_far: FUR_D,
        hip: -8.0,
        body: FUR,
        body_d: FUR_D,
        size: (11.5, 10.5),
        body_y: -14.5,
        sleeve: FUR,
        sleeve_far: FUR_D,
        hand: Some((PAW, PAW_D)),
        shoulder: (9.5, -20.0),
        arm_len: 7.5,
        boxy: false,
    };
    torso(ink, f, m, arms, &t, by, &|f, _| match f {
        Facing::Front => ink.flat(0.0, -13.0 + by, 7.0, 7.0, 0.0, BELLY),
        Facing::Side => ink.flat(-4.8, -13.5 + by, 4.5, 6.5, 0.0, BELLY),
        Facing::Back => {}
    });
    // sleepy eyes: a heavy lid unless surprised or happy
    let calm_eye = |x: f64, y: f64| {
        ink.eye(x, y, 2.5, eyes);
        if eyes == Eyes::Open {
            ink.lid(x, y, 2.5, FUR);
        }
    };
    let wob = m.wag * 0.9 + m.nod * 0.6;
    let orange = |x: f64| {
        let x = x + wob;
        ink.oval(x, hy - 14.0, 5.2, 4.8, ORANGE, ORANGE_D);
        ink.flat(x - 1.6, hy - 15.6, 1.4, 1.0, 0.0, "#ffb36b");
        ink.curve((x + 0.3, hy - 18.6), (x + 0.2, hy - 19.4), (x, hy - 20.2), 1.4, INK);
        ink.shaded(&|c| oval(c, x + 3.8, hy - 19.6, 3.4, 1.7, -0.5), LEAF, LEAF_D);
    };
    if side {
        circle(ink.c, 5.5, hy - 10.0, 3.0);
        inked(ink.c, EAR, ink.lw);
        let head = move |c: &Ctx| rrect(c, -18.0, hy - 10.0, 31.0, 21.0, 9.5);
        ink.shaded(&head, FUR, FUR_D);
        ink.inside(&head, &|c| c.rect(-19.0, hy - 11.0, 9.5, 23.0), SNOUT);
        ink.flat(-15.5, hy - 1.5, 1.0, 1.5, 0.0, INK);
        calm_eye(-4.5, hy - 3.5);
        ink.mouth(-14.0, hy + 6.0, 1.6, eyes, false);
        ink.flat(-6.0, hy + 2.5, 2.6, 1.6, 0.0, CHEEK);
        orange(0.0);
    } else {
        for x in [-11.5, 11.5] {
            circle(ink.c, x, hy - 9.5, 3.2);
            inked(ink.c, EAR, ink.lw);
        }
        ink.shaded(&|c| rrect(c, -15.5, hy - 11.0, 31.0, 23.0, 11.0), FUR, FUR_D);
        if f == Facing::Front {
            ink.shaded(&|c| rrect(c, -8.5, hy + 0.5, 17.0, 10.5, 5.2), SNOUT, SNOUT_D);
            ink.flat(-3.0, hy + 4.2, 1.1, 1.6, 0.0, INK);
            ink.flat(3.0, hy + 4.2, 1.1, 1.6, 0.0, INK);
            calm_eye(-7.0, hy - 3.6);
            calm_eye(7.0, hy - 3.6);
            ink.mouth(0.0, hy + 7.6, 1.6, eyes, false);
            ink.flat(-11.5, hy + 1.8, 2.6, 1.6, 0.0, CHEEK);
            ink.flat(11.5, hy + 1.8, 2.6, 1.6, 0.0, CHEEK);
        }
        orange(3.0);
    }
    hy
}

/// The ghost a dead hero flies about as, over its feet at (x, y): its own
/// picture without legs, see-through, inside a pale sheet with a waving hem.
/// `alpha` is how solid it is, 1 as a living hero.
pub fn draw_ghost(ctx: &CanvasRenderingContext2d, hero: usize, x: f64, y: f64, pose: &Pose, alpha: f64) {
    if alpha <= 0.0 {
        return;
    }
    let (t, own) = (pose.time, hero as f64 * 1.7);
    let float = 10.0 + (t / 420.0 + own).sin() * 3.0;
    // the sheet: from over the head down to the hem, which drags behind a
    // ghost flying sideways
    let (half, head, hem) = (19.0, y - float - 38.0, y - float + 3.0);
    let drag = match pose.walk {
        Some(_) if pose.side => if pose.flip { -7.0 } else { 7.0 },
        _ => 0.0,
    };
    ctx.save();
    ctx.begin_path();
    let _ = ctx.arc(x, head, half, PI, TAU);
    ctx.quadratic_curve_to(x + half + 1.0, hem - 14.0, x + half + drag, hem);
    let folds = 4;
    let wide = half * 2.0 / folds as f64;
    for k in 0..folds {
        let from = x + half + drag - k as f64 * wide;
        let wave = (t / 170.0 + own + k as f64 * 1.9).sin() * 2.5;
        ctx.quadratic_curve_to(from - wide / 2.0, hem + 9.0 + wave, from - wide, hem);
    }
    ctx.quadratic_curve_to(x - half - 1.0, hem - 14.0, x - half, head);
    ctx.close_path();
    ctx.set_global_alpha(alpha);
    let g = ctx.create_linear_gradient(x, head - half, x, hem + 9.0);
    let _ = g.add_color_stop(0.0, "#ffffff");
    let _ = g.add_color_stop(1.0, "#c3d8ff");
    ctx.set_fill_style_canvas_gradient(&g);
    ctx.fill();
    ctx.set_stroke_style_str("#6f8fd0");
    ctx.set_line_width(2.0);
    ctx.stroke();

    // the hero in it, down to where its legs would start
    ctx.begin_path();
    ctx.rect(x - 60.0, hem - 125.0, 120.0, 115.0);
    ctx.clip();
    draw_hero(ctx, hero, x, y, 1.0, &Pose { walk: None, lift: float, ..*pose });
    ctx.restore();
}

/// A hero's head and shoulders filling a `size` square centred on (cx, cy).
pub fn portrait(ctx: &CanvasRenderingContext2d, hero: usize, cx: f64, cy: f64, size: f64) {
    let hero = hero % HERO_COLORS.len();
    if hero == MUN {
        return mun::portrait(ctx, cx, cy, size);
    }
    if let Some((img, a)) = picture(hero, hero_art::FRONT) {
        // a square from just above the head down through the shoulders
        let side = ((a.ay - a.top) * 0.62).min(a.w).min(a.h);
        let sx = (a.ax - side / 2.0).clamp(0.0, a.w - side);
        let sy = (a.top - side * 0.04).max(0.0);
        smooth(ctx, "high");
        let half = size / 2.0;
        let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            &img,
            a.x + sx,
            a.y + sy,
            side,
            side,
            cx - half,
            cy - half,
            size,
            size,
        );
        return;
    }
    let k = size / 36.0;
    let pose = Pose { blink: false, ..Pose::default() };
    draw_hero(ctx, hero, cx, cy + 31.0 * k + size * 0.08, k, &pose);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_hero_walking_side_on_swings_its_legs() {
        let side = Pose { side: true, ..Pose::default() };
        assert_eq!(art_state(&Pose { walk: Some(0.3), ..side }, 0), hero_art::SIDE_BODY, "walking side on");
        assert_eq!(art_state(&side, 0), hero_art::SIDE_STAND, "standing side on");
        let (mut ahead, mut behind) = (0.0f64, 0.0f64);
        for k in 0..112 {
            let p = k as f64 / 112.0;
            let (swing, lift, drop) = leg_swing(p);
            assert_eq!(swing[0], -swing[1], "at {p}: the legs swing in turn");
            ahead = ahead.max(swing[0]);
            behind = behind.min(swing[0]);
            for leg in 0..2 {
                // the foot's height above the ground, in legs: the hip is a leg up, less the drop
                let foot = 1.0 - drop - swing[leg].cos() + lift[leg];
                if lift[leg] == 0.0 {
                    assert!(foot.abs() < 1e-9, "at {p}: the standing foot is {foot} off the ground");
                } else {
                    assert!(foot > 0.0, "at {p}: the swinging foot drags");
                }
            }
            assert!(lift[0] == 0.0 || lift[1] == 0.0, "at {p}: both feet in the air");
        }
        assert!(ahead >= 0.6 && behind <= -0.6, "the legs hardly swing: {behind:.2}..{ahead:.2}");
        // passing: legs straight down, the one swinging forward lifted
        let (swing, lift, _) = leg_swing(0.0);
        assert!(swing[0].abs() < 1e-9 && lift[0] > 0.2, "{swing:?} {lift:?}");
    }

    #[test]
    fn every_hero_can_swing_its_legs() {
        for (h, row) in hero_art::ART.iter().enumerate() {
            let at = |s: usize| (row[s].x as i64, row[s].y as i64);
            let own: BTreeSet<_> =
                [hero_art::FRONT, hero_art::SIDE_STAND, hero_art::SIDE_BODY, hero_art::SIDE_LEGS, hero_art::SIDE_LEGS_FAR].into_iter().map(at).collect();
            assert_eq!(own.len(), 5, "hero {h}: a side picture falls back to another");
            let (stand, body, legs) = (row[hero_art::SIDE_STAND], row[hero_art::SIDE_BODY], row[hero_art::SIDE_LEGS]);
            assert_eq!((body.ax, body.ay), (stand.ax, stand.ay), "hero {h}: the body is not where it stood");
            let hip = (legs.top - stand.top) / (stand.ay - stand.top);
            assert!((0.65..0.95).contains(&hip), "hero {h}: hip {hip:.2} of the way down");
            assert!((legs.ax - stand.ax).abs() < stand.w * 0.2, "hero {h}: hip {:.0} px off the middle", legs.ax - stand.ax);
            assert_eq!(row[hero_art::SIDE_LEGS_FAR].top, legs.top, "hero {h}: the far leg swings from elsewhere");
        }
    }
}
