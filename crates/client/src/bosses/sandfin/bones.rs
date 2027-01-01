//! The bones of the sandfin's model (art-direction/blender/sandfin.py), laid as its body is.
//! It was modelled standing: there every bone lies as `Lie::modelled` has it.

use super::*;
use crate::mesh::{BONES, Bone, Frame, NONE, put};

// which bone is which, as in sandfin.py
const TRUNK: usize = 0;
const TAILS: usize = 4;
const HEAD: usize = 12;
const JAWS: usize = 13;
const CHEEKS: usize = 14;
const FINS: usize = 16;
const SHARDS: usize = 19;
const ARMS: usize = 20;
const STERN: usize = 30;
const CHIPS: usize = 31;

const X: V3 = [1.0, 0.0, 0.0];
const Y: V3 = [0.0, 1.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const TRUNK_AT: [f64; 4] = [-0.55, -0.15, 0.20, 0.55];
const TAIL_Z: f64 = 0.27;
const NECK: V3 = [0.62, 0.0, 0.72];
const HINGE: V3 = [0.02, 0.0, -0.09];

/// What an arm lies by, on the board but for the ways, which are on the axes of the chest.
struct Arm {
    shoulder: V3,
    elbow: V3,
    wrist: V3,
    tip: V3,
    /// Square to both its bones.
    square: V3,
    /// Out of the back of the hand.
    back: V3,
}

/// `v` turned the shortest way that turns `a` to `b`, all one long.
fn swung(v: V3, a: V3, b: V3) -> V3 {
    let (axis, c) = (cross(a, b), dot(a, b));
    // right about there is no shortest way: nothing of it comes near that
    add(add(mul(v, c), cross(axis, v)), mul(axis, dot(axis, v) / (1.0 + c).max(1e-3)))
}

/// `v` turned by `a` about `axis`.
fn about(v: V3, axis: V3, a: f64) -> V3 {
    let (n, c) = a.sin_cos();
    add(add(mul(v, c), mul(cross(axis, v), n)), mul(axis, dot(axis, v) * (1.0 - c)))
}

/// How far about `axis` it is from `a` to `b`, both square to it.
fn between(a: V3, b: V3, axis: V3) -> f64 {
    dot(cross(a, b), axis).atan2(dot(a, b))
}

/// A bone along `x`, `long` times as long as it was, with `y` the next of its axes.
fn along(at: V3, x: V3, y: V3, long: f64) -> Frame {
    Frame { at, axes: [mul(x, long), y, cross(x, y)] }
}

/// How far skin gives way to a turn of `a` (-π..π) about a bone: wholly, but the nearer that
/// comes to right about the less, so that it is the same either way round and never jumps.
fn gives(a: f64, from: f64) -> f64 {
    a * (1.0 - smooth((a.abs() - from) / (PI - from)))
}

/// The five bones of an arm. `stood` is the same arm as it was modelled, None for itself.
fn arm_frames(a: &Arm, stood: Option<&Arm>) -> [Frame; 5] {
    let was = stood.unwrap_or(a);
    let ways = |a: &Arm| (unit(sub(a.elbow, a.shoulder)), unit(sub(a.wrist, a.elbow)), unit(sub(a.tip, a.wrist)));
    let long = |p: V3, q: V3, was: (V3, V3)| len(sub(q, p)) / len(sub(was.1, was.0));
    let ((upper, fore, hand), (upper0, fore0, hand0)) = (ways(a), ways(was));
    // at the shoulder it swings with the arm; the elbow turns it about it, as far as skin goes
    // along, the shoulder half of that
    let hangs = swung(askew(was.square, upper0), upper0, upper);
    let bent = gives(between(hangs, askew(a.square, upper), upper), 1.5);
    // round the elbow it swings on, and at the wrist it has turned half as far as the hand
    let on = |upper: V3, fore: V3, square: V3| askew(swung(square, upper, fore), fore);
    let (above, below) = (about(hangs, upper, bent), on(upper, fore, about(hangs, upper, bent)));
    let back = askew(a.back, hand);
    let turn = |fore: V3, hand: V3, square: V3, back: V3| between(square, askew(swung(askew(back, hand), hand, fore), fore), fore);
    let wrung = gives(wrap(turn(fore, hand, below, a.back) - turn(fore0, hand0, on(upper0, fore0, askew(was.square, upper0)), was.back)), 2.2);
    let (l1, l2, l3) = (long(a.shoulder, a.elbow, (was.shoulder, was.elbow)), long(a.elbow, a.wrist, (was.elbow, was.wrist)), long(a.wrist, a.tip, (was.wrist, was.tip)));
    [
        along(a.shoulder, upper, about(hangs, upper, bent / 2.0), l1),
        along(a.elbow, upper, above, l1),
        along(a.elbow, fore, below, l2),
        along(a.wrist, fore, about(below, fore, wrung / 2.0), l2),
        along(a.tip, hand, back, l3),
    ]
}

/// Cheek fin `side`, on the axes of the head, spread by `flare`.
fn cheek(side: f64, flare: f64) -> Frame {
    let way = [-(0.50 - 0.18 * flare), side * (0.18 + 0.34 * flare), 0.16 + 0.24 * flare];
    let x = unit(way);
    along([0.06, side * 0.37, 0.13], x, askew([0.1, side * 0.15, 1.0], x), 1.0)
}

/// How the sandfin lay when it was modelled.
fn modelled() -> [Frame; BONES] {
    let lies = |at: V3| Frame { at, axes: [X, Y, Z] };
    let mut out = [lies([0.0; 3]); BONES];
    for (k, f) in TRUNK_AT.into_iter().enumerate() {
        out[TRUNK + k] = lies([f, 0.0, 0.55]);
    }
    for k in 0..TAIL {
        out[TAILS + k] = lies([-0.74 - k as f64 * TAIL_LEN / (TAIL - 1) as f64, 0.0, TAIL_Z]);
    }
    out[HEAD] = lies(NECK);
    out[JAWS] = lies(add(NECK, HINGE));
    for k in 0..3 {
        let t = k as f64 / 2.0;
        out[FINS + k] = lies([0.04 - 0.58 * t.powf(1.5), 0.0, 0.94 + 1.26 * t]);
    }
    for (i, side) in SIDES.into_iter().enumerate() {
        let f = cheek(side, 0.0);
        out[CHEEKS + i] = Frame { at: add(NECK, f.at), ..f };
        for (k, f) in arm_frames(&stood(i), None).into_iter().enumerate() {
            out[ARMS + 5 * i + k] = f;
        }
    }
    out[STERN] = out[TAILS + TAIL - 1];
    out
}

/// Arm `i` as it was modelled.
fn stood(i: usize) -> Arm {
    let side = SIDES[i];
    let (shoulder, wrist, tip) = ([0.26, side * 0.56, 0.78], [0.76, side * 1.20, 0.78], [1.02, side * 1.04, 0.0]);
    let way = unit(sub(wrist, shoulder));
    let crook = askew([-0.20, side * 0.78, 0.59], way);
    Arm { shoulder, elbow: joint(shoulder, wrist, ARM.0, ARM.1, crook), wrist, tip, square: cross(way, crook), back: [0.78, side * 0.50, 0.45] }
}

thread_local! {
    static MODELLED: [Frame; BONES] = modelled();
}

impl Sandfin {
    /// Its bones as they lie, round the spot it is over.
    pub(super) fn bones(&self) -> [Bone; BONES] {
        let here = |p: V3| sub(p, self.at);
        // the axes of a part of the body about a place on it, from how it takes its points
        let of = |at: &Axes, [f, s, z]: V3| {
            const D: f64 = 0.05;
            let way = |a: V3, b: V3| mul(sub(a, b), 0.5 / D);
            let axes = [way(at(f + D, s, z), at(f - D, s, z)), way(at(f, s + D, z), at(f, s - D, z)), way(at(f, s, z + D), at(f, s, z - D))];
            Frame { at: at(f, s, z), axes }
        };
        let body = |f: f64, s: f64, z: f64| here(self.place(f, s, z));
        let head = |f: f64, s: f64, z: f64| here(self.on_head(f, s, z));
        let skull = of(&head, [0.0; 3]);
        let on = |f: &Frame, v: V3| (0..3).fold([0.0; 3], |sum, k| add(sum, mul(f.axes[k], v[k])));
        let mut lie = [Frame { at: [0.0; 3], axes: [[0.0; 3]; 3] }; BONES];

        for (k, f) in TRUNK_AT.into_iter().enumerate() {
            lie[TRUNK + k] = of(&body, [f, 0.0, 0.55]);
        }
        let line = self.tail.map(|q| here(q.p));
        // bone after bone swings on from the one before it, and the first is half the trunk's:
        // in a quick turn the tail may point anywhere
        let mut back = unit(mul(lie[TRUNK].axes[0], -1.0));
        let mut across = askew(lie[TRUNK].axes[1], back);
        for k in 0..TAIL {
            let d = unit(sub(line[(k + 1).min(TAIL - 1)], line[k.saturating_sub(1)]));
            let d = if k == 0 { unit(add(back, d)) } else { d };
            (across, back) = (askew(swung(across, back, d), d), d);
            lie[TAILS + k] = Frame { at: line[k], axes: [mul(d, -1.0), across, cross(across, d)] };
        }
        lie[HEAD] = skull;
        let (s, c) = (self.h(JAW).clamp(0.0, 1.15) * 0.62).sin_cos();
        lie[JAWS] = Frame { at: head(HINGE[0], HINGE[1], HINGE[2]), axes: [on(&skull, [c, 0.0, -s]), on(&skull, Y), on(&skull, [s, 0.0, c])] };
        let tall = self.h(FIN_UP);
        for k in 0..3 {
            let t = k as f64 / 2.0;
            let f = of(&body, [0.04 - 0.58 * tall * t.powf(1.5), self.bend.x * t * t, 0.94 + 1.26 * tall * t]);
            let lean = add(mul(f.axes[2], tall), mul(f.axes[1], 2.0 * self.bend.x * t / 1.26));
            // under the sand it is all there is to see, so from the front too it is a fin
            let thick = mix(1.0, 2.1, ((tall - 1.0) / 0.42).clamp(0.0, 1.0));
            lie[FINS + k] = Frame { at: f.at, axes: [mul(f.axes[0], 0.4 + 0.6 * tall), mul(f.axes[1], thick), lean] };
        }
        for (i, side) in SIDES.into_iter().enumerate() {
            let f = cheek(side, self.h(FLARE));
            lie[CHEEKS + i] = Frame { at: head(f.at[0], f.at[1], f.at[2]), axes: f.axes.map(|a| on(&skull, a)) };
            // an arm on the axes of the chest, as it was modelled, and from there on the board
            let to = |v: V3| self.on_chest(v, -1.0);
            let (shoulder, wrist) = self.ends(i);
            let arm = Arm {
                shoulder: to(shoulder),
                elbow: to(self.elbow(i)),
                wrist: to(wrist),
                tip: to(here(self.tips[i].p)),
                square: to(self.square(i)),
                back: [0.78, side * 0.50, 0.45],
            };
            for (k, f) in arm_frames(&arm, Some(&stood(i))).into_iter().enumerate() {
                lie[ARMS + 5 * i + k] = Frame { at: self.on_chest(f.at, 1.0), axes: f.axes.map(|a| self.on_chest(a, 1.0)) };
            }
        }
        // it stands upright, as a shark's does
        let d = unit(sub(line[TAIL - 1], line[TAIL - 3]));
        let (sx, sy) = round(self.rump.x + self.spin, 0.0, 1.0);
        let up = unit(cross(d, [sx, sy, 0.0]));
        let up = if up[2] < 0.0 { mul(up, -1.0) } else { up };
        lie[STERN] = Frame { at: line[TAIL - 1], axes: [mul(d, -1.0), cross(up, mul(d, -1.0)), up] };

        let mut out = MODELLED.with(|was| std::array::from_fn(|k| lie[k].from(&was[k])));
        out[SHARDS..ARMS].fill(NONE);
        out[CHIPS..].fill(NONE);
        if let Some(s) = &self.shard {
            out[SHARDS] = s.bone(here(s.at()));
            for (k, chip) in s.chips(mul(self.at, -1.0)).into_iter().enumerate() {
                out[CHIPS + k] = chip.map_or(NONE, |(at, x, y)| Frame { at, axes: [x, y, cross(x, y)] }.from(&Frame { at: [0.0; 3], axes: [X, Y, Z] }));
            }
        }
        out
    }

    /// Where skin is that lay a hand's breadth off each bone of the tail and the arms.
    #[cfg(test)]
    pub(super) fn skin_points(&self) -> Vec<V3> {
        let bones = self.bones();
        MODELLED.with(|was| (TAILS..HEAD).chain(ARMS..CHIPS).map(|k| put(&bones[k], add(was[k].at, mul(was[k].axes[1], 0.2)))).collect())
    }

    /// Its head as it is on the board.
    pub(super) fn head_bone(&self) -> Bone {
        let mut b = self.bones()[HEAD];
        for (row, by) in b.iter_mut().zip(self.at) {
            row[3] += by;
        }
        b
    }
}

impl Shard {
    /// What takes the end of the tusk from where it was on the head to where it is, its
    /// middle at `here`.
    fn bone(&self, here: V3) -> Bone {
        let turn = self.turn();
        let to = |p: V3| add(here, turn(sub(put(&self.head, p), self.from)));
        let o = to([0.0; 3]);
        let [x, y, z] = [X, Y, Z].map(|e| sub(to(e), o));
        [0, 1, 2].map(|k| [x[k], y[k], z[k], o[k]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bosses::{Act, beat};
    use crate::mesh::tests::model;

    /// How far along the line from `p` to `q` a point is (0..1), and how far off it.
    fn off_line(v: V3, p: V3, q: V3) -> (f64, f64) {
        let d = sub(q, p);
        let t = dot(sub(v, p), d) / dot(d, d);
        (t, len(sub(v, add(p, mul(d, t)))))
    }

    /// Standing as it was modelled its bones move nothing of its arms and its trunk: what
    /// sandfin.py says of it and what its body does are the same.
    #[test]
    fn it_stands_as_it_was_modelled() {
        let m = model("sandfin");
        let d = Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir: Dir::Right, beat: beat(Act::Roam), angry: false, hit: false, look: None };
        let mut b = Sandfin::new(&d);
        (0..120).for_each(|_| b.step(1.0 / 60.0, &d));
        let bones = b.bones();
        let (mut hands, mut trunk) = (0, 0);
        for k in 0..m.len() {
            let was = m.modelled(k);
            // not its tail, which curls, nor its head, which it holds up, nor what is on that
            let hand = was[1].abs() > 0.75 && m.held(k, ARMS..STERN);
            if hand || (-0.5..0.35).contains(&was[0]) && m.held(k, TRUNK..TAILS) {
                let off = len(sub(m.moved(k, &bones), was));
                assert!(off < 0.06, "vertex {k} at {was:.2?} is {off:.2} off");
                if hand { hands += 1 } else { trunk += 1 }
            }
        }
        assert!(hands > 1000 && trunk > 1000, "{hands} of the arms, {trunk} of the trunk");
        // its tail may curl, but its back is up all along it and its left is left
        for (k, bone) in bones.iter().enumerate().take(HEAD).skip(TAILS) {
            let way = |e: V3| dot(sub(put(bone, e), put(bone, [0.0; 3])), e);
            assert!(way(Y) > 0.7 && way(Z) > 0.5, "bone {k} of its tail is rolled over: {:.2} {:.2}", way(Y), way(Z));
        }
    }

    /// Swimming, its big fin stands out of the sand and nothing else of it, the small fins
    /// of its tail least of all.
    #[test]
    fn only_its_big_fin_shows_as_it_swims() {
        let m = model("sandfin");
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let (x, y) = dir.delta();
            let mut d = Drive { at: (6.0, 6.0), v: (x as f64 * 3.0, y as f64 * 3.0), dir, beat: beat(Act::Tunnel(1)), angry: false, hit: false, look: None };
            let mut b = Sandfin::new(&d);
            for t in 0..150 {
                d.at = (d.at.0 + d.v.0 / 60.0, d.at.1 + d.v.1 / 60.0);
                b.step(1.0 / 60.0, &d);
                if t < 60 || t % 6 != 0 {
                    continue;
                }
                let bones = b.bones();
                let up = |k: usize| m.moved(k, &bones)[2];
                let (fin, rest): (Vec<usize>, Vec<usize>) = (0..m.len()).partition(|&k| m.held(k, FINS..SHARDS));
                assert!(fin.into_iter().map(up).fold(f64::MIN, f64::max) > 0.5, "{dir:?}: its fin is under");
                let top = rest.into_iter().max_by(|&i, &j| up(i).total_cmp(&up(j))).unwrap();
                // a part put away lies in one point on the floor
                assert!(up(top) < 0.01, "{dir:?}: {:.2?} stands {:.2} out of the sand", m.modelled(top), up(top));
            }
        }
    }

    /// Whatever it does, its skin stays in one piece: no side of a triangle is drawn out far,
    /// and its claws are where the rules have its hands.
    #[test]
    fn its_skin_holds() {
        let m = model("sandfin");
        let sides: Vec<(usize, usize, f64)> = m.faces(0).step_by(3).flat_map(|[a, b, c]| [(a, b), (b, c)]).map(|(a, b)| (a, b, len(sub(m.modelled(a), m.modelled(b))))).collect();
        // the skin of its arms, slice by slice along each bone: (arm, half, if at the wrist, its vertices)
        let mut slices: Vec<(usize, usize, bool, Vec<usize>)> = Vec::new();
        for (arm, half, from) in (0..2).flat_map(|a| (0..2).flat_map(move |h| (3..9).chain([10]).map(move |f| (a, h, f)))) {
            let st = stood(arm);
            let (p, q) = [(st.shoulder, st.elbow), (st.elbow, st.wrist)][half];
            let of = (0..m.len()).filter(|&k| m.held(k, ARMS + 5 * arm..ARMS + 5 * arm + 5)).filter(|&k| {
                let (t, r) = off_line(m.modelled(k), p, q);
                (from as f64 / 10.0..(from + 1) as f64 / 10.0).contains(&t) && r < 0.3
            });
            // the end of the upper arm is the elbow, which bends: no measure of its thickness
            if half == 1 || from < 10 {
                slices.push((arm, half, from == 10, of.collect()));
            }
        }
        slices.retain(|s| s.3.len() > 20);
        assert!(slices.len() > 20 && slices.iter().filter(|s| s.2).count() == 2, "{} slices of its arms", slices.len());
        let mut wrists = Vec::new();
        let claws: Vec<usize> = (0..m.len()).filter(|&k| m.modelled(k)[2] < 0.03 && m.modelled(k)[0] > 0.5).collect();
        assert!(claws.len() > 20);
        type Move = (fn(u16) -> Act, u16, f64);
        let moves: [Move; 8] = [(|_| Act::Roam, 90, 1.8), (Act::Stomp, 60, 0.0), (Act::Roar, 50, 0.0), (Act::Dig, 50, 0.0), (|_| Act::Tunnel(1), 50, 3.0), (|t| Act::Rise { t, to: (0, 0) }, 40, 0.0), (Act::Storm, 120, 2.0), (Act::Dazed, 90, 0.0)];
        let mut d = Drive { at: (6.0, 6.0), v: (0.0, 0.0), dir: Dir::Down, beat: beat(Act::Roam), angry: false, hit: false, look: None };
        let mut b = Sandfin::new(&d);
        for n in 0..16 {
            let (act, ticks, v) = moves[n % 8];
            d.dir = [Dir::Up, Dir::Left, Dir::Right, Dir::Down][(n * 5 + n / 8) % 4];
            let (x, y) = d.dir.delta();
            d.v = (x as f64 * v, y as f64 * v);
            for t in (0..ticks).rev() {
                (d.beat, d.hit, d.angry) = (beat(act(t)), t == ticks / 2, n > 8);
                d.at = (d.at.0 + d.v.0 / 60.0, d.at.1 + d.v.1 / 60.0);
                b.step(1.0 / 60.0, &d);
                if t % 6 != 0 {
                    continue;
                }
                let bones = b.bones();
                for &(i, j, was) in &sides {
                    let now = len(sub(m.moved(i, &bones), m.moved(j, &bones)));
                    assert!(now < was * 2.5 + 0.16, "{:?}, {:?}: a side of {was:.2} at {:.2?} is {now:.2} long", d.beat, d.dir, m.modelled(i));
                }
                for (arm, half, wrist, of) in &slices {
                    let st = stood(*arm);
                    let (sh, w) = b.ends(*arm);
                    let e = b.elbow(*arm);
                    let (was, now) = ([(st.shoulder, st.elbow), (st.elbow, st.wrist)][*half], [(sh, e), (e, w)][*half]);
                    let thick = |at: &dyn Fn(usize) -> V3, l: (V3, V3)| of.iter().map(|&k| off_line(at(k), l.0, l.1).1).sum::<f64>();
                    let left = thick(&|k| m.moved(k, &bones), now) / thick(&|k| m.modelled(k), was);
                    if *wrist {
                        wrists.push(left);
                    } else {
                        assert!(left > 0.72, "{:?}, {:?}: of an arm's thickness {left:.2} is left", d.beat, d.dir);
                    }
                }
                for &k in &claws {
                    let hand = usize::from(m.modelled(k)[1] > 0.0);
                    let off = len(sub(m.moved(k, &bones), sub(b.tips[hand].p, b.at)));
                    assert!(off < 0.55, "{:?}: a claw is {off:.2} from where its hand is", d.beat);
                }
            }
        }
        // a wrist bends and turns the most: half of its turn is the forearm's, or it is wrung thin
        wrists.sort_by(f64::total_cmp);
        let thin = wrists[wrists.len() / 50];
        assert!(thin > 0.55, "its wrists are wrung down to {thin:.2}");
    }
}
