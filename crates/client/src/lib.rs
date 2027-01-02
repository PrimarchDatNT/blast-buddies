//! Blast Buddies browser client: the game loop, rendering and prediction
//! run here; web/main.js owns the menus and the WebSocket.
//!
//! Online, the client runs its own copy of the simulation ahead of the
//! server: every tick it applies the local input immediately and sends it.
//! When a snapshot arrives it restarts from the server's state and replays
//! the inputs the server has not applied yet (`ack` says which).

mod ambient;
mod bombs;
mod bosses;
mod bursts;
mod hero_art;
mod item_art;
mod heroes;
mod mesh;
mod modes;
mod monsters;
mod mun;
mod gifts;
mod plane_art;
mod planes;
mod render;
mod rig;
mod solid;
mod sounds;
mod sprites;
mod style;

use std::collections::VecDeque;

use bb_proto::{C2S, PROTOCOL, S2C};
use bb_sim::{BOMB_SKINS, Dir, HEROES, Input, Phase, PlayerSpec, State, TICK_HZ, ai::Brain, maps};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

const STEP_MS: f64 = 1000.0 / TICK_HZ as f64;
/// Inputs kept for replay; beyond this the server is not answering anyway.
const MAX_PENDING: usize = 180;
/// Unacknowledged inputs sent per packet, as many as the server reads.
const MAX_SENT: usize = 32;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[derive(Default)]
struct Keys {
    /// Held directions, most recent last; the most recent one wins.
    dirs: Vec<Dir>,
    bomb: bool,
    needle: bool,
    blink: bool,
    dig: bool,
    /// Presses since the last tick, so a tap shorter than a tick still
    /// counts.
    bomb_tap: bool,
    needle_tap: bool,
    blink_tap: bool,
    dig_tap: bool,
}

impl Keys {
    /// This tick's input; consumes the taps.
    fn take_input(&mut self) -> Input {
        let input = Input {
            dir: self.dirs.last().copied(),
            bomb: self.bomb || self.bomb_tap,
            needle: self.needle || self.needle_tap,
            blink: self.blink || self.blink_tap,
            dig: self.dig || self.dig_tap,
        };
        self.bomb_tap = false;
        self.needle_tap = false;
        self.blink_tap = false;
        self.dig_tap = false;
        input
    }
}

#[derive(Clone)]
struct OfflineSetup {
    name: String,
    hero: u8,
    skin: u8,
    bots: u8,
    map: u8,
    teams: bool,
    straight: bool,
}

struct Offline {
    st: State,
    brains: Vec<Option<Brain>>,
    names: Vec<String>,
    setup: OfflineSetup,
}

struct Online {
    st: State,
    me: usize,
    names: Vec<String>,
    pending: VecDeque<(u32, Input)>,
    seq: u32,
    round: u32,
    /// The tick of the newest snapshot applied; packets can arrive late.
    seen: u32,
    /// There is a new input to send.
    unsent: bool,
    /// The room went back to its lobby; keep showing the last state.
    done: bool,
    /// The cells the round began with, which snapshots' cells are against.
    base: Vec<bb_sim::Tile>,
}

enum Mode {
    Idle,
    Offline(Offline),
    Online(Online),
}

fn random_seed() -> u64 {
    (js_sys::Math::random() * u32::MAX as f64) as u64 ^ (((js_sys::Math::random() * u32::MAX as f64) as u64) << 32)
}

/// The inputs to predict one tick: ours, and everyone else's last known.
fn predicted_inputs(st: &State, me: usize, mine: Input) -> Vec<Input> {
    let mut inputs: Vec<Input> = st.players.iter().map(|p| p.input).collect();
    if let Some(slot) = inputs.get_mut(me) {
        *slot = mine;
    }
    inputs
}

#[wasm_bindgen]
pub struct App {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    /// Offscreen canvases; drawing works without them, only slower.
    layers: Option<render::Layers>,
    fx: render::Fx,
    ears: sounds::Ears,
    keys: Keys,
    mode: Mode,
    acc: f64,
    last: f64,
    now: f64,
    offsets: Vec<(f64, f64)>,
    ping: Option<f64>,
    events: VecDeque<String>,
    /// How far the canvas is shifted, in CSS px, while an air raid's bombs go off.
    shake: (f64, f64),
}

#[wasm_bindgen]
impl App {
    /// The page sizes the canvas's backing store to its on-screen size (see
    /// `size` in the catalog); drawing scales to it.
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<App, JsValue> {
        let doc = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
        let canvas: HtmlCanvasElement = doc.get_element_by_id(canvas_id).ok_or("no canvas element")?.dyn_into()?;
        canvas.set_width(render::GAME_W);
        canvas.set_height(render::GAME_H);
        let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
        Ok(App {
            canvas,
            ctx,
            layers: render::Layers::new(&doc),
            fx: render::Fx::default(),
            ears: sounds::Ears::default(),
            keys: Keys::default(),
            mode: Mode::Idle,
            acc: 0.0,
            last: 0.0,
            now: 0.0,
            offsets: Vec::new(),
            ping: None,
            events: VecDeque::new(),
            shake: (0.0, 0.0),
        })
    }

    /// Hero, map and team names for the menus, as JSON.
    pub fn catalog() -> String {
        let maps: Vec<&str> = maps::MAPS.iter().map(|m| m.name).collect();
        let slugs: Vec<&str> = maps::MAPS.iter().map(|m| m.slug).collect();
        let boss: Vec<bool> = maps::MAPS.iter().map(|m| m.mode.rules().co_op()).collect();
        let solo: Vec<bool> = maps::MAPS.iter().map(|m| m.mode.rules().solo()).collect();
        serde_json::json!({
            "heroes": HEROES,
            "skins": BOMB_SKINS,
            "blasts": render::BLAST_STYLES.iter().map(|b| b.name).collect::<Vec<_>>(),
            "sheets": sprites::names(),
            "heroColors": heroes::HERO_COLORS,
            "heroLines": heroes::HERO_LINES,
            "size": [render::GAME_W, render::GAME_H],
            "sounds": sounds::NAMES,
            "themes": maps::THEMES[..maps::BRUSH as usize],
            "maps": maps,
            "bossMaps": boss,
            "soloMaps": solo,
            "mapSlugs": slugs,
            "teams": style::TEAM_NAMES,
            "teamColors": style::TEAM_COLORS,
        })
        .to_string()
    }

    /// A key went down or up (`KeyboardEvent.code`). Returns whether the
    /// game used it, so the page can prevent scrolling.
    pub fn key(&mut self, code: &str, down: bool) -> bool {
        let dir = match code {
            "ArrowUp" | "KeyW" => Some(Dir::Up),
            "ArrowDown" | "KeyS" => Some(Dir::Down),
            "ArrowLeft" | "KeyA" => Some(Dir::Left),
            "ArrowRight" | "KeyD" => Some(Dir::Right),
            _ => None,
        };
        if let Some(d) = dir {
            self.keys.dirs.retain(|&x| x != d);
            if down {
                self.keys.dirs.push(d);
            }
            return true;
        }
        match code {
            "Space" | "KeyJ" => {
                self.keys.bomb_tap |= down && !self.keys.bomb;
                self.keys.bomb = down;
            }
            "ShiftLeft" | "ShiftRight" | "KeyK" | "KeyE" => {
                self.keys.needle_tap |= down && !self.keys.needle;
                self.keys.needle = down;
            }
            "KeyL" | "KeyQ" => {
                self.keys.blink_tap |= down && !self.keys.blink;
                self.keys.blink = down;
            }
            "KeyF" | "KeyI" => {
                self.keys.dig_tap |= down && !self.keys.dig;
                self.keys.dig = down;
            }
            "Enter" if down => {
                // a round that never ends starts over when asked
                if let Mode::Offline(o) = &self.mode
                    && (matches!(o.st.phase, Phase::Over { .. }) || o.st.mode.rules().solo())
                {
                    let s = o.setup.clone();
                    self.start_offline(&s.name, s.hero, s.skin, s.bots, s.map, s.teams, s.straight);
                }
            }
            "Escape" if down => {
                if matches!(self.mode, Mode::Offline(_)) {
                    self.mode = Mode::Idle;
                    self.events.push_back(r#"{"Menu":null}"#.into());
                }
            }
            _ => return false,
        }
        true
    }

    /// Offline, lays the `n`-th power-up (in the order of `bb_sim::Item`) under
    /// our hero, to try it out: `blastBuddies.app.give(12)` in the console.
    /// Returns whether it did.
    pub fn give(&mut self, n: usize) -> bool {
        let Mode::Offline(o) = &mut self.mode else { return false };
        let odds = o.st.mode.rules().item_odds();
        let Some(&(item, _)) = odds.iter().find(|(item, _)| *item as usize == n) else { return false };
        let (x, y) = o.st.player_tile(0);
        let c = bb_sim::lidx(o.st.players[0].layer, x, y);
        o.st.items[c] = Some(item);
        true
    }

    /// Forget held keys (the window lost focus).
    pub fn clear_keys(&mut self) {
        self.keys = Keys::default();
    }

    /// Starts a round against bots. On a boss map the bots are teammates
    /// and there may be none, and on a sandbox map there never are any; with
    /// `straight` there is no first wave, and the boss lands as the round
    /// starts (to try out the bosses).
    #[allow(clippy::too_many_arguments)]
    pub fn start_offline(&mut self, name: &str, hero: u8, skin: u8, bots: u8, map: u8, teams: bool, straight: bool) {
        let rules = maps::get(map).mode.rules();
        let bots = match () {
            _ if rules.solo() => 0,
            _ if rules.co_op() => bots.min(7),
            _ => bots.clamp(1, 7),
        } as usize;
        let seed = random_seed();
        let mut rng = bb_sim::splitmix(seed);
        let team_of = |i: usize| if teams { (i % 2) as u8 } else { i as u8 };
        let mut specs = vec![PlayerSpec { team: team_of(0), hero, skin }];
        let mut names = vec![if name.trim().is_empty() { "Bạn".to_string() } else { name.trim().to_string() }];
        for b in 0..bots {
            let taken: Vec<u8> = specs.iter().map(|s| s.hero).collect();
            let (h, bot) = bb_sim::cast_bot(&taken, &names, bb_sim::rand_next(&mut rng));
            let skin = (bb_sim::rand_next(&mut rng) as usize % BOMB_SKINS.len()) as u8;
            specs.push(PlayerSpec { team: team_of(b + 1), hero: h, skin });
            names.push(bot);
        }
        let mut st = bb_sim::new_game(map, seed, &specs);
        if straight {
            st.mode.rules().straight(&mut st);
        }
        let brains = (0..specs.len()).map(|i| (i > 0).then(|| Brain::new(seed ^ ((i as u64) << 20)))).collect();
        self.offsets = vec![(0.0, 0.0); specs.len()];
        self.ears = sounds::Ears::default();
        self.mode = Mode::Offline(Offline {
            st,
            brains,
            names,
            setup: OfflineSetup { name: name.to_string(), hero, skin, bots: bots as u8, map, teams, straight },
        });
    }

    /// Back to the menu backdrop.
    pub fn stop(&mut self) {
        self.mode = Mode::Idle;
        self.ping = None;
    }

    /// The theme (an index into the catalog's) whose tune belongs under what
    /// is on screen: that of the round until it is decided, else none. A theme's
    /// toy set shares its tune.
    pub fn music(&self) -> Option<u8> {
        let st = match &self.mode {
            Mode::Idle => return None,
            Mode::Offline(o) => &o.st,
            Mode::Online(n) if n.done => return None,
            Mode::Online(n) => &n.st,
        };
        (!matches!(st.phase, Phase::Over { .. })).then_some(sounds::tune(st.theme))
    }

    pub fn in_game(&self) -> bool {
        match &self.mode {
            Mode::Idle => false,
            Mode::Offline(_) => true,
            Mode::Online(n) => !n.done,
        }
    }

    /// Runs the ticks due by time `t` (ms, from requestAnimationFrame) and
    /// draws.
    pub fn frame(&mut self, t: f64) {
        if self.last == 0.0 {
            self.last = t;
        }
        let dt = (t - self.last).clamp(0.0, 250.0);
        self.last = t;
        self.now = t;
        self.acc += dt;
        while self.acc >= STEP_MS {
            self.acc -= STEP_MS;
            self.tick();
            self.listen();
        }
        for o in &mut self.offsets {
            o.0 *= 0.82;
            o.1 *= 0.82;
        }
        self.draw();
    }

    fn tick(&mut self) {
        let input = if matches!(self.mode, Mode::Idle) { Input::default() } else { self.keys.take_input() };
        match &mut self.mode {
            Mode::Idle => {}
            Mode::Offline(o) => {
                let inputs: Vec<Input> = (0..o.st.players.len())
                    .map(|i| match o.brains[i].as_mut() {
                        Some(brain) => bb_sim::ai::think(&o.st, i, brain),
                        None => input,
                    })
                    .collect();
                bb_sim::step(&mut o.st, &inputs);
            }
            Mode::Online(n) if !n.done => {
                n.seq += 1;
                n.pending.push_back((n.seq, input));
                if n.pending.len() > MAX_PENDING {
                    n.pending.pop_front();
                }
                n.unsent = true;
                let inputs = predicted_inputs(&n.st, n.me, input);
                bb_sim::step(&mut n.st, &inputs);
            }
            Mode::Online(_) => {}
        }
    }

    /// Tells the page what this tick sounded like: `{"Sounds":[["blast", 1.0,
    /// -0.2], …]}`, each with its loudness and its side.
    fn listen(&mut self) {
        let plays = match &self.mode {
            Mode::Idle => return,
            Mode::Offline(o) => self.ears.listen(&o.st, 0, 0),
            Mode::Online(n) => self.ears.listen(&n.st, n.me, if n.done { 0 } else { sounds::CONFIRM }),
        };
        if !plays.is_empty() {
            let list: Vec<_> = plays.iter().map(|p| serde_json::json!([p.sound.name(), p.gain, p.pan])).collect();
            self.events.push_back(serde_json::json!({ "Sounds": list }).to_string());
        }
    }

    fn draw(&mut self) {
        let zoom = self.canvas.width() as f64 / render::GAME_W as f64;
        let st = match &self.mode {
            Mode::Idle => None,
            Mode::Offline(o) => Some(&o.st),
            Mode::Online(n) => Some(&n.st),
        };
        if let Some(st) = st {
            render::watch_blows(st);
        }
        // the screen shakes with an air raid's bombs and the sandfin's blow: the canvas moves as a whole,
        // which costs the page no drawing
        let shake = st.map_or((0.0, 0.0), |st| render::screen_shake(st, self.now));
        let shake = ((shake.0 * 2.0).round() / 2.0, (shake.1 * 2.0).round() / 2.0);
        if shake != self.shake {
            self.shake = shake;
            let style = if shake == (0.0, 0.0) { String::new() } else { format!("transform: translate({}px, {}px)", shake.0, shake.1) };
            let _ = self.canvas.set_attribute("style", &style);
        }
        let (st, me, names, ping, hint) = match &self.mode {
            Mode::Idle => return render::draw_idle(&self.ctx, self.layers.as_mut(), self.now, zoom),
            Mode::Offline(o) => {
                let hint = matches!(o.st.phase, Phase::Over { .. }).then_some("Enter: chơi lại  ·  Esc: về menu");
                (&o.st, Some(0), &o.names, None, hint)
            }
            Mode::Online(n) => (&n.st, Some(n.me), &n.names, self.ping, None),
        };
        self.fx.update(st, self.now);
        let view = render::View { st, me, names, offsets: &self.offsets, time: self.now, ping, hint };
        self.fx.animate(&view);
        render::draw(&self.ctx, self.layers.as_mut(), &view, &self.fx, zoom);
    }

    /// The input frame to send now, if any. It repeats every input the
    /// server has not acknowledged, so a lost packet needs no retransmit.
    pub fn take_input_packet(&mut self) -> Option<Vec<u8>> {
        let Mode::Online(n) = &mut self.mode else { return None };
        if !std::mem::take(&mut n.unsent) {
            return None;
        }
        let from = n.pending.len().saturating_sub(MAX_SENT);
        let &(seq, _) = n.pending.get(from)?;
        let inputs = n.pending.range(from..).map(|&(_, i)| i.to_byte()).collect();
        Some(bb_proto::encode(&C2S::Input { round: n.round, seq, inputs }))
    }

    pub fn hello(name: &str, password: &str) -> Vec<u8> {
        bb_proto::encode(&C2S::Hello { name: name.into(), password: password.into(), protocol: PROTOCOL })
    }

    pub fn ping_packet(&self) -> Vec<u8> {
        bb_proto::encode(&C2S::Ping { t: js_sys::Date::now() })
    }

    /// Encodes a lobby command given as JSON, e.g. `{"JoinRoom":{"room":3}}`.
    pub fn encode(json: &str) -> Result<Vec<u8>, JsValue> {
        let msg: C2S = serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(bb_proto::encode(&msg))
    }

    /// Handles a server frame. Game frames are consumed here; lobby frames
    /// come back as JSON for the page.
    pub fn handle_server(&mut self, bytes: &[u8]) -> Option<String> {
        let msg: S2C = bb_proto::decode(bytes)?;
        match msg {
            S2C::Snapshot { ack, round, mut state } => {
                if let Mode::Online(n) = &self.mode {
                    bb_proto::restore(&mut state.tiles, &n.base);
                }
                self.reconcile(ack, round, state);
                None
            }
            S2C::GameStart { you, names, state, round } => {
                self.offsets = vec![(0.0, 0.0); state.players.len()];
                self.ears = sounds::Ears::default();
                self.mode = Mode::Online(Online {
                    base: state.tiles.clone(),
                    st: state,
                    me: you as usize,
                    names,
                    pending: VecDeque::new(),
                    seq: 0,
                    round,
                    seen: 0,
                    unsent: false,
                    done: false,
                });
                Some(serde_json::json!({ "GameStart": { "you": you } }).to_string())
            }
            S2C::Pong { t } => {
                // 0 only kept the WebSocket awake
                if t > 0.0 {
                    self.ping = Some(js_sys::Date::now() - t);
                }
                None
            }
            S2C::Room { room } => {
                if !room.in_game
                    && let Mode::Online(n) = &mut self.mode
                {
                    n.done = true;
                }
                serde_json::to_string(&S2C::Room { room }).ok()
            }
            S2C::LeftRoom => {
                self.stop();
                serde_json::to_string(&S2C::LeftRoom).ok()
            }
            other => serde_json::to_string(&other).ok(),
        }
    }

    /// A summary of the running game for tests and debugging (JSON).
    pub fn debug_json(&self) -> String {
        let (mode, st, me, pending) = match &self.mode {
            Mode::Idle => return r#"{"mode":"idle"}"#.into(),
            Mode::Offline(o) => ("offline", &o.st, 0, 0),
            Mode::Online(n) => ("online", &n.st, n.me, n.pending.len()),
        };
        let players: Vec<_> = st
            .players
            .iter()
            .map(|p| serde_json::json!({ "x": p.x, "y": p.y, "layer": format!("{:?}", p.layer), "digs": p.digs, "dug": p.dug, "alive": p.alive, "trapped": p.trapped, "team": p.team, "skin": p.skin, "mount": p.mount.map(|m| format!("{:?} {} {}", m.kind, m.fuel, m.hits)) }))
            .collect();
        serde_json::json!({
            "mode": mode,
            "tick": st.tick,
            "me": me,
            "phase": format!("{:?}", st.phase),
            "bombs": st.bombs.len(),
            "flames": st.flames.iter().filter(|&&f| f > 0).count(),
            "crates": st.tiles.iter().filter(|&&t| t == bb_sim::Tile::Crate).count(),
            "boss": st.mode.rules().co_op(),
            "wave": st.waves().map_or(0, |w| w.wave),
            "raid": st.raid.map(|r| serde_json::json!({ "t": r.t, "plane": plane_art::PLANES[planes::flying(st)].name })),
            "airdrop": st.airdrop.as_ref().map(|a| serde_json::json!({ "t": a.t, "gifts": a.gifts.len() })),
            "monsters": st.monsters.len(),
            "boss_at": st.monsters.iter().find(|m| m.big()).map(|m| (m.x, m.y, format!("{:?} {:?}", m.act, m.facing), m.hp)),
            "pending": pending,
            "ping": self.ping,
            "players": players,
        })
        .to_string()
    }

    /// Pops one event for the page (JSON), such as `{"Menu":null}`.
    pub fn take_event(&mut self) -> Option<String> {
        self.events.pop_front()
    }
}

/// Hands over the hero sheet (web/assets/heroes.webp) once the page has
/// loaded it. Until then, or without it, heroes are drawn as vectors.
#[wasm_bindgen]
pub fn set_hero_art(img: HtmlImageElement) {
    heroes::set_art(img);
}

/// Picks how blasts look on this screen, one of `render::BLAST_STYLES`
/// (wrapping round): the menu's "Tia nổ", or `blastBuddies.setBlast(n)`.
#[wasm_bindgen]
pub fn set_blast_style(n: usize) {
    render::set_blast_style(n);
}

/// A frame of map `map` with two blasts going off in the middle, `age` ticks
/// after they went off, drawn in blast style `style`, for comparing the
/// styles: `blastBuddies.blastPreview(map, style)` in the console. The page's
/// picture of the map is not in it.
#[wasm_bindgen]
pub fn blast_preview(canvas: &HtmlCanvasElement, map: u8, style: usize, scale: f64, time: f64, age: u8) -> Result<(), JsValue> {
    use bb_sim::{FLAME_CENTER, FLAME_H, FLAME_TICKS, FLAME_V, Tile, W};
    canvas.set_width((render::GAME_W as f64 * scale) as u32);
    canvas.set_height((render::GAME_H as f64 * scale) as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    let doc = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    let mut st = bb_sim::new_game(map, 7, &[PlayerSpec { team: 0, hero: 0, skin: 0 }]);
    st.phase = Phase::Playing;
    st.time_left -= 300; // past the "start!" card
    // a big cross and a smaller one, on cleared floor, at full strength
    for (bx, by, r) in [(11i32, 7i32, 6i32), (17, 3, 3)] {
        let mut burn = |x: i32, y: i32, shape: u8| {
            let c = (y * W + x) as usize;
            st.tiles[c] = Tile::Floor;
            st.items[c] = None;
            st.flames[c] = FLAME_TICKS.saturating_sub(age).max(1);
            st.flame_shape[c] |= shape;
        };
        burn(bx, by, FLAME_CENTER);
        for k in 1..=r {
            burn(bx - k, by, FLAME_H);
            burn(bx + k, by, FLAME_H);
            if by - k >= 0 {
                burn(bx, by - k, FLAME_V);
            }
            if by + k < bb_sim::H {
                burn(bx, by + k, FLAME_V);
            }
        }
    }
    // and one on the upper floor, where the map has one: its rays stop at
    // walls and at the edge of the floor
    if st.levels & bb_sim::Layer::Upper.bit() != 0 {
        let (bx, by, r) = (11i32, 6i32, 3i32);
        let mut burn = |x: i32, y: i32, shape: u8| -> bool {
            let c = bb_sim::lidx(bb_sim::Layer::Upper, x, y);
            if !bb_sim::in_bounds(x, y) || matches!(st.tiles[c], Tile::Wall | Tile::Void) {
                return false;
            }
            st.tiles[c] = Tile::Floor;
            st.items[c] = None;
            st.flames[c] = FLAME_TICKS.saturating_sub(age).max(1);
            st.flame_shape[c] |= shape;
            true
        };
        burn(bx, by, FLAME_CENTER);
        for (dx, dy, shape) in [(1, 0, FLAME_H), (-1, 0, FLAME_H), (0, 1, FLAME_V), (0, -1, FLAME_V)] {
            for k in 1..=r {
                if !burn(bx + dx * k, by + dy * k, shape) {
                    break;
                }
            }
        }
    }
    render::set_blast_style(style);
    let names = ["Bạn".to_string()];
    let view = render::View { st: &st, me: Some(0), names: &names, offsets: &[], time, ping: None, hint: None };
    render::draw(&ctx, render::Layers::new(&doc).as_mut(), &view, &render::Fx::default(), scale);
    Ok(())
}

/// Draws map `map` as a round on it starts, with nobody there but its boss, for
/// the menu's map cards. Returns the board's place in the picture (x, y, width,
/// height) and the point to look at: the boss, or the middle of the board.
#[wasm_bindgen]
pub fn map_picture(canvas: &HtmlCanvasElement, map: u8, scale: f64) -> Result<Vec<f64>, JsValue> {
    canvas.set_width((render::GAME_W as f64 * scale) as u32);
    canvas.set_height((render::GAME_H as f64 * scale) as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    let st = bb_sim::scene(map, 7);
    let time = 1000.0;
    let view = render::View { st: &st, me: None, names: &[], offsets: &[], time, ping: None, hint: None };
    render::draw_scene(&ctx, &view, scale);
    let (x, y) = render::pos(0.0, 0.0);
    let (r, b) = render::pos(bb_sim::W as f64, bb_sim::H as f64);
    let (fx, fy) = match st.monsters.first() {
        Some(m) => render::pos(render::units_to_tiles(m.x), render::units_to_tiles(m.y)),
        None => ((x + r) / 2.0, (y + b) / 2.0),
    };
    Ok([x, y, r - x, b - y, fx, fy].map(|v| v * scale).to_vec())
}

/// Hands over the power-up icon sheet (web/assets/items.webp) once the page
/// has loaded it. Until then, or without it, the icons are drawn as vectors.
#[wasm_bindgen]
pub fn set_item_art(img: HtmlImageElement) {
    render::set_item_art(img);
}

/// Hands over the sheet web/assets/<name>.webp once the page has loaded it.
/// The catalog lists the names under `sheets`. Without a sheet its things are
/// drawn as vectors.
#[wasm_bindgen]
pub fn set_sheet(name: &str, img: HtmlImageElement) {
    sprites::set(name, img);
}

/// Hands over web/assets/bosses/<name>.mesh, unpacked: the boss as a solid model. Without
/// it, or if it is none, it is drawn from flat parts.
#[wasm_bindgen]
pub fn set_model(name: &str, file: &[u8]) -> bool {
    let boss = match name {
        "sandfin" => bb_sim::Boss::Sandfin,
        "spider" => bb_sim::Boss::Spider,
        "fortress" => bb_sim::Boss::Turtle,
        _ => return false,
    };
    mesh::set(boss, file)
}

/// Draws a bomb of skin `skin` into a square canvas for the menus; `scale` is
/// the canvas's pixels per CSS pixel.
#[wasm_bindgen]
pub fn bomb_portrait(canvas: &HtmlCanvasElement, skin: u8, scale: f64) -> Result<(), JsValue> {
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    render::draw_bomb_portrait(&ctx, skin as usize, canvas.width() as f64 / scale, scale);
    Ok(())
}

/// Draws hero `hero` into a square canvas for the menus; `scale` is the
/// canvas's pixels per CSS pixel.
#[wasm_bindgen]
pub fn portrait(canvas: &HtmlCanvasElement, hero: u8, scale: f64) -> Result<(), JsValue> {
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    render::draw_portrait(&ctx, hero as usize, canvas.width() as f64 / scale, scale);
    Ok(())
}

/// Draws every hero in every pose, one row each, for checking the art:
/// `blastBuddies.heroSheet()` in the console. Returns the size it needs.
#[wasm_bindgen]
pub fn hero_sheet(canvas: &HtmlCanvasElement, scale: f64, time: f64) -> Result<Vec<u32>, JsValue> {
    let (w, h) = render::HERO_SHEET;
    canvas.set_width((w * scale) as u32);
    canvas.set_height((h * scale) as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    render::draw_hero_sheet(&ctx, scale, time);
    Ok(vec![canvas.width(), canvas.height()])
}

/// Draws every monster in every pose, for checking the art:
/// `blastBuddies.monsterSheet()` in the console.
#[wasm_bindgen]
pub fn monster_sheet(canvas: &HtmlCanvasElement, scale: f64, time: f64) -> Result<Vec<u32>, JsValue> {
    let (w, h) = render::MONSTER_SHEET;
    canvas.set_width((w * scale) as u32);
    canvas.set_height((h * scale) as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    render::draw_monster_sheet(&ctx, scale, time);
    Ok(vec![canvas.width(), canvas.height()])
}

/// Draws every air raid plane, for checking the art:
/// `blastBuddies.planeSheet()` in the console.
#[wasm_bindgen]
pub fn plane_sheet(canvas: &HtmlCanvasElement, scale: f64, time: f64) -> Result<Vec<u32>, JsValue> {
    let (w, h) = render::PLANE_SHEET;
    canvas.set_width((w * scale) as u32);
    canvas.set_height((h * scale) as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    render::draw_plane_sheet(&ctx, scale, time);
    Ok(vec![canvas.width(), canvas.height()])
}

impl App {
    fn reconcile(&mut self, ack: u32, round: u32, state: State) {
        let Mode::Online(n) = &mut self.mode else { return };
        if round != n.round || state.tick <= n.seen {
            return;
        }
        n.seen = state.tick;
        if n.done {
            n.st = state;
            return;
        }
        while n.pending.front().is_some_and(|&(s, _)| s <= ack) {
            n.pending.pop_front();
        }
        let mut st = state;
        for &(_, input) in &n.pending {
            let inputs = predicted_inputs(&st, n.me, input);
            bb_sim::step(&mut st, &inputs);
        }
        // Keep each player where it was drawn and ease into the corrected
        // position over the next frames.
        for (i, p) in st.players.iter().enumerate() {
            let (Some(old), Some(o)) = (n.st.players.get(i), self.offsets.get_mut(i)) else { continue };
            o.0 += render::units_to_tiles(old.x - p.x);
            o.1 += render::units_to_tiles(old.y - p.y);
            // a jump is not a correction, however short
            if o.0.abs() > 2.0 || o.1.abs() > 2.0 || p.blinks < old.blinks {
                *o = (0.0, 0.0);
            }
        }
        n.st = st;
    }
}
