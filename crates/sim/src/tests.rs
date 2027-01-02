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

const BOMB: Input = Input { dir: None, bomb: true, needle: false, blink: false, dig: false };
const IDLE: Input = Input { dir: None, bomb: false, needle: false, blink: false, dig: false };

#[test]
fn input_bytes_round_trip() {
    for b in 0..128u8 {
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
    assert_eq!(st.flames[idx(6, 2)], 0, "the broken crate's cell does not burn");
}

#[test]
fn stepping_where_a_crate_just_broke_does_not_hurt() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.tiles[idx(4, 2)] = Tile::Crate;
    hold(&mut st, 0, BOMB, 1);
    // hide below the bomb's reach, then wait for it
    st.players[0].x = center(5);
    st.players[0].y = center(5);
    while !st.bombs.is_empty() {
        hold(&mut st, 0, IDLE, 1);
    }
    assert_eq!(st.tiles[idx(4, 2)], Tile::Floor, "the blast broke the crate");
    assert!(st.flames[idx(3, 2)] > 0, "the cell before it burns");
    assert_eq!(st.flames[idx(4, 2)], 0, "where the crate was does not");
    // straight into the crate's cell while the blast still burns next to it
    st.items[idx(4, 2)] = None;
    st.players[0].x = center(4);
    st.players[0].y = center(2);
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players[0].alive && st.players[0].trapped == 0, "nothing hurt the player there");
}

#[test]
fn a_crate_broken_by_one_bomb_still_stops_the_next_in_the_chain() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    // two bombs on either side of a crate, both going off in the same tick
    st.tiles[idx(5, 2)] = Tile::Crate;
    st.players[0].bombs = 2;
    st.players[0].range = 4;
    hold(&mut st, 0, BOMB, 1);
    st.players[0].x = center(8);
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, BOMB, 1);
    for b in &mut st.bombs {
        b.fuse = 1;
    }
    st.players[0].x = center(12);
    st.players[0].y = center(6);
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(st.tiles[idx(5, 2)], Tile::Floor);
    assert_eq!(st.flames[idx(5, 2)], 0, "neither blast burns through where the crate was");
    assert!(st.flames[idx(4, 2)] > 0 && st.flames[idx(6, 2)] > 0);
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
fn power_ups_do_what_they_say() {
    let mut st = board(&[(2, 2, 0), (12, 12, 1)]);
    let take = |st: &mut State, item: Item| {
        st.items[idx(2, 2)] = Some(item);
        hold(st, 0, IDLE, 1);
        assert_eq!(st.items[idx(2, 2)], None, "{item:?} is still there");
    };
    // speed shoes and kicking shoes are two things
    take(&mut st, Item::Kick);
    assert_eq!((st.players[0].kick, st.players[0].speed), (true, 0));
    take(&mut st, Item::SpeedUp);
    assert_eq!((st.players[0].speed, st.players[0].needles), (1, 0));
    // a second one of a kind is one more bomb, never speed
    for (item, bombs) in [(Item::Kick, 2), (Item::Glove, 2), (Item::Glove, 3), (Item::Remote, 3), (Item::Remote, 4)] {
        take(&mut st, item);
        assert_eq!((st.players[0].bombs, st.players[0].speed), (bombs, 1), "after {item:?}");
    }
    for (item, most) in [(Item::Shield, MAX_SHIELDS), (Item::Blink, MAX_BLINKS), (Item::Burrow, MAX_DIGS)] {
        st.players[0].bombs = 1;
        for n in 1..=most + 1 {
            take(&mut st, item);
            let p = &st.players[0];
            let has = match item {
                Item::Shield => p.shield,
                Item::Blink => p.blinks,
                _ => p.digs,
            };
            assert_eq!((has, p.bombs), (n.min(most), 1 + n.saturating_sub(most)), "{n} of {item:?}");
        }
    }
    // and a needle when it has all the bombs
    st.players[0].bombs = MAX_BOMBS;
    take(&mut st, Item::Kick);
    assert_eq!((st.players[0].bombs, st.players[0].needles), (MAX_BOMBS, 1));
}

#[test]
fn two_shields_take_two_hits() {
    let mut st = board(&[(2, 2, 0), (12, 12, 1)]);
    st.players[0].shield = 2;
    for left in [1, 0] {
        st.players[0].invuln = 0;
        st.flames[idx(2, 2)] = 2;
        hold(&mut st, 0, IDLE, 3);
        assert_eq!((st.players[0].shield, st.players[0].trapped), (left, 0));
    }
    st.players[0].invuln = 0;
    st.flames[idx(2, 2)] = 2;
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players[0].trapped > 0);
}

#[test]
fn full_range_wears_off_and_leaves_the_range_as_it_was() {
    let mut st = board(&[(2, 2, 0), (12, 12, 1)]);
    st.players[0].bombs = 2;
    st.items[idx(2, 2)] = Some(Item::RangeMax);
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, BOMB, 1);
    assert_eq!((st.bombs[0].range, st.players[0].range), (MAX_RANGE, START_RANGE));
    st.bombs.clear();
    hold(&mut st, 0, IDLE, BOOST_TICKS as u32);
    hold(&mut st, 0, BOMB, 1);
    assert_eq!(st.bombs[0].range, START_RANGE);
}

#[test]
fn a_jump_goes_over_anything_to_the_furthest_free_cell() {
    let jump = Input { blink: true, ..IDLE };
    let mut st = board(&[(2, 2, 0), (12, 12, 1)]);
    hold(&mut st, 0, jump, 1);
    assert_eq!(st.player_tile(0), (2, 2), "without one nothing happens");
    hold(&mut st, 0, IDLE, 1);
    st.players[0].blinks = 2;
    st.players[0].facing = Dir::Right;
    st.tiles[idx(3, 2)] = Tile::Wall;
    st.tiles[idx(4, 2)] = Tile::Crate;
    st.tiles[idx(6, 2)] = Tile::Wall;
    // held down, it is one jump
    hold(&mut st, 0, jump, 10);
    assert_eq!((st.player_tile(0), st.players[0].blinks), ((5, 2), 1));
    assert_eq!((st.players[0].x, st.players[0].y), (center(5), center(2)));
    // nowhere to land: it is not spent
    st.players[0].facing = Dir::Up;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, jump, 1);
    assert_eq!((st.player_tile(0), st.players[0].blinks), ((5, 0), 0), "two cells up is the edge");
    st.players[0].blinks = 1;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, jump, 1);
    assert_eq!((st.player_tile(0), st.players[0].blinks), ((5, 0), 1));
    // nor out of a bubble, nor into fire
    st.players[0].facing = Dir::Down;
    for y in 1..=5 {
        st.flames[idx(5, y)] = FLAME_TICKS;
    }
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, jump, 1);
    assert_eq!(st.players[0].blinks, 1);
    st.flames.fill(0);
    st.players[0].trapped = 100;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, jump, 1);
    assert_eq!(st.players[0].blinks, 1);
    st.players[0].trapped = 0;
    st.players[0].frozen = 100;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, jump, 1);
    assert_eq!(st.players[0].blinks, 1, "nor out of ice");
    st.players[0].frozen = 0;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, jump, 1);
    assert_eq!((st.player_tile(0), st.players[0].blinks), ((5, 4), 0));
}

#[test]
fn a_skull_slows_its_taker_or_turns_its_keys_round() {
    let mut seen = [0; 2];
    for seed in 0..12 {
        let mut st = board(&[(8, 6, 0), (20, 12, 1)]);
        st.rng = splitmix(seed);
        st.items[idx(8, 6)] = Some(Item::Skull);
        hold(&mut st, 0, IDLE, 1);
        let p = &st.players[0];
        assert!((p.slow > 0) != (p.dizzy > 0));
        let dizzy = p.dizzy > 0;
        seen[dizzy as usize] += 1;
        hold(&mut st, 0, go(Dir::Right), 20);
        let went = st.players[0].x - center(8);
        if dizzy {
            assert_eq!(went, -20 * speed_units(0));
            assert_eq!(st.players[0].input.dir, Some(Dir::Right), "the input stays as pressed");
        } else {
            assert!(went > 0 && went < 20 * speed_units(0) * 2 / 3, "slowed, it went {went}");
        }
        hold(&mut st, 0, IDLE, CURSE_TICKS as u32);
        let x = st.players[0].x;
        hold(&mut st, 0, go(Dir::Right), 5);
        assert_eq!(st.players[0].x - x, 5 * speed_units(0), "the curse is over");
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

#[test]
fn who_is_out_for_good_drops_some_of_its_power_ups() {
    let count = |st: &State| st.items.iter().flatten().count();
    let mut st = board(&[(8, 6, 0), (20, 12, 1), (2, 12, 2)]);
    let p = &mut st.players[0];
    (p.bombs, p.range, p.speed, p.kick, p.boost, p.trapped) = (3, 4, 2, true, 500, 1);
    hold(&mut st, 0, IDLE, 1);
    assert!(!st.players[0].alive && st.players[0].boost == 0);
    assert_eq!(count(&st), DEATH_DROPS);
    for (c, item) in st.items.iter().enumerate().filter_map(|(c, i)| i.map(|i| (c, i))) {
        assert!(matches!(item, Item::BombUp | Item::RangeUp | Item::SpeedUp | Item::Kick), "it never had {item:?}");
        assert!((c as i32 % W - 8).abs() <= 3 && (c as i32 / W - 6).abs() <= 3);
    }
    hold(&mut st, 0, IDLE, 30);
    assert_eq!(count(&st), DEATH_DROPS, "once only");
    // with nothing on it nothing falls
    st.items.fill(None);
    st.players[1].trapped = 1;
    st.players[2].trapped = 0;
    st.players[1].team = 3;
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(count(&st), 0);

    // against a boss it keeps everything until its last life
    let mut st = arena(&[(8, 6), (2, 2)]);
    st.players[0].bombs = 4;
    st.players[0].trapped = 1;
    hold(&mut st, 0, IDLE, 1);
    assert_eq!((count(&st), st.players[0].bombs), (0, 4));
    st.players[0].alive = true;
    st.players[0].respawn = 0;
    st.players[0].lives = 1;
    st.players[0].trapped = 1;
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(count(&st), 3);
}

#[test]
fn each_mode_has_its_own_odds() {
    for odds in [&BATTLE_ODDS[..], &BOSS_ODDS[..]] {
        assert_eq!(odds.iter().map(|o| o.1).sum::<u32>(), 100);
        assert!(odds.contains(&(Item::Plane, 2)), "planes the rarest");
        assert!(odds.contains(&(Item::Burrow, 3)), "digs as rare as jumps");
        assert!(odds.contains(&(Item::RangeUp, 19)));
    }
    assert!(BATTLE_ODDS.contains(&(Item::BombUp, 21)) && BOSS_ODDS.contains(&(Item::BombUp, 23)));
    let mut st = arena(&[(2, 2)]);
    for _ in 0..4000 {
        assert_ne!(roll_item_with(&mut st, 100), Some(Item::Skull), "no traps against a boss");
    }
    let mut st = board(&[(2, 2, 0)]);
    let skulls = (0..4000).filter(|_| roll_item_with(&mut st, 100) == Some(Item::Skull)).count();
    assert!((120..=280).contains(&skulls), "{skulls} skulls in 4000");
}

#[test]
fn bots_leave_skulls_alone_and_jump_out_of_a_dead_end() {
    // a skull in a corridor, a power-up beyond it
    let mut st = board(&[(2, 2, 0), (20, 12, 1)]);
    for x in 0..W {
        st.tiles[idx(x, 1)] = Tile::Wall;
        st.tiles[idx(x, 3)] = Tile::Wall;
    }
    st.tiles[idx(1, 2)] = Tile::Wall;
    st.items[idx(4, 2)] = Some(Item::Skull);
    let mut brain = ai::Brain::new(1);
    st.players[0].bombs = 0;
    for _ in 0..300 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input]);
    }
    assert_eq!(st.items[idx(4, 2)], Some(Item::Skull));
    // shut in with a bomb: over the wall
    let mut st = board(&[(2, 2, 0), (20, 12, 1)]);
    for (x, y) in [(1, 2), (2, 1), (2, 3), (4, 2)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    st.tiles[idx(3, 1)] = Tile::Wall;
    st.tiles[idx(3, 3)] = Tile::Wall;
    st.players[0].blinks = 1;
    hold(&mut st, 0, BOMB, 1);
    for _ in 0..FUSE_TICKS + 5 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input]);
    }
    assert!(st.players[0].blinks == 0 && st.players[0].trapped == 0, "it is at {:?}", st.player_tile(0));
}

#[test]
fn the_dead_fly_over_everything_and_touch_nothing() {
    let mut st = board(&[(2, 2, 0), (10, 10, 1), (20, 12, 2)]);
    st.players[0].alive = false;
    st.players[0].lives = 0;
    st.players[0].glove = true;
    st.players[0].kick = true;
    st.players[0].blinks = 1;
    st.tiles[idx(3, 2)] = Tile::Wall;
    st.tiles[idx(4, 2)] = Tile::Crate;
    st.items[idx(5, 2)] = Some(Item::BombUp);
    st.items[idx(3, 2)] = None;
    // a living player's bomb in the way, and that player in a bubble further on
    st.players[1].x = center(6);
    st.players[1].y = center(2);
    hold(&mut st, 1, BOMB, 1);
    st.players[1].x = center(8);
    st.players[1].trapped = TRAP_TICKS;
    let bomb = st.bombs[0].clone();
    let act = Input { dir: Some(Dir::Right), bomb: true, needle: true, blink: true, dig: false };
    hold(&mut st, 0, act, (6 * TILE / GHOST_SPEED) as u32);
    let ghost = &st.players[0];
    assert!((ghost.x - center(8)).abs() < TILE / 4 && ghost.y == center(2) && ghost.moving, "it flew straight on, to {}", ghost.x);
    assert!(!ghost.alive && ghost.trapped == 0);
    assert_eq!(st.items[idx(5, 2)], Some(Item::BombUp), "it takes no items");
    assert_eq!((st.bombs.len(), st.bombs[0].tx, st.bombs[0].slide), (1, bomb.tx, None), "it neither places nor kicks bombs");
    assert!(st.players[1].alive && st.players[1].trapped > 0, "it neither pops nor frees a bubble");
    // fire does nothing to it, and the board ends for it too
    st.flames[idx(8, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 5);
    assert_eq!(st.players[0].trapped, 0);
    hold(&mut st, 0, go(Dir::Up), 60);
    hold(&mut st, 0, go(Dir::Left), 300);
    assert_eq!((st.players[0].x, st.players[0].y), (center(0), center(0)));
    assert!(!st.players[0].moving);
}

#[test]
fn a_ghost_waiting_for_its_next_life_comes_back_home() {
    let mut st = arena(&[(2, 2)]);
    st.players[0].trapped = 1;
    hold(&mut st, 0, go(Dir::Right), RESPAWN_TICKS as u32);
    assert!(!st.players[0].alive && st.players[0].x > center(6), "it flies while it waits");
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players[0].alive);
    assert_eq!((st.players[0].x, st.players[0].y), (center(2), center(2)));
}

#[test]
fn a_dead_bots_ghost_wanders_the_whole_board() {
    let mut st = board(&[(2, 2, 0), (10, 10, 1), (20, 12, 2)]);
    st.tiles.iter_mut().for_each(|t| *t = Tile::Wall);
    st.players[0].alive = false;
    st.players[0].lives = 0;
    let mut brain = ai::Brain::new(3);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..60 * TICK_HZ {
        let input = ai::think(&st, 0, &mut brain);
        assert!(!input.bomb && !input.needle);
        step(&mut st, &[input]);
        seen.insert(st.player_tile(0));
    }
    assert!(seen.len() > 40, "it saw only {} cells", seen.len());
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

/// About a third of four-bot rounds end with a winner (33/96 with planes,
/// 36/96 without): 24 rounds keep a change of drop odds from tipping it.
#[test]
fn bots_finish_rounds_on_every_map() {
    let mut decided = 0;
    for seed in 0..24 {
        let st = bot_match(seed, 4);
        let crates = st.tiles.iter().filter(|&&t| t == Tile::Crate).count();
        if matches!(st.phase, Phase::Over { winner: Some(_), .. }) {
            decided += 1;
        } else {
            // a round that ran out of time must at least have been played
            assert!(crates < 50, "seed {seed}: bots broke only a few crates ({crates} left)");
        }
    }
    assert!(decided >= 8, "only {decided}/24 bot rounds had a winner");
}


/// Bots play random heroes, a different one each while some are free, and
/// have names of their own.
#[test]
fn bots_play_heroes_nobody_plays_yet() {
    let mut rng = splitmix(5);
    let (mut taken, mut names) = (vec![3u8], vec!["Bạn".to_string()]);
    for _ in 0..HEROES.len() + 3 {
        let (hero, name) = cast_bot(&taken, &names, rand_next(&mut rng));
        if taken.len() < HEROES.len() {
            assert!(!taken.contains(&hero), "{} twice", HEROES[hero as usize]);
        }
        assert!(name.starts_with(&format!("Bot {}", HEROES[hero as usize])), "{name}");
        assert!(!names.contains(&name), "{name} twice");
        taken.push(hero);
        names.push(name);
    }
    let firsts: std::collections::HashSet<u8> = (0..40).map(|r| cast_bot(&[], &[], rand_next(&mut splitmix(r))).0).collect();
    assert!(firsts.len() > 10, "a first bot is any hero, not always the same: {firsts:?}");
}

/// A bot does not bomb where its blast would catch a teammate, even with an
/// enemy in reach; with the teammate away it does.
#[test]
fn bots_do_not_bomb_their_teammates() {
    let bombs = |mate: (i32, i32)| {
        let mut st = board(&[(5, 5, 0), (mate.0, mate.1, 0), (5, 7, 1)]);
        st.players[0].range = 3;
        (0..20).filter(|&seed| ai::think(&st, 0, &mut ai::Brain::new(seed)).bomb).count()
    };
    assert_eq!(bombs((6, 5)), 0, "a teammate next to it");
    assert_eq!(bombs((5, 3)), 0, "a teammate up its blast");
    assert!(bombs((12, 12)) > 0, "the teammate away");
}

/// Bots against a boss never drop a bomb whose blast covers a player of
/// theirs standing still.
#[test]
fn bots_fighting_a_boss_leave_the_player_out_of_their_blasts() {
    for map in (0..maps::MAPS.len() as u8).filter(|&m| maps::get(m).mode == Mode::Boss) {
        let specs: Vec<PlayerSpec> = (0..4).map(|_| PlayerSpec { team: 0, hero: 0, skin: 0 }).collect();
        let mut st = new_game(map, 11, &specs);
        st.phase = Phase::Playing;
        let mut brains: Vec<ai::Brain> = (0..4).map(|i| ai::Brain::new(90 + i)).collect();
        let mut seen = 0;
        for _ in 0..2400 {
            let mut inputs = vec![Input::default(); 4];
            for i in 1..4 {
                inputs[i] = ai::think(&st, i, &mut brains[i - 1]);
            }
            step(&mut st, &inputs);
            let me = &st.players[0];
            let here = lidx(me.layer, tile_of(me.x), tile_of(me.y));
            let mut cells = vec![false; LAYERS * CELLS];
            for b in &st.bombs {
                cells[lidx(b.layer, b.tx as i32, b.ty as i32)] = true;
            }
            for b in st.bombs.iter().filter(|b| b.id >= seen && b.owner != 0 && b.owner != BOSS_OWNER) {
                let hit = ai::blast_cells(&st, b.layer, b.tx as i32, b.ty as i32, b.range, &cells);
                assert!(!me.alive || !hit.contains(&here), "map {map}: bot {} bombed the player", b.owner);
            }
            seen = st.next_bomb;
        }
    }
}

/// A remote bomb of a bot's, catching an enemy (or nobody, or a teammate):
/// the tick its bot sets it off, if it does in 200 ticks.
fn remote_press(other: (i32, i32, u8), seed: u64) -> Option<u16> {
    let mut st = board(&[(5, 2, 0), other]);
    st.players[0].remote = true;
    st.bombs.push(Bomb { remote: true, range: 3, ..bomb_at_rest(1, 0, 2, 4) });
    let mut brain = ai::Brain::new(seed);
    (0..200).find(|&t| {
        st.bombs[0].fuse = REMOTE_FUSE - t;
        ai::think(&st, 0, &mut brain).needle
    })
}

/// A bot sets off its remote bombs like a person: once they have lain a
/// while, a reaction time after it sees an enemy in the blast, sooner or
/// later each time; with nobody about only much later; never on a teammate.
#[test]
fn bots_set_off_remote_bombs_after_a_reaction() {
    use ai::{REACT_MIN, REACT_SPREAD, REMOTE_AIM_AGE, REMOTE_IDLE_AGE};
    let mut times = std::collections::HashSet::new();
    for seed in 0..12 {
        let t = remote_press((2, 6, 1), seed).expect("it sets it off at the enemy");
        assert!((REMOTE_AIM_AGE + REACT_MIN..REMOTE_AIM_AGE + REACT_MIN + REACT_SPREAD).contains(&t), "pressed at {t}");
        times.insert(t);
        let t = remote_press((12, 12, 1), seed).expect("it clears it in the end");
        assert!((REMOTE_IDLE_AGE + REACT_MIN..REMOTE_IDLE_AGE + REACT_MIN + REACT_SPREAD).contains(&t), "pressed at {t} with nobody about");
        assert_eq!(remote_press((2, 6, 0), seed), None, "a teammate in the blast");
    }
    assert!(times.len() > 3, "the same reaction every time: {times:?}");
}

// ---------------------------------------------------------------- boss mode

/// An open boss-mode board without monsters or waves, already playing.
fn arena(players: &[(i32, i32)]) -> State {
    let specs: Vec<PlayerSpec> = players.iter().map(|_| PlayerSpec { team: 0, hero: 0, skin: 0 }).collect();
    let mut st = new_game(maps::first(Mode::Boss), 7, &specs);
    assert_eq!(st.mode, Mode::Boss);
    st.tiles.iter_mut().for_each(|t| *t = Tile::Floor);
    st.monsters.clear();
    st.waves.as_mut().unwrap().wave = 0;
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
    assert_eq!(st.waves().unwrap().wave, 1);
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
    st.bombs.push(Bomb { id: 99, owner: BOSS_OWNER, tx: 10, ty: 6, fuse: 1, range: 3, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false, layer: Layer::Ground });
    hold(&mut st, 0, IDLE, 1);
    assert!(st.flames[idx(8, 6)] > 0 && st.monsters[0].alive(), "the boss's fire spares monsters");
    hold(&mut st, 0, IDLE, FLAME_TICKS as u32);
    st.bombs.push(Bomb { id: 100, owner: 1, tx: 10, ty: 6, fuse: 1, range: 3, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false, layer: Layer::Ground });
    hold(&mut st, 0, IDLE, 1);
    assert!(!st.monsters[0].alive());
    hold(&mut st, 0, IDLE, monsters::DYING_TICKS as u32);
    assert!(st.monsters.is_empty());
}

#[test]
fn beating_the_boss_wins_the_round() {
    let mut st = arena(&[(1, 11), (17, 11)]);
    st.waves.as_mut().unwrap().wave = 2;
    monsters::spawn(&mut st, Kind::Boss, 8, 4);
    hold(&mut st, 0, IDLE, monsters::LAND_TICKS as u32);
    assert!(st.monsters[0].solid());
    let hp = st.monsters[0].hp;
    let (bx, by) = st.monsters[0].cells()[0];
    // two bombs going off together take one life point
    st.bombs.push(Bomb { id: 1, owner: 0, tx: bx as u8, ty: by as u8, fuse: 1, range: 2, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false, layer: Layer::Ground });
    st.bombs.push(Bomb { id: 2, owner: 1, tx: bx as u8 + 1, ty: by as u8, fuse: 1, range: 2, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false, layer: Layer::Ground });
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(st.monsters[0].hp, hp - 1);
    st.monsters[0].hp = 1;
    st.monsters[0].hurt = 0;
    let (bx, by) = st.monsters[0].cells()[0];
    st.bombs.push(Bomb { id: 3, owner: 0, tx: bx as u8, ty: by as u8, fuse: 1, range: 2, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false, layer: Layer::Ground });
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
    assert_eq!(st.waves().unwrap().wave, 2);
    hold(&mut st, 0, IDLE, monsters::WAVE_GAP as u32);
    let boss = st.monsters.iter().find(|m| m.kind == Kind::Boss).expect("the boss is here");
    assert!(matches!(boss.act, Act::Land(_)));
    let lair = st.waves().unwrap().lair;
    assert_eq!(boss.anchor(), (lair.0 as i32, lair.1 as i32));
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
    Bomb { id, owner, tx, ty, fuse: FUSE_TICKS, range: 1, pass: 0, slide: None, off: 0, fly: 0, from: (0, 0), remote: false, layer: Layer::Ground }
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
fn a_gift_plane_drops_power_ups_on_free_cells() {
    for seed in 0..40 {
        let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
        st.rng = splitmix(seed);
        for x in 0..W {
            st.tiles[idx(x, 7)] = if x % 2 == 0 { Tile::Wall } else { Tile::Crate };
        }
        (st.airdrop_in, st.raid_in) = (1, u32::MAX);
        hold(&mut st, 0, IDLE, 1);
        let gifts = st.airdrop.clone().expect("a plane comes once its wait is over").gifts;
        assert!((airdrop::GIFTS_MIN as usize..=airdrop::GIFTS_MAX as usize).contains(&gifts.len()), "{} gifts", gifts.len());
        let mut cells: Vec<usize> = gifts.iter().map(|g| g.cell()).collect();
        assert!(cells.iter().all(|&c| st.tiles[c] == Tile::Floor));
        cells.sort_unstable();
        cells.dedup();
        assert_eq!(cells.len(), gifts.len(), "each has a cell of its own");
        // out of the players' reach until they land
        for p in &mut st.players {
            p.frozen = u16::MAX;
        }
        let home = st.players.iter().map(|p| idx(tile_of(p.x), tile_of(p.y))).collect::<Vec<_>>();
        let first = gifts.iter().map(|g| g.lands()).min().unwrap();
        hold(&mut st, 0, IDLE, first as u32 - 1);
        assert!(st.items.iter().all(|i| i.is_none()), "none before its time");
        while st.airdrop.is_some() {
            hold(&mut st, 0, IDLE, 1);
        }
        for g in gifts.iter().filter(|g| !home.contains(&g.cell())) {
            assert_eq!(st.items[g.cell()], Some(g.item));
        }
        assert!(st.airdrop_in > 0);
    }
}

#[test]
fn a_gift_that_falls_into_fire_is_lost() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    let gift = airdrop::Gift { item: Item::Needle, k: 4, to: (8, 6) };
    let path = raid::Path { vertical: false, line: 5, back: false };
    st.airdrop = Some(Airdrop { path, t: gift.lands() - 1, gifts: vec![gift] });
    st.flames[idx(8, 6)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(st.items[idx(8, 6)], None);
}

#[test]
fn two_planes_are_never_out_at_once() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    (st.raid_in, st.airdrop_in, st.time_left) = (1, 1, u32::MAX);
    let (mut raids, mut drops) = (0, 0);
    for _ in 0..240 * TICK_HZ {
        let was = (st.raid.is_some(), st.airdrop.is_some());
        for p in &mut st.players {
            p.invuln = 9;
        }
        hold(&mut st, 0, IDLE, 1);
        assert!(st.raid.is_none() || st.airdrop.is_none());
        raids += (st.raid.is_some() && !was.0) as u32;
        drops += (st.airdrop.is_some() && !was.1) as u32;
    }
    assert!(raids >= 4 && drops >= 3, "{raids} raids, {drops} gift planes in 4 minutes");
}

#[test]
fn bots_go_and_wait_for_a_gift_but_not_for_a_skull() {
    for (item, wants) in [(Item::Shield, true), (Item::Skull, false)] {
        let mut st = board(&[(8, 6, 0), (20, 12, 1)]);
        (st.raid_in, st.time_left) = (u32::MAX, u32::MAX);
        let gift = airdrop::Gift { item, k: 11, to: (11, 6) };
        let path = raid::Path { vertical: false, line: 5, back: false };
        st.airdrop = Some(Airdrop { path, t: gift.drops(), gifts: vec![gift] });
        let mut brain = ai::Brain::new(3);
        for _ in 0..airdrop::GIFT_FALL + 40 {
            let input = ai::think(&st, 0, &mut brain);
            step(&mut st, &[input]);
        }
        assert_eq!(st.items[idx(11, 6)].is_none(), wants, "{item:?}");
        assert_eq!(st.players[0].shield, wants as u8);
        assert_eq!((st.players[0].slow, st.players[0].dizzy), (0, 0));
    }
}

#[test]
fn a_shield_takes_one_hit() {
    let mut st = board(&[(2, 2, 0), (12, 10, 1)]);
    st.players[0].shield = 1;
    st.flames[idx(2, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 1);
    let p = &st.players[0];
    assert!(p.trapped == 0 && p.shield == 0 && p.invuln > 0, "the shield breaks instead");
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

// ---------------------------------------------------------------- boss moves

/// A boss at rest with its top-left cell at (ax, ay), in no hurry to attack.
fn boss_at(st: &mut State, ax: i32, ay: i32) {
    st.waves.as_mut().unwrap().wave = 2;
    monsters::spawn(st, Kind::Boss, ax, ay);
    let m = st.monsters.last_mut().unwrap();
    m.act = Act::Roam;
    m.timer = u16::MAX;
}

#[test]
fn each_boss_has_its_own_move() {
    let bosses = [
        (maps::LAVA, Boss::Turtle),
        (maps::FROST, Boss::Crab),
        (maps::JUNGLE, Boss::Leopard),
        (maps::MEADOW, Boss::Mole),
        (maps::WORKSHOP, Boss::Spider),
        (maps::LAKE, Boss::Hippo),
        (maps::DESERT, Boss::Sandfin),
    ];
    for (theme, boss) in bosses {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..80 {
            // in line, close and out of line in turn
            let mut st = arena(&[[(14, 6), (11, 6), (16, 12)][seed % 3]]);
            st.theme = theme;
            st.rng = splitmix(seed as u64);
            boss_at(&mut st, 8, 6);
            st.monsters[0].timer = 0;
            hold(&mut st, 0, IDLE, 1);
            seen.insert(match st.monsters[0].act {
                Act::Stomp(_) => "stomp",
                Act::Spin(_) => "spin",
                Act::Erupt(_) => "erupt",
                Act::Frost { .. } => "frost",
                Act::Pounce { .. } => "pounce",
                Act::Dig(_) => "dig",
                Act::Zap { .. } => "zap",
                Act::Weave(_) => "weave",
                Act::Spray { .. } => "spray",
                act => panic!("{act:?}"),
            });
        }
        let want: &[&str] = match boss {
            Boss::Turtle => &["erupt", "spin", "stomp"],
            Boss::Crab => &["frost", "spin", "stomp"],
            Boss::Leopard => &["pounce", "stomp"],
            Boss::Mole => &["dig", "stomp"],
            Boss::Spider => &["stomp", "weave", "zap"],
            Boss::Hippo => &["spray", "stomp"],
            Boss::Sandfin => &["dig", "stomp"],
        };
        assert_eq!(Boss::of(theme), boss);
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), want, "{boss:?}");
    }
}

fn frozen(st: &State) -> Vec<bool> {
    st.players.iter().map(|p| p.frozen > 0).collect()
}

#[test]
fn ice_spikes_run_out_to_walls_through_crates_and_freeze() {
    // left lane, right lane behind a wall, right lane behind a crate,
    // diagonal, out of range, off every lane
    let mut st = arena(&[(5, 6), (12, 6), (12, 7), (6, 4), (1, 7), (5, 5)]);
    st.theme = maps::FROST;
    st.tiles[idx(11, 6)] = Tile::Wall;
    st.tiles[idx(10, 7)] = Tile::Crate;
    boss_at(&mut st, 8, 6);
    st.monsters[0].act = Act::Frost { t: 0, range: 6 };
    hold(&mut st, 0, IDLE, monsters::spike_at(3) as u32 - 1);
    assert_eq!(frozen(&st), [false, false, false, true, false, false], "only as far as the wave got");
    assert_eq!(st.tiles[idx(10, 7)], Tile::Floor, "a spike breaks the crate");
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(frozen(&st), [true, false, true, true, false, false]);
    hold(&mut st, 0, IDLE, (monsters::spike_at(6) + monsters::SPIKE_TICKS) as u32 - monsters::spike_at(3) as u32);
    assert_eq!(frozen(&st), [true, false, true, true, false, false]);
    assert_eq!(st.monsters[0].act, Act::Roam, "the wave is over");
    assert!(st.players.iter().all(|p| p.trapped == 0));
}

#[test]
fn a_crab_down_to_a_third_reaches_one_cell_further() {
    let mut st = arena(&[(1, 6)]);
    boss_at(&mut st, 8, 6);
    let far = |st: &State| monsters::frost_cells(st, &st.monsters[0]).iter().any(|&(c, _)| c == idx(1, 6));
    assert!(!far(&st));
    st.monsters[0].act = Act::Frost { t: 0, range: 6 };
    st.monsters[0].hp = 1;
    assert!(!far(&st), "a wave under way keeps the reach it warned of");
    st.monsters[0].act = Act::Roam;
    assert!(far(&st));
    // and so does the next wave it starts
    let mut reach = 0;
    for seed in 0..100 {
        let mut next = st.clone();
        next.theme = maps::FROST;
        next.monsters[0].calls = 2;
        next.monsters[0].timer = 0;
        next.rng = splitmix(seed);
        hold(&mut next, 0, IDLE, 1);
        if let Act::Frost { range, .. } = next.monsters[0].act {
            reach = range;
            break;
        }
    }
    assert_eq!(reach, 7);
}

#[test]
fn spikes_spare_bubbles_and_the_safe_and_break_a_shield() {
    let mut st = arena(&[(7, 6), (7, 7), (10, 6)]);
    st.players[0].shield = 1;
    st.players[1].invuln = 200;
    st.players[2].trapped = 200;
    boss_at(&mut st, 8, 6);
    st.monsters[0].act = Act::Frost { t: 0, range: 6 };
    hold(&mut st, 0, IDLE, monsters::spike_at(1) as u32);
    assert_eq!(frozen(&st), [false, false, false]);
    let p = &st.players[0];
    assert!(p.shield == 0 && p.invuln > 0 && p.trapped == 0, "the shield takes the spike");
}

#[test]
fn frozen_players_stand_still_until_they_thaw() {
    let mut st = arena(&[(2, 2), (12, 10)]);
    st.players[0].remote = true;
    st.players[0].bombs = 2;
    st.bombs.push(Bomb { remote: true, ..bomb_at_rest(1, 0, 6, 6) });
    st.players[0].frozen = FROZEN_TICKS;
    hold(&mut st, 0, Input { dir: Some(Dir::Right), bomb: true, needle: true, blink: true, dig: true }, 1);
    hold(&mut st, 0, go(Dir::Right), FROZEN_TICKS as u32 - 2);
    assert_eq!((st.players[0].x, st.bombs.len()), (center(2), 1), "no move, no bomb, no remote");
    assert!(st.players[0].frozen > 0);
    hold(&mut st, 0, IDLE, 1);
    assert_eq!((st.players[0].frozen, st.players[0].thaw), (0, THAW_TICKS));
    st.players[0].chill();
    assert_eq!(st.players[0].frozen, 0, "not again right away");
    hold(&mut st, 0, go(Dir::Right), 5);
    assert!(st.players[0].x > center(2));
    hold(&mut st, 0, IDLE, THAW_TICKS as u32);
    st.players[0].chill();
    assert_eq!(st.players[0].frozen, FROZEN_TICKS);
}

#[test]
fn fire_and_monsters_still_trap_the_frozen() {
    let mut st = arena(&[(2, 2), (8, 8)]);
    st.players[0].frozen = 50;
    st.players[1].frozen = 50;
    st.flames[idx(2, 2)] = FLAME_TICKS;
    walls_around(&mut st, 8, 8);
    monsters::spawn(&mut st, Kind::Slime, 8, 8);
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players.iter().all(|p| p.trapped > 0 && p.frozen == 0));
}

/// A web on the floor at (x, y), already down.
fn web_at(st: &mut State, x: i32, y: i32) {
    st.webs.push(Web { x: x as u8, y: y as u8, fly: 0, left: WEB_LIFE });
}

/// The spider throws its webs a step or two from the players, never on one, on free floor
/// only; they are marked while they fly and hold nobody yet.
#[test]
fn a_spider_throws_webs_about_the_players() {
    for (hp, want) in [(18, 4), (5, 6)] {
        for seed in 0..40 {
            let at = [(3, 3), (18, 11)];
            let mut st = arena(&at);
            st.theme = maps::WORKSHOP;
            st.rng = splitmix(seed);
            boss_at(&mut st, 10, 6);
            (st.monsters[0].hp, st.monsters[0].max_hp) = (hp, 18);
            st.tiles[idx(4, 3)] = Tile::Crate;
            st.tiles[idx(3, 4)] = Tile::Wall;
            st.monsters[0].act = Act::Weave(monsters::WEAVE_TICKS);
            hold(&mut st, 0, IDLE, monsters::WEAVE_TICKS as u32 - 1);
            assert!(st.webs.is_empty(), "not before its move is over");
            hold(&mut st, 0, IDLE, 1);
            assert_eq!((st.webs.len(), st.monsters[0].act), (want, Act::Roam));
            for w in &st.webs {
                let (x, y) = (w.x as i32, w.y as i32);
                let near = at.iter().map(|p| (p.0 - x).abs() + (p.1 - y).abs()).min().unwrap();
                assert!((1..=2).contains(&near) && st.tile(x, y) == Tile::Floor, "{w:?}");
            }
            let cells: std::collections::BTreeSet<usize> = st.webs.iter().map(Web::cell).collect();
            assert_eq!(cells.len(), want, "each on a cell of its own");
        }
    }
}

/// Whoever steps on a web is held for WEBBED_TICKS; the web is torn and holds nobody else.
#[test]
fn a_web_holds_whoever_steps_on_it() {
    let mut st = arena(&[(2, 2), (12, 10)]);
    web_at(&mut st, 4, 2);
    let mut steps = 0;
    while st.players[0].webbed == 0 {
        hold(&mut st, 0, go(Dir::Right), 1);
        steps += 1;
        assert!(steps < 120, "never caught");
    }
    let p = &st.players[0];
    assert!((p.x - center(4)).abs() < HALF && p.trapped == 0 && p.invuln == 0);
    assert!(st.webs.is_empty());
    let x = p.x;
    let all = Input { dir: Some(Dir::Right), bomb: true, needle: true, blink: true, dig: true };
    for t in 0..WEBBED_TICKS as u32 - 1 {
        hold(&mut st, 0, if t % 2 == 0 { all } else { go(Dir::Right) }, 1);
    }
    assert_eq!((st.players[0].x, st.bombs.len(), st.players[0].webbed), (x, 0, 0));
    hold(&mut st, 0, go(Dir::Right), 5);
    assert!(st.players[0].x > x && st.players[0].webbed == 0, "free again");
}

/// Where the tortoise has slid in its shell lava burns for two seconds: it catches heroes,
/// spares the tortoise and what lies there, and a blast blows it away. The crab leaves none.
#[test]
fn a_sliding_tortoise_leaves_lava_behind() {
    let slid = |theme: u8, dir: Dir| {
        let mut st = arena(&[(1, 1)]);
        st.theme = theme;
        boss_at(&mut st, 8, 6);
        (st.monsters[0].facing, st.monsters[0].act) = (dir, Act::Slide);
        st
    };
    let burning = |st: &State| -> Vec<usize> { (0..CELLS).filter(|&c| st.flames[c] > 0).collect() };
    for dir in Dir::ALL {
        let mut st = slid(maps::LAVA, dir);
        st.items[idx(8, 6)] = Some(Item::Shield);
        let hp = st.monsters[0].hp;
        let mut ticks = 0;
        while st.monsters[0].act == Act::Slide {
            let under = st.monsters[0].cells();
            hold(&mut st, 0, IDLE, 1);
            ticks += 1;
            // never further ahead than it is
            let (dx, dy) = dir.delta();
            let front = under.iter().map(|(x, y)| x * dx + y * dy).max().unwrap();
            assert!(burning(&st).iter().all(|&c| (c as i32 % W) * dx + (c as i32 / W) * dy <= front));
        }
        let (ax, ay) = st.monsters[0].anchor();
        let gone = (ax - 8).abs() + (ay - 6).abs();
        let lava = burning(&st);
        assert!(gone > 2 && lava.len() as i32 == 2 * gone, "{dir:?}: {} cells of {gone} gone", lava.len());
        assert!(lava.iter().all(|&c| st.flame_shape[c] == FLAME_LAVA && st.flame_foe[c] && !st.monsters[0].cells().contains(&(c as i32 % W, c as i32 / W))));
        assert!(st.items[idx(8, 6)].is_some() && st.monsters[0].hp == hp, "{dir:?}: what lies there stays, and it is not hurt");

        // one cell burns away, a blast blows another one out
        let c = idx(8 + (dir == Dir::Left) as i32, 6 + (dir == Dir::Up) as i32);
        let mut blown = st.clone();
        ignite(&mut blown, c, FLAME_H, false, &vec![false; CELLS]);
        assert_eq!((blown.flames[c], blown.flame_shape[c]), (FLAME_TICKS, FLAME_H));
        let left = st.flames[c] as u32;
        assert!(left + ticks >= monsters::LAVA_TICKS as u32, "{left} ticks left after {ticks}");
        let mut on = st.clone();
        (on.players[0].x, on.players[0].y) = (center(c as i32 % W), center(c as i32 / W));
        hold(&mut on, 0, IDLE, 1);
        assert!(on.players[0].trapped > 0, "{dir:?}: whoever steps in is caught");
        hold(&mut st, 0, IDLE, left);
        assert!(st.flames[c] == 0 && st.flame_shape[c] == 0);
    }
    let mut crab = slid(maps::FROST, Dir::Right);
    let mut ticks = 0;
    while crab.monsters[0].act == Act::Slide {
        hold(&mut crab, 0, IDLE, 1);
        ticks += 1;
        assert!(ticks < 200 && burning(&crab).is_empty(), "after {ticks} ticks: {:?}", burning(&crab));
    }
}

/// A shield takes the web: both are gone, one shield to a web, and the player walks on.
#[test]
fn a_shield_and_a_web_take_each_other() {
    for shield in [1, 2] {
        let mut st = arena(&[(2, 2), (12, 10)]);
        st.players[0].shield = shield;
        web_at(&mut st, 4, 2);
        let mut last = st.players[0].x;
        for _ in 0..90 {
            hold(&mut st, 0, go(Dir::Right), 1);
            let p = &st.players[0];
            assert!(p.webbed == 0 && p.trapped == 0 && p.x > last, "it is not held up");
            last = p.x;
        }
        assert!(last > center(5), "past the web");
        assert_eq!((st.players[0].shield, st.webs.len()), (shield - 1, 0));
    }
}

/// In the air, under the ground, in a bubble, flashing after a hit and while the web is still
/// flying nobody is held.
#[test]
fn a_web_holds_only_those_on_foot_on_the_ground() {
    let tried = |change: &dyn Fn(&mut State)| {
        let mut st = arena(&[(4, 4), (12, 10)]);
        web_at(&mut st, 4, 4);
        change(&mut st);
        hold(&mut st, 0, IDLE, 1);
        assert_eq!((st.players[0].webbed, st.webs.len()), (0, 1));
    };
    tried(&|st| st.players[0].mount = plane(300));
    tried(&|st| (st.players[0].layer, st.players[0].dug) = (Layer::Under, 200));
    tried(&|st| st.players[0].trapped = 100);
    tried(&|st| st.players[0].invuln = 100);
    tried(&|st| st.webs[0].fly = WEB_FLY);
}

/// Fire burns a web, whoever made it, and it falls apart by itself in the end.
#[test]
fn webs_burn_and_wear_off() {
    let mut st = arena(&[(2, 2), (12, 10)]);
    web_at(&mut st, 6, 6);
    web_at(&mut st, 8, 6);
    st.flames[idx(6, 6)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 2);
    assert_eq!(st.webs.iter().map(Web::cell).collect::<Vec<_>>(), [idx(8, 6)]);
    hold(&mut st, 0, IDLE, WEB_LIFE as u32 - 3);
    assert_eq!(st.webs.len(), 1);
    hold(&mut st, 0, IDLE, 1);
    assert!(st.webs.is_empty());
}

/// Tied up one can still be caught, and the hit tears the web.
#[test]
fn fire_and_monsters_still_trap_the_tied() {
    let mut st = arena(&[(2, 2), (8, 8), (14, 4)]);
    st.players.iter_mut().for_each(|p| p.webbed = 100);
    st.players[2].shield = 1;
    st.flames[idx(2, 2)] = FLAME_TICKS;
    st.flames[idx(14, 4)] = FLAME_TICKS;
    walls_around(&mut st, 8, 8);
    monsters::spawn(&mut st, Kind::Slime, 8, 8);
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players.iter().all(|p| p.webbed == 0));
    assert_eq!(st.players.iter().map(|p| p.trapped > 0).collect::<Vec<_>>(), [true, true, false], "a shield left still takes the fire");
}

/// Bots walk round webs they have had time to see, and run through one only out of a blast
/// they cannot leave another way.
#[test]
fn bots_walk_round_webs() {
    let mut st = arena(&[(3, 6), (20, 1)]);
    st.players[1].team = 1;
    st.items[idx(7, 6)] = Some(Item::SpeedUp);
    web_at(&mut st, 5, 6);
    let mut brain = ai::Brain::new(5);
    for _ in 0..400 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[Input { bomb: false, ..input }]);
        assert_eq!(st.players[0].webbed, 0);
    }
    assert_eq!(st.items[idx(7, 6)], None, "it went round to the item");
    // a dead end with a web across it and a bomb inside
    let mut st = arena(&[(3, 6), (20, 1)]);
    walls_around(&mut st, 3, 6);
    st.tiles[idx(4, 6)] = Tile::Floor;
    web_at(&mut st, 4, 6);
    st.bombs.push(bomb_at_rest(1, 1, 3, 6));
    let input = ai::think(&st, 0, &mut ai::Brain::new(5));
    assert_eq!(input.dir, Some(Dir::Right));
}

#[test]
fn a_pounce_lands_on_a_free_spot_over_the_player() {
    let mut st = arena(&[(15, 10)]);
    st.theme = maps::JUNGLE;
    st.tiles[idx(16, 10)] = Tile::Wall;
    st.tiles[idx(15, 11)] = Tile::Wall;
    st.tiles[idx(14, 9)] = Tile::Crate;
    st.tiles[idx(8, 6)] = Tile::Wall;
    boss_at(&mut st, 2, 2);
    for seed in 0..40 {
        let mut st = st.clone();
        st.rng = splitmix(seed);
        st.monsters[0].timer = 0;
        hold(&mut st, 0, IDLE, 1);
        let Act::Pounce { to, .. } = st.monsters[0].act else { continue };
        assert_eq!(to, (14, 9), "the only spot over the player without a wall");
        hold(&mut st, 0, IDLE, (monsters::CROUCH_TICKS + monsters::LEAP_TICKS) as u32 - 1);
        assert!(st.monsters[0].airborne() && st.players[0].trapped == 0);
        hold(&mut st, 0, IDLE, 1);
        assert_eq!(st.monsters[0].anchor(), (14, 9));
        assert_eq!((st.monsters[0].x, st.monsters[0].y), (15 * TILE, 10 * TILE));
        assert_eq!(st.tiles[idx(14, 9)], Tile::Floor, "it breaks the crates it lands on");
        assert!(st.players[0].trapped > 0);
        return;
    }
    panic!("never pounced");
}

#[test]
fn nothing_touches_the_leopard_in_the_air() {
    let mut st = arena(&[(5, 6)]);
    st.theme = maps::JUNGLE;
    boss_at(&mut st, 4, 5);
    let hp = st.monsters[0].hp;
    st.monsters[0].act = Act::Pounce { t: monsters::LEAP_TICKS, to: (14, 5), left: 0 };
    st.flames[idx(5, 6)] = FLAME_TICKS;
    st.players[0].invuln = 2;
    hold(&mut st, 0, IDLE, 1);
    st.flames[idx(5, 6)] = 0;
    st.players[0].invuln = 0;
    hold(&mut st, 0, IDLE, 1);
    assert_eq!((st.monsters[0].hp, st.players[0].trapped), (hp, 0));
}

/// How many pounces the boss makes in a row, with a fresh player for each.
fn pounces(hp: u8) -> u8 {
    let mut st = arena(&[(3, 3), (10, 3), (17, 3)]);
    st.theme = maps::JUNGLE;
    boss_at(&mut st, 8, 9);
    st.monsters[0].hp = hp;
    st.monsters[0].calls = 2;
    st.monsters[0].act = Act::Pounce { t: 1, to: (8, 9), left: 0 };
    // one stomp or pounce, by chance: draw until it is a pounce
    for seed in 0..100 {
        let mut next = st.clone();
        next.monsters[0].act = Act::Roam;
        next.monsters[0].timer = 0;
        next.rng = splitmix(seed);
        hold(&mut next, 0, IDLE, 1);
        if matches!(next.monsters[0].act, Act::Pounce { .. }) {
            st = next;
            break;
        }
    }
    let mut count = 1;
    let mut was = u16::MAX;
    while let Act::Pounce { t, .. } = st.monsters[0].act {
        count += (t > was) as u8;
        was = t;
        hold(&mut st, 0, IDLE, 1);
    }
    assert!(matches!(st.monsters[0].act, Act::Dazed(_)), "it is dazed after the last one");
    count
}

#[test]
fn the_leopard_pounces_twice_or_thrice_and_is_dazed() {
    let hp = monsters::boss_hp(3);
    assert_eq!((pounces(hp), pounces(1)), (2, 3));
}

/// Bots alone against a boss move already under way: who got caught.
fn bots_dodge(theme: u8, at: (i32, i32), act: Act, ticks: u16) {
    let mut st = arena(&[at]);
    st.theme = theme;
    boss_at(&mut st, 8, 6);
    st.monsters[0].act = act;
    let mut brain = ai::Brain::new(3);
    for _ in 0..ticks {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input]);
    }
    let p = &st.players[0];
    assert!(p.frozen == 0 && p.thaw == 0 && p.trapped == 0, "caught at {at:?}");
}

#[test]
fn a_coming_pounce_is_danger_to_bots() {
    let mut st = arena(&[(1, 1)]);
    st.theme = maps::JUNGLE;
    boss_at(&mut st, 8, 6);
    st.monsters[0].act = Act::Pounce { t: 30, to: (3, 4), left: 0 };
    let d = ai::danger_map(&st, None);
    assert!([(3, 4), (4, 4), (3, 5), (4, 5)].iter().all(|&(x, y)| d[idx(x, y)] == 30));
    assert_eq!(d[idx(5, 4)], ai::SAFE);
}

#[test]
fn bots_step_out_of_the_way_of_ice_and_pounces() {
    let wave = monsters::spike_at(6) + monsters::SPIKE_TICKS;
    // on a lane, on the other side, on a diagonal
    for at in [(6, 6), (12, 7), (6, 4)] {
        bots_dodge(maps::FROST, at, Act::Frost { t: 0, range: 6 }, wave);
    }
    // in the middle of where it will land
    for to in [(2u8, 2u8), (13, 9)] {
        let jump = monsters::CROUCH_TICKS + monsters::LEAP_TICKS;
        bots_dodge(maps::JUNGLE, (to.0 as i32, to.1 as i32), Act::Pounce { t: jump, to, left: 0 }, jump);
    }
}

/// The tile of a player just past the edge is not under the leopard, but the
/// landing catches them all the same.
#[test]
fn the_next_pounce_is_not_at_someone_just_caught() {
    for free in [true, false] {
        let mut st = arena(&[(4, 6), (15, 10)]);
        st.theme = maps::JUNGLE;
        boss_at(&mut st, 9, 2);
        st.players[0].x = 5 * TILE - 50;
        st.players[1].alive = free;
        st.monsters[0].act = Act::Pounce { t: 1, to: (5, 6), left: 1 };
        hold(&mut st, 0, IDLE, 1);
        assert!(st.players[0].trapped > 0);
        match st.monsters[0].act {
            Act::Pounce { to: (x, y), left: 0, .. } => assert!(free && (14..=15).contains(&x) && (9..=10).contains(&y), "{x} {y}"),
            act => assert!(!free && matches!(act, Act::Dazed(_)), "{act:?}"),
        }
    }
}

/// Ticks a bubble lasts under a boss that is dazed on top of it.
fn bubble_under(theme: u8) -> u16 {
    let mut st = arena(&[(6, 6)]);
    st.theme = theme;
    boss_at(&mut st, 5, 6);
    st.monsters[0].act = Act::Dazed(monsters::DAZED_TICKS);
    walls_around(&mut st, 6, 6);
    let gone = (0..TRAP_TICKS).find(|_| {
        hold(&mut st, 0, IDLE, 1);
        !st.players[0].alive
    });
    gone.unwrap()
}

#[test]
fn a_bubble_outlasts_the_dazed_leopard() {
    assert!(bubble_under(maps::FROST) < monsters::DAZED_TICKS);
    assert!(bubble_under(maps::JUNGLE) > monsters::DAZED_TICKS + 60);
}

/// On the real map, where bots used to stop right at the edge of the landing,
/// within its reach.
#[test]
fn bots_keep_clear_of_the_edge_of_a_landing() {
    let map = maps::MAPS.iter().position(|m| m.theme == maps::JUNGLE && m.mode == Mode::Boss).unwrap() as u8;
    for (seed, x, y) in [(46, 14, 13), (53, 5, 1), (124, 18, 12), (139, 5, 13), (150, 18, 6), (154, 5, 12)] {
        let mut st = new_game(map, seed, &[PlayerSpec { team: 0, hero: 0, skin: 0 }]);
        st.phase = Phase::Playing;
        st.monsters.clear();
        (st.players[0].x, st.players[0].y) = (center(x), center(y));
        boss_at(&mut st, 11, 7);
        let jump = monsters::CROUCH_TICKS + monsters::LEAP_TICKS;
        st.monsters[0].act = Act::Pounce { t: jump, to: (x as u8 - 1, y as u8 - 1), left: 0 };
        let mut brain = ai::Brain::new(seed);
        for _ in 0..jump {
            let input = ai::think(&st, 0, &mut brain);
            step(&mut st, &[input]);
        }
        assert_eq!(st.players[0].trapped, 0, "caught from {x} {y}");
    }
}

// ---------------------------------------------------------------- the newer bosses

#[test]
fn the_mole_comes_up_under_a_player_and_catches_them() {
    let mut st = arena(&[(14, 10)]);
    st.theme = maps::MEADOW;
    // walls and crates between: it goes under them
    for y in 0..H {
        st.tiles[idx(12, y)] = Tile::Wall;
    }
    st.tiles[idx(14, 9)] = Tile::Crate;
    st.tiles[idx(15, 10)] = Tile::Wall;
    boss_at(&mut st, 4, 6);
    let hp = st.monsters[0].hp;
    st.monsters[0].act = Act::Dig(1);
    hold(&mut st, 0, IDLE, 1);
    assert!(matches!(st.monsters[0].act, Act::Tunnel(_)) && st.monsters[0].underground());
    // fire does not reach it down there, and the player walking past is not caught
    st.flames.iter_mut().for_each(|f| *f = FLAME_TICKS);
    st.flame_foe.iter_mut().for_each(|f| *f = false);
    st.players[0].invuln = u16::MAX;
    hold(&mut st, 0, IDLE, 2);
    st.flames.iter_mut().for_each(|f| *f = 0);
    st.players[0].invuln = 0;
    assert_eq!(st.monsters[0].hp, hp);
    let mut rose = None;
    for _ in 0..400 {
        hold(&mut st, 0, IDLE, 1);
        if let Act::Rise { to, .. } = st.monsters[0].act {
            rose = Some(to);
            break;
        }
    }
    let to = rose.expect("it comes up");
    assert!(st.players[0].trapped == 0, "not before it is up");
    hold(&mut st, 0, IDLE, monsters::RISE_TICKS as u32);
    let m = &st.monsters[0];
    assert_eq!(m.anchor(), (to.0 as i32, to.1 as i32));
    assert!(m.cells().contains(&(14, 10)), "{to:?}: over the player");
    assert!(!m.cells().contains(&(15, 10)), "not on a wall");
    assert!(matches!(m.act, Act::Dazed(_)));
    assert!(st.players[0].trapped > 0);
    assert_eq!(st.tiles[idx(14, 9)], Tile::Floor, "it breaks the crates it comes up under");
}

#[test]
fn a_mole_out_of_time_comes_up_where_it_is() {
    let mut st = arena(&[(20, 12)]);
    st.theme = maps::MEADOW;
    boss_at(&mut st, 2, 2);
    st.monsters[0].act = Act::Tunnel(5);
    hold(&mut st, 0, IDLE, 5);
    let Act::Rise { to, .. } = st.monsters[0].act else { panic!("{:?}", st.monsters[0].act) };
    assert!((to.0 as i32) < 6 && (to.1 as i32) < 6, "{to:?}");
}

#[test]
fn lightning_strikes_the_rows_and_columns_of_the_players() {
    // marked, marked's row behind a crate, behind a wall, off every lane
    let mut st = arena(&[(5, 3), (14, 3), (5, 12), (10, 10)]);
    st.theme = maps::WORKSHOP;
    st.tiles[idx(9, 3)] = Tile::Crate;
    st.tiles[idx(5, 9)] = Tile::Wall;
    // standing in the row it strikes
    boss_at(&mut st, 16, 2);
    st.monsters[0].act = Act::Zap { t: 0, at: [Some((5, 3)), None, None, None] };
    st.bombs.push(bomb_at_rest(1, 0, 5, 1));
    hold(&mut st, 0, IDLE, monsters::ZAP_CHARGE as u32 - 1);
    assert!(st.players.iter().all(|p| p.trapped == 0), "not before the strike");
    hold(&mut st, 0, IDLE, 1);
    let caught: Vec<bool> = st.players.iter().map(|p| p.trapped > 0).collect();
    assert_eq!(caught, [true, true, false, false]);
    assert_eq!(st.tiles[idx(9, 3)], Tile::Floor, "it breaks the crate");
    assert!(st.monsters[0].hp == st.monsters[0].max_hp, "its fire spares monsters");
    assert!(st.bombs.iter().all(|b| b.fuse <= 1), "a bomb there goes off");
    hold(&mut st, 0, IDLE, monsters::ZAP_SHOW as u32);
    assert_eq!(st.monsters[0].act, Act::Roam);
}

#[test]
fn the_spider_marks_every_free_player() {
    let mut st = arena(&[(2, 2), (20, 2), (2, 12), (20, 12)]);
    st.theme = maps::WORKSHOP;
    st.players[3].trapped = 100;
    boss_at(&mut st, 10, 6);
    for seed in 0..80 {
        let mut st = st.clone();
        st.rng = splitmix(seed);
        st.monsters[0].timer = 0;
        hold(&mut st, 0, IDLE, 1);
        let Act::Zap { at, .. } = st.monsters[0].act else { continue };
        let mut at: Vec<(u8, u8)> = at.into_iter().flatten().collect();
        at.sort();
        assert_eq!(at, [(2, 2), (2, 12), (20, 2)]);
        return;
    }
    panic!("never zapped");
}

#[test]
fn the_jet_catches_players_in_its_lanes_and_washes_bombs_away() {
    // in the lane, in the other lane behind a crate, behind a wall, beside it
    let mut st = arena(&[(14, 6), (18, 7), (20, 6), (14, 8)]);
    st.theme = maps::LAKE;
    st.tiles[idx(16, 7)] = Tile::Crate;
    st.tiles[idx(19, 6)] = Tile::Wall;
    boss_at(&mut st, 8, 6);
    st.bombs.push(bomb_at_rest(1, 0, 12, 7));
    st.bombs.push(bomb_at_rest(2, 0, 12, 8));
    st.monsters[0].act = Act::Spray { t: 0, dir: Dir::Right };
    hold(&mut st, 0, IDLE, monsters::SPRAY_CHARGE as u32 - 1);
    assert!(st.players.iter().all(|p| p.trapped == 0) && st.bombs.len() == 2, "not before it blasts");
    hold(&mut st, 0, IDLE, 1);
    let caught: Vec<bool> = st.players.iter().map(|p| p.trapped > 0).collect();
    assert_eq!(caught, [true, true, false, false]);
    assert_eq!(st.tiles[idx(16, 7)], Tile::Floor);
    assert_eq!(st.bombs.iter().map(|b| b.id).collect::<Vec<_>>(), [2], "the bomb in the jet is gone");
    hold(&mut st, 0, IDLE, monsters::SPRAY_TICKS as u32);
    assert_eq!(st.monsters[0].act, Act::Roam);
}

#[test]
fn the_hippo_aims_down_a_lane_a_player_is_in() {
    for (at, want) in [((9, 1), Dir::Up), ((20, 7), Dir::Right), ((1, 6), Dir::Left), ((8, 13), Dir::Down), ((18, 12), Dir::Right)] {
        let mut st = arena(&[at]);
        st.theme = maps::LAKE;
        boss_at(&mut st, 8, 6);
        for seed in 0..80 {
            let mut st = st.clone();
            st.rng = splitmix(seed);
            st.monsters[0].timer = 0;
            hold(&mut st, 0, IDLE, 1);
            if let Act::Spray { dir, .. } = st.monsters[0].act {
                assert_eq!(dir, want, "{at:?}");
                break;
            }
        }
    }
}

/// A desert arena with a sandfin in it and players on `at`.
fn desert(at: &[(i32, i32)], boss: (i32, i32)) -> State {
    let mut st = arena(at);
    st.theme = maps::DESERT;
    boss_at(&mut st, boss.0, boss.1);
    st
}

#[test]
fn the_sandfin_comes_up_as_a_sandstorm() {
    let mut st = desert(&[(14, 10), (2, 2)], (8, 6));
    st.monsters[0].act = Act::Dig(monsters::DIG_TICKS);
    let mut ticks = 0;
    while !matches!(st.monsters[0].act, Act::Storm(_)) {
        hold(&mut st, 0, IDLE, 1);
        ticks += 1;
        assert!(ticks < 600, "never came up: {:?}", st.monsters[0].act);
    }
    assert!(st.monsters[0].cells().contains(&(14, 10)) && st.players[0].trapped > 0, "over the player, who is caught");
    // it whirls faster and faster on the spot first, so whoever stands beside it can run
    let up = (st.monsters[0].x, st.monsters[0].y);
    hold(&mut st, 0, IDLE, monsters::STORM_SPIN as u32);
    assert_eq!((st.monsters[0].x, st.monsters[0].y), up);
    // then it goes after the one it has not caught, slower than anyone runs
    let far = |st: &State| (st.monsters[0].x - st.players[1].x).abs() + (st.monsters[0].y - st.players[1].y).abs();
    let was = far(&st);
    hold(&mut st, 0, IDLE, 60);
    let went = was - far(&st);
    assert!(went > TILE && went < 60 * speed_units(0), "it went {went}");
    // and comes to rest on the grid, dazed
    ticks = 0;
    while matches!(st.monsters[0].act, Act::Storm(_)) {
        hold(&mut st, 0, IDLE, 1);
        ticks += 1;
        assert!(ticks < 400, "the storm never blows over");
    }
    let m = &st.monsters[0];
    assert!(matches!(m.act, Act::Dazed(_)) && m.x % TILE == 0 && m.y % TILE == 0, "{:?} at {}, {}", m.act, m.x, m.y);
}

#[test]
fn fire_hurts_a_sandfin_but_not_its_storm() {
    for (act, hurt) in [(Act::Storm(100), false), (Act::Dazed(100), true)] {
        let mut st = desert(&[(1, 1)], (10, 6));
        st.monsters[0].act = act;
        st.players[0].invuln = 9;
        st.flames.iter_mut().for_each(|f| *f = FLAME_TICKS);
        hold(&mut st, 0, IDLE, 1);
        assert_eq!(st.monsters[0].hp < st.monsters[0].max_hp, hurt, "{act:?}");
    }
}

#[test]
fn a_storm_breaks_crates_and_stops_at_walls() {
    let mut st = desert(&[(16, 6)], (8, 6));
    st.tiles[idx(11, 6)] = Tile::Crate;
    for y in 0..H {
        st.tiles[idx(14, y)] = Tile::Wall;
    }
    st.monsters[0].act = Act::Storm(monsters::STORM_TICKS);
    for _ in 0..monsters::STORM_TICKS {
        hold(&mut st, 0, IDLE, 1);
        assert!(st.monsters[0].cells().iter().all(|&(x, y)| st.tile(x, y) == Tile::Floor), "in a block");
    }
    assert_eq!(st.players[0].trapped, 0, "safe behind the wall");
}

#[test]
fn whoever_a_sandfin_comes_up_under_has_time_to_get_out() {
    for seed in 0..40 {
        let mut st = desert(&[(14, 10)], (8, 6));
        st.rng = splitmix(seed);
        st.monsters[0].act = Act::Rise { t: 1, to: (14, 10) };
        hold(&mut st, 0, IDLE, monsters::STORM_TICKS as u32 / 2);
        assert!(st.players[0].alive && st.players[0].trapped > 0, "seed {seed}: alone with it, and still in the bubble");
    }
}

#[test]
fn an_angry_storm_leaves_twisters_that_shrug_off_fire_catch_players_and_blow_over() {
    let twisters = |st: &State| st.monsters.iter().filter(|m| m.kind == Kind::Twister && m.alive()).count();
    let mut st = desert(&[(2, 12)], (10, 6));
    st.monsters[0].act = Act::Storm(1);
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(twisters(&st), 0, "not while it is well");
    st.monsters[0].hp = 1;
    st.monsters[0].act = Act::Storm(1);
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(twisters(&st), 2);
    let t = st.monsters.iter().find(|m| m.kind == Kind::Twister).unwrap();
    let (x, y, id) = (tile_of(t.x), tile_of(t.y), t.id);
    assert_eq!(st.tile(x, y), Tile::Floor);
    // fire everywhere
    st.monsters[0].hurt = 5;
    st.flames.iter_mut().for_each(|f| *f = FLAME_TICKS);
    st.players[0].invuln = 5;
    hold(&mut st, 0, IDLE, 1);
    assert_eq!(twisters(&st), 2, "fire does not hurt them");
    // one put right on the player catches them
    st.flames.iter_mut().for_each(|f| *f = 0);
    st.players[0].invuln = 0;
    let t = st.monsters.iter_mut().find(|m| m.id == id).unwrap();
    (t.x, t.y, t.step_left) = (center(2), center(12), 0);
    hold(&mut st, 0, IDLE, 1);
    assert!(st.players[0].trapped > 0);
    st.monsters[0].act = Act::Dazed(u16::MAX);
    hold(&mut st, 0, IDLE, (monsters::TWISTER_LIFE + monsters::DYING_TICKS) as u32);
    assert_eq!(st.monsters.iter().filter(|m| m.kind == Kind::Twister).count(), 0, "they blow over");
}

#[test]
fn bots_run_from_a_storm() {
    for at in [(11, 6), (6, 7), (9, 9), (12, 9)] {
        bots_dodge(maps::DESERT, at, Act::Storm(monsters::STORM_TICKS), monsters::STORM_TICKS);
    }
}

#[test]
fn bots_step_out_of_lightning_and_jets() {
    for at in [(5, 6), (8, 3), (11, 9)] {
        bots_dodge(maps::WORKSHOP, at, Act::Zap { t: 0, at: [Some((at.0 as u8, at.1 as u8)), None, None, None] }, monsters::ZAP_CHARGE + 2);
    }
    for at in [(13, 6), (4, 7)] {
        let dir = if at.0 > 8 { Dir::Right } else { Dir::Left };
        bots_dodge(maps::LAKE, at, Act::Spray { t: 0, dir }, monsters::SPRAY_CHARGE + 10);
    }
}

/// A toy map is its theme's map in other blocks: the same rows, mode
/// and crates, and the same boss.
#[test]
fn brush_maps_play_like_their_themes_maps() {
    let brushed: Vec<_> = maps::MAPS.iter().filter(|m| (maps::BRUSH..maps::PLAIN).contains(&m.theme)).collect();
    assert!(!brushed.is_empty());
    for m in brushed {
        let base = maps::base(m.theme);
        assert!(base < maps::BRUSH, "{}", m.name);
        let twin = maps::MAPS.iter().find(|o| o.theme == base && o.rows == m.rows).unwrap_or_else(|| panic!("{} has no map of its theme", m.name));
        assert_eq!((twin.mode, twin.crates), (m.mode, m.crates), "{}", m.name);
        assert_eq!(monsters::Boss::of(m.theme), monsters::Boss::of(base), "{}", m.name);
    }
}

/// Each mode answers for its own rules: who plays with whom, lives, the
/// length of a round, the odds of an item.
#[test]
fn each_mode_has_its_rules() {
    let battle = Mode::Battle.rules();
    assert!(!battle.co_op());
    assert_eq!((battle.lives(), battle.round_ticks()), (1, ROUND_TICKS));
    assert_eq!(battle.item_odds(), &BATTLE_ODDS[..]);
    assert!(battle.raids() && battle.airdrops());
    let boss = Mode::Boss.rules();
    assert!(boss.co_op());
    assert_eq!((boss.lives(), boss.round_ticks()), (BOSS_LIVES, BOSS_ROUND_TICKS));
    assert_eq!(boss.item_odds(), &BOSS_ODDS[..]);
    assert!(boss.raids() && boss.airdrops());
    assert!(!battle.solo() && !boss.solo());
    let sandbox = Mode::Sandbox.rules();
    assert!(sandbox.solo() && !sandbox.co_op() && !sandbox.raids() && !sandbox.airdrops());
}

/// One hero on the sandbox map, the round under way.
fn sandbox() -> State {
    let mut st = new_game(maps::first(Mode::Sandbox), 5, &[PlayerSpec { team: 0, hero: 0, skin: 0 }]);
    st.phase = Phase::Playing;
    st
}

fn stand(st: &mut State, (x, y): (i32, i32)) {
    (st.players[0].x, st.players[0].y) = (center(x), center(y));
}

/// The cells `item` lies on.
fn lying(st: &State, item: Item) -> Vec<(i32, i32)> {
    (0..CELLS).filter(|&c| st.items[c] == Some(item)).map(|c| (c as i32 % W, c as i32 / W)).collect()
}

/// Every kind of power-up lies on the shelf from the start, once, and stepping
/// off and on again takes one more each time.
#[test]
fn the_sandbox_shelf_has_every_item_and_fills_up_again() {
    let mut st = sandbox();
    for (item, _) in BATTLE_ODDS {
        assert_eq!(lying(&st, item).len(), 1, "{item:?}");
    }
    let at = lying(&st, Item::BombUp)[0];
    let home = st.player_tile(0);
    assert!((0..H).all(|y| st.items[idx(home.0, y)].is_none()), "nothing to step on by chance above or below the start");
    for bombs in 2..=MAX_BOMBS {
        stand(&mut st, at);
        hold(&mut st, 0, IDLE, 30);
        assert_eq!(st.players[0].bombs, bombs, "one for each time it steps on");
        stand(&mut st, home);
        hold(&mut st, 0, IDLE, 2);
    }
    for (item, _) in BATTLE_ODDS {
        assert_eq!(lying(&st, item).len(), 1, "{item:?} is back");
    }
}

/// Fire clears the shelf as it does any floor, and it fills up once it is out.
#[test]
fn the_sandbox_shelf_burns_and_comes_back() {
    let mut st = sandbox();
    let at = lying(&st, Item::Kick)[0];
    st.flames[idx(at.0, at.1)] = 10;
    st.items[idx(at.0, at.1)] = None;
    hold(&mut st, 0, IDLE, 5);
    assert_eq!(lying(&st, Item::Kick), [], "not into the fire");
    hold(&mut st, 0, IDLE, 6);
    assert_eq!(lying(&st, Item::Kick), [at]);
}

/// Broken crates come back, but never next to the hero, and nothing piles up
/// where they stand.
#[test]
fn sandbox_crates_come_back_away_from_the_hero() {
    let mut st = sandbox();
    let crates: Vec<usize> = (0..CELLS).filter(|&c| st.tiles[c] == Tile::Crate).collect();
    assert!(crates.len() >= 40);
    for &c in &crates {
        st.tiles[c] = Tile::Floor;
        st.items[c] = Some(Item::Needle);
    }
    stand(&mut st, (0, 2));
    hold(&mut st, 0, IDLE, RESTOCK);
    let (near, far): (Vec<usize>, Vec<usize>) = crates.iter().partition(|&&c| c as i32 % W <= 2 && c as i32 / W <= 4);
    assert!(near.len() == 6 && near.iter().all(|&c| st.tiles[c] == Tile::Floor), "none within two cells of the hero");
    assert!(far.iter().all(|&c| st.tiles[c] == Tile::Crate && st.items[c].is_none()), "all the others");
}

/// Nothing ends a round there: not the clock, not being caught again and again,
/// and nothing comes from the sky.
#[test]
fn a_sandbox_round_never_ends() {
    let mut st = sandbox();
    let mut caught = 0;
    for _ in 0..2 * ROUND_TICKS {
        if st.players[0].alive && st.players[0].trapped == 0 && st.players[0].invuln == 0 {
            st.players[0].hit();
            caught += 1;
        }
        step(&mut st, &[IDLE]);
        assert!(st.phase == Phase::Playing && st.raid.is_none() && st.airdrop.is_none() && st.monsters.is_empty());
        assert!(st.time_left >= ROUND_TICKS / 2, "the clock stands");
    }
    assert!(caught > 20, "caught {caught} times, back each time");
}

/// A boss round is lost, with no winner, once nobody is left to play.
#[test]
fn boss_round_is_lost_when_nobody_is_left() {
    let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let mut st = new_game(maps::first(Mode::Boss), 7, &specs);
    st.phase = Phase::Playing;
    for p in &mut st.players {
        (p.alive, p.respawn, p.lives) = (false, 0, 0);
    }
    step(&mut st, &[IDLE, IDLE]);
    assert!(matches!(st.phase, Phase::Over { winner: None, .. }), "{:?}", st.phase);
}

/// In a battle the last team standing wins.
#[test]
fn battle_round_goes_to_the_last_team() {
    let mut st = board(&[(1, 1, 0), (5, 5, 1)]);
    (st.players[0].alive, st.players[0].lives) = (false, 0);
    step(&mut st, &[IDLE, IDLE]);
    assert!(matches!(st.phase, Phase::Over { winner: Some(1), .. }), "{:?}", st.phase);
}

/// The boss's waves are kept by boss rounds only.
#[test]
fn waves_live_in_boss_rounds_only() {
    let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    assert!(new_game(maps::first(Mode::Battle), 7, &specs).waves().is_none());
    let st = new_game(maps::first(Mode::Boss), 7, &specs);
    assert_eq!(st.waves().map(|w| w.wave), Some(1));
}

/// Every game has the cells of four layers, the ground's first; an old map
/// uses only the ground and leaves the rest empty.
#[test]
fn a_new_game_has_four_layers_and_uses_only_the_ground() {
    let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let st = new_game(maps::first(Mode::Battle), 7, &specs);
    assert_eq!(st.tiles.len(), LAYERS * CELLS);
    assert_eq!((st.items.len(), st.flames.len(), st.flame_shape.len(), st.flame_foe.len()), (LAYERS * CELLS, LAYERS * CELLS, LAYERS * CELLS, LAYERS * CELLS));
    assert!(st.players.iter().all(|p| p.layer == Layer::Ground));
    assert_eq!(st.levels, Layer::Ground.bit());
    assert!(st.tiles[CELLS..].iter().all(|&t| t == Tile::Floor));
    assert!(st.items[CELLS..].iter().all(Option::is_none) && st.flames[CELLS..].iter().all(|&f| f == 0));
    assert_eq!(lidx(Layer::Upper, 2, 3), Layer::Upper.slot() * CELLS + idx(2, 3));
    assert_eq!(Layer::of(lidx(Layer::Under, 2, 3)), Layer::Under);
    assert_eq!(Layer::Ground.slot(), 0);
}

// ---------------------------------------------------------------- layers

/// An open board on every layer, with heroes (x, y, team, layer), playing.
fn layered_board(players: &[(i32, i32, u8, Layer)]) -> State {
    let mut st = board(&players.iter().map(|&(x, y, team, _)| (x, y, team)).collect::<Vec<_>>());
    st.levels = Layer::ALL.iter().fold(0, |b, l| b | l.bit());
    for (p, &(_, _, _, layer)) in st.players.iter_mut().zip(players) {
        p.layer = layer;
    }
    st
}

/// A hero walks on its own layer: a wall on another layer is no wall to it.
#[test]
fn a_hero_walks_on_its_own_layer() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Upper), (2, 6, 1, Layer::Ground)]);
    st.tiles[idx(4, 2)] = Tile::Wall;
    st.tiles[lidx(Layer::Upper, 4, 6)] = Tile::Wall;
    let both = Input { dir: Some(Dir::Right), ..Input::default() };
    for _ in 0..90 {
        step(&mut st, &[both, both]);
    }
    assert!(tile_of(st.players[0].x) > 4, "the ground's wall stopped the hero upstairs");
    assert!(tile_of(st.players[1].x) > 4, "the upper floor's wall stopped the hero on the ground");
    st.tiles[lidx(Layer::Upper, 10, 2)] = Tile::Wall;
    for _ in 0..120 {
        step(&mut st, &[both, IDLE]);
    }
    assert!(tile_of(st.players[0].x) < 10, "its own layer's wall stops it");
}

/// A blast burns its own layer only.
#[test]
fn a_blast_hurts_only_its_own_layer() {
    let mut st = layered_board(&[(5, 5, 0, Layer::Ground), (5, 5, 1, Layer::Upper)]);
    st.bombs.push(Bomb { fuse: 1, range: 2, ..bomb_at_rest(1, 0, 5, 5) });
    hold(&mut st, 0, IDLE, 2);
    assert!(st.players[0].trapped > 0 || !st.players[0].alive, "the ground burns");
    assert!(st.players[1].alive && st.players[1].trapped == 0, "upstairs does not");
    assert!(st.flames[lidx(Layer::Upper, 5, 5)] == 0 && st.flames[idx(6, 5)] > 0);
}

/// A bomb stands in the way on its own layer only.
#[test]
fn a_bomb_blocks_only_its_own_layer() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Upper), (2, 6, 1, Layer::Ground)]);
    st.bombs.push(bomb_at_rest(1, 1, 4, 2));
    st.bombs.push(bomb_at_rest(2, 1, 4, 6));
    let both = Input { dir: Some(Dir::Right), ..Input::default() };
    for _ in 0..90 {
        step(&mut st, &[both, both]);
    }
    assert!(tile_of(st.players[0].x) > 4, "a bomb on the ground does not block upstairs");
    assert!(tile_of(st.players[1].x) < 4, "a bomb on the ground blocks the ground");
}

/// An item lies on its layer, and only a hero on that layer picks it up.
#[test]
fn items_lie_on_their_layer() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Ground), (2, 6, 1, Layer::Upper)]);
    st.items[lidx(Layer::Upper, 3, 2)] = Some(Item::BombUp);
    st.items[lidx(Layer::Upper, 3, 6)] = Some(Item::BombUp);
    let both = Input { dir: Some(Dir::Right), ..Input::default() };
    for _ in 0..40 {
        step(&mut st, &[both, both]);
    }
    assert_eq!(st.players[0].bombs, 1, "the hero on the ground walked under it");
    assert_eq!(st.players[1].bombs, 2, "the hero upstairs picked it up");
    assert!(st.items[lidx(Layer::Upper, 3, 2)].is_some());
}

/// The upper floor's gaps are no floor: feet and fire stop there.
#[test]
fn void_stops_feet_and_fire() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Upper), (9, 9, 1, Layer::Ground)]);
    st.tiles[lidx(Layer::Upper, 5, 2)] = Tile::Void;
    hold(&mut st, 0, go(Dir::Right), 90);
    assert!(tile_of(st.players[0].x) < 5, "it walked into the gap");
    st.bombs.push(Bomb { fuse: 1, range: 4, layer: Layer::Upper, ..bomb_at_rest(1, 1, 3, 4) });
    st.tiles[lidx(Layer::Upper, 5, 4)] = Tile::Void;
    hold(&mut st, 0, IDLE, 2);
    assert!(st.flames[lidx(Layer::Upper, 4, 4)] > 0, "the upper floor burns");
    assert_eq!((st.flames[lidx(Layer::Upper, 5, 4)], st.flames[lidx(Layer::Upper, 6, 4)]), (0, 0), "the gap stops the fire");
    assert_eq!(st.flames[idx(4, 4)], 0, "the ground below does not burn");
}

/// A bomb kicked along the upper floor stops at its edge.
#[test]
fn a_kicked_bomb_stops_at_the_edge_of_the_upper_floor() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Upper), (9, 9, 1, Layer::Ground)]);
    st.players[0].kick = true;
    st.bombs.push(Bomb { layer: Layer::Upper, ..bomb_at_rest(1, 1, 3, 2) });
    st.tiles[lidx(Layer::Upper, 7, 2)] = Tile::Void;
    hold(&mut st, 0, go(Dir::Right), 20);
    hold(&mut st, 0, IDLE, 120);
    let b = &st.bombs[0];
    assert_eq!((b.tx, b.ty, b.layer), (6, 2, Layer::Upper));
}

/// A hero out of lives upstairs leaves its things upstairs.
#[test]
fn a_hero_upstairs_drops_items_upstairs() {
    let mut st = layered_board(&[(4, 4, 0, Layer::Upper), (12, 12, 1, Layer::Ground)]);
    st.players[0].bombs = 4;
    (st.players[0].alive, st.players[0].lives) = (false, 1);
    hold(&mut st, 1, IDLE, 1);
    assert!(st.items[CELLS..].iter().any(Option::is_some), "dropped upstairs");
    assert!(st.items[..CELLS].iter().all(Option::is_none), "nothing on the ground");
}

/// A hero that loses a life upstairs comes back on the ground, at home.
#[test]
fn a_hero_losing_a_life_upstairs_comes_back_on_the_ground() {
    let mut st = arena(&[(1, 11), (17, 11)]);
    st.levels |= Layer::Upper.bit();
    st.players[0].layer = Layer::Upper;
    (st.players[0].alive, st.players[0].respawn) = (false, 0);
    hold(&mut st, 1, IDLE, RESPAWN_TICKS as u32 + 2);
    assert!(st.players[0].alive);
    assert_eq!(st.players[0].layer, Layer::Ground);
}

/// An air raid burns the ground: heroes upstairs are safe from it.
#[test]
fn raid_fire_spares_heroes_upstairs() {
    let mut st = layered_board(&[(5, 6, 0, Layer::Ground), (9, 6, 1, Layer::Upper)]);
    // a bomb upstairs on the plane's row, next to the hero there
    st.bombs.push(Bomb { fuse: 5000, range: 2, layer: Layer::Upper, ..bomb_at_rest(1, 1, 10, 6) });
    st.raid = Some(Raid { vertical: false, line: 6, back: false, t: 0 });
    hold(&mut st, 0, IDLE, Raid::lands(W - 1) as u32 + 2);
    assert!(st.players[0].trapped > 0 || !st.players[0].alive, "the raid burns the ground");
    assert!(st.players[1].alive && st.players[1].trapped == 0, "and not upstairs");
    assert!(st.bombs.iter().any(|b| b.layer == Layer::Upper && b.fuse > 1000), "nor sets off the bombs there");
}

/// Monsters walk the ground and only touch heroes there.
#[test]
fn monsters_hunt_only_on_the_ground() {
    let mut st = arena(&[(6, 6), (8, 6)]);
    st.levels |= Layer::Upper.bit();
    st.players[1].layer = Layer::Upper;
    monsters::spawn(&mut st, Kind::Slime, 6, 6);
    monsters::spawn(&mut st, Kind::Slime, 8, 6);
    for m in &mut st.monsters {
        m.act = Act::Roam;
    }
    hold(&mut st, 0, IDLE, 2);
    assert!(st.players[0].trapped > 0 || !st.players[0].alive, "touched on the ground");
    assert!(st.players[1].alive && st.players[1].trapped == 0, "not upstairs");
}

/// Walking onto the stairs takes a hero up; walking back onto them, down.
#[test]
fn walking_onto_the_stairs_goes_up_and_back_down() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Ground), (12, 12, 1, Layer::Ground)]);
    st.tiles[idx(4, 2)] = Tile::Stairs;
    st.tiles[lidx(Layer::Upper, 4, 2)] = Tile::Stairs;
    hold(&mut st, 0, go(Dir::Right), 60);
    assert_eq!(st.players[0].layer, Layer::Upper, "up the stairs");
    assert!(tile_of(st.players[0].x) > 4, "and on along the upper floor");
    hold(&mut st, 0, go(Dir::Left), 60);
    assert_eq!(st.players[0].layer, Layer::Ground, "back down");
}

/// Walking into a hole takes a hero down to the tunnels.
#[test]
fn walking_into_a_hole_goes_under() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Ground), (12, 12, 1, Layer::Ground)]);
    st.tiles[idx(4, 2)] = Tile::Hole;
    st.tiles[lidx(Layer::Under, 4, 2)] = Tile::Hole;
    hold(&mut st, 0, go(Dir::Right), 60);
    assert_eq!(st.players[0].layer, Layer::Under);
}

/// Standing still on the stairs changes nothing: only walking onto them does.
#[test]
fn standing_on_the_stairs_keeps_the_layer() {
    let mut st = layered_board(&[(4, 2, 0, Layer::Ground), (12, 12, 1, Layer::Ground)]);
    st.tiles[idx(4, 2)] = Tile::Stairs;
    st.tiles[lidx(Layer::Upper, 4, 2)] = Tile::Stairs;
    hold(&mut st, 0, IDLE, 120);
    assert_eq!(st.players[0].layer, Layer::Ground);
    hold(&mut st, 0, go(Dir::Right), 30);
    hold(&mut st, 0, go(Dir::Left), 30);
    let layer = st.players[0].layer;
    hold(&mut st, 0, IDLE, 120);
    assert_eq!(st.players[0].layer, layer, "stopped on the stairs, it stays where it got to");
}

/// Fire burns its own layer up to the stairs, and not the hero upstairs on them.
#[test]
fn fire_does_not_climb_the_stairs() {
    let mut st = layered_board(&[(4, 2, 0, Layer::Upper), (12, 12, 1, Layer::Ground)]);
    st.tiles[idx(4, 2)] = Tile::Stairs;
    st.tiles[lidx(Layer::Upper, 4, 2)] = Tile::Stairs;
    st.bombs.push(Bomb { fuse: 1, range: 2, ..bomb_at_rest(1, 1, 3, 2) });
    hold(&mut st, 0, IDLE, 2);
    assert!(st.flames[idx(4, 2)] > 0, "the ground's stairs burn");
    assert!(st.players[0].alive && st.players[0].trapped == 0, "the hero on the upper stairs does not");
}

/// The four-layer map.
fn four_layers() -> u8 {
    maps::MAPS.iter().position(|m| m.slug == "22-thap-bon-tang").expect("the four-layer map") as u8
}

/// A bot goes up the stairs to an enemy standing on the upper floor.
#[test]
fn a_bot_climbs_to_its_enemy_upstairs() {
    let specs: Vec<PlayerSpec> = (0..2).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let mut st = new_game(four_layers(), 3, &specs);
    // no crates to break on the way: what is measured is finding the stairs
    st.tiles.iter_mut().filter(|t| **t == Tile::Crate).for_each(|t| *t = Tile::Floor);
    st.phase = Phase::Playing;
    (st.players[1].x, st.players[1].y, st.players[1].layer) = (center(11), center(6), Layer::Upper);
    let mut brain = ai::Brain::new(5);
    let mut met = false;
    for _ in 0..1800 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input, IDLE]);
        let (a, b) = (&st.players[0], &st.players[1]);
        if a.layer == Layer::Upper && (tile_of(a.x) - tile_of(b.x)).abs() + (tile_of(a.y) - tile_of(b.y)).abs() <= 1 {
            met = true;
            break;
        }
    }
    assert!(met, "the bot never came up to its enemy");
}

/// A bot weighs blasts on its own layer: one upstairs beside it makes it run,
/// one on the ground below it does not threaten it.
#[test]
fn a_bot_runs_from_a_blast_on_its_layer() {
    let mut st = layered_board(&[(5, 5, 0, Layer::Upper), (12, 12, 1, Layer::Ground)]);
    st.bombs.push(Bomb { fuse: 40, range: 2, ..bomb_at_rest(1, 1, 6, 5) });
    assert_eq!(ai::danger_map(&st, None)[lidx(Layer::Upper, 5, 5)], ai::SAFE, "a bomb on the ground is no danger upstairs");
    st.bombs[0].layer = Layer::Upper;
    assert!(ai::danger_map(&st, None)[lidx(Layer::Upper, 5, 5)] < ai::SAFE);
    let mut brain = ai::Brain::new(1);
    for _ in 0..60 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input, IDLE]);
    }
    assert!(st.players[0].alive && st.players[0].trapped == 0, "the bot ran from the blast upstairs");
}

/// Four bots play the four-layer map to its end, none standing about.
#[test]
fn bots_fight_on_the_four_layer_map() {
    let specs: Vec<PlayerSpec> = (0..4).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
    let mut st = new_game(four_layers(), 9, &specs);
    let mut brains: Vec<ai::Brain> = (0..4).map(|i| ai::Brain::new(9 ^ ((i as u64) << 20))).collect();
    let mut still = [0u32; 4];
    let mut last = [(0, 0, Layer::Ground); 4];
    for _ in 0..15_000 {
        let inputs: Vec<Input> = brains.iter_mut().enumerate().map(|(i, b)| ai::think(&st, i, b)).collect();
        step(&mut st, &inputs);
        if matches!(st.phase, Phase::Over { .. }) {
            break;
        }
        for (i, p) in st.players.iter().enumerate() {
            let now = (p.x, p.y, p.layer);
            still[i] = if p.alive && p.trapped == 0 && matches!(st.phase, Phase::Playing) && now == last[i] { still[i] + 1 } else { 0 };
            last[i] = now;
            assert!(still[i] < 600, "bot {i} stood about at {now:?}");
        }
    }
    assert!(matches!(st.phase, Phase::Over { .. }), "the round did not end");
}

/// Stairs whose foot is on one side and top on another (each layer its
/// own side): stepping back off the way one came goes back down.
#[test]
fn stepping_back_off_the_stairs_comes_back_down() {
    let mut st = layered_board(&[(6, 8, 0, Layer::Ground), (12, 12, 1, Layer::Ground)]);
    let upper = |x: i32, y: i32| lidx(Layer::Upper, x, y);
    for c in CELLS..2 * CELLS {
        st.tiles[Layer::Upper.slot() * CELLS + c % CELLS] = Tile::Void;
    }
    st.tiles[idx(6, 6)] = Tile::Stairs;
    st.tiles[upper(6, 6)] = Tile::Stairs;
    // the foot below on the ground, the top above upstairs
    for (x, y) in [(5, 6), (7, 6), (6, 5)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    for (x, y) in [(6, 5), (6, 4)] {
        st.tiles[upper(x, y)] = Tile::Floor;
    }
    while tile_of(st.players[0].y) > 6 {
        hold(&mut st, 0, go(Dir::Up), 1);
    }
    assert_eq!(st.players[0].layer, Layer::Upper, "on the stairs");
    let walk = |st: &mut State, d: Dir, to: i32| {
        for _ in 0..90 {
            if tile_of(st.players[0].y) == to {
                break;
            }
            hold(st, 0, go(d), 1);
        }
        (tile_of(st.players[0].y), st.players[0].layer)
    };
    assert_eq!(walk(&mut st, Dir::Down, 7), (7, Layer::Ground), "back down at their foot");
    assert_eq!(walk(&mut st, Dir::Up, 4), (4, Layer::Upper), "and up past their top");
}

/// Bombs lie on plain floor only: not on stairs or holes, where they would
/// stand on one layer and be walked into from the other.
#[test]
fn bombs_go_only_on_the_floor() {
    let mut st = layered_board(&[(4, 2, 0, Layer::Ground), (12, 12, 1, Layer::Ground)]);
    st.tiles[idx(4, 2)] = Tile::Stairs;
    st.tiles[lidx(Layer::Upper, 4, 2)] = Tile::Stairs;
    st.tiles[idx(8, 2)] = Tile::Hole;
    st.tiles[lidx(Layer::Under, 8, 2)] = Tile::Hole;
    hold(&mut st, 0, Input { bomb: true, ..IDLE }, 1);
    assert!(st.bombs.is_empty(), "none placed on the stairs");
    // one kicked towards the hole stops before it
    st.bombs.push(Bomb { slide: Some(Dir::Right), ..bomb_at_rest(1, 1, 6, 2) });
    hold(&mut st, 0, IDLE, 30);
    assert_eq!((st.bombs[0].tx, st.bombs[0].ty), (7, 2), "the kicked bomb stops short of the hole");
    // one thrown over the hole lands beyond it
    st.bombs.clear();
    st.players[0].glove = true;
    st.players[0].facing = Dir::Right;
    st.bombs.push(bomb_at_rest(2, 0, 5, 2));
    (st.players[0].x, st.players[0].y) = (center(5), center(2));
    let mut b = st.clone();
    b.bombs[0].tx = 5;
    hold(&mut st, 0, Input { bomb: true, ..IDLE }, 1);
    assert!(st.bombs[0].fly > 0, "thrown");
    assert_ne!((st.bombs[0].tx, st.bombs[0].ty), (8, 2), "not onto the hole");
}

/// A bot in the tunnels does not climb out of a hole into a blast on the
/// ground: what lies past stairs and holes is the other layer.
#[test]
fn a_bot_does_not_climb_out_into_a_blast() {
    for seed in 0..12 {
        let mut st = layered_board(&[(4, 4, 0, Layer::Under), (20, 12, 1, Layer::Ground)]);
        for c in 0..CELLS {
            st.tiles[Layer::Under.slot() * CELLS + c] = Tile::Wall;
        }
        st.tiles[idx(4, 2)] = Tile::Hole;
        for (x, y) in [(4, 2), (4, 3), (4, 4), (4, 5)] {
            st.tiles[lidx(Layer::Under, x, y)] = if y == 2 { Tile::Hole } else { Tile::Floor };
        }
        // a bomb on the ground whose blast covers the hole's top
        st.bombs.push(Bomb { fuse: 90, range: 2, ..bomb_at_rest(1, 1, 6, 2) });
        let mut brain = ai::Brain::new(seed);
        for _ in 0..140 {
            let input = ai::think(&st, 0, &mut brain);
            step(&mut st, &[input, IDLE]);
        }
        let p = &st.players[0];
        assert!(p.alive && p.trapped == 0, "seed {seed}: the bot climbed out into the blast ({:?} at {}, {})", p.layer, tile_of(p.x), tile_of(p.y));
    }
}

/// The plane's full tank.
const TANK: u16 = MountKind::Plane.spec().fuel;

/// A plane with `fuel` ticks left and both its hits still to take.
fn plane(fuel: u16) -> Option<Mount> {
    Some(Mount { fuel, ..Mount::new(MountKind::Plane) })
}

/// A hero on a plane with `fuel` ticks left at (x, y) on an open board, the other far off.
fn flier(x: i32, y: i32, fuel: u16) -> State {
    let mut st = board(&[(x, y, 0), (20, 12, 1)]);
    st.players[0].mount = plane(fuel);
    st
}

/// Picked up, the hero rides a plane with a full tank and two hits to take.
#[test]
fn picking_up_a_plane_mounts_it() {
    assert_eq!(*MountKind::Plane.spec(), MountSpec { fuel: 900, hits: 2, speed: 3 });
    assert_eq!(MountKind::Plane.item(), Item::Plane);
    assert_eq!(Item::Plane.mount(), Some(MountKind::Plane));
    assert_eq!(Item::Kick.mount(), None);
    let mut st = board(&[(2, 2, 0), (20, 12, 1)]);
    assert_eq!((st.players[0].mount, st.players[0].fuel()), (None, 0));
    st.items[idx(3, 2)] = Some(Item::Plane);
    hold(&mut st, 0, go(Dir::Right), 20);
    let m = st.players[0].mount.expect("riding");
    assert_eq!((m.kind, m.hits), (MountKind::Plane, 2));
    assert!(m.fuel > 880 && m.fuel == st.players[0].fuel(), "a full tank: {}", m.fuel);
}

/// Another plane fills up the one ridden, tank and hits. The hero stays up
/// all along, even over a wall.
#[test]
fn another_plane_fills_it_up() {
    let mut st = flier(2, 2, 100);
    st.players[0].mount = Some(Mount { kind: MountKind::Plane, fuel: 100, hits: 1 });
    st.tiles[idx(3, 2)] = Tile::Wall;
    st.items[idx(4, 2)] = Some(Item::Plane);
    while tile_of(st.players[0].x) < 4 {
        hold(&mut st, 0, go(Dir::Right), 1);
        assert!(st.players[0].flying(), "still up at {}", tile_of(st.players[0].x));
    }
    let m = st.players[0].mount.expect("riding");
    assert!(m.fuel > TANK - 5 && m.hits == 2, "filled up, tank and hits: {m:?}");
}

/// A plane takes two hits for its rider, before the shield: the first leaves
/// it flying, the second brings it down.
#[test]
fn a_plane_takes_two_hits() {
    let mut st = board(&[(4, 2, 0), (20, 12, 1)]);
    st.players[0].mount = plane(600);
    st.players[0].shield = 1;
    st.flames[idx(4, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 2);
    let p = &st.players[0];
    assert!(p.trapped == 0 && p.invuln > 0, "not trapped, a moment to get away");
    assert_eq!((p.shield, p.mount.map(|m| m.hits)), (1, Some(1)), "the plane took it, not the shield");
    assert!(p.flying() && p.fuel() > 500, "still flying");
    st.players[0].invuln = 0;
    let c = idx(tile_of(st.players[0].x), tile_of(st.players[0].y));
    st.flames[c] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 2);
    let p = &st.players[0];
    assert!(!p.flying() && p.trapped == 0, "down, not trapped");
    assert_eq!(p.shield, 1, "the shield is still there");
}

/// An ice spike costs a ride one of its hits instead of freezing the rider.
#[test]
fn an_ice_spike_costs_a_ride_a_hit() {
    let mut st = flier(4, 2, TANK);
    st.players[0].chill();
    let p = &st.players[0];
    assert_eq!(p.frozen, 0, "not frozen");
    assert_eq!(p.mount.map(|m| m.hits), Some(1), "a hit taken");
}

/// A plane goes three speed levels faster than its rider walks, past the top
/// speed on foot too; a skull's slowness still wins.
#[test]
fn a_plane_is_faster_than_walking() {
    let mut st = board(&[(2, 2, 0), (2, 6, 1)]);
    st.players[0].mount = plane(600);
    assert_eq!(st.players[0].pace(), speed_units(3));
    st.players[0].speed = MAX_SPEED;
    assert_eq!(st.players[0].pace(), speed_units(MAX_SPEED + 3));
    st.players[0].speed = 0;
    for _ in 0..60 {
        step(&mut st, &[go(Dir::Right), go(Dir::Right)]);
    }
    assert!(st.players[0].x > st.players[1].x, "ahead of the walker: {} against {}", st.players[0].x, st.players[1].x);
    st.players[0].slow = 100;
    assert_eq!(st.players[0].pace(), SLOW_SPEED);
}

/// The plane's last hit over a wall brings it down beside the wall.
#[test]
fn a_planes_last_hit_over_a_wall_lands_beside_it() {
    let mut st = board(&[(4, 4, 0), (20, 12, 1)]);
    st.players[0].mount = Some(Mount { kind: MountKind::Plane, fuel: 600, hits: 1 });
    for (x, y) in [(4, 4), (4, 3), (3, 4)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    st.tiles[idx(5, 4)] = Tile::Crate;
    st.players[0].hit();
    hold(&mut st, 0, IDLE, 2);
    let p = &st.players[0];
    let (x, y) = (tile_of(p.x), tile_of(p.y));
    assert!(!p.flying(), "down");
    assert_eq!(st.tiles[idx(x, y)], Tile::Floor, "on floor, at ({x}, {y})");
    assert_eq!((x - 4).abs() + (y - 4).abs(), 1, "next to where it was");
}

/// Flying goes through walls, crates and bombs, and not off the board.
#[test]
fn a_plane_flies_through_walls_crates_and_bombs() {
    let mut st = flier(2, 2, TANK);
    st.players[0].kick = true;
    st.tiles[idx(4, 2)] = Tile::Wall;
    st.tiles[idx(6, 2)] = Tile::Crate;
    st.bombs.push(Bomb { fuse: 5000, ..bomb_at_rest(1, 1, 8, 2) });
    hold(&mut st, 0, go(Dir::Right), 150);
    assert!(tile_of(st.players[0].x) > 9, "flew past them, at {}", tile_of(st.players[0].x));
    assert_eq!(st.bombs[0].slide, None, "and kicked nothing");
    hold(&mut st, 0, go(Dir::Up), 120);
    assert_eq!(st.players[0].y, center(0), "but not off the board");
}

/// The tank running dry over a wall, the hero comes down beside it, in the
/// middle of a cell it can stand in, on its own layer.
#[test]
fn a_plane_running_out_over_a_wall_lands_beside_it() {
    let mut st = flier(4, 4, 2);
    for (x, y) in [(4, 4), (4, 3), (3, 4)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    st.tiles[idx(5, 4)] = Tile::Crate;
    hold(&mut st, 0, IDLE, 3);
    let p = &st.players[0];
    let (x, y) = (tile_of(p.x), tile_of(p.y));
    assert!(!p.flying(), "down");
    assert_eq!(st.tiles[idx(x, y)], Tile::Floor, "on floor, at ({x}, {y})");
    assert_eq!((p.x, p.y), (center(x), center(y)), "in the middle of its cell");
    assert_eq!((x - 4).abs() + (y - 4).abs(), 1, "next to where it was");
}

/// The hit that takes a plane brings its rider down out of the fire, neither
/// trapped nor cost the shield, with a moment to get away.
#[test]
fn a_planes_last_hit_brings_it_down_out_of_the_fire() {
    let mut st = flier(4, 2, 300);
    st.players[0].mount = Some(Mount { kind: MountKind::Plane, fuel: 300, hits: 1 });
    st.players[0].shield = 1;
    st.flames[idx(4, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 2);
    let p = &st.players[0];
    assert!(p.trapped == 0 && p.alive, "not trapped");
    assert_eq!(p.shield, 1, "the shield is still there");
    assert!(p.invuln > 0, "a moment to get away");
    assert!(!p.flying(), "the plane is gone");
    assert_eq!(st.flames[idx(tile_of(p.x), tile_of(p.y))], 0, "it came down out of the fire");
}

/// Over a wall there is no floor to put a bomb on.
#[test]
fn no_bomb_from_the_air_over_a_wall() {
    let mut st = flier(4, 2, 300);
    st.tiles[idx(4, 2)] = Tile::Wall;
    hold(&mut st, 0, Input { bomb: true, ..IDLE }, 1);
    assert!(st.bombs.is_empty(), "none over the wall");
    st.tiles[idx(4, 2)] = Tile::Floor;
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, Input { bomb: true, ..IDLE }, 1);
    assert_eq!(st.bombs.len(), 1, "one over the floor");
}

/// Flying over a hole or stairs keeps the hero on its layer.
#[test]
fn flying_over_a_hole_keeps_the_layer() {
    let mut st = layered_board(&[(2, 2, 0, Layer::Ground), (20, 12, 1, Layer::Ground)]);
    st.players[0].mount = plane(TANK);
    st.tiles[idx(4, 2)] = Tile::Hole;
    st.tiles[lidx(Layer::Under, 4, 2)] = Tile::Hole;
    st.tiles[idx(7, 2)] = Tile::Stairs;
    st.tiles[lidx(Layer::Upper, 7, 2)] = Tile::Stairs;
    hold(&mut st, 0, go(Dir::Right), 120);
    assert!(tile_of(st.players[0].x) > 7);
    assert_eq!(st.players[0].layer, Layer::Ground);
}

/// A flying bot goes straight through a wall to what it wants, where on
/// foot it would go all the way round.
#[test]
fn a_flying_bot_takes_a_short_cut_through_walls() {
    let mut st = flier(2, 6, TANK);
    // a wall from top to bottom but for a gap far below
    for y in 0..H - 1 {
        st.tiles[idx(4, y)] = Tile::Wall;
    }
    st.items[idx(6, 6)] = Some(Item::Kick);
    let mut brain = ai::Brain::new(3);
    for _ in 0..120 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input, IDLE]);
    }
    let (x, y) = (tile_of(st.players[0].x), tile_of(st.players[0].y));
    assert!(st.players[0].kick, "picked up the kick behind the wall, at ({x}, {y})");
}

/// A bot leaves a plane alone while its own has a full tank and every hit
/// left, and takes it when its own is nearly dry.
#[test]
fn a_bot_takes_a_plane_when_it_needs_one() {
    for (fuel, takes) in [(TANK, false), (100, true)] {
        let mut st = flier(2, 2, fuel);
        st.items[idx(5, 2)] = Some(Item::Plane);
        let mut brain = ai::Brain::new(3);
        for _ in 0..90 {
            if !takes {
                st.players[0].mount = plane(TANK);
            }
            let input = ai::think(&st, 0, &mut brain);
            step(&mut st, &[input, IDLE]);
        }
        assert_eq!(st.items[idx(5, 2)].is_none(), takes, "with {fuel} fuel in its own");
    }
}

/// A flying bot never has its tank run dry over what it cannot stand on.
#[test]
fn a_flying_bot_never_lands_in_a_wall() {
    for (map, seed) in [maps::first(Mode::Battle), four_layers()].into_iter().flat_map(|m| (0..12u64).map(move |s| (m, s))) {
        let specs: Vec<PlayerSpec> = (0..4).map(|i| PlayerSpec { team: i, hero: i, skin: 0 }).collect();
        let mut st = new_game(map, seed, &specs);
        let mut brains: Vec<ai::Brain> = (0..4).map(|i| ai::Brain::new(seed * 10 + i)).collect();
        for _ in 0..2400 {
            if matches!(st.phase, Phase::Playing) {
                for p in st.players.iter_mut().filter(|p| p.alive && p.fuel() == 0 && p.trapped == 0) {
                    p.mount = plane(TANK / 4);
                }
            }
            let landing: Vec<bool> = st.players.iter().map(|p| p.alive && p.fuel() == 1 && p.invuln == 0).collect();
            let inputs: Vec<Input> = (0..4).map(|i| ai::think(&st, i, &mut brains[i])).collect();
            for (i, p) in st.players.iter().enumerate() {
                if landing[i] {
                    let (x, y) = (tile_of(p.x), tile_of(p.y));
                    assert!(walkable(st.tile_at(p.layer, x, y)), "map {map} seed {seed}: bot {i} ran dry over {:?} at ({x}, {y})", st.tile_at(p.layer, x, y));
                }
            }
            step(&mut st, &inputs);
            if st.is_over() {
                break;
            }
        }
    }
}

/// A bot flying over a hole, whatever fuel it has left, does not step off
/// it towards the tunnels while it may still be in the air: up there it
/// would go over the ground's wall, not down the hole.
#[test]
fn a_flying_bot_takes_a_hole_only_on_foot() {
    for fuel in 1..80u16 {
        let mut st = layered_board(&[(4, 2, 0, Layer::Ground), (20, 12, 1, Layer::Ground)]);
        for c in 0..CELLS {
            st.tiles[Layer::Under.slot() * CELLS + c] = Tile::Wall;
        }
        st.tiles[idx(4, 2)] = Tile::Hole;
        st.tiles[idx(4, 3)] = Tile::Wall;
        st.tiles[lidx(Layer::Under, 4, 2)] = Tile::Hole;
        for y in 3..9 {
            st.tiles[lidx(Layer::Under, 4, y)] = Tile::Floor;
        }
        st.items[lidx(Layer::Under, 4, 8)] = Some(Item::Kick);
        st.players[0].mount = plane(fuel);
        let mut brain = ai::Brain::new(1);
        for _ in 0..300 + 3 * fuel as u32 {
            let p = &st.players[0];
            if p.fuel() == 1 {
                assert!(walkable(st.tile_at(p.layer, tile_of(p.x), tile_of(p.y))), "fuel {fuel}: ran dry over the wall");
            }
            let input = ai::think(&st, 0, &mut brain);
            step(&mut st, &[input, IDLE]);
        }
        assert!(st.players[0].kick, "fuel {fuel}: it got down to the kick");
    }
}

/// Running dry almost across a wall, a hero comes down on the far side,
/// nearest to where it is, not back where it came from.
#[test]
fn a_plane_running_dry_mid_crossing_lands_ahead() {
    for d in [Dir::Right, Dir::Down] {
        let mut st = flier(6, 6, 1);
        for k in 0..W.max(H) {
            let (x, y) = if d == Dir::Right { (5, k) } else { (k, 5) };
            if in_bounds(x, y) {
                st.tiles[idx(x, y)] = Tile::Wall;
            }
        }
        // over the wall, nearly out of it
        let (dx, dy) = d.delta();
        (st.players[0].x, st.players[0].y) = (center(6 - dx) + dx * 420, center(6 - dy) + dy * 420);
        hold(&mut st, 0, IDLE, 1);
        assert_eq!(st.player_tile(0), (6, 6), "{d:?}: down ahead of the wall");
    }
}

/// A hero coming down does not land in a monster.
#[test]
fn a_hero_does_not_come_down_onto_a_monster() {
    let mut st = arena(&[(6, 5), (12, 12)]);
    // the monster's cell is the only open one next to it
    for (x, y) in [(6, 5), (6, 4), (6, 6), (7, 5)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    monsters::spawn(&mut st, Kind::Slime, 5, 5);
    for m in &mut st.monsters {
        m.act = Act::Roam;
    }
    st.players[0].mount = plane(1);
    // nearer the monster's cell than any other
    st.players[0].x = center(6) - 300;
    hold(&mut st, 0, IDLE, 1);
    assert_ne!(st.player_tile(0), (5, 5), "not onto the monster");
    assert_eq!(st.players[0].trapped, 0);
}

/// Nor on a skull, when there is a cell without one.
#[test]
fn a_hero_does_not_come_down_onto_a_skull() {
    let mut st = flier(5, 2, 1);
    // the skull's cell is the only open one next to it
    for (x, y) in [(5, 2), (5, 1), (5, 3), (4, 2)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    st.items[idx(6, 2)] = Some(Item::Skull);
    st.players[0].x = center(5) + 300;
    hold(&mut st, 0, IDLE, 1);
    assert_ne!(st.player_tile(0), (6, 2), "not onto the skull");
    assert_eq!((st.players[0].slow, st.players[0].dizzy), (0, 0), "not cursed");
}

// ---------------------------------------------------------------- burrowing

const DIG: Input = Input { dir: None, bomb: false, needle: false, blink: false, dig: true };

/// A board with a hero at (x, y) that has just dug itself in, and another far off.
fn digger(x: i32, y: i32) -> State {
    let mut st = board(&[(x, y, 0), (20, 12, 1)]);
    st.players[0].digs = 1;
    hold(&mut st, 0, DIG, 1);
    assert_eq!((st.players[0].layer, st.players[0].digs), (Layer::Under, 0), "down it goes, for one of its digs");
    assert!(st.players[0].burrowing());
    st
}

/// Digging in takes a hero to the layer under the ground, and there it passes
/// under walls, crates, bombs and fire; the key again brings it up.
#[test]
fn a_digger_goes_under_everything_and_comes_up_on_the_key() {
    let mut st = digger(2, 2);
    st.tiles[idx(3, 2)] = Tile::Wall;
    st.tiles[idx(4, 2)] = Tile::Crate;
    st.bombs.push(Bomb { fuse: 500, ..bomb_at_rest(1, 1, 5, 2) });
    st.flames[idx(6, 2)] = u8::MAX;
    // held down, the key does not bring it straight up again
    let on = Input { dir: Some(Dir::Right), ..DIG };
    while st.player_tile(0).0 < 7 {
        hold(&mut st, 0, on, 1);
        let p = &st.players[0];
        assert!(p.layer == Layer::Under && p.trapped == 0 && p.moving, "at {:?}", st.player_tile(0));
    }
    assert_eq!((st.tiles[idx(4, 2)], st.bombs.len(), st.bombs[0].slide), (Tile::Crate, 1, None), "it leaves what is over it alone");
    hold(&mut st, 0, IDLE, 1);
    hold(&mut st, 0, DIG, 1);
    let p = &st.players[0];
    assert_eq!((p.layer, p.dug), (Layer::Ground, 0));
    assert_eq!((p.x, p.y), (center(7), center(2)), "up in the cell it was under");
    // and up here the wall is a wall again
    st.tiles[idx(8, 2)] = Tile::Wall;
    hold(&mut st, 0, go(Dir::Right), 60);
    assert_eq!(st.player_tile(0), (7, 2));
}

/// Out of time it comes up by itself; under a wall, a crate, a bomb or a fire,
/// in the nearest cell beside it.
#[test]
fn a_digger_out_of_time_comes_up_beside_what_is_over_it() {
    let mut st = digger(4, 4);
    hold(&mut st, 0, IDLE, BURROW_TICKS as u32 - 1);
    assert_eq!(st.players[0].layer, Layer::Under, "not yet");
    for (x, y, tile) in [(4, 4, Tile::Wall), (3, 4, Tile::Crate), (4, 3, Tile::Wall)] {
        st.tiles[idx(x, y)] = tile;
    }
    st.bombs.push(Bomb { fuse: 500, ..bomb_at_rest(1, 1, 5, 4) });
    hold(&mut st, 0, IDLE, 1);
    assert_eq!((st.players[0].layer, st.players[0].dug), (Layer::Ground, 0));
    assert_eq!(st.player_tile(0), (4, 5), "the only free cell next to it");
}

/// The edge of the board is the edge under it too.
#[test]
fn a_digger_stays_under_the_board() {
    let mut st = digger(1, 0);
    hold(&mut st, 0, go(Dir::Up), 30);
    hold(&mut st, 0, go(Dir::Left), 120);
    assert_eq!((st.players[0].x, st.players[0].y), (center(0), center(0)));
}

/// Under the ground there is nothing to do but dig: no bombs, no throws, no
/// kicks, no jumps.
#[test]
fn a_digger_has_its_hands_full() {
    let mut st = digger(4, 4);
    let p = &mut st.players[0];
    (p.blinks, p.glove, p.kick, p.bombs) = (1, true, true, 3);
    st.bombs.push(Bomb { layer: Layer::Under, fuse: 500, ..bomb_at_rest(1, 1, 5, 4) });
    st.players[0].facing = Dir::Right;
    hold(&mut st, 0, Input { dir: Some(Dir::Right), bomb: true, needle: false, blink: true, dig: false }, 1);
    assert_eq!((st.bombs.len(), st.bombs[0].slide, st.bombs[0].fly, st.players[0].blinks), (1, None, 0, 1));
}

/// Without a dig left, in a bubble, in ice, up in the air or upstairs the key
/// does nothing, and costs nothing.
#[test]
fn digging_in_needs_the_ground_under_free_feet() {
    let tried = |change: &dyn Fn(&mut Player)| {
        let mut st = layered_board(&[(4, 4, 0, Layer::Ground), (20, 12, 1, Layer::Ground)]);
        st.players[0].digs = 1;
        change(&mut st.players[0]);
        let before = (st.players[0].layer, st.players[0].digs);
        hold(&mut st, 0, DIG, 1);
        assert_eq!((st.players[0].layer, st.players[0].digs), before);
        assert!(!st.players[0].burrowing());
    };
    tried(&|p| p.digs = 0);
    tried(&|p| p.trapped = 100);
    tried(&|p| p.frozen = 100);
    tried(&|p| p.webbed = 100);
    tried(&|p| p.mount = plane(300));
    tried(&|p| p.layer = Layer::Upper);
}

/// In a map with tunnels they are on the layer it digs through: it goes past
/// their holes, and their fire catches it, down there.
#[test]
fn a_digger_meets_what_is_in_the_tunnels() {
    let mut st = digger(2, 2);
    st.levels |= Layer::Under.bit();
    for x in 3..6 {
        st.tiles[lidx(Layer::Under, x, 2)] = Tile::Wall;
    }
    st.tiles[idx(6, 2)] = Tile::Hole;
    st.tiles[lidx(Layer::Under, 6, 2)] = Tile::Hole;
    while st.player_tile(0).0 < 7 {
        hold(&mut st, 0, go(Dir::Right), 1);
        assert_eq!(st.players[0].layer, Layer::Under, "at {:?}", st.player_tile(0));
    }
    st.flames[lidx(Layer::Under, 7, 2)] = FLAME_TICKS;
    hold(&mut st, 0, IDLE, 1);
    let p = &st.players[0];
    assert!(p.trapped > 0 && !p.burrowing() && p.layer == Layer::Under, "in a bubble, in the tunnel");
}

/// Nothing a boss does on the ground gets at a hero under it.
#[test]
fn bosses_do_not_reach_a_digger() {
    let under = |theme: u8, act: Act, ticks: u32| {
        let mut st = arena(&[(8, 6)]);
        st.theme = theme;
        boss_at(&mut st, 4, 6);
        st.players[0].layer = Layer::Under;
        st.players[0].dug = u16::MAX;
        st.monsters[0].facing = Dir::Right;
        st.monsters[0].act = act;
        for _ in 0..ticks {
            hold(&mut st, 0, IDLE, 1);
            assert!(st.players[0].trapped == 0 && st.players[0].frozen == 0, "{act:?}");
        }
        st.monsters[0].act
    };
    under(maps::LAKE, Act::Spray { t: 0, dir: Dir::Right }, monsters::SPRAY_CHARGE as u32 + 30);
    under(maps::FROST, Act::Frost { t: 0, range: 6 }, monsters::FROST_CHARGE as u32 + 60);
    let landed = under(maps::JUNGLE, Act::Pounce { t: 1, to: (8, 6), left: 2 }, 1);
    assert!(matches!(landed, Act::Dazed(_)), "nobody to go for: {landed:?}");
    under(maps::JUNGLE, Act::Pounce { t: 1, to: (8, 6), left: 2 }, 200);
    under(maps::MEADOW, Act::Rise { t: 1, to: (8, 6) }, 60);
}

/// A bot under the ground comes up out of the way of the blast to come, not in
/// the nearest free cell.
#[test]
fn a_bot_comes_up_out_of_the_blast() {
    let mut st = digger(4, 4);
    st.bombs.push(Bomb { fuse: 100, range: 6, ..bomb_at_rest(1, 1, 4, 4) });
    let mut brain = ai::Brain::new(1);
    while st.players[0].burrowing() {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input]);
    }
    let (x, y) = st.player_tile(0);
    assert!(x != 4 && y != 4, "up at ({x}, {y}), in the blast");
    assert!(!st.bombs.is_empty(), "before it goes off");
}

/// A bot shut in with a bomb and a dig left digs out from under it, and comes
/// up where nothing burns.
#[test]
fn a_bot_digs_out_of_a_dead_end() {
    let mut st = board(&[(2, 2, 0), (20, 12, 1)]);
    for (x, y) in [(1, 2), (2, 1), (2, 3), (3, 2)] {
        st.tiles[idx(x, y)] = Tile::Wall;
    }
    st.players[0].digs = 1;
    let mut brain = ai::Brain::new(1);
    hold(&mut st, 0, BOMB, 1);
    let mut under = 0;
    for _ in 0..FUSE_TICKS + 5 {
        let input = ai::think(&st, 0, &mut brain);
        step(&mut st, &[input]);
        under += st.players[0].burrowing() as u32;
    }
    let p = &st.players[0];
    assert!(p.digs == 0 && p.trapped == 0 && p.alive, "it is at {:?}", st.player_tile(0));
    assert!(under > 0 && under < BURROW_TICKS as u32 && p.layer == Layer::Ground, "{under} ticks under, up by its own will");
}

/// Whatever keys heroes with digs press, on a map with tunnels and on one
/// without: they are on the layer they should be, on the board, and on foot
/// never in a wall.
#[test]
fn diggers_always_come_up_somewhere_they_can_stand() {
    for map in [maps::first(Mode::Battle), four_layers(), maps::first(Mode::Boss)] {
        let co_op = maps::get(map).mode.rules().co_op();
        let specs: Vec<PlayerSpec> = (0..4).map(|i| PlayerSpec { team: if co_op { 0 } else { i }, hero: i, skin: 0 }).collect();
        let mut st = new_game(map, 5, &specs);
        let mut rng = splitmix(map as u64);
        let mut inputs = vec![Input::default(); 4];
        let (mut dives, mut was) = (0, [false; 4]);
        for t in 0..60 * TICK_HZ {
            for (input, p) in inputs.iter_mut().zip(&mut st.players) {
                if t % 20 == 0 {
                    input.dir = Dir::ALL.get(rand_next(&mut rng) as usize % 5).copied();
                }
                input.dig = rand_next(&mut rng).is_multiple_of(40);
                input.bomb = rand_next(&mut rng).is_multiple_of(90);
                // hit as often as may be, but never out of the round
                (p.digs, p.lives, p.trapped) = (MAX_DIGS, 3, 0);
            }
            step(&mut st, &inputs);
            for (i, p) in st.players.iter().enumerate().filter(|(_, p)| p.alive) {
                let (x, y) = st.player_tile(i);
                assert!(in_bounds(x, y), "map {map} tick {t}: hero {i} at ({x}, {y})");
                dives += (p.burrowing() && !was[i]) as u32;
                was[i] = p.burrowing();
                if p.burrowing() {
                    assert_eq!(p.layer, Layer::Under, "map {map} tick {t}: hero {i}");
                } else if !p.flying() {
                    assert!(walkable(st.tile_at(p.layer, x, y)), "map {map} tick {t}: hero {i} in a {:?}", st.tile_at(p.layer, x, y));
                    assert!(p.layer == Layer::Ground || st.levels & p.layer.bit() != 0, "map {map} tick {t}: hero {i} left on {:?}", p.layer);
                }
            }
        }
        assert!(dives > 40, "map {map}: only {dives} dives");
    }
}

/// The picture of a map: nobody on it, and its boss there if it has one.
#[test]
fn a_scene_shows_the_map_and_its_boss() {
    for (map, def) in maps::MAPS.iter().enumerate() {
        let st = scene(map as u8, 7);
        assert!(st.players.is_empty());
        let boss = def.mode.rules().co_op();
        assert_eq!(st.monsters.iter().map(|m| (m.kind, m.act)).collect::<Vec<_>>(), if boss { vec![(Kind::Boss, Act::Roam)] } else { vec![] }, "{}", def.name);
    }
}
