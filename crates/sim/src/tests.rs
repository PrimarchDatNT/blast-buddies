use super::*;

/// An open board with players on the given cells, already playing.
fn board(players: &[(i32, i32, u8)]) -> State {
    let specs: Vec<PlayerSpec> = players.iter().map(|&(_, _, team)| PlayerSpec { team, hero: 0, skin: 0 }).collect();
    let mut st = new_game(maps::first(Mode::Battle), 7, &specs);
    st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
    for (p, &(x, y, _)) in st.players.iter_mut().zip(players) {
        p.x = center(x);
        p.y = center(y);
    }
    st.phase = Phase::Playing;
    st
}

fn hold(st: &mut State, me: usize, input: Input, ticks: u32) {
    for _ in 0..ticks {
        let mut inputs = vec![Input::default(); st.players.len()];
        inputs[me] = input;
        step(st, &inputs);
    }
}

fn go(d: Dir) -> Input {
    Input { dir: Some(d), ..Input::default() }
}

const BOMB: Input = Input { dir: None, bomb: true, needle: false };
const IDLE: Input = Input { dir: None, bomb: false, needle: false };

#[test]
fn input_bytes_round_trip() {
    for b in 0..32u8 {
        let i = Input::from_byte(b);
        if b & 7 <= 4 {
            assert_eq!(i.to_byte(), b);
        }
    }
}

#[test]
fn walls_stop_movement_at_the_cell_centre() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.tiles[idx(4, 2)] = Tile::Wall;
    hold(&mut st, 0, go(Dir::Right), 120);
    assert_eq!((st.players[0].x, st.players[0].y), (center(3), center(2)));
}

#[test]
fn board_edges_stop_movement() {
    let mut st = board(&[(1, 0, 0), (12, 10, 1)]);
    hold(&mut st, 0, go(Dir::Up), 30);
    hold(&mut st, 0, go(Dir::Left), 60);
    assert_eq!((st.players[0].x, st.players[0].y), (center(0), center(0)));
}

#[test]
fn turning_slides_to_the_lane_then_moves() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.players[0].y = center(2) + 200;
    hold(&mut st, 0, go(Dir::Right), 40);
    assert_eq!(st.players[0].y, center(2));
    assert!(st.players[0].x > center(3));
}

#[test]
fn corner_assist_slides_toward_the_open_lane() {
    // Wall straight ahead, open cell diagonally below: the player, slightly
    // below its lane centre, is guided down into the lower lane.
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.tiles[idx(3, 2)] = Tile::Wall;
    st.players[0].y = center(2) + 300;
    hold(&mut st, 0, go(Dir::Right), 60);
    assert_eq!(st.players[0].y, center(3));
    assert!(st.players[0].x > center(3));
}

#[test]
fn bombs_explode_break_crates_and_chain() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.tiles[idx(2, 5)] = Tile::Crate;
    st.tiles[idx(6, 2)] = Tile::Crate;
    hold(&mut st, 0, BOMB, 1);
    assert_eq!(st.bombs.len(), 1);
    // Second bomb two cells right, within range of the first.
    hold(&mut st, 0, go(Dir::Right), 40);
    st.players[0].x = center(4);
    st.players[0].bombs = 2;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, BOMB, 1);
    assert_eq!(st.bombs.len(), 2);
    // Walk away and wait for the first fuse.
    st.players[0].x = center(10);
    st.players[0].y = center(10);
    let mut waited = 0;
    while st.bombs.len() == 2 {
        hold(&mut st, 0, IDLE, 1);
        waited += 1;
        assert!(waited <= FUSE_TICKS, "first bomb never went off");
    }
    assert!(st.bombs.is_empty(), "the second bomb should go off with the first");
    assert_eq!(st.tiles[idx(6, 2)], Tile::Floor, "chained bomb breaks the crate in its range");
    assert_eq!(st.tiles[idx(2, 5)], Tile::Crate, "range 2 does not reach three cells");
    assert!(st.flames[idx(3, 2)] > 0);
}

#[test]
fn a_bomb_blocks_others_but_not_the_player_standing_on_it() {
    let mut st = board(&[(2, 2, 0), (5, 2, 1)]);
    hold(&mut st, 0, BOMB, 1);
    hold(&mut st, 0, go(Dir::Right), 30);
    assert!(st.players[0].x > center(2) + HALF, "owner walks off its bomb");
    hold(&mut st, 0, go(Dir::Left), 30);
    assert_eq!(st.players[0].x, center(3), "but cannot walk back onto it");
}

#[test]
fn flames_trap_and_enemies_pop() {
    let mut st = board(&[(2, 2, 0), (4, 2, 1)]);
    st.players[0].range = 3;
    hold(&mut st, 0, BOMB, 1);
    st.players[0].x = center(2);
    st.players[0].y = center(6);
    hold(&mut st, 0, IDLE, FUSE_TICKS as u32);
    assert!(st.players[1].trapped > 0);
    // Owner walks up to the bubble and pops it.
    st.players[0].x = center(4);
    st.players[0].y = center(4);
    hold(&mut st, 0, IDLE, FLAME_TICKS as u32);
    hold(&mut st, 0, go(Dir::Up), 40);
    assert!(!st.players[1].alive);
    assert!(matches!(st.phase, Phase::Over { winner: Some(0), .. }));
}

#[test]
fn teammates_rescue_and_needles_free() {
    let mut st = board(&[(2, 2, 0), (8, 8, 0), (12, 12, 1)]);
    st.players[0].trapped = 100;
    st.players[1].x = center(2);
    st.players[1].y = center(3);
    hold(&mut st, 1, go(Dir::Up), 20);
    assert_eq!(st.players[0].trapped, 0);
    assert!(st.players[0].alive && st.players[0].invuln > 0);

    st.players[1].trapped = 100;
    st.players[1].needles = 1;
    hold(&mut st, 1, Input { needle: true, ..IDLE }, 1);
    assert_eq!(st.players[1].trapped, 0);
    assert_eq!(st.players[1].needles, 0);
}

#[test]
fn bubbles_burst_after_their_time() {
    let mut st = board(&[(2, 2, 0), (12, 12, 1)]);
    st.players[0].trapped = TRAP_TICKS;
    hold(&mut st, 0, IDLE, TRAP_TICKS as u32);
    assert!(!st.players[0].alive);
    assert!(matches!(st.phase, Phase::Over { winner: Some(1), .. }));
}

/// The maps of a mode in turn, one per seed.
fn nth_map(mode: Mode, seed: u64) -> u8 {
    let of_mode: Vec<u8> = (0..maps::MAPS.len() as u8).filter(|&m| maps::get(m).mode == mode).collect();
    of_mode[seed as usize % of_mode.len()]
}

fn bot_match(seed: u64, n: usize) -> State {
    let specs: Vec<PlayerSpec> = (0..n).map(|i| PlayerSpec { team: i as u8, hero: i as u8, skin: 0 }).collect();
    let mut st = new_game(nth_map(Mode::Battle, seed), seed, &specs);
    let mut brains: Vec<ai::Brain> = (0..n).map(|i| ai::Brain::new(seed * 31 + i as u64)).collect();
    while !matches!(st.phase, Phase::Over { .. }) {
        let inputs: Vec<Input> = (0..n).map(|i| ai::think(&st, i, &mut brains[i])).collect();
        step(&mut st, &inputs);
    }
    st
}

#[test]
fn bot_matches_are_deterministic() {
    let a = bot_match(42, 4);
    let b = bot_match(42, 4);
    assert_eq!(postcard::to_allocvec(&a).unwrap(), postcard::to_allocvec(&b).unwrap());
}

#[test]
fn bots_finish_rounds_on_every_map() {
    let mut decided = 0;
    for seed in 0..12 {
        let st = bot_match(seed, 4);
        let crates = st.tiles.iter().filter(|&&t| t == Tile::Crate).count();
        if matches!(st.phase, Phase::Over { winner: Some(_), .. }) {
            decided += 1;
        } else {
            // a round that ran out of time must at least have been played
            assert!(crates < 50, "seed {seed}: bots broke only a few crates ({crates} left)");
        }
    }
    assert!(decided >= 5, "only {decided}/12 bot rounds had a winner");
}


/// Bots get the heroes of the map, each about as often, under names of
/// their own.
#[test]
fn bots_are_cast_to_fit_the_map() {
    for map in 0..maps::MAPS.len() as u8 {
        let jungle = maps::get(map).theme == maps::JUNGLE;
        for seed in 0..20 {
            let (mut heroes, mut names) = (vec![0], vec!["Bot Hổ".to_string()]);
            for i in 0..7 {
                let (hero, name) = cast_bot(map, &heroes, &names, splitmix(seed * 7 + i));
                assert_eq!(["Hổ", "Báo"].contains(&HEROES[hero as usize]), jungle, "{} on {}", HEROES[hero as usize], maps::get(map).name);
                assert!(!names.contains(&name), "{name} twice");
                heroes.push(hero);
                names.push(name);
            }
            let most = heroes.iter().map(|h| heroes.iter().filter(|&x| x == h).count()).max().unwrap();
            assert_eq!(most, if jungle { 4 } else { 1 });
        }
    }
}

// ---------------------------------------------------------------- boss mode

/// An open boss-mode board without monsters or waves, already playing.
fn arena(players: &[(i32, i32)]) -> State {
    let specs: Vec<PlayerSpec> = players.iter().map(|_| PlayerSpec { team: 0, hero: 0, skin: 0 }).collect();
    let mut st = new_game(maps::first(Mode::Boss), 7, &specs);
    assert_eq!(st.mode, Mode::Boss);
    st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
    st.monsters.clear();
    st.wave = 0;
    for (p, &(x, y)) in st.players.iter_mut().zip(players) {
        p.x = center(x);
        p.y = center(y);
        p.home = (x as u8, y as u8);
    }
    st.phase = Phase::Playing;
    st
}

fn walls_around(st: &mut State, x: i32, y: i32) {
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        st.tiles[idx(x + dx, y + dy)] = Tile::Wall;
    }
}

#[test]
fn boss_mode_puts_everyone_on_one_team_against_a_first_wave() {
    let specs: Vec<PlayerSpec> = (0..4).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let st = new_game(maps::first(Mode::Boss), 3, &specs);
    assert!(st.players.iter().all(|p| p.team == 0 && p.lives == BOSS_LIVES));
    assert_eq!(st.wave, 1);
    assert!(st.monsters.len() >= 6 && st.monsters.iter().all(|m| m.kind != Kind::Boss));
    assert_eq!(st.time_left, BOSS_ROUND_TICKS);
}

#[test]
fn touching_a_monster_traps_and_then_pops() {
    let mut st = arena(&[(5, 5), (12, 10)]);
    walls_around(&mut st, 5, 5);
    monsters::spawn(&mut st, Kind::Slime, 5, 5);
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players[0].trapped > 0);
    hold(&mut st, 0, IDLE, 80);
    assert!(!st.players[0].alive, "a monster sitting on a bubble pops it");
    assert_eq!(st.players[0].lives, BOSS_LIVES - 1);
}

#[test]
fn player_fire_kills_monsters_but_boss_fire_does_not() {
    let mut st = arena(&[(1, 1), (17, 11)]);
    walls_around(&mut st, 8, 6);
    st.tiles[idx(9, 6)] = Tile::Floor;
    monsters::spawn(&mut st, Kind::Slime, 8, 6);
    st.bombs.push(Bomb { id: 99, owner: BOSS_OWNER, tx: 10, ty: 6, fuse: 1, range: 3, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false });
    hold(&mut st, 0, IDLE, 1);
    assert!(st.flames[idx(8, 6)] > 0 && st.monsters[0].alive(), "the boss's fire spares monsters");
    hold(&mut st, 0, IDLE, FLAME_TICKS as u32);
    st.bombs.push(Bomb { id: 100, owner: 1, tx: 10, ty: 6, fuse: 1, range: 3, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false });
    hold(&mut st, 0, IDLE, 1);
    assert!(!st.monsters[0].alive());
    hold(&mut st, 0, IDLE, monsters::DYING_TICKS as u32);
    assert!(st.monsters.is_empty());
}

#[test]
fn beating_the_boss_wins_the_round() {
    let mut st = arena(&[(1, 11), (17, 11)]);
    st.wave = 2;
    monsters::spawn(&mut st, Kind::Boss, 8, 4);
    hold(&mut st, 0, IDLE, monsters::LAND_TICKS as u32);
    assert!(st.monsters[0].solid());
    let hp = st.monsters[0].hp;
    let (bx, by) = st.monsters[0].cells()[0];
    // two bombs going off together take one life point
    st.bombs.push(Bomb { id: 1, owner: 0, tx: bx as u8, ty: by as u8, fuse: 1, range: 2, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false });
    st.bombs.push(Bomb { id: 2, owner: 1, tx: bx as u8 + 1, ty: by as u8, fuse: 1, range: 2, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false });
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(st.monsters[0].hp, hp - 1);
    st.monsters[0].hp = 1;
    st.monsters[0].hurt = 0;
    let (bx, by) = st.monsters[0].cells()[0];
    st.bombs.push(Bomb { id: 3, owner: 0, tx: bx as u8, ty: by as u8, fuse: 1, range: 2, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false });
    hold(&mut st, 0, IDLE, 1);
    assert!(!st.monsters[0].alive());
    hold(&mut st, 0, IDLE, monsters::BOSS_DYING_TICKS as u32);
    assert!(matches!(st.phase, Phase::Over { winner: Some(0), .. }));
}

#[test]
fn the_boss_lands_once_the_first_wave_is_gone() {
    let specs = [PlayerSpec { team: 0, hero: 0, skin: 0 }];
    let mut st = new_game(maps::first(Mode::Boss), 5, &specs);
    st.phase = Phase::Playing;
    st.monsters.clear();
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(st.wave, 2);
    hold(&mut st, 0, IDLE, monsters::WAVE_GAP as u32);
    let boss = st.monsters.iter().find(|m| m.kind == Kind::Boss).expect("the boss is here");
    assert!(matches!(boss.act, Act::Land(_)));
    assert_eq!(boss.anchor(), (st.lair.0 as i32, st.lair.1 as i32));
}

#[test]
fn lost_lives_come_back_home_and_the_last_one_ends_the_round() {
    let mut st = arena(&[(2, 2)]);
    st.players[0].x = center(9);
    st.players[0].trapped = 1;
    hold(&mut st, 0, IDLE, 1);
    assert!(!st.players[0].alive);
    assert!(!matches!(st.phase, Phase::Over { .. }));
    hold(&mut st, 0, IDLE, RESPAWN_TICKS as u32);
    let p = &st.players[0];
    assert!(p.alive && p.invuln > 0 && p.lives == BOSS_LIVES - 1);
    assert_eq!((p.x, p.y), (center(2), center(2)));
    st.players[0].lives = 1;
    st.players[0].trapped = 1;
    hold(&mut st, 0, IDLE, 1);
    assert!(matches!(st.phase, Phase::Over { winner: None, .. }));
}

fn boss_match(seed: u64, n: usize) -> State {
    let specs: Vec<PlayerSpec> = (0..n).map(|i| PlayerSpec { team: 0, hero: i as u8, skin: 0 }).collect();
    let mut st = new_game(nth_map(Mode::Boss, seed), seed, &specs);
    let mut brains: Vec<ai::Brain> = (0..n).map(|i| ai::Brain::new(seed * 31 + i as u64)).collect();
    while !matches!(st.phase, Phase::Over { .. }) {
        let inputs: Vec<Input> = (0..n).map(|i| ai::think(&st, i, &mut brains[i])).collect();
        step(&mut st, &inputs);
    }
    st
}

#[test]
fn boss_matches_are_deterministic() {
    let a = boss_match(11, 3);
    let b = boss_match(11, 3);
    assert_eq!(postcard::to_allocvec(&a).unwrap(), postcard::to_allocvec(&b).unwrap());
}

#[test]
fn bots_can_beat_the_boss() {
    let won = (0..6).filter(|&seed| matches!(boss_match(seed, 2 + seed as usize % 3).phase, Phase::Over { winner: Some(0), .. })).count();
    assert!(won >= 3, "bots beat the boss in only {won}/6 rounds");
}


fn bomb_at_rest(id: u32, owner: u8, tx: u8, ty: u8) -> Bomb {
    Bomb { id, owner, tx, ty, fuse: FUSE_TICKS, range: 1, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false }
}

#[test]
fn kicked_bombs_roll_until_a_wall() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.tiles[idx(9, 2)] = Tile::Wall;
    st.bombs.push(bomb_at_rest(1, 1, 4, 2));
    hold(&mut st, 0, go(Dir::Right), 40);
    assert_eq!((st.players[0].x, st.bombs[0].tx), (center(3), 4), "without the kick a bomb is in the way");
    st.players[0].kick = true;
    hold(&mut st, 0, go(Dir::Right), 1);
    assert_eq!(st.bombs[0].slide, Some(Dir::Right));
    hold(&mut st, 0, IDLE, 60);
    let b = &st.bombs[0];
    assert_eq!((b.tx, b.ty, b.slide, b.off), (8, 2, None, 0), "it rests in front of the wall");
}

#[test]
fn kicked_bombs_stop_at_players_and_go_off_in_fire() {
    let mut st = board(&[(2, 2, 0), (7, 2, 1)]);
    st.players[0].kick = true;
    st.bombs.push(bomb_at_rest(1, 1, 3, 2));
    hold(&mut st, 0, go(Dir::Right), 1);
    hold(&mut st, 0, IDLE, 50);
    assert_eq!((st.bombs[0].tx, st.bombs[0].slide), (6, None), "it rests in front of the other player");

    let mut st = board(&[(2, 4, 0), (12, 10, 1)]);
    st.players[0].kick = true;
    st.bombs.push(bomb_at_rest(1, 1, 3, 4));
    st.flames[idx(5, 4)] = FLAME_TICKS;
    hold(&mut st, 0, go(Dir::Right), 1);
    hold(&mut st, 0, IDLE, 20);
    assert!(st.bombs.is_empty(), "rolling into fire sets it off");
    assert!(st.flames[idx(6, 4)] > 0 && st.players[0].alive && st.players[0].trapped == 0);
}

#[test]
fn a_bomb_you_stand_on_cannot_be_kicked() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.players[0].kick = true;
    hold(&mut st, 0, BOMB, 1);
    hold(&mut st, 0, go(Dir::Right), 30);
    assert_eq!((st.bombs[0].tx, st.bombs[0].slide), (2, None));
    assert!(st.players[0].x > center(2));
}

#[test]
fn air_raids_aim_at_a_player() {
    let mut st = board(&[(4, 3, 0), (12, 10, 1)]);
    st.raid_in = 1;
    hold(&mut st, 0, IDLE, 1);
    let r = st.raid.expect("a raid starts once its wait is over");
    assert!(if r.vertical { [4, 12].contains(&r.line) } else { [3, 10].contains(&r.line) });
    assert!(st.raid_in > 0);
}

#[test]
fn air_raids_burn_their_line_through_walls() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.tiles[idx(5, 6)] = Tile::Wall;
    st.tiles[idx(8, 6)] = Tile::Crate;
    st.bombs.push(bomb_at_rest(1, 1, 16, 6));
    st.raid = Some(Raid { vertical: false, line: 6, back: true, t: 0 });
    let wait = st.raid_in;
    let mut burnt = vec![false; CELLS];
    for _ in 0..=Raid::lands(W - 1) {
        hold(&mut st, 0, IDLE, 1);
        for (c, b) in burnt.iter_mut().enumerate() {
            *b |= st.flames[c] > 0;
        }
    }
    assert!(st.raid.is_none(), "it is over once every bomb went off");
    assert_eq!(st.raid_in, wait, "the wait stands still during a raid: clients pick the plane by it");
    assert!((0..W).all(|x| burnt[idx(x, 6)]), "the whole row burns, through the wall");
    // flying right to left, its first bomb is on the last column
    let first = W - 1;
    assert!(burnt[idx(first, 5)] && burnt[idx(first, 7)] && !burnt[idx(first - 1, 5)], "every other step burns either side too");
    assert_eq!((st.tiles[idx(5, 6)], st.tiles[idx(8, 6)]), (Tile::Wall, Tile::Floor), "walls stay, crates break");
    assert!(st.bombs.is_empty(), "a bomb on the row goes off");
    assert!(st.players.iter().all(|p| p.alive && p.trapped == 0), "players off the row are safe");
}

#[test]
fn a_shield_takes_one_hit() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.players[0].shield = true;
    st.flames[idx(2, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 1);
    let p = &st.players[0];
    assert!(p.trapped == 0 && !p.shield && p.invuln > 0, "the shield breaks instead");
    hold(&mut st, 0, IDLE, INVULN_TICKS as u32);
    st.flames[idx(2, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players[0].trapped > 0, "without it the next hit traps");
}

#[test]
fn the_glove_throws_bombs_over_walls() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.players[0].glove = true;
    st.players[0].facing = Dir::Right;
    st.tiles[idx(3, 2)] = Tile::Wall;
    st.tiles[idx(5, 2)] = Tile::Crate;
    hold(&mut st, 0, BOMB, 1);
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, BOMB, 1);
    let b = &st.bombs[0];
    assert_eq!((b.tx, b.ty, b.from), (6, 2, (2, 2)), "it skips the crate and lands on the first free cell");
    assert!(b.fly > 0 && !st.solid_for(6, 2, 1), "it blocks nothing in the air");
    let fuse = b.fuse;
    hold(&mut st, 0, IDLE, THROW_TICKS as u32 - 2);
    assert_eq!((st.bombs[0].fly, st.bombs[0].fuse), (1, fuse), "its fuse waits while it flies");
    hold(&mut st, 0, IDLE, 1);
    assert!(st.bombs[0].fly == 0 && st.solid_for(6, 2, 1), "then it lands");
}

#[test]
fn remote_bombs_go_off_on_the_needle_key() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.players[0].remote = true;
    hold(&mut st, 0, BOMB, 1);
    hold(&mut st, 0, go(Dir::Down), 60);
    assert_eq!(st.bombs.len(), 1, "it waits past the usual fuse");
    assert!(st.bombs[0].remote && st.bombs[0].fuse > FUSE_TICKS);
    hold(&mut st, 0, Input { needle: true, ..IDLE }, 1);
    assert!(st.bombs.is_empty() && st.flames[idx(2, 2)] > 0);
    assert!(st.players[0].alive && st.players[0].trapped == 0);
}
