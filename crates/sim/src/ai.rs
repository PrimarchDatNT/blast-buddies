//! Bot players. A bot reads the state and produces the same `Input` a
//! human would; only the authority (server, or the browser in offline
//! mode) runs it.
//!
//! Each tick a bot: escapes if its cell is in a coming blast; otherwise
//! bombs when it stands where a bomb hits something, no teammate stands in
//! its blast, and it can still reach a safe cell; otherwise walks toward the
//! best target it can reach without entering a blast zone (items, bubbles
//! to pop or rescue, bombing spots). In the boss mode the monsters are the
//! enemies, every player is a teammate, and bots keep a cell away from the
//! monsters. Remote bombs it sets off like a person would: not the moment
//! they are down, and a reaction time after it sees its chance.

use crate::*;

/// A remote bomb lies this long before a bot sets it off at someone, and
/// this long before it does so with nobody about (to clear crates and get
/// the bomb back).
pub const REMOTE_AIM_AGE: u16 = 40;
pub const REMOTE_IDLE_AGE: u16 = 100;
/// Ticks from a bot seeing its chance to its pressing the key, at least the
/// first and up to the first plus the second: a person's reaction, so a
/// quick player can still step out of the blast.
pub const REACT_MIN: u16 = 14;
pub const REACT_SPREAD: u16 = 24;

/// `danger_map` value of a cell no blast reaches.
pub const SAFE: u16 = u16::MAX;

#[derive(Clone, Debug)]
pub struct Brain {
    rng: u64,
    bomb_cooldown: u16,
    needle_wait: u16,
    wander: Option<Dir>,
    wander_left: u16,
    /// Ticks until it presses the key to set off its remote bombs; 0 when it
    /// has not decided to.
    trigger: u16,
}

impl Brain {
    pub fn new(seed: u64) -> Self {
        Brain { rng: splitmix(seed), bomb_cooldown: 0, needle_wait: 0, wander: None, wander_left: 0, trigger: 0 }
    }

    fn rand(&mut self) -> u32 {
        rand_next(&mut self.rng)
    }
}

/// Cells (`lidx`) hit by a bomb on `layer` at (bx, by): the centre plus rays
/// that stop at walls and gaps (excluded) and at crates or bombs (included).
pub fn blast_cells(st: &State, layer: Layer, bx: i32, by: i32, range: u8, bomb_cells: &[bool]) -> Vec<usize> {
    let mut out = vec![lidx(layer, bx, by)];
    for d in Dir::ALL {
        let (dx, dy) = d.delta();
        for r in 1..=range as i32 {
            let (x, y) = (bx + dx * r, by + dy * r);
            if !in_bounds(x, y) {
                break;
            }
            let c = lidx(layer, x, y);
            match st.tiles[c] {
                Tile::Wall | Tile::Void => break,
                Tile::Crate => {
                    out.push(c);
                    break;
                }
                Tile::Floor | Tile::Stairs | Tile::Hole => {
                    out.push(c);
                    if bomb_cells[c] {
                        break;
                    }
                }
            }
        }
    }
    out
}

/// Ticks until each cell of each layer (`lidx`) burns (0 = burning now,
/// SAFE = not in any blast), following chain reactions. `extra` adds a
/// hypothetical bomb (layer, tx, ty, range) with a full fuse.
pub fn danger_map(st: &State, extra: Option<(Layer, i32, i32, u8)>) -> Vec<u16> {
    let mut bombs: Vec<(Layer, i32, i32, u8, u16)> =
        st.bombs.iter().map(|b| (b.layer, b.tx as i32, b.ty as i32, b.range, b.fuse)).collect();
    if let Some((layer, x, y, r)) = extra {
        bombs.push((layer, x, y, r, FUSE_TICKS));
    }
    let mut at = vec![usize::MAX; LAYERS * CELLS];
    let mut bomb_cells = vec![false; LAYERS * CELLS];
    for (k, b) in bombs.iter().enumerate() {
        at[lidx(b.0, b.1, b.2)] = k;
        bomb_cells[lidx(b.0, b.1, b.2)] = true;
    }
    let blasts: Vec<Vec<usize>> = bombs.iter().map(|b| blast_cells(st, b.0, b.1, b.2, b.3, &bomb_cells)).collect();
    let mut fuse: Vec<u16> = bombs.iter().map(|b| b.4).collect();
    loop {
        let mut changed = false;
        for k in 0..bombs.len() {
            for &c in &blasts[k] {
                let j = at[c];
                if j != usize::MAX && fuse[j] > fuse[k] {
                    fuse[j] = fuse[k];
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut d = vec![SAFE; LAYERS * CELLS];
    for k in 0..bombs.len() {
        for &c in &blasts[k] {
            d[c] = d[c].min(fuse[k]);
        }
    }
    for c in 0..st.flames.len() {
        if st.flames[c] > 0 {
            d[c] = 0;
        }
    }
    if let Some(r) = st.raid {
        for (x, y, k, _) in r.targets() {
            let lands = Raid::lands(k);
            if lands > r.t {
                let c = idx(x, y);
                d[c] = d[c].min(lands - r.t);
            }
        }
    }
    for m in &st.monsters {
        match m.act {
            Act::Stomp(t) => {
                for (c, _) in monsters::stomp_cells(st, m) {
                    d[c] = d[c].min(t);
                }
            }
            Act::Frost { t, .. } => {
                for (c, r) in monsters::frost_cells(st, m) {
                    let at = monsters::spike_at(r);
                    if t + 1 < at + monsters::SPIKE_TICKS {
                        d[c] = d[c].min(at.saturating_sub(t));
                    }
                }
            }
            Act::Pounce { t, to: (x, y), .. } | Act::Rise { t, to: (x, y) } => {
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let c = idx(x as i32 + i, y as i32 + j);
                    d[c] = d[c].min(t);
                }
            }
            Act::Zap { t, .. } if t < monsters::ZAP_CHARGE => {
                for (c, _) in monsters::zap_cells(st, m) {
                    d[c] = d[c].min(monsters::ZAP_CHARGE - t);
                }
            }
            Act::Spray { t, .. } => {
                for c in monsters::spray_cells(st, m) {
                    d[c] = d[c].min(monsters::SPRAY_CHARGE.saturating_sub(t));
                }
            }
            _ => {}
        }
    }
    d
}

/// Cells a web lies on or comes down on, once there has been time to see it.
fn web_cells(st: &State) -> Vec<bool> {
    let mut on = vec![false; LAYERS * CELLS];
    for w in st.webs.iter().filter(|w| w.fly as u16 + REACT_MIN <= WEB_FLY as u16) {
        on[w.cell()] = true;
    }
    on
}

/// Cells monsters stand on (`block`), and those plus the cells around
/// them (two deep round a storm) and in a sliding boss's way (`threat`).
fn monster_zones(st: &State) -> (Vec<bool>, Vec<bool>) {
    let mut block = vec![false; LAYERS * CELLS];
    let mut threat = vec![false; LAYERS * CELLS];
    let mark = |x: i32, y: i32, threat: &mut Vec<bool>| {
        if in_bounds(x, y) {
            threat[idx(x, y)] = true;
        }
    };
    for m in &st.monsters {
        // it touches a little beyond the cells it lands on
        if let Act::Pounce { to: (x, y), .. } | Act::Rise { to: (x, y), .. } = m.act {
            for (dx, dy) in [(0, -1), (1, -1), (-1, 0), (2, 0), (-1, 1), (2, 1), (0, 2), (1, 2)] {
                mark(x as i32 + dx, y as i32 + dy, &mut threat);
            }
        }
    }
    for m in st.monsters.iter().filter(|m| m.alive() && !m.airborne()) {
        // a digger under the ground: keep off the spot over it
        if m.underground() {
            let (x, y) = (tile_of(m.x), tile_of(m.y));
            for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                mark(x + dx, y + dy, &mut threat);
            }
            continue;
        }
        let cells = m.cells();
        for &(x, y) in &cells {
            block[idx(x, y)] = true;
            for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                mark(x + dx, y + dy, &mut threat);
            }
        }
        if matches!(m.act, Act::Storm(_)) {
            for &(x, y) in &cells {
                for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    mark(x + dx, y + dy, &mut threat);
                }
            }
        }
        if matches!(m.act, Act::Spin(_) | Act::Slide) {
            let (dx, dy) = m.facing.delta();
            for &(x, y) in &cells {
                for s in 1..W {
                    let (x, y) = (x + dx * s, y + dy * s);
                    if st.tile(x, y) == Tile::Wall {
                        break;
                    }
                    mark(x, y, &mut threat);
                }
            }
        }
    }
    (block, threat)
}

/// The column and row of a cell of any layer.
fn cell_xy(c: usize) -> (i32, i32) {
    let g = (c % CELLS) as i32;
    (g % W, g / W)
}

/// The cell (`lidx`) player `p` stands on.
fn cell_of(p: &Player) -> usize {
    lidx(p.layer, tile_of(p.x), tile_of(p.y))
}

fn ticks_per_tile(st: &State, me: usize) -> u32 {
    let s = st.players[me].pace() as u32;
    TILE as u32 / s + 1
}

struct Search {
    dist: Vec<u32>,
    first: Vec<Option<Dir>>,
    order: Vec<usize>,
}

/// Breadth-first search from the bot's cell over the cells of every layer
/// (`lidx`): a step goes to the next cell of the same layer, and onto stairs
/// or into a hole on to the layer they lead to. Flying, it goes over walls,
/// crates and bombs and stays on its layer, but only into cells it can stand
/// in once its tank is nearly dry. `enter(cell, arrival_tick)` decides
/// whether a neighbour may be entered.
fn search(st: &State, me: usize, enter: impl Fn(usize, u32) -> bool) -> Search {
    let (sx, sy) = st.player_tile(me);
    let tpt = ticks_per_tile(st, me);
    let fuel = st.players[me].fuel() as u32;
    let mut s = Search { dist: vec![u32::MAX; LAYERS * CELLS], first: vec![None; LAYERS * CELLS], order: Vec::with_capacity(CELLS) };
    let start = lidx(st.players[me].layer, sx, sy);
    s.dist[start] = 0;
    s.order.push(start);
    let mut k = 0;
    while k < s.order.len() {
        let c = s.order[k];
        k += 1;
        let layer = Layer::of(c);
        let (x, y) = cell_xy(c);
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let (nx, ny) = (x + dx, y + dy);
            if !in_bounds(nx, ny) {
                continue;
            }
            let arrive = (s.dist[c] + 1) * tpt;
            let n = if arrive + 4 * tpt < fuel {
                // surely up in the air, with the tank to get on: over anything
                lidx(layer, nx, ny)
            } else if arrive < fuel + tpt {
                // up or down by then, it cannot tell: only onto the floor of
                // its own layer (off stairs or a hole up in the air it would go
                // over the next cell, not to the other layer); over a bomb it
                // flies, and coming down on one it is set beside it (`land`)
                if !walkable(st.tile_at(layer, nx, ny)) {
                    continue;
                }
                lidx(layer, nx, ny)
            } else {
                // off stairs or a hole, a step may go onto either layer they join
                let here = st.tile_at(layer, x, y);
                let other = if matches!(here, Tile::Stairs | Tile::Hole) { led_to(here, layer) } else { layer };
                if st.solid_on(layer, nx, ny, me) && st.solid_on(other, nx, ny, me) {
                    continue;
                }
                lidx(st.step_layer(layer, (x, y), (nx, ny)), nx, ny)
            };
            if s.dist[n] != u32::MAX || !enter(n, (s.dist[c] + 1) * tpt) {
                continue;
            }
            s.dist[n] = s.dist[c] + 1;
            s.first[n] = if c == start { Some(d) } else { s.first[c] };
            s.order.push(n);
        }
    }
    s
}

/// First step toward the nearest cell outside every blast, passing only
/// through cells it leaves before they burn and around monsters; a cell
/// away from monsters if there is one.
fn escape(st: &State, me: usize, danger: &[u16], block: &[bool], threat: &[bool]) -> Option<Dir> {
    let webs = web_cells(st);
    let on_foot = !st.players[me].flying();
    // through a web only if there is no other way: it would be held there
    let clear = flee(st, me, danger, threat, |n| block[n] || on_foot && webs[n]);
    clear.or_else(|| if st.webs.is_empty() { None } else { flee(st, me, danger, threat, |n| block[n]) })
}

/// `escape` that goes into no cell `shut` tells.
fn flee(st: &State, me: usize, danger: &[u16], threat: &[bool], shut: impl Fn(usize) -> bool) -> Option<Dir> {
    let tpt = ticks_per_tile(st, me);
    let s = search(st, me, |n, t| !shut(n) && (danger[n] == SAFE || (danger[n] != 0 && t + tpt < danger[n] as u32)));
    // one it can stand in: flying, it may pass over the rest
    let safe = |c: usize| danger[c] == SAFE && stands(st, c);
    let away = s.order.iter().skip(1).find(|&&c| safe(c) && !threat[c]);
    away.or_else(|| s.order.iter().skip(1).find(|&&c| safe(c))).and_then(|&c| s.first[c])
}

/// Whether one can stand in cell `c` (`lidx`) on foot: what a flying bot
/// heads for.
fn stands(st: &State, c: usize) -> bool {
    walkable(st.tiles[c])
}

/// What a bomb at (bx, by) would hit: crates and free enemies. Enemies
/// further than two cells away have time to step aside, so they count only
/// as long as the bot cannot get closer. Nothing at all if a teammate stands
/// in its blast: a bot does not bomb its own side.
fn bomb_value(st: &State, me: usize, at: usize, bomb_cells: &[bool], enemies: &[usize]) -> i32 {
    let (bx, by) = cell_xy(at);
    let cells = blast_cells(st, Layer::of(at), bx, by, st.players[me].reach(), bomb_cells);
    if teammate_in(st, me, &cells) {
        return 0;
    }
    let mut v = 0;
    for &c in &cells {
        if st.tiles[c] == Tile::Crate {
            v += 10;
        }
        if enemies.contains(&c) {
            let (x, y) = cell_xy(c);
            let d = (x - bx).abs() + (y - by).abs();
            v += if d <= 2 { 25 } else { 6 };
        }
    }
    v
}

/// Whether a living teammate of `me` (not `me`) stands on one of `cells`.
fn teammate_in(st: &State, me: usize, cells: &[usize]) -> bool {
    let team = st.players[me].team;
    st.players.iter().enumerate().any(|(j, q)| j != me && q.alive && q.team == team && cells.contains(&cell_of(q)))
}

fn press(dir: Option<Dir>, bomb: bool) -> Input {
    Input { dir, bomb, ..Input::default() }
}

/// The input bot `me` gives this tick. Under a curse that turns its keys round
/// it presses the opposite ones.
pub fn think(st: &State, me: usize, brain: &mut Brain) -> Input {
    let mut input = decide(st, me, brain);
    if st.players[me].alive && st.players[me].dizzy > 0 {
        input.dir = input.dir.map(Dir::opposite);
    }
    input
}

/// What a power-up is worth to `p`, in the points `decide` weighs targets by.
fn item_value(p: &Player, item: Item) -> i32 {
    match item {
        Item::Skull => 0,
        Item::BombUp if p.bombs >= MAX_BOMBS => 0,
        Item::RangeUp if p.range >= MAX_RANGE => 0,
        Item::SpeedUp if p.speed >= MAX_SPEED => 0,
        Item::Needle if p.needles >= MAX_NEEDLES => 0,
        // a ride with no more tank and no more hits than the one it is on
        _ if item.mount().is_some_and(|k| p.mount.is_some_and(|m| m.fuel >= k.spec().fuel && m.hits >= k.spec().hits)) => 0,
        _ => 40,
    }
}

/// With no way out of a blast on foot: turns to where a jump ends in safety,
/// then jumps.
fn jump_out(st: &State, me: usize, danger: &[u16], block: &[bool]) -> Option<Input> {
    let p = &st.players[me];
    if p.blinks == 0 || p.trapped > 0 {
        return None;
    }
    let layer = p.layer;
    let safe = |d: &Dir| blink_cell(st, me, *d).is_some_and(|(x, y)| danger[lidx(layer, x, y)] == SAFE && !block[lidx(layer, x, y)]);
    if safe(&p.facing) {
        return Some(Input { blink: !p.input.blink, ..Input::default() });
    }
    Dir::ALL.into_iter().find(safe).map(|d| press(Some(d), false))
}

/// With no way out of a blast on foot nor by a jump: into the ground.
fn dig_in(st: &State, me: usize) -> Option<Input> {
    let p = &st.players[me];
    p.can_dig().then(|| Input { dig: !p.input.dig, ..Input::default() })
}

/// Under the ground: to the nearest cell it can come up in with no blast,
/// monster or skull about, nothing being in its way down there, and up. While
/// there is none it stays where it is.
fn come_up(st: &State, me: usize, danger: &[u16], threat: &[bool]) -> Input {
    let (tx, ty) = st.player_tile(me);
    let fine = |&(x, y): &(i32, i32)| {
        let c = idx(x, y);
        walkable(st.tiles[c]) && danger[c] == SAFE && !threat[c] && st.items[c] != Some(Item::Skull) && st.bomb_at(x, y).is_none()
    };
    let far = |&(x, y): &(i32, i32)| (x - tx).abs() + (y - ty).abs();
    let Some((x, y)) = (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).filter(fine).min_by_key(far) else {
        return Input::default();
    };
    if (x, y) == (tx, ty) {
        return Input { dig: !st.players[me].input.dig, ..Input::default() };
    }
    press(Dir::ALL.into_iter().find(|d| d.delta() == if x != tx { ((x - tx).signum(), 0) } else { (0, (y - ty).signum()) }), false)
}

/// The way bot `me` wants to go this tick, and what it wants to do.
fn decide(st: &State, me: usize, brain: &mut Brain) -> Input {
    let p = &st.players[me];
    if !matches!(st.phase, Phase::Playing) {
        return Input::default();
    }
    if !p.alive {
        return press(drift(p, brain), false);
    }
    brain.bomb_cooldown = brain.bomb_cooldown.saturating_sub(1);

    if p.trapped > 0 {
        if p.needles > 0 {
            brain.needle_wait += 1;
            if brain.needle_wait > 40 && !p.input.needle {
                brain.needle_wait = 0;
                return Input { needle: true, ..Input::default() };
            }
        }
        return Input::default();
    }
    brain.needle_wait = 0;

    // Remote bombs: once ours have lain a while and catch an enemy (or have
    // lain long with nobody about), press the key a reaction time later,
    // then even if the enemy has stepped away; never while they would catch
    // us or a teammate.
    let remote = |b: &&Bomb| b.owner as usize == me && b.remote && b.fly == 0;
    if !p.remote || !st.bombs.iter().any(|b| remote(&b)) {
        brain.trigger = 0;
    } else if !p.input.needle {
        let mut cells = vec![false; LAYERS * CELLS];
        for b in &st.bombs {
            cells[lidx(b.layer, b.tx as i32, b.ty as i32)] = true;
        }
        let hit: Vec<usize> =
            st.bombs.iter().filter(remote).flat_map(|b| blast_cells(st, b.layer, b.tx as i32, b.ty as i32, b.range, &cells)).collect();
        let on = |c: usize| hit.contains(&c);
        let clear = !on(cell_of(p)) && !teammate_in(st, me, &hit);
        if brain.trigger > 0 {
            brain.trigger -= 1;
            if brain.trigger == 0 && clear {
                return Input { needle: true, ..Input::default() };
            }
        } else if clear {
            let youngest = st.bombs.iter().filter(remote).map(|b| REMOTE_FUSE.saturating_sub(b.fuse)).min().unwrap_or(0);
            let target = if st.mode.rules().co_op() {
                st.monsters.iter().filter(|m| m.solid() && m.hurtable()).flat_map(|m| m.cells()).any(|(x, y)| on(idx(x, y)))
            } else {
                st.players.iter().any(|q| q.alive && q.team != p.team && on(cell_of(q)))
            };
            if (target && youngest >= REMOTE_AIM_AGE) || youngest >= REMOTE_IDLE_AGE {
                brain.trigger = REACT_MIN + (brain.rand() % REACT_SPREAD as u32) as u16;
            }
        }
    }

    let (tx, ty) = st.player_tile(me);
    let here = cell_of(p);
    let danger = danger_map(st, None);
    let team = p.team;
    let boss = st.mode.rules().co_op();
    let mut bomb_cells = vec![false; LAYERS * CELLS];
    for b in &st.bombs {
        bomb_cells[lidx(b.layer, b.tx as i32, b.ty as i32)] = true;
    }
    let (block, threat) = monster_zones(st);
    if p.burrowing() {
        return come_up(st, me, &danger, &threat);
    }
    let enemies: Vec<usize> = if boss {
        st.monsters.iter().filter(|m| m.solid() && m.hurtable()).flat_map(|m| m.cells()).map(|(x, y)| idx(x, y)).collect()
    } else {
        st.players
            .iter()
            .filter(|q| q.alive && q.trapped == 0 && q.team != team)
            .map(cell_of)
            .collect()
    };

    // flying over what it cannot stand in: down into the nearest cell it
    // can (a safe one if it can), before anything else once the tank holds
    // little more than the way there
    if p.flying() && !stands(st, here) {
        let tpt = ticks_per_tile(st, me);
        let down = search(st, me, |n, _| !block[n]);
        // a cell with no bomb in it first: it cannot come down on one
        let free = |c: usize| st.bomb_on(Layer::of(c), cell_xy(c).0, cell_xy(c).1).is_none_or(|k| st.bombs[k].pass & (1 << me) != 0);
        let stand = |safe: bool, clear: bool| {
            down.order.iter().copied().find(|&c| stands(st, c) && (!safe || danger[c] == SAFE) && (!clear || free(c)))
        };
        if let Some(c) = stand(true, true).or_else(|| stand(true, false)).or_else(|| stand(false, false))
            && (down.dist[c] + 5) * tpt >= p.fuel() as u32
        {
            return press(down.first[c], false);
        }
    }
    if danger[here] != SAFE {
        if let Some(d) = escape(st, me, &danger, &block, &threat) {
            return press(Some(d), false);
        }
        return jump_out(st, me, &danger, &block).or_else(|| dig_in(st, me)).unwrap_or_else(|| press(random_step(st, me, brain, None), false));
    }

    let can_bomb = brain.bomb_cooldown == 0
        && !p.input.bomb
        && st.tile_at(p.layer, tx, ty) == Tile::Floor
        && st.bomb_on(p.layer, tx, ty).is_none()
        && st.active_bombs(me) < p.bombs as usize;
    if can_bomb && bomb_value(st, me, here, &bomb_cells, &enemies) > 0 && brain.rand() % 100 < 85 {
        let with_bomb = danger_map(st, Some((p.layer, tx, ty, p.reach())));
        if let Some(d) = escape(st, me, &with_bomb, &block, &threat) {
            brain.bomb_cooldown = 20;
            return press(Some(d), true);
        }
    }
    if threat[here]
        && let Some(d) = escape(st, me, &danger, &block, &threat)
    {
        return press(Some(d), false);
    }

    // Walk toward the best target reachable without entering a blast zone or
    // stepping on a skull. A gift on its parachute counts as lying there, and
    // is waited for.
    let gift = |c: usize| st.airdrop.as_ref().and_then(|a| a.falling(c)).map(|(item, _)| item);
    if gift(here).is_some_and(|item| item_value(p, item) > 0) {
        return Input::default();
    }
    let webs = web_cells(st);
    let on_foot = !p.flying();
    let s = search(st, me, |n, _| danger[n] == SAFE && !threat[n] && !(on_foot && webs[n]) && st.items[n].or_else(|| gift(n)) != Some(Item::Skull));
    let mut best: Option<(i32, usize)> = None;
    for &c in s.order.iter().skip(1).filter(|&&c| stands(st, c)) {
        let mut v = 0;
        if let Some(item) = st.items[c].or_else(|| gift(c)) {
            v += item_value(p, item);
        }
        for (j, q) in st.players.iter().enumerate() {
            if j == me || !q.alive || cell_of(q) != c {
                continue;
            }
            if q.trapped > 0 {
                v += if q.team == team { 70 } else { 80 };
            } else if q.team != team {
                v += 4;
            }
        }
        // bombs go on plain floor only
        if can_bomb && st.tiles[c] == Tile::Floor {
            v += bomb_value(st, me, c, &bomb_cells, &enemies);
        }
        if v == 0 {
            continue;
        }
        let score = v * 4 - s.dist[c] as i32 * 6;
        if best.is_none_or(|(b, _)| score > b) {
            best = Some((score, c));
        }
    }
    if let Some((_, c)) = best {
        return press(s.first[c], false);
    }
    // Boss mode: close in on the monsters, two cells off.
    if boss && !enemies.is_empty() {
        let gap = |c: usize| {
            let (x, y) = cell_xy(c);
            let d = enemies.iter().map(|&e| cell_xy(e)).map(|(ex, ey)| (ex - x).abs() + (ey - y).abs()).min().unwrap_or(0);
            ((d - 2).abs(), s.dist[c])
        };
        if let Some(&c) = s.order.iter().min_by_key(|&&c| gap(c))
            && c != here
        {
            return press(s.first[c], false);
        }
    }
    // Nothing to do nearby: drift toward the nearest enemy, else wander.
    let enemy = st
        .players
        .iter()
        .filter(|q| q.alive && q.team != team)
        .map(cell_of)
        .find(|&c| s.dist[c] != u32::MAX);
    if let Some(c) = enemy.filter(|&c| c != here) {
        return press(s.first[c], false);
    }
    press(random_step(st, me, brain, Some(&danger)), false)
}

/// Where a dead bot's ghost flies: now this way, now that, with a rest in
/// between, and never on against the edge of the board.
fn drift(p: &Player, brain: &mut Brain) -> Option<Dir> {
    let ahead = |d: Dir| {
        let (dx, dy) = d.delta();
        in_bounds(tile_of(p.x) + dx, tile_of(p.y) + dy)
    };
    if brain.wander_left == 0 || brain.wander.is_some_and(|d| !ahead(d)) {
        let ways: Vec<Dir> = Dir::ALL.into_iter().filter(|&d| ahead(d)).collect();
        let rest = brain.rand() % 4 == 0;
        brain.wander = (!rest).then(|| ways[brain.rand() as usize % ways.len()]);
        brain.wander_left = 30 + (brain.rand() % 70) as u16;
    }
    brain.wander_left -= 1;
    brain.wander
}

/// A wandering step; with `danger`, only into cells outside every blast.
fn random_step(st: &State, me: usize, brain: &mut Brain, danger: Option<&[u16]>) -> Option<Dir> {
    let (tx, ty) = st.player_tile(me);
    let layer = st.players[me].layer;
    let open: Vec<Dir> = Dir::ALL
        .into_iter()
        .filter(|d| {
            let (dx, dy) = d.delta();
            let (x, y) = (tx + dx, ty + dy);
            // past stairs or a hole is the other layer
            let c = || lidx(st.step_layer(layer, (tx, ty), (x, y)), x, y);
            // flying, only where it could come down
            let under = !st.players[me].flying() || walkable(st.tile_at(layer, x, y));
            let webbed = || !st.webs.is_empty() && web_cells(st)[c()];
            !st.solid_for(x, y, me) && under && danger.is_none_or(|dm| dm[c()] == SAFE && st.items[c()] != Some(Item::Skull) && !webbed())
        })
        .collect();
    if open.is_empty() {
        return None;
    }
    if brain.wander_left == 0 || !brain.wander.is_some_and(|d| open.contains(&d)) {
        brain.wander = Some(open[brain.rand() as usize % open.len()]);
        brain.wander_left = 20 + (brain.rand() % 40) as u16;
    }
    brain.wander_left -= 1;
    brain.wander
}
