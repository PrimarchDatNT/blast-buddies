//! What there is to hear: compares each tick's state with the last one, as
//! `render::Fx` does for what there is to see, and names the sounds to play.
//! They are made and played by web/sfx.js.
//!
//! Online the state is a prediction that the server corrects, so something
//! can happen, unhappen and happen again. A flicker is not seen but would be
//! heard: each sound has a key (whose bomb, which cell) under which it does
//! not come twice in a moment, and those that cannot be taken back (someone
//! is out, the round is over) wait until they have stayed true for a while.

use std::mem::discriminant;

use crate::bosses;
use bb_sim::monsters::{Act, FROST_CHARGE, Kind, LEAP_TICKS, Monster, SPRAY_CHARGE, ZAP_CHARGE};
use bb_sim::airdrop::GIFT_WARN;
use bb_sim::raid::RAID_WARN;
use bb_sim::{BOSS_OWNER, Bomb, CELLS, FLAME_CENTER, Item, Layer, Phase, State, TICK_HZ, TILE, Tile, W, center, lidx, maps};

macro_rules! sounds {
    ($($id:ident $name:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Sound { $($id),* }
        /// Their names in web/sfx.js, in the order of `Sound`.
        pub const NAMES: &[&str] = &[$($name),*];
    };
}

sounds! {
    Place "place", Blast "blast", Kick "kick", Throw "throw", Land "land", Whistle "whistle", Crate "crate",
    Item "item", Power "power", Trap "trap", Free "free", Out "out", Shield "shield", Freeze "freeze", Back "back", Blink "blink", Curse "curse",
    Count "count", Go "go", Tick "tick", Win "win", Lose "lose", Draw "draw",
    Siren "siren", Plane "plane",
    Gifts "gifts", Cargo "cargo", Chute "chute", Parcel "parcel",
    Squish "squish", Hit "hit", BossDown "bossdown", Alarm "alarm", Charge "charge", Slam "slam", Rumble "rumble",
    Ice "ice", Leap "leap", Dig "dig", Zap "zap", Spray "spray", Wind "wind", Spin "spin", Roar "roar", Dizzy "dizzy", Crack "crack", Web "web", Tied "tied",
}

impl Sound {
    pub fn name(self) -> &'static str {
        NAMES[self as usize]
    }
}

/// The theme whose tune is played under `theme`: a toy set shares its theme's,
/// the practice ground has the workshop's and the farm the meadow's.
pub fn tune(theme: u8) -> u8 {
    match maps::base(theme) {
        maps::PLAIN => maps::WORKSHOP,
        maps::FARM => maps::MEADOW,
        own => own,
    }
}

/// A sound to play: how loud (1 is as made) and from where, -1 left to 1
/// right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub sound: Sound,
    pub gain: f64,
    pub pan: f64,
}

/// The same sound under the same key is not heard again within this many
/// ticks.
const AGAIN: u32 = 20;
/// Online, how long something the server may take back must have been true.
pub const CONFIRM: u32 = 8;
/// A state further from the last than this is another moment of the game (the
/// tab was asleep): nothing in between is played.
const JUMP: u32 = 30;
/// The countdown of a new round is heard from its first beat if we get here
/// within this many ticks of it.
const LATE: u16 = 30;
/// Seconds left from which the clock ticks.
const LAST_SECONDS: u32 = 10;
/// Ticks before the plane is over the board at which it starts to be heard.
const PLANE_AHEAD: u16 = 30;
/// How loud other players' small doings are.
const OTHERS: f64 = 0.55;

struct Held {
    play: Play,
    /// The player it is about.
    who: usize,
    due: u32,
}

/// Compares states tick by tick.
#[derive(Default)]
pub struct Ears {
    prev: Option<State>,
    /// What was played lately: sound, key, tick.
    heard: Vec<(Sound, u32, u32)>,
    held: Vec<Held>,
    went: bool,
    over: bool,
    out: Vec<Play>,
}

impl Ears {
    /// The sounds of getting to `st`, seen by player `me`. `confirm` is how
    /// many ticks a sound waits if the state may still be corrected.
    pub fn listen(&mut self, st: &State, me: usize, confirm: u32) -> Vec<Play> {
        self.out.clear();
        let old = match self.prev.take() {
            // drawn again, or set back a little by the server: wait for it to
            // get past where we were
            Some(p) if p.players.len() == st.players.len() && st.tick <= p.tick && p.tick - st.tick <= JUMP => {
                self.prev = Some(p);
                return Vec::new();
            }
            Some(p) if p.players.len() == st.players.len() && st.tick > p.tick && st.tick - p.tick <= JUMP => Some(p),
            _ => None,
        };
        match &old {
            Some(old) => self.compare(old, st, me, confirm),
            None => {
                self.heard.clear();
                self.held.clear();
                self.went = !matches!(st.phase, Phase::Countdown(_));
                self.over = matches!(st.phase, Phase::Over { .. });
                if matches!(st.phase, Phase::Countdown(t) if t + LATE > bb_sim::COUNTDOWN_TICKS) {
                    self.say(st, Sound::Count, 3, 1.0, 0.0);
                }
            }
        }
        self.heard.retain(|h| st.tick - h.2 < AGAIN);
        self.prev = Some(st.clone());
        merge(&self.out)
    }

    fn say(&mut self, st: &State, sound: Sound, key: u32, gain: f64, pan: f64) {
        if self.heard.iter().any(|h| h.0 == sound && h.1 == key) {
            return;
        }
        self.heard.push((sound, key, st.tick));
        self.out.push(Play { sound, gain, pan });
    }

    fn hold(&mut self, sound: Sound, who: usize, due: u32, gain: f64, pan: f64) {
        if !self.held.iter().any(|h| h.play.sound == sound && h.who == who) {
            self.held.push(Held { play: Play { sound, gain, pan }, who, due });
        }
    }

    fn compare(&mut self, old: &State, st: &State, me: usize, confirm: u32) {
        self.round(old, st, me, confirm);
        self.board(old, st, me);
        self.bombs(old, st, me);
        self.players(old, st, me, confirm);
        self.monsters(old, st);
        for h in std::mem::take(&mut self.held) {
            if h.due > st.tick {
                self.held.push(h);
                continue;
            }
            let p = st.players.get(h.who);
            let still = match h.play.sound {
                Sound::Trap => p.is_some_and(|p| p.alive && p.trapped > 0),
                Sound::Out => p.is_some_and(|p| !p.alive),
                _ => matches!(st.phase, Phase::Over { .. }) && !std::mem::replace(&mut self.over, true),
            };
            if still {
                self.say(st, h.play.sound, h.who as u32, h.play.gain, h.play.pan);
            }
        }
    }

    fn round(&mut self, old: &State, st: &State, me: usize, confirm: u32) {
        match (old.phase, st.phase) {
            (Phase::Countdown(a), Phase::Countdown(b)) => {
                let n = (b as u32).div_ceil(TICK_HZ);
                if n < (a as u32).div_ceil(TICK_HZ) {
                    self.say(st, Sound::Count, n, 1.0, 0.0);
                }
            }
            (Phase::Countdown(_), _) if !self.went => {
                self.went = true;
                self.say(st, Sound::Go, 0, 1.0, 0.0);
            }
            (_, Phase::Playing) => {
                let left = st.time_left.div_ceil(TICK_HZ);
                if left < old.time_left.div_ceil(TICK_HZ) && (1..=LAST_SECONDS).contains(&left) {
                    self.say(st, Sound::Tick, left, 1.0, 0.0);
                }
            }
            _ => {}
        }
        if let Phase::Over { winner, .. } = st.phase
            && !matches!(old.phase, Phase::Over { .. })
            && !self.over
        {
            let boss = st.mode.rules().co_op();
            let sound = match winner {
                Some(w) if boss || st.players.get(me).is_some_and(|p| p.team == w) => Sound::Win,
                None if !boss => Sound::Draw,
                _ => Sound::Lose,
            };
            // the server may yet say that someone else won
            self.held.retain(|h| !matches!(h.play.sound, Sound::Win | Sound::Lose | Sound::Draw));
            self.hold(sound, me, st.tick + confirm, 1.0, 0.0);
        }
        let coming = |s: &State| s.waves().is_some_and(|w| w.wave_in > 0);
        if !coming(old) && coming(st) {
            self.say(st, Sound::Alarm, 0, 1.0, 0.0);
        }
        if let Some(r) = st.raid {
            if old.raid.is_none() {
                self.say(st, Sound::Siren, 0, 1.0, 0.0);
            }
            let at = RAID_WARN - PLANE_AHEAD;
            if old.raid.is_some_and(|o| o.t < at) && r.t >= at {
                self.say(st, Sound::Plane, 0, 1.0, 0.0);
            }
        }
        if let Some(a) = &st.airdrop {
            // whether tick `t` of its visit has just come
            let was = old.airdrop.as_ref().map(|o| o.t);
            let now = |t: u16| a.t >= t && was.is_some_and(|o| o < t);
            if was.is_none() {
                self.say(st, Sound::Gifts, 0, 1.0, 0.0);
            }
            if now(GIFT_WARN - PLANE_AHEAD) {
                self.say(st, Sound::Cargo, 0, 1.0, 0.0);
            }
            for (k, g) in a.gifts.iter().enumerate() {
                let pan = side(center(g.to.0 as i32));
                if now(g.drops()) {
                    self.say(st, Sound::Chute, k as u32, 1.0, pan);
                }
                if now(g.lands()) {
                    self.say(st, Sound::Parcel, k as u32, 1.0, pan);
                }
            }
        }
    }

    fn board(&mut self, old: &State, st: &State, me: usize) {
        for c in 0..st.tiles.len().min(old.tiles.len()) {
            let layer = Layer::of(c);
            if !heard(st, me, layer) {
                continue;
            }
            let (x, y) = ((c % CELLS) as i32 % W, (c % CELLS) as i32 / W);
            let pan = side(center(x));
            if old.tiles[c] == Tile::Crate && st.tiles[c] == Tile::Floor {
                self.say(st, Sound::Crate, c as u32, 0.8, pan);
            }
            // The middle of a blast, of a bomb or of the plane's: a cell that
            // one lit before may only have been crossed by another.
            let middle = |s: &State| s.flames[c] > 0 && s.flame_shape[c] & FLAME_CENTER != 0;
            if middle(st) && st.flames[c] > old.flames[c] && (!middle(old) || old.bomb_on(layer, x, y).is_some()) {
                self.say(st, Sound::Blast, c as u32, 1.0, pan);
            }
            if let (Some(item), None) = (old.items[c], st.items[c])
                && st.flames[c] == 0
            {
                let near = |i: &usize| {
                    let p = &st.players[*i];
                    p.alive && p.layer == layer && (p.x - center(x)).abs() < TILE && (p.y - center(y)).abs() < TILE
                };
                let far = |i: &usize| (st.players[*i].x - center(x)).abs() + (st.players[*i].y - center(y)).abs();
                if let Some(i) = (0..st.players.len()).filter(near).min_by_key(far) {
                    let rare = matches!(item, Item::RangeMax | Item::Kick | Item::Shield | Item::Glove | Item::Remote | Item::Blink | Item::Plane | Item::Burrow);
                    let gain = if i == me { 1.0 } else { OTHERS * 0.7 };
                    let sound = if item == Item::Skull { Sound::Curse } else if rare { Sound::Power } else { Sound::Item };
                    self.say(st, sound, c as u32, gain, pan);
                }
            }
        }
    }

    fn bombs(&mut self, old: &State, st: &State, me: usize) {
        for b in st.bombs.iter().filter(|b| heard(st, me, b.layer)) {
            let gain = if b.owner as usize == me { 1.0 } else { OTHERS };
            let pan = side(center(b.tx as i32));
            let spot = b.owner as u32 * (bb_sim::LAYERS * CELLS) as u32 + lidx(b.layer, b.tx as i32, b.ty as i32) as u32;
            // The server may number bombs otherwise than we did: one of the
            // same owner on the same cell is the same bomb.
            let same = |o: &&Bomb| o.owner == b.owner && (o.id == b.id || (o.tx, o.ty) == (b.tx, b.ty));
            let Some(o) = old.bombs.iter().find(same) else {
                let sound = if b.owner == BOSS_OWNER { Sound::Whistle } else { Sound::Place };
                self.say(st, sound, spot, if b.owner == BOSS_OWNER { 1.0 } else { gain }, pan);
                continue;
            };
            if b.slide.is_some() && o.slide.is_none() {
                self.say(st, Sound::Kick, b.id, 0.9, pan);
            }
            if b.fly > 0 && o.fly == 0 {
                self.say(st, Sound::Throw, b.id, 0.9, pan);
            }
            if b.fly == 0 && o.fly > 0 {
                self.say(st, Sound::Land, b.id, 0.9, pan);
            }
        }
    }

    fn players(&mut self, old: &State, st: &State, me: usize, confirm: u32) {
        for (i, (o, p)) in old.players.iter().zip(&st.players).enumerate() {
            let mine = i == me;
            let (gain, key, pan) = (if mine { 1.0 } else { OTHERS }, i as u32, side(p.x));
            // digging in or out is heard up on the ground
            if o.alive && p.alive && p.trapped == 0 && o.burrowing() != p.burrowing() {
                self.say(st, if p.burrowing() { Sound::Dig } else { Sound::Leap }, key, gain, pan);
            }
            if !mine && !heard(st, me, p.layer) {
                continue;
            }
            if o.alive && !p.alive {
                self.hold(Sound::Out, i, st.tick + confirm, if mine { 1.0 } else { 0.8 }, pan);
                continue;
            }
            if !p.alive {
                continue;
            }
            if !o.alive {
                // else it was never out: the server has put it right
                if (1..=JUMP as u16).contains(&o.respawn) {
                    self.say(st, Sound::Back, key, gain, pan);
                }
                continue;
            }
            if o.trapped == 0 && p.trapped > 0 {
                // where we stand is no guess, where the others do is
                self.hold(Sound::Trap, i, st.tick + if mine { 0 } else { confirm }, if mine { 1.0 } else { 0.7 }, pan);
            }
            if o.trapped > 0 && p.trapped == 0 {
                self.say(st, Sound::Free, key, gain, pan);
            }
            if p.shield < o.shield {
                self.say(st, Sound::Shield, key, gain, pan);
            }
            // a hit costs a ride one of its hits; gone before its tank could
            // run dry, it was hit and came down between two listens
            let ticks = st.tick.wrapping_sub(old.tick);
            let hit = match (o.mount, p.mount) {
                (Some(a), Some(b)) => a.kind == b.kind && (b.hits < a.hits || (b.fuel as u32) + ticks < a.fuel as u32),
                (Some(a), None) => a.hits > 0 && a.fuel as u32 > ticks,
                _ => false,
            };
            if hit {
                self.say(st, Sound::Shield, key, gain, pan);
            } else if o.flying() && !p.flying() && p.invuln == 0 {
                self.say(st, Sound::Land, key, gain, pan);
            }
            if p.blinks < o.blinks {
                self.say(st, Sound::Blink, key, gain, pan);
            }
            if o.frozen == 0 && p.frozen > 0 {
                self.say(st, Sound::Freeze, key, gain, pan);
            }
            if o.webbed == 0 && p.webbed > 0 {
                self.say(st, Sound::Tied, key, gain, pan);
            } else if o.webbed > 0 && p.webbed == 0 && p.alive && p.trapped == 0 {
                self.say(st, Sound::Free, key, gain, pan);
            }
        }
    }

    fn monsters(&mut self, old: &State, st: &State) {
        for m in &st.monsters {
            let pan = side(m.x);
            match old.monsters.iter().find(|o| o.id == m.id) {
                Some(o) => {
                    if m.hp < o.hp && m.alive() {
                        self.say(st, Sound::Hit, m.id, 1.0, pan);
                        // a tusk of the sandfin breaks, or a mortar of the tortoise and its shell
                        if m.big() && m.angry() && !o.angry() && matches!(bb_sim::Boss::of(st.theme), bb_sim::Boss::Sandfin | bb_sim::Boss::Turtle) {
                            self.say(st, Sound::Crack, m.id, 1.0, pan);
                        }
                    }
                    if let (Act::Erupt(was), Act::Erupt(now)) = (o.act, m.act) {
                        // its mortars, one after another
                        for t in bosses::SHOT_TICKS.into_iter().filter(|t| (now..was).contains(t)) {
                            self.say(st, Sound::Blast, m.id | u32::from(t) << 24, 0.55, pan);
                        }
                    }
                    for sound in doings(o, m) {
                        self.say(st, sound, m.id, 1.0, pan);
                        if sound == Sound::Slam && matches!(o.act, Act::Stomp(_)) {
                            // where the sandfin's hands come down it goes off like a raid's
                            // bombs, under the spider's scythes the floor is live, and lava
                            // breaks out under the tortoise
                            let goes_off: &[(Sound, f64)] = match bb_sim::Boss::of(st.theme) {
                                bb_sim::Boss::Sandfin | bb_sim::Boss::Turtle => &[(Sound::Blast, 1.0)],
                                bb_sim::Boss::Spider => &[(Sound::Zap, 1.0), (Sound::Blast, 0.7)],
                                _ => &[],
                            };
                            for &(sound, gain) in goes_off {
                                self.say(st, sound, m.id, gain, pan);
                            }
                        }
                    }
                }
                // (the sandfin comes from below)
                None if matches!(m.act, Act::Land(_)) => {
                    let from_below = bb_sim::Boss::of(st.theme) == bb_sim::Boss::Sandfin;
                    self.say(st, if from_below { Sound::Rumble } else { Sound::Whistle }, m.id, 1.0, pan);
                }
                None => {}
            }
        }
    }
}

/// The sounds of what a monster has begun, or got to, since it was `o`.
fn doings(o: &Monster, m: &Monster) -> Vec<Sound> {
    let begun = discriminant(&o.act) != discriminant(&m.act);
    let mut out = Vec::new();
    match (o.act, m.act) {
        // cut short: no blow falls
        (_, Act::Dying(_)) => {}
        (Act::Pounce { t, .. }, Act::Pounce { t: n, .. }) => {
            if n > t {
                out.push(Sound::Slam);
            } else if t > LEAP_TICKS && n <= LEAP_TICKS {
                out.push(Sound::Leap);
            }
        }
        (Act::Pounce { .. } | Act::Land(_) | Act::Stomp(_) | Act::Rise { .. } | Act::Slide, _) if begun => out.push(Sound::Slam),
        (Act::Weave(_), Act::Roam) => out.push(Sound::Web),
        (Act::Frost { t, .. }, Act::Frost { t: n, .. }) if t < FROST_CHARGE && n >= FROST_CHARGE => out.push(Sound::Ice),
        (Act::Zap { t, .. }, Act::Zap { t: n, .. }) if t < ZAP_CHARGE && n >= ZAP_CHARGE => out.push(Sound::Zap),
        (Act::Spray { t, .. }, Act::Spray { t: n, .. }) if t < SPRAY_CHARGE && n >= SPRAY_CHARGE => out.push(Sound::Spray),
        _ => {}
    }
    if begun {
        out.extend(match m.act {
            Act::Stomp(_) | Act::Frost { .. } | Act::Pounce { .. } | Act::Zap { .. } | Act::Spray { .. } | Act::Weave(_) => Some(Sound::Charge),
            Act::Erupt(_) | Act::Rise { .. } => Some(Sound::Rumble),
            Act::Dig(_) => Some(Sound::Dig),
            Act::Storm(_) => Some(Sound::Wind),
            Act::Spin(_) => Some(Sound::Spin),
            Act::Dazed(_) => Some(Sound::Dizzy),
            Act::Roar(_) => Some(Sound::Roar),
            Act::Dying(_) if m.kind == Kind::Boss => Some(Sound::BossDown),
            // twisters only blow over
            Act::Dying(_) if m.kind != Kind::Twister => Some(Sound::Squish),
            _ => None,
        });
    }
    out
}

/// Whether player `me` hears what happens on `layer`: the tunnels only from
/// inside them.
fn heard(st: &State, me: usize, layer: Layer) -> bool {
    layer != Layer::Under || st.players.get(me).is_some_and(|p| p.layer == Layer::Under && !p.burrowing())
}

/// Where something at `x`, in world units, is heard: never all on one side.
fn side(x: i32) -> f64 {
    (x as f64 / (W * TILE) as f64 * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.6
}

/// The same sound several times in one tick is one, a little louder, from
/// the middle of them: played together they would only roar.
fn merge(plays: &[Play]) -> Vec<Play> {
    let mut out: Vec<(Play, f64)> = Vec::new();
    for p in plays {
        match out.iter_mut().find(|o| o.0.sound == p.sound) {
            Some((o, n)) => {
                o.gain = o.gain.max(p.gain);
                o.pan += p.pan;
                *n += 1.0;
            }
            None => out.push((*p, 1.0)),
        }
    }
    out.into_iter()
        .map(|(p, n)| Play { gain: p.gain * (1.0 + 0.12 * (n - 1.0)).min(1.4), pan: p.pan / n, ..p })
        .collect()
}

#[cfg(test)]
mod tests {
    use bb_sim::ai::{Brain, think};
    use bb_sim::{Dir, Input, Mode, Mount, MountKind, PlayerSpec, idx, maps, new_game, step, tile_of};

    use super::*;

    fn game(mode: Mode, players: u8, seed: u64) -> State {
        let specs: Vec<PlayerSpec> = (0..players).map(|i| PlayerSpec { team: if mode == Mode::Boss { 0 } else { i }, hero: i, skin: 0 }).collect();
        new_game(maps::first(mode), seed, &specs)
    }

    fn started(mode: Mode, players: u8) -> State {
        let mut st = game(mode, players, 5);
        while matches!(st.phase, Phase::Countdown(_)) {
            step(&mut st, &[]);
        }
        st
    }

    fn names(plays: &[Play]) -> Vec<&'static str> {
        plays.iter().map(|p| p.sound.name()).collect()
    }

    /// What breaks in the tunnels is heard only from inside them; upstairs
    /// is heard from anywhere.
    #[test]
    fn the_tunnels_are_heard_only_from_inside() {
        use bb_sim::{Layer, lidx};
        let mut st = started(Mode::Battle, 2);
        let (under, upper) = (lidx(Layer::Under, 4, 7), lidx(Layer::Upper, 9, 6));
        st.tiles[under] = Tile::Crate;
        st.tiles[upper] = Tile::Crate;
        let heard = |st: &State, me_layer: Layer| {
            let mut st = st.clone();
            st.players[0].layer = me_layer;
            let mut ears = Ears::default();
            ears.listen(&st, 0, 0);
            let mut broken = st.clone();
            broken.tick += 1;
            broken.tiles[under] = Tile::Floor;
            broken.tiles[upper] = Tile::Floor;
            // as they come out, before those of one tick are merged
            ears.listen(&broken, 0, 0);
            ears.out.iter().filter(|p| p.sound == Sound::Crate).count()
        };
        assert_eq!(heard(&st, Layer::Ground), 1, "upstairs only");
        assert_eq!(heard(&st, Layer::Under), 2, "both, from the tunnels");
    }

    /// A plane is heard when picked up (as the rare items), at each hit it
    /// takes (as a shield), also a last hit between two listens, and when its
    /// tank runs dry (coming down), but not as it comes down after a hit.
    #[test]
    fn a_plane_is_heard() {
        let st = started(Mode::Battle, 2);
        let heard = |from: &State, to: &State| {
            let mut ears = Ears::default();
            ears.listen(from, 0, 0);
            ears.listen(to, 0, 0);
            ears.out.iter().map(|p| p.sound).collect::<Vec<_>>()
        };
        let plane = |fuel: u16, hits: u8| Some(Mount { kind: MountKind::Plane, fuel, hits });
        let c = idx(tile_of(st.players[0].x), tile_of(st.players[0].y));
        let (mut a, mut b) = (st.clone(), st.clone());
        a.items[c] = Some(Item::Plane);
        b.tick += 1;
        b.players[0].mount = Some(Mount::new(MountKind::Plane));
        assert!(heard(&a, &b).contains(&Sound::Power), "picked up");
        let (mut a, mut b) = (st.clone(), st.clone());
        a.players[0].mount = plane(600, 2);
        b.tick += 1;
        b.players[0].mount = plane(599, 1);
        b.players[0].invuln = bb_sim::INVULN_TICKS;
        assert_eq!(heard(&a, &b), [Sound::Shield], "the first hit");
        let mut c2 = b.clone();
        c2.players[0].invuln = 0;
        let mut d = c2.clone();
        d.tick += 1;
        d.players[0].mount = plane(1, 0);
        d.players[0].invuln = bb_sim::INVULN_TICKS;
        assert_eq!(heard(&c2, &d), [Sound::Shield], "the last hit");
        let mut e = d.clone();
        e.tick += 1;
        e.players[0].mount = None;
        assert!(heard(&d, &e).is_empty(), "no second sound as it comes down after the hit");
        let mut f = a.clone();
        f.tick += 5;
        f.players[0].mount = None;
        f.players[0].invuln = bb_sim::INVULN_TICKS;
        assert_eq!(heard(&a, &f), [Sound::Shield], "hit and down between two listens");
        let (mut a, mut b) = (st.clone(), st.clone());
        a.players[0].mount = plane(1, 2);
        b.tick += 1;
        assert_eq!(heard(&a, &b), [Sound::Land], "the tank ran dry");
    }

    /// Anyone digging in or coming up is heard from the ground, though the
    /// layer it goes to is not.
    #[test]
    fn a_digger_is_heard_going_in_and_out() {
        let st = started(Mode::Battle, 2);
        let mut under = st.clone();
        under.tick += 1;
        (under.players[1].dug, under.players[1].layer) = (100, Layer::Under);
        let heard = |from: &State, to: &State| {
            let mut to = to.clone();
            to.tick = from.tick + 1;
            let mut ears = Ears::default();
            ears.listen(from, 0, 0);
            ears.listen(&to, 0, 0);
            ears.out.iter().map(|p| p.sound).collect::<Vec<_>>()
        };
        assert_eq!(heard(&st, &under), [Sound::Dig]);
        assert_eq!(heard(&under, &st), [Sound::Leap]);
        assert_eq!(heard(&under, &under), []);
    }

    /// Bots play whole rounds; what is heard is what happened.
    #[test]
    fn a_round_is_heard_as_it_was_played() {
        for (mode, seed) in [(Mode::Battle, 1), (Mode::Battle, 2), (Mode::Battle, 3), (Mode::Boss, 4), (Mode::Boss, 5)] {
            let mut st = game(mode, 4, seed);
            let mut brains: Vec<Brain> = (0..4).map(|i| Brain::new(seed * 100 + i)).collect();
            let mut ears = Ears::default();
            // sounds as they come out before those of one tick are merged
            let mut heard = Vec::new();
            ears.listen(&st, 0, 0);
            heard.extend(ears.out.iter().map(|p| p.sound));
            let (mut placed, mut rains) = (0, 0);
            for _ in 0..bb_sim::BOSS_ROUND_TICKS + 1000 {
                let old = st.clone();
                let inputs: Vec<Input> = (0..4).map(|i| think(&st, i, &mut brains[i])).collect();
                step(&mut st, &inputs);
                for b in st.bombs.iter().filter(|b| !old.bombs.iter().any(|o| o.id == b.id)) {
                    if b.owner == BOSS_OWNER { rains += 1 } else { placed += 1 }
                }
                ears.listen(&st, 0, 0);
                heard.extend(ears.out.iter().map(|p| p.sound));
                if matches!(st.phase, Phase::Over { left, .. } if left < 200) {
                    break;
                }
            }
            let n = |s: Sound| heard.iter().filter(|&&h| h == s).count();
            assert!(matches!(st.phase, Phase::Over { .. }), "seed {seed}: the round never ended");
            assert_eq!(n(Sound::Count), 3, "seed {seed}");
            assert_eq!(n(Sound::Go), 1, "seed {seed}");
            assert_eq!(n(Sound::Win) + n(Sound::Lose) + n(Sound::Draw), 1, "seed {seed}");
            assert!(placed > 5, "seed {seed}: the bots did nothing");
            assert_eq!(n(Sound::Place), placed, "seed {seed}");
            assert!(n(Sound::Whistle) <= rains + 1, "seed {seed}");
            assert!(n(Sound::Blast) + st.bombs.len() >= placed, "seed {seed}: {} blasts of {placed} bombs", n(Sound::Blast));
        }
    }

    /// The server takes back what was predicted, and then it happens.
    #[test]
    fn a_correction_is_not_heard_twice() {
        let a = started(Mode::Battle, 2);
        let mut b = a.clone();
        step(&mut b, &[Input { bomb: true, ..Input::default() }]);
        assert_eq!(b.bombs.len(), 1);
        let mut ears = Ears::default();
        let mut heard = Vec::new();
        for (k, s) in [&a, &b, &a, &b, &b, &a, &b].into_iter().enumerate() {
            let mut s = s.clone();
            s.tick = a.tick + k as u32;
            heard.extend(ears.listen(&s, 0, CONFIRM));
        }
        assert_eq!(names(&heard), ["place"]);

        // the server had numbered another bomb first
        let mut c = b.clone();
        c.tick = a.tick + 60;
        ears.listen(&c, 0, CONFIRM);
        c.tick += AGAIN + 1;
        c.bombs[0].id += 1;
        assert!(ears.listen(&c, 0, CONFIRM).is_empty());
    }

    /// Someone out for a tick by mistake is not mourned; one who stays out
    /// is, once, and so is the end of the round.
    #[test]
    fn what_cannot_be_taken_back_waits() {
        let a = started(Mode::Battle, 2);
        let mut dead = a.clone();
        dead.players[1].alive = false;
        dead.phase = Phase::Over { winner: Some(0), left: 200 };
        let mut ears = Ears::default();
        let mut run = |from: u32, states: &[&State]| -> Vec<Play> {
            let mut out = Vec::new();
            for (k, s) in states.iter().enumerate() {
                let mut s = (*s).clone();
                s.tick = a.tick + from + k as u32;
                out.extend(ears.listen(&s, 0, CONFIRM));
            }
            out
        };
        let mut states = vec![&a, &dead];
        states.extend([&a; 20]);
        assert!(run(0, &states).is_empty());
        let heard = run(30, &[&dead; 40]);
        assert_eq!(names(&heard), ["win", "out"], "both on the same tick");
    }

    /// The plane's bombs are no `Bomb`s, but bang all the same.
    #[test]
    fn an_air_raid_is_heard() {
        let mut st = started(Mode::Battle, 2);
        st.raid_in = 1;
        let mut ears = Ears::default();
        let mut heard = Vec::new();
        for _ in 0..400 {
            for p in &mut st.players {
                p.invuln = 60;
            }
            heard.extend(ears.listen(&st, 0, 0));
            step(&mut st, &[]);
        }
        let heard = names(&heard);
        assert_eq!(heard.iter().filter(|n| **n == "siren").count(), 1);
        assert_eq!(heard.iter().filter(|n| **n == "plane").count(), 1);
        assert!(heard.iter().filter(|n| **n == "blast").count() >= 7);
    }

    #[test]
    fn a_gift_plane_is_heard() {
        let mut st = started(Mode::Battle, 2);
        (st.airdrop_in, st.raid_in) = (1, u32::MAX);
        let mut ears = Ears::default();
        let mut heard = Vec::new();
        let mut gifts = 0;
        for _ in 0..500 {
            heard.extend(ears.listen(&st, 0, 0));
            step(&mut st, &[]);
            gifts = gifts.max(st.airdrop.as_ref().map_or(0, |a| a.gifts.len()));
        }
        let count = |name: &str| names(&heard).iter().filter(|n| **n == name).count();
        assert!(gifts >= 3);
        assert_eq!([count("gifts"), count("cargo"), count("chute"), count("parcel")], [1, 1, gifts, gifts]);
        assert_eq!(count("siren"), 0);
    }

    /// Waking up after a long sleep, or a new round, plays nothing old; a new
    /// round starts its countdown.
    #[test]
    fn a_jump_is_silent() {
        let a = started(Mode::Battle, 2);
        let mut ears = Ears::default();
        assert!(ears.listen(&a, 0, 0).is_empty());
        let mut b = a.clone();
        b.tick += 500;
        b.players[1].trapped = 50;
        b.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
        assert!(ears.listen(&b, 0, 0).is_empty());
        assert_eq!(names(&ears.listen(&game(Mode::Battle, 2, 9), 0, 0)), ["count"]);
    }

    /// Every attack of a boss makes its sound, each once.
    #[test]
    fn a_boss_is_heard() {
        let mut st = started(Mode::Boss, 1);
        st.monsters.truncate(1);
        let m = st.monsters[0].clone();
        let with = |act: Act| Monster { act, kind: Kind::Boss, ..m.clone() };
        let to = (3, 3);
        let at = [None; 4];
        for (from, then, want) in [
            (Act::Roam, Act::Stomp(54), vec![Sound::Charge]),
            (Act::Stomp(1), Act::Roam, vec![Sound::Slam]),
            (Act::Stomp(20), Act::Dying(150), vec![Sound::BossDown]),
            (Act::Pounce { t: 29, to, left: 1 }, Act::Pounce { t: 27, to, left: 1 }, vec![Sound::Leap]),
            (Act::Pounce { t: 1, to, left: 1 }, Act::Pounce { t: 68, to, left: 0 }, vec![Sound::Slam]),
            (Act::Pounce { t: 1, to, left: 0 }, Act::Dazed(100), vec![Sound::Slam, Sound::Dizzy]),
            (Act::Zap { t: 58, at }, Act::Zap { t: 61, at }, vec![Sound::Zap]),
            (Act::Zap { t: 60, at }, Act::Zap { t: 61, at }, vec![]),
            (Act::Spray { t: 49, dir: Dir::Up }, Act::Spray { t: 50, dir: Dir::Up }, vec![Sound::Spray]),
            (Act::Frost { t: 47, range: 3 }, Act::Frost { t: 48, range: 3 }, vec![Sound::Ice]),
            (Act::Rise { t: 1, to }, Act::Dazed(100), vec![Sound::Slam, Sound::Dizzy]),
            (Act::Spin(1), Act::Slide, vec![]),
            (Act::Roam, Act::Weave(48), vec![Sound::Charge]),
            (Act::Weave(1), Act::Roam, vec![Sound::Web]),
            (Act::Weave(20), Act::Dying(150), vec![Sound::BossDown]),
        ] {
            assert_eq!(doings(&with(from), &with(then)), want, "{from:?} to {then:?}");
        }
    }

    /// The tusk of the sandfin breaks on the hit that makes it angry, and a mortar of the
    /// tortoise; most bosses lose nothing that cracks.
    #[test]
    fn a_tusk_is_heard_to_break() {
        for (theme, hp, want) in [(maps::DESERT, 4, false), (maps::DESERT, 3, true), (maps::DESERT, 2, false), (maps::LAVA, 3, true), (maps::LAVA, 4, false), (maps::MEADOW, 3, false)] {
            let mut st = started(Mode::Boss, 1);
            st.theme = theme;
            st.monsters.truncate(1);
            let m = &mut st.monsters[0];
            (m.kind, m.act, m.max_hp, m.hp) = (Kind::Boss, Act::Roam, 9, hp + 1);
            let mut ears = Ears::default();
            ears.listen(&st, 0, 0);
            st.monsters[0].hp = hp;
            st.tick += 1;
            let got = names(&ears.listen(&st, 0, 0));
            assert!(got.contains(&"hit") && got.contains(&"crack") == want, "down to {hp} of 9 on {theme}: {got:?}");
        }
    }

    /// Where the sandfin's hands come down it goes off, and the tortoise's feet, and under the
    /// spider's scythes with a crackle; the other bosses only stomp.
    #[test]
    fn a_blow_is_heard_to_go_off() {
        for (theme, left, want) in [(maps::DESERT, 1, true), (maps::DESERT, 2, false), (maps::WORKSHOP, 1, true), (maps::WORKSHOP, 2, false), (maps::LAVA, 1, true), (maps::LAVA, 2, false), (maps::MEADOW, 1, false)] {
            let mut st = started(Mode::Boss, 1);
            st.theme = theme;
            st.monsters.truncate(1);
            (st.monsters[0].kind, st.monsters[0].act) = (Kind::Boss, Act::Stomp(left));
            let mut ears = Ears::default();
            ears.listen(&st, 0, 0);
            step(&mut st, &[]);
            let got = names(&ears.listen(&st, 0, 0));
            assert!(got.contains(&"blast") == want && got.contains(&"slam") == (left == 1), "{left} ticks before, on {theme}: {got:?}");
            assert_eq!(got.contains(&"zap"), want && theme == maps::WORKSHOP, "{left} ticks before, on {theme}: {got:?}");
        }
    }

    /// The tortoise's three mortars are heard as they fire, each once.
    #[test]
    fn three_mortars_are_heard() {
        let mut st = started(Mode::Boss, 1);
        st.theme = maps::LAVA;
        st.monsters.truncate(1);
        (st.monsters[0].kind, st.monsters[0].act) = (Kind::Boss, Act::Erupt(bb_sim::monsters::ERUPT_TICKS));
        let mut ears = Ears::default();
        ears.listen(&st, 0, 0);
        let mut at = Vec::new();
        while let Act::Erupt(left) = st.monsters[0].act {
            step(&mut st, &[]);
            let shots = names(&ears.listen(&st, 0, 0)).iter().filter(|n| **n == "blast").count();
            at.extend(std::iter::repeat_n(left - 1, shots));
        }
        assert_eq!(at, bosses::SHOT_TICKS);
    }

    /// A web is heard to catch a hero and to let it go, but not as a hit tears it.
    #[test]
    fn a_web_is_heard() {
        let heard = |from: u16, to: u16, hit: bool| {
            let mut st = started(Mode::Boss, 1);
            st.players[0].webbed = from;
            let mut ears = Ears::default();
            ears.listen(&st, 0, 0);
            st.players[0].webbed = to;
            st.players[0].trapped = if hit { 100 } else { 0 };
            st.tick += 1;
            names(&ears.listen(&st, 0, 0))
        };
        assert_eq!(heard(0, 180, false), ["tied"]);
        assert_eq!(heard(1, 0, false), ["free"]);
        assert_eq!(heard(90, 89, false), [""; 0]);
        assert_eq!(heard(90, 0, true), ["trap"]);
    }

    /// web/sfx.js makes every sound named here.
    #[test]
    fn the_page_has_every_sound() {
        let js = include_str!("../../../web/sfx.js");
        for name in NAMES {
            assert!(js.contains(&format!("\n  {name}: () =>")), "web/sfx.js has no {name}");
        }
    }

    #[test]
    fn every_theme_has_a_tune() {
        let js = include_str!("../../../web/music.js");
        for theme in 0..bb_sim::maps::THEMES.len() as u8 {
            let name = bb_sim::maps::THEMES[tune(theme) as usize];
            assert!(js.contains(&format!("\n  {name}: {{\n    title:")), "web/music.js has no {name}");
        }
    }
}
