//! The generated art sheets (web/assets/<name>.webp, packed by
//! art-direction/cutout/gemini_atlas.py): square cells in a row, and under
//! each the same picture in one colour or tinted, or more rows of cells. The
//! page hands them over as they load; until then, or without them, callers
//! draw vectors.

use std::cell::RefCell;

use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

use crate::heroes;

#[derive(Clone, Copy)]
pub enum Sheet {
    /// Tinted: the silhouette in ink, for the shadow.
    Planes,
    /// Tinted: white, for the flash after a hit.
    Boss,
    /// Tinted: red, for the last moments of the fuse.
    Bombs,
    /// Has no tinted row.
    Jungle,
    /// The maps' bot heroes, a row of six poses each. Has no tinted rows.
    Beasts,
}

/// File name and cell side in pixels, in the order of `Sheet`.
const SHEETS: [(&str, f64); 5] = [("planes", 256.0), ("boss", 320.0), ("bombs", 128.0), ("jungle", 160.0), ("beasts", 256.0)];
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
/// counted row by row.
pub fn cell(sheet: Sheet, n: usize, tinted: bool) -> Option<(HtmlImageElement, f64, f64, f64)> {
    let img = ART.with(|a| a.borrow()[sheet as usize].clone())?;
    let side = SHEETS[sheet as usize].1;
    let at = |k: usize| GAP + k as f64 * (side + GAP);
    let across = (img.natural_width() as f64 / (side + GAP)) as usize;
    Some((img, at(n % across), at(n / across + tinted as usize), side))
}

/// Draws cell `n` of a sheet into the box (x, y, w, h), if it has loaded.
pub fn draw(ctx: &CanvasRenderingContext2d, sheet: Sheet, n: usize, tinted: bool, (x, y, w, h): (f64, f64, f64, f64)) {
    let Some((img, sx, sy, side)) = cell(sheet, n, tinted) else { return };
    heroes::smooth(ctx, "high");
    let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &img, sx, sy, side, side, x, y, w, h,
    );
}
