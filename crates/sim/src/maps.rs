//! Map layouts. Every layout is original to Blast Buddies.
//!
//! They are the files in maps/ at the root of the repo, built in by build.rs
//! so that the server and the browser always play the same ones.
//!
//! Legend: `#` wall, `X` crate, `.` crate or floor (random), ` ` floor,
//! `1`–`8` spawn points (floor). Boss maps also have `m`, where the first
//! monsters start, and `B`, the top-left cell of the 2×2 spot where the
//! boss lands (both floor).

use crate::{CELLS, H, Mode, Tile, idx, rand_next};

/// The sunny meadow's `theme`.
pub const MEADOW: u8 = 0;
/// The frosty maps'.
pub const FROST: u8 = 1;
/// The gear workshop's.
pub const WORKSHOP: u8 = 2;
/// The volcano's.
pub const LAVA: u8 = 3;
/// The jungle's.
pub const JUNGLE: u8 = 4;
/// The lily lake's.
pub const LAKE: u8 = 5;
/// The desert's.
pub const DESERT: u8 = 6;
/// Christmas Eve's.
pub const CHRISTMAS: u8 = 7;
/// A theme in its toy set (art-direction/cutout/toy_paint.py) instead of the one
/// its maps were made with: the theme plus BRUSH, once painted with a brush.
/// Christmas Eve has only a toy set.
pub const BRUSH: u8 = 8;

/// The theme whose rules a map plays by: `theme`, or the one its toy set is of.
pub fn base(theme: u8) -> u8 {
    if theme >= BRUSH { theme - BRUSH } else { theme }
}

/// Spawn point used by the n-th player: opposite corners first.
pub const SPAWN_ORDER: [usize; 8] = [0, 3, 1, 2, 4, 5, 6, 7];

pub struct MapDef {
    /// The file name without `.txt`: the page's picture of the map goes by it.
    pub slug: &'static str,
    pub name: &'static str,
    pub mode: Mode,
    /// Index into the themes of build.rs and of the client's render.rs.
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

// `MAPS`, in file name order, and `THEMES`.
include!(concat!(env!("OUT_DIR"), "/maps.rs"));

pub fn get(map: u8) -> &'static MapDef {
    &MAPS[map as usize % MAPS.len()]
}

/// The first map of `mode`: which numbers maps get depends on their file names.
pub fn first(mode: Mode) -> u8 {
    MAPS.iter().position(|m| m.mode == mode).expect("build.rs wants a map of each mode") as u8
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

    /// build.rs checks the rest, against its own copy of the width.
    #[test]
    fn rows_are_as_wide_as_the_board() {
        for m in &MAPS {
            assert!(m.rows.iter().all(|r| r.chars().count() == W as usize), "{}", m.name);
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

    /// With the crates gone, every open cell of every map is connected: all
    /// spawns reach each other and nothing is walled in.
    #[test]
    fn no_cell_is_walled_in() {
        for m in &MAPS {
            let b = m.build(&mut 1);
            let open = |(x, y): (i32, i32)| crate::in_bounds(x, y) && b.tiles[idx(x, y)] != Tile::Wall;
            let mut region = vec![b.spawns[0]];
            let mut k = 0;
            while k < region.len() {
                let (x, y) = region[k];
                k += 1;
                for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if open(next) && !region.contains(&next) {
                        region.push(next);
                    }
                }
            }
            let cells = b.tiles.iter().filter(|&&t| t != Tile::Wall).count();
            assert_eq!(region.len(), cells, "{}: cells cut off from spawn 1", m.name);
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
