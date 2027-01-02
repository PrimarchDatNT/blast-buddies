//! The generated art sheets (web/assets/<name>.webp, packed by
//! art-direction/cutout/gemini_atlas.py): square cells in a row, and under
//! each the same picture in one colour or tinted, or more rows of cells. The
//! page hands them over as they load; until then, or without them, callers
//! draw vectors.

use std::cell::RefCell;

use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

use crate::heroes;

#[derive(Clone, Copy, Debug)]
pub enum Sheet {
    /// Tinted: the silhouette in ink, for the shadow.
    Planes,
    /// The volcano turtle. Tinted, like the other bosses: white, for the flash
    /// after a hit.
    Boss,
    Crab,
    Leopard,
    /// Tinted: red, for the last moments of the fuse.
    Bombs,
    /// Has no tinted row.
    Jungle,
    /// The lily lake, the desert and the meadow, laid out like the jungle.
    Lake,
    Desert,
    Meadow,
    /// The bosses of the meadow, the workshop and the lake, laid out like the
    /// turtle.
    Mole,
    Beetle,
    Hippo,
    /// The frost, the workshop, the volcano and Christmas Eve, laid out like the jungle.
    Frost,
    Workshop,
    Lava,
    Christmas,
    /// The toy sets of the first seven themes, in their order.
    MeadowBrush,
    FrostBrush,
    WorkshopBrush,
    LavaBrush,
    JungleBrush,
    LakeBrush,
    DesertBrush,
    /// The gift plane and a parachute. Tinted: the silhouette in ink, for the shadow.
    Airdrop,
    /// The orbs, frame by frame. No tinted row: the red frames follow the others.
    Energy,
    Emerald,
    /// The lightning orb: the ball, then strikes of lightning; the tinted row is red.
    Storm,
    /// The red eye, a cell for each pattern and one for a moving part; the tinted row is gold.
    Eye,
    /// The shark's fin over a digging hero, going right and seen edge on (klein_items.py).
    /// Has no tinted row.
    Fin,
    /// The farm, laid out like the jungle, with a second row as the toy sets have.
    Farm,
    /// The buildings on four or nine cells, and their moving or nearer parts
    /// (farm_paint.py; `render::landmarks`). Has no tinted row.
    Landmarks,
    /// The farm's animals, then what grows in its four crates. Has no tinted row.
    Critters,
}

/// File name and cell side in pixels, in the order of `Sheet`.
const SHEETS: [(&str, f64); 32] = [
    ("planes", 256.0),
    ("boss", 320.0),
    ("crab", 320.0),
    ("leopard", 320.0),
    ("bombs", 128.0),
    ("jungle", 160.0),
    ("lake", 160.0),
    ("desert", 160.0),
    ("meadow", 160.0),
    ("mole", 320.0),
    ("beetle", 320.0),
    ("hippo", 320.0),
    ("frost", 160.0),
    ("workshop", 160.0),
    ("lava", 160.0),
    ("christmas", 160.0),
    ("meadow-brush", 160.0),
    ("frost-brush", 160.0),
    ("workshop-brush", 160.0),
    ("lava-brush", 160.0),
    ("jungle-brush", 160.0),
    ("lake-brush", 160.0),
    ("desert-brush", 160.0),
    ("airdrop", 256.0),
    ("energy", 128.0),
    ("emerald", 128.0),
    ("storm", 192.0),
    ("eye", 192.0),
    ("fin", 160.0),
    ("farm", 160.0),
    ("landmarks", 408.0),
    ("critters", 128.0),
];
/// Pixels between cells and around the sheet.
const GAP: f64 = 4.0;

thread_local! {
    static ART: RefCell<[Option<HtmlImageElement>; SHEETS.len()]> = const { RefCell::new([const { None }; SHEETS.len()]) };
}

/// Names of the sheets, for the page to load.
pub fn names() -> [&'static str; SHEETS.len()] {
    SHEETS.map(|s| s.0)
}

/// Takes the loaded sheet `name`.
pub fn set(name: &str, img: HtmlImageElement) {
    if let Some(k) = SHEETS.iter().position(|s| s.0 == name) {
        ART.with(|a| a.borrow_mut()[k] = Some(img));
    }
}

pub fn loaded(sheet: Sheet) -> bool {
    ART.with(|a| a.borrow()[sheet as usize].is_some())
}

/// A loaded sheet, and the left edge, top edge and side of its cell `n`,
/// counted row by row. None too if the sheet has no such cell.
pub fn cell(sheet: Sheet, n: usize, tinted: bool) -> Option<(HtmlImageElement, f64, f64, f64)> {
    let img = ART.with(|a| a.borrow()[sheet as usize].clone())?;
    let side = SHEETS[sheet as usize].1;
    let (x, y) = place(n, tinted, side, (img.natural_width() as f64, img.natural_height() as f64))?;
    Some((img, x, y, side))
}

/// The cell below `n` when `other`, in a sheet of `across` cells a row that has such
/// a row (a toy set's second look for each block), else `n` itself.
pub fn or_below(sheet: Sheet, n: usize, across: usize, other: bool) -> usize {
    if other && cell(sheet, n + across, false).is_some() { n + across } else { n }
}

/// Where cell `n` is on a sheet of size (w, h). A page can hold an older sheet
/// than its code: a cell beyond the edge would draw as nothing at all.
fn place(n: usize, tinted: bool, side: f64, (w, h): (f64, f64)) -> Option<(f64, f64)> {
    let at = |k: usize| GAP + k as f64 * (side + GAP);
    let across = (w / (side + GAP)) as usize;
    let (x, y) = (at(n.checked_rem(across)?), at(n / across + tinted as usize));
    (y + side <= h).then_some((x, y))
}

/// Draws cell `n` of a sheet into the box (x, y, w, h), if it has loaded.
pub fn draw(ctx: &CanvasRenderingContext2d, sheet: Sheet, n: usize, tinted: bool, (x, y, w, h): (f64, f64, f64, f64)) {
    let Some((img, sx, sy, side)) = cell(sheet, n, tinted) else { return };
    heroes::smooth(ctx, "high");
    let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &img, sx, sy, side, side, x, y, w, h,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet's file is named after it: the meadow's once went in at the end of
    /// SHEETS but in the middle of `Sheet`, and its blocks were drawn as the mole.
    #[test]
    fn each_sheet_has_its_own_file() {
        use Sheet::*;
        let all = [
            Planes, Boss, Crab, Leopard, Bombs, Jungle, Lake, Desert, Meadow, Mole, Beetle, Hippo, Frost, Workshop, Lava, Christmas, MeadowBrush,
            FrostBrush, WorkshopBrush, LavaBrush, JungleBrush, LakeBrush, DesertBrush, Airdrop, Energy, Emerald, Storm, Eye, Fin,
            Farm, Landmarks, Critters,
        ];
        assert_eq!(all.len(), SHEETS.len());
        for (k, sheet) in all.into_iter().enumerate() {
            assert_eq!(sheet as usize, k);
            // MeadowBrush is meadow-brush.webp
            assert_eq!(SHEETS[k].0, format!("{sheet:?}").to_lowercase().replace("brush", "-brush"));
        }
    }

    /// The bots' sheet was one row of 12 cells before it was 7 rows of 6.
    #[test]
    fn cells_beyond_an_older_sheet_are_not_drawn() {
        let size = |across: f64, down: f64| (GAP + across * 260.0, GAP + down * 260.0);
        assert_eq!(place(41, false, 256.0, size(6.0, 7.0)), Some((GAP + 5.0 * 260.0, GAP + 6.0 * 260.0)));
        assert_eq!(place(42, false, 256.0, size(6.0, 7.0)), None);
        assert_eq!(place(11, false, 256.0, size(12.0, 1.0)), Some((GAP + 11.0 * 260.0, GAP)));
        assert_eq!(place(12, false, 256.0, size(12.0, 1.0)), None);
        assert_eq!(place(3, true, 256.0, size(12.0, 1.0)), None);
        assert_eq!(place(0, false, 256.0, (0.0, 0.0)), None);
    }
}
