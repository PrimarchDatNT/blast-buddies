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

/// Cells hit by a bomb at (bx, by): the centre plus rays that stop at walls
/// (excluded) and at crates or bombs (included).
pub fn blast_cells(st: &State, bx: i32, by: i32, range: u8, bomb_cells: &[bool]) -> Vec<usize> {
    let mut out = vec![idx(bx, by)];
    for d in Dir::ALL {
        let (dx, dy) = d.delta();
        for r in 1..=range as i32 {
            let (x, y) = (bx + dx * r, by + dy * r);
            if !in_bounds(x, y) {
                break;
            }
            let c = idx(x, y);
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

/// Ticks until each cell burns (0 = burning now, SAFE = not in any blast),
/// following chain reactions. `extra` adds a hypothetical bomb
/// (tx, ty, range) with a full fuse.
pub fn danger_map(st: &State, extra: Option<(i32, i32, u8)>) -> Vec<u16> {
    let mut bombs: Vec<(i32, i32, u8, u16)> =
        st.bombs.iter().map(|b| (b.tx as i32, b.ty as i32, b.range, b.fuse)).collect();
    if let Some((x, y, r)) = extra {
        bombs.push((x, y, r, FUSE_TICKS));
    }
    let mut at = vec![usize::MAX; CELLS];
    let mut bomb_cells = vec![false; CELLS];
    for (k, b) in bombs.iter().enumerate() {
        at[idx(b.0, b.1)] = k;
        bomb_cells[idx(b.0, b.1)] = true;
    }
    let blasts: Vec<Vec<usize>> = bombs.iter().map(|b| blast_cells(st, b.0, b.1, b.2, &bomb_cells)).collect();
    let mut fuse: Vec<u16> = bombs.iter().map(|b| b.3).collect();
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
    let mut d = vec![SAFE; CELLS];
    for k in 0..bombs.len() {
        for &c in &blasts[k] {
            d[c] = d[c].min(fuse[k]);
        }
    }
    for c in 0..CELLS {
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

/// Cells monsters stand on (`block`), and those plus the cells around
/// them and in a sliding boss's way (`threat`).
fn monster_zones(st: &State) -> (Vec<bool>, Vec<bool>) {
    let mut block = vec![false; CELLS];
    let mut threat = vec![false; CELLS];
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
        // a mole under the ground: keep off the mound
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

fn ticks_per_tile(st: &State, me: usize) -> u32 {
    let s = st.players[me].pace() as u32;
    TILE as u32 / s + 1
}

struct Search {
    dist: Vec<u32>,
    first: Vec<Option<Dir>>,
    order: Vec<usize>,
}

/// Breadth-first search from the bot's cell. `enter(cell, arrival_tick)`
/// decides whether a neighbour may be entered.
fn search(st: &State, me: usize, enter: impl Fn(usize, u32) -> bool) -> Search {
    let (sx, sy) = st.player_tile(me);
    let tpt = ticks_per_tile(st, me);
    let mut s = Search { dist: vec![u32::MAX; CELLS], first: vec![None; CELLS], order: Vec::with_capacity(CELLS) };
    let start = idx(sx, sy);
    s.dist[start] = 0;
    s.order.push(start);
    let mut k = 0;
    while k < s.order.len() {
        let c = s.order[k];
        k += 1;
        let (x, y) = (c as i32 % W, c as i32 / W);
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let (nx, ny) = (x + dx, y + dy);
            if !in_bounds(nx, ny) || st.solid_for(nx, ny, me) {
                continue;
            }
            let n = idx(nx, ny);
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
    let tpt = ticks_per_tile(st, me);
    let s = search(st, me, |n, t| !block[n] && (danger[n] == SAFE || (danger[n] != 0 && t + tpt < danger[n] as u32)));
    let away = s.order.iter().skip(1).find(|&&c| danger[c] == SAFE && !threat[c]);
    away.or_else(|| s.order.iter().skip(1).find(|&&c| danger[c] == SAFE)).and_then(|&c| s.first[c])
}

/// What a bomb at (bx, by) would hit: crates and free enemies. Enemies
/// further than two cells away have time to step aside, so they count only
/// as long as the bot cannot get closer. Nothing at all if a teammate stands
/// in its blast: a bot does not bomb its own side.
fn bomb_value(st: &State, me: usize, bx: i32, by: i32, bomb_cells: &[bool], enemies: &[usize]) -> i32 {
    let cells = blast_cells(st, bx, by, st.players[me].reach(), bomb_cells);
    if teammate_in(st, me, &cells) {
        return 0;
    }
    let mut v = 0;
    for &c in &cells {
        if st.tiles[c] == Tile::Crate {
            v += 10;
        }
        if enemies.contains(&c) {
            let d = (c as i32 % W - bx).abs() + (c as i32 / W - by).abs();
            v += if d <= 2 { 25 } else { 6 };
        }
    }
    v
}

/// Whether a living teammate of `me` (not `me`) stands on one of `cells`.
fn teammate_in(st: &State, me: usize, cells: &[usize]) -> bool {
    let team = st.players[me].team;
    st.players.iter().enumerate().any(|(j, q)| j != me && q.alive && q.team == team && cells.contains(&idx(tile_of(q.x), tile_of(q.y))))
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
    let safe = |d: &Dir| blink_cell(st, me, *d).is_some_and(|(x, y)| danger[idx(x, y)] == SAFE && !block[idx(x, y)]);
    if safe(&p.facing) {
        return Some(Input { blink: !p.input.blink, ..Input::default() });
    }
    Dir::ALL.into_iter().find(safe).map(|d| press(Some(d), false))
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
        let mut cells = vec![false; CELLS];
        for b in &st.bombs {
            cells[idx(b.tx as i32, b.ty as i32)] = true;
        }
        let hit: Vec<usize> = st.bombs.iter().filter(remote).flat_map(|b| blast_cells(st, b.tx as i32, b.ty as i32, b.range, &cells)).collect();
        let on = |x: i32, y: i32| hit.contains(&idx(x, y));
        let clear = !on(tile_of(p.x), tile_of(p.y)) && !teammate_in(st, me, &hit);
        if brain.trigger > 0 {
            brain.trigger -= 1;
            if brain.trigger == 0 && clear {
                return Input { needle: true, ..Input::default() };
            }
        } else if clear {
            let youngest = st.bombs.iter().filter(remote).map(|b| REMOTE_FUSE.saturating_sub(b.fuse)).min().unwrap_or(0);
            let target = if st.mode.rules().co_op() {
                st.monsters.iter().filter(|m| m.solid() && m.hurtable()).flat_map(|m| m.cells()).any(|(x, y)| on(x, y))
            } else {
                st.players.iter().any(|q| q.alive && q.team != p.team && on(tile_of(q.x), tile_of(q.y)))
            };
            if (target && youngest >= REMOTE_AIM_AGE) || youngest >= REMOTE_IDLE_AGE {
                brain.trigger = REACT_MIN + (brain.rand() % REACT_SPREAD as u32) as u16;
            }
        }
    }

    let (tx, ty) = st.player_tile(me);
    let here = idx(tx, ty);
    let danger = danger_map(st, None);
    let team = p.team;
    let boss = st.mode.rules().co_op();
    let mut bomb_cells = vec![false; CELLS];
    for b in &st.bombs {
        bomb_cells[idx(b.tx as i32, b.ty as i32)] = true;
    }
    let (block, threat) = monster_zones(st);
    let enemies: Vec<usize> = if boss {
        st.monsters.iter().filter(|m| m.solid() && m.hurtable()).flat_map(|m| m.cells()).map(|(x, y)| idx(x, y)).collect()
    } else {
        st.players
            .iter()
            .filter(|q| q.alive && q.trapped == 0 && q.team != team)
            .map(|q| idx(tile_of(q.x), tile_of(q.y)))
            .collect()
    };

    if danger[here] != SAFE {
        if let Some(d) = escape(st, me, &danger, &block, &threat) {
            return press(Some(d), false);
        }
        return jump_out(st, me, &danger, &block).unwrap_or_else(|| press(random_step(st, me, brain, None), false));
    }

    let can_bomb = brain.bomb_cooldown == 0
        && !p.input.bomb
        && st.bomb_at(tx, ty).is_none()
        && st.active_bombs(me) < p.bombs as usize;
    if can_bomb && bomb_value(st, me, tx, ty, &bomb_cells, &enemies) > 0 && brain.rand() % 100 < 85 {
        let with_bomb = danger_map(st, Some((tx, ty, p.reach())));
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
    let s = search(st, me, |n, _| danger[n] == SAFE && !threat[n] && st.items[n].or_else(|| gift(n)) != Some(Item::Skull));
    let mut best: Option<(i32, usize)> = None;
    for &c in s.order.iter().skip(1) {
        let mut v = 0;
        if let Some(item) = st.items[c].or_else(|| gift(c)) {
            v += item_value(p, item);
        }
        for (j, q) in st.players.iter().enumerate() {
            if j == me || !q.alive || idx(tile_of(q.x), tile_of(q.y)) != c {
                continue;
            }
            if q.trapped > 0 {
                v += if q.team == team { 70 } else { 80 };
            } else if q.team != team {
                v += 4;
            }
        }
        if can_bomb {
            v += bomb_value(st, me, c as i32 % W, c as i32 / W, &bomb_cells, &enemies);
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
            let (x, y) = (c as i32 % W, c as i32 / W);
            let d = enemies.iter().map(|&e| (e as i32 % W - x).abs() + (e as i32 / W - y).abs()).min().unwrap_or(0);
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
        .map(|q| idx(tile_of(q.x), tile_of(q.y)))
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
    let open: Vec<Dir> = Dir::ALL
        .into_iter()
        .filter(|d| {
            let (dx, dy) = d.delta();
            let (x, y) = (tx + dx, ty + dy);
            !st.solid_for(x, y, me) && danger.is_none_or(|dm| dm[idx(x, y)] == SAFE && st.items[idx(x, y)] != Some(Item::Skull))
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
