//! Turns maps/*.txt into the `MAPS` array of src/maps.rs, in file name order.
//! A mistake in a map stops the build and names the file and line.

use std::path::Path;
use std::{env, fs};

/// The board, as in src/lib.rs.
const W: usize = 23;
const H: usize = 15;
/// In the order of `THEMES` in the client's render.rs, then the toy sets
/// of the first seven (`TOY_THEMES`), from `maps::BRUSH` on, then `maps::PLAIN`
/// and those that came later.
const THEMES: [&str; 17] = [
    "meadow",
    "frost",
    "workshop",
    "lava",
    "jungle",
    "lake",
    "desert",
    "christmas",
    "meadow-brush",
    "frost-brush",
    "workshop-brush",
    "lava-brush",
    "jungle-brush",
    "lake-brush",
    "desert-brush",
    "plain",
    "farm",
];

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../maps");
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(&dir).expect("maps/").map(|f| f.unwrap().path()).collect();
    files.retain(|f| f.extension().is_some_and(|e| e == "txt"));
    files.sort();
    let mut defs = String::new();
    for f in &files {
        let slug = f.file_stem().unwrap().to_str().expect("a map's file name is UTF-8");
        match map_def(slug, &fs::read_to_string(f).unwrap()) {
            Ok(def) => defs += &def,
            Err(e) => println!("cargo::error=maps/{}: {e}", f.file_name().unwrap().display()),
        }
    }
    if !["Battle", "Boss", "Sandbox"].iter().all(|m| defs.contains(&format!("Mode::{m}"))) {
        println!("cargo::error=maps/ needs a battle map, a boss map and a sandbox map");
    }
    let code = format!(
        "pub static MAPS: [MapDef; {}] = [\n{defs}];\n/// The names of the themes a map can have.\npub const THEMES: [&str; {}] = {THEMES:?};\n",
        files.len(),
        THEMES.len()
    );
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("maps.rs"), code).unwrap();
}

/// One map as a `MapDef` literal, or what is wrong with it.
fn map_def(slug: &str, text: &str) -> Result<String, String> {
    let (mut name, mut mode, mut theme, mut crates) = (None, None, None, None);
    // the ground's rows, then those of `[under]` and `[upper]` if the map has them
    let (mut rows, mut under, mut upper) = (Vec::new(), Vec::new(), Vec::new());
    let mut section = 0;
    // Layer::bit of the ground, the tunnels, the upper floor, the sky
    let mut levels = 1u8;
    for (n, line) in text.lines().enumerate() {
        let at = |what: String| format!("line {}: {what}", n + 1);
        let line = line.trim();
        if line == "[under]" || line == "[upper]" {
            section = if line == "[under]" { 1 } else { 2 };
        } else if let Some(row) = line.strip_prefix('|') {
            let row = row.strip_suffix('|').ok_or_else(|| at("a row ends with |".into()))?;
            let w = row.chars().count();
            if w != W {
                return Err(at(format!("{w} cells, a row has {W}")));
            }
            let cells = ["#X. 12345678mBHOi", "#_OX", " =#X.H"][section];
            if let Some(c) = row.chars().find(|&c| !cells.contains(c)) {
                return Err(at(format!("unknown cell {c:?}")));
            }
            [&mut rows, &mut under, &mut upper][section].push(row);
        } else if let Some((key, value)) = line.split_once(':') {
            let value = value.trim();
            match key {
                "name" => name = Some(value),
                "mode" if value == "battle" => mode = Some("Battle"),
                "mode" if value == "boss" => mode = Some("Boss"),
                "mode" if value == "sandbox" => mode = Some("Sandbox"),
                "theme" if THEMES.contains(&value) => theme = THEMES.iter().position(|&t| t == value),
                "crates" if value.parse().is_ok_and(|c: u8| c <= 100) => crates = Some(value),
                "layers" => {
                    for word in value.split_whitespace() {
                        levels |= match word {
                            "under" => 2,
                            "upper" => 4,
                            "sky" => 8,
                            _ => return Err(at(format!("a layer is under, upper or sky, not {word:?}"))),
                        };
                    }
                }
                "mode" => return Err(at("mode is battle, boss or sandbox".into())),
                "theme" => return Err(at(format!("theme is one of {THEMES:?}"))),
                "crates" => return Err(at("crates is a percentage, 0 to 100".into())),
                _ => return Err(at(format!("unknown key {key:?}"))),
            }
        } else if !line.is_empty() {
            return Err(at(format!("expected `key: value` or a |row|, got {line:?}")));
        }
    }
    let (Some(name), Some(mode), Some(theme), Some(crates)) = (name, mode, theme, crates) else {
        return Err("needs name, mode, theme and crates".into());
    };
    if rows.len() != H {
        return Err(format!("{} rows, a map has {H}", rows.len()));
    }
    for (rows, name, bit) in [(&under, "[under]", 2), (&upper, "[upper]", 4)] {
        if levels & bit == 0 && !rows.is_empty() {
            return Err(format!("{name} rows, but `layers` does not name it"));
        }
        if levels & bit != 0 && rows.len() != H {
            return Err(format!("{name} has {} rows, a layer has {H}", rows.len()));
        }
    }
    // Stairs lead between the ground and the upper floor, holes between the
    // ground and the tunnels: at the same cell on both. Each layer has its
    // own sides of it, so that stepping back off goes back to where one came
    // from, and on each a way off that is never a crate, so that whoever
    // comes through is never boxed in. No two are side by side.
    let at_cell = |rows: &[&str], x: i32, y: i32| {
        if x < 0 || y < 0 { None } else { rows.get(y as usize).and_then(|r| r.chars().nth(x as usize)) }
    };
    // what is never a crate, and what is never open, on each layer
    let ground_free = " 12345678mBi";
    for (way, other, other_free, other_shut) in [('H', &upper, "=", " #"), ('O', &under, "_", "#")] {
        for y in 0..H as i32 {
            for x in 0..W as i32 {
                let here = at_cell(&rows, x, y) == Some(way);
                let there = at_cell(other, x, y) == Some(way);
                if here != there {
                    return Err(format!("{way} at ({x}, {y}) on one layer only"));
                }
                if !here {
                    continue;
                }
                let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| (x + dx, y + dy));
                for (side, free) in [(&rows, ground_free), (other, other_free)] {
                    if !sides.iter().any(|&(nx, ny)| at_cell(side, nx, ny).is_some_and(|c| free.contains(c))) {
                        return Err(format!("{way} at ({x}, {y}) has no way off that is never a crate"));
                    }
                }
                for &(nx, ny) in &sides {
                    if at_cell(&rows, nx, ny).is_some_and(|c| "HO".contains(c)) {
                        return Err(format!("{way} at ({x}, {y}) is next to another way between layers"));
                    }
                    let open_below = at_cell(&rows, nx, ny).is_some_and(|c| c != '#');
                    let open_above = at_cell(other, nx, ny).is_some_and(|c| !other_shut.contains(c));
                    if open_below && open_above {
                        return Err(format!("{way} at ({x}, {y}) is open to ({nx}, {ny}) on both layers: each needs its own side"));
                    }
                }
            }
        }
    }
    let count = |cell: char| rows.iter().map(|r| r.matches(cell).count()).sum::<usize>();
    if let Some(d) = ('1'..='8').find(|&d| count(d) != 1) {
        return Err(format!("spawn {d} appears {} times, not once", count(d)));
    }
    let (lairs, monsters) = (count('B'), count('m'));
    if mode != "Boss" && lairs + monsters > 0 {
        return Err("B and m are for boss maps only".into());
    }
    if (mode == "Sandbox") != (count('i') > 0) {
        return Err("a sandbox map has a shelf of i cells, and no other has".into());
    }
    if mode == "Boss" && (lairs != 1 || monsters < 6) {
        return Err(format!("a boss map has one B and at least 6 m, not {lairs} and {monsters}"));
    }
    // the boss lands on 2×2 cells, of which B is the top left
    let open = |x: usize, y: usize| rows.get(y).and_then(|r| r.chars().nth(x)).is_some_and(|c| c != '#');
    if let Some((x, y)) = rows.iter().enumerate().find_map(|(y, r)| Some((r.find('B')?, y)))
        && !(open(x + 1, y) && open(x, y + 1) && open(x + 1, y + 1))
    {
        return Err("no room for the boss: B needs open cells to its right and below".into());
    }
    let layer = |rows: &Vec<&str>| if rows.is_empty() { "None".to_string() } else { format!("Some({rows:?})") };
    Ok(format!(
        "    MapDef {{ slug: {slug:?}, name: {name:?}, mode: Mode::{mode}, theme: {theme}, crates: {crates}, rows: {rows:?}, levels: {levels}, under: {}, upper: {} }},\n",
        layer(&under),
        layer(&upper)
    ))
}
