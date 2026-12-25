//! Map layouts. Every layout is original to Blast Buddies.
//!
//! Legend: `#` wall, `X` crate, `.` crate or floor (random), ` ` floor,
//! `1`–`8` spawn points (floor). Boss maps also have `m`, where the first
//! monsters start, and `B`, the top-left cell of the 2×2 spot where the
//! boss lands (both floor).

use crate::{CELLS, H, Mode, Tile, idx, rand_next};

pub const THEME_MEADOW: u8 = 0;
pub const THEME_FROST: u8 = 1;
pub const THEME_WORKSHOP: u8 = 2;
pub const THEME_LAVA: u8 = 3;
pub const THEME_JUNGLE: u8 = 4;

/// Spawn point used by the n-th player: opposite corners first.
pub const SPAWN_ORDER: [usize; 8] = [0, 3, 1, 2, 4, 5, 6, 7];

pub struct MapDef {
    pub name: &'static str,
    pub mode: Mode,
    pub theme: u8,
    /// Chance in percent that a `.` cell becomes a crate.
    pub crates: u32,
    pub rows: [&'static str; H as usize],
}

/// A map made ready for a round.
pub struct Built {
    pub tiles: Vec<Tile>,
    /// The eight spawn cells, indexed by spawn digit - 1.
    pub spawns: [(i32, i32); 8],
    pub monsters: Vec<(i32, i32)>,
    pub lair: (i32, i32),
}

pub const MAPS: [MapDef; 7] = [
    MapDef {
        name: "Đồng Cỏ Nắng",
        mode: Mode::Battle,
        theme: THEME_MEADOW,
        crates: 72,
        rows: [
            "1 ........ 5 ........ 2",
            " #.#.#.#.# # #.#.#.#.# ",
            ".......................",
            ".#.#.#.#.#.#.#.#.#.#.#.",
            ".......................",
            ".#.#.#.#.#.#.#.#.#.#.#.",
            "  ...................  ",
            "7#.#.#.#.#.#.#.#.#.#.#8",
            "  ...................  ",
            ".#.#.#.#.#.#.#.#.#.#.#.",
            ".......................",
            ".#.#.#.#.#.#.#.#.#.#.#.",
            ".......................",
            " #.#.#.#.# # #.#.#.#.# ",
            "3 ........ 6 ........ 4",
        ],
    },
    MapDef {
        name: "Hồ Băng",
        mode: Mode::Battle,
        theme: THEME_FROST,
        crates: 72,
        rows: [
            "1  ....... 5 .......  2",
            " ##.#.....   .....#.## ",
            " #...XXXXXXXXXXXXX...# ",
            "...#...............#...",
            ".#..X..#########..X..#.",
            " ..X...............X.. ",
            " ..X...............X.. ",
            "7 .X.#           #.X. 8",
            " ..X...............X.. ",
            " ..X...............X.. ",
            ".#..X..#########..X..#.",
            "...#...............#...",
            " #...XXXXXXXXXXXXX...# ",
            " ##.#.....   .....#.## ",
            "3  ....... 6 .......  4",
        ],
    },
    MapDef {
        name: "Xưởng Bánh Răng",
        mode: Mode::Battle,
        theme: THEME_WORKSHOP,
        crates: 72,
        rows: [
            "1 ....     5     .... 2",
            " #.##.##.## ##.##.##.# ",
            ".......................",
            "##.#XX...........XX#.##",
            ".......................",
            " .#.#.#.#.#.#.#.#.#.#. ",
            "  ...................  ",
            "7 X.................X 8",
            "  ...................  ",
            " .#.#.#.#.#.#.#.#.#.#. ",
            ".......................",
            "##.#XX...........XX#.##",
            ".......................",
            " #.##.##.## ##.##.##.# ",
            "3 ....     6     .... 4",
        ],
    },
    MapDef {
        name: "Hang Núi Lửa",
        mode: Mode::Boss,
        theme: THEME_LAVA,
        crates: 45,
        rows: [
            "m...m...       ...m...m",
            "........  B    ........",
            "........       ........",
            "..#..#..#..#..#..#..#..",
            ".m...................m.",
            "......m.........m......",
            "..#..#..#..#..#..#..#..",
            ".X......m.....m......X.",
            "....X.............X....",
            "..#..#..#..#..#..#..#..",
            " ..................... ",
            "7 ................... 8",
            " .#..#..#..#..#..#..#. ",
            " . ..             .. . ",
            ". 5   2  1   4  3   6 .",
        ],
    },
    MapDef {
        name: "Cảng Băng Trôi",
        mode: Mode::Boss,
        theme: THEME_FROST,
        crates: 45,
        rows: [
            "m...m....m...m....m...m",
            ".......................",
            "..##..##.......##..##..",
            "..##..##...m...##..##..",
            "m.......       .......m",
            ".....X..  B    ..X.....",
            "..##m...       ...m##..",
            " ....X..       ..X.... ",
            " ..................... ",
            "7 ................... 8",
            " .##..##.......##..##. ",
            "..##..##.......##..##..",
            ".......................",
            " ... ..         .. ... ",
            "5 . 2 . 1 . . 4 . 3 . 6",
        ],
    },
    MapDef {
        name: "Rừng Rậm",
        mode: Mode::Battle,
        theme: THEME_JUNGLE,
        crates: 72,
        rows: [
            "1 ....#... 5 ...#.... 2",
            " #.##.#.#.   .#.#.##.# ",
            ".......................",
            ".##.#X.##.#.#.##.X#.##.",
            "....#......#......#....",
            ".#.X..##.#...#.##..X.#.",
            " .#.#....X.X.X....#.#. ",
            "7 ....#.#..#..#.#.... 8",
            " .#.#....X.X.X....#.#. ",
            ".#.X..##.#...#.##..X.#.",
            "....#......#......#....",
            ".##.#X.##.#.#.##.X#.##.",
            ".......................",
            " #.##.#.#.   .#.#.##.# ",
            "3 ....#... 6 ...#.... 4",
        ],
    },
    MapDef {
        name: "Đền Rừng Cổ",
        mode: Mode::Boss,
        theme: THEME_JUNGLE,
        crates: 45,
        rows: [
            "m....m.....m.....m....m",
            ".......................",
            "..##...##.....##...##..",
            "..##...##.....##...##..",
            "m......         ......m",
            "..X....    B    ....X..",
            "..##.m.         .m.##..",
            "..##...         ...##..",
            " ...X..#.......#..X... ",
            "7 ................... 8",
            " .##..##.......##..##. ",
            "..##..##.......##..##..",
            ".......................",
            " ... ..         .. ... ",
            "5 . 2 . 1 . . 4 . 3 . 6",
        ],
    },
];

pub fn get(map: u8) -> &'static MapDef {
    &MAPS[map as usize % MAPS.len()]
}

impl MapDef {
    pub fn build(&self, rng: &mut u64) -> Built {
        let mut b = Built { tiles: vec![Tile::Floor; CELLS], spawns: [(0, 0); 8], monsters: Vec::new(), lair: (0, 0) };
        for (y, row) in self.rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let (x, y) = (x as i32, y as i32);
                let t = match ch {
                    '#' => Tile::Wall,
                    'X' => Tile::Crate,
                    '.' if rand_next(rng) % 100 < self.crates => Tile::Crate,
                    '1'..='8' => {
                        b.spawns[ch as usize - '1' as usize] = (x, y);
                        Tile::Floor
                    }
                    'm' => {
                        b.monsters.push((x, y));
                        Tile::Floor
                    }
                    'B' => {
                        b.lair = (x, y);
                        Tile::Floor
                    }
                    _ => Tile::Floor,
                };
                b.tiles[idx(x, y)] = t;
            }
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::W;

    #[test]
    fn layouts_are_well_formed() {
        for m in &MAPS {
            let mut seen = [false; 8];
            for row in m.rows {
                assert_eq!(row.chars().count(), W as usize, "{}: {row:?}", m.name);
                for ch in row.chars() {
                    assert!("#X. 12345678mB".contains(ch), "{}: bad char {ch:?}", m.name);
                    if let Some(d) = ch.to_digit(10) {
                        seen[d as usize - 1] = true;
                    }
                }
            }
            assert!(seen.iter().all(|&s| s), "{}: missing spawn", m.name);
        }
    }

    /// Boss maps have monster starts and a lair the boss fits in.
    #[test]
    fn boss_maps_have_monsters_and_a_lair() {
        for m in MAPS.iter().filter(|m| m.mode == Mode::Boss) {
            let mut rng = 1;
            let b = m.build(&mut rng);
            assert!(b.monsters.len() >= 6, "{}: too few monster starts", m.name);
            let (lx, ly) = b.lair;
            for (x, y) in [(lx, ly), (lx + 1, ly), (lx, ly + 1), (lx + 1, ly + 1)] {
                assert!(crate::in_bounds(x, y) && b.tiles[idx(x, y)] != Tile::Wall, "{}: lair blocked", m.name);
            }
        }
    }

    /// With every random cell a crate, each spawn still has a cell to bomb
    /// from and a free cell to hide in outside that bomb's blast.
    #[test]
    fn spawns_can_escape_their_first_bomb() {
        for m in &MAPS {
            let mut tiles = [Tile::Floor; CELLS];
            for (y, row) in m.rows.iter().enumerate() {
                for (x, ch) in row.chars().enumerate() {
                    tiles[idx(x as i32, y as i32)] = match ch { '#' => Tile::Wall, 'X' | '.' => Tile::Crate, _ => Tile::Floor };
                }
            }
            let mut rng = 1;
            let spawns = m.build(&mut rng).spawns;
            let free = |x: i32, y: i32| crate::in_bounds(x, y) && tiles[idx(x, y)] == Tile::Floor;
            for (sx, sy) in spawns {
                // Cells reachable from the spawn through free floor.
                let mut region = vec![(sx, sy)];
                let mut k = 0;
                while k < region.len() {
                    let (x, y) = region[k];
                    k += 1;
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if free(x + dx, y + dy) && !region.contains(&(x + dx, y + dy)) {
                            region.push((x + dx, y + dy));
                        }
                    }
                }
                let in_blast = |bx: i32, by: i32, x: i32, y: i32| {
                    let r = crate::START_RANGE as i32;
                    (x == bx && (y - by).abs() <= r) || (y == by && (x - bx).abs() <= r)
                };
                let ok = region.iter().any(|&(bx, by)| region.iter().any(|&(x, y)| !in_blast(bx, by, x, y)));
                assert!(ok, "{}: spawn ({sx},{sy}) cannot escape its first bomb", m.name);
            }
        }
    }
}
