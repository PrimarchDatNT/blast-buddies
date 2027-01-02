"""Cuts Gemini's sheets out and packs them for the game.

    python3 art-direction/cutout/gemini_atlas.py [planes boss bombs jungle lake desert meadow frost workshop lava christmas
        meadow-brush frost-brush workshop-brush lava-brush jungle-brush lake-brush desert-brush backdrops]

Needs numpy and Pillow, any OS. Reads art-direction/<planes|boss|bombs|jungle|lake|desert>/:
sheets drawn by Gemini (prompts in PROMPTS-PLANES.md and PROMPTS-BOSS.md), a grid
of objects on flat magenta, which is keyed out, and the transparent pictures
render_planes.py makes. Writes web/assets/<name>.webp: square cells in a row and,
under each, the same picture tinted, or more rows of cells. Cell sizes must match crates/client/src/sprites.rs.
Also writes crates/client/src/plane_art.rs, and art-direction/backdrops/ to web/assets/bg/
(PROMPTS-BACKDROPS.md).
"""

import sys
from functools import partial
from pathlib import Path

import numpy as np
from PIL import (
    Image,
    ImageDraw,
    ImageEnhance,
    ImageOps,
    ImageStat,
)

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / "art-direction"
GAP = 4

# name, picture, cell in it (None: the whole picture), then what the game animates:
# fans seen from above (x, y, radius) and exhausts (x, y, half width) in fractions of
# the cell from its centre, how far the wings beat, and the colour of its flames where
# not orange (a `Fire` of planes.rs). The game picks one of these for each raid: delete
# a line to retire a plane, add new ones at the end (a hero rides the plane of its number).
PLANES = [
    # futuristic fighter jets drawn by klein on this Mac (gen_jets.py), flames at
    # their glowing exhausts, measured on the cut-out pictures
    ("Phượng Đỏ", "jet-00.webp", None, [], [(-0.381, -0.143, 0.047), (-0.381, 0.145, 0.05)], 0),
    ("Mũi Tên Xanh", "jet-01.webp", None, [], [(-0.419, -0.003, 0.044)], 0),
    ("Ong Bắp Cày", "jet-02.webp", None, [], [(-0.433, -0.15, 0.055), (-0.436, 0.153, 0.055)], 0),
    ("Song Thân", "jet-03.webp", None, [], [(-0.393, 0.011, 0.039)], 0),
    ("Pháo Đài Cam", "jet-04.webp", None, [], [(-0.316, 0.017, 0.042)], 0),
    ("Lá Thép", "jet-05.webp", None, [], [(-0.373, -0.153, 0.041), (-0.373, 0.16, 0.042)], 0),
    ("Cánh Dơi", "jet-06.webp", None, [], [(-0.43, 0.0, 0.03)], 0),
    ("Bạc Sao", "jet-07.webp", None, [], [(-0.422, -0.006, 0.039)], 0),
    ("Kim Cương", "jet-08.webp", None, [], [(-0.411, 0.0, 0.06)], 0),
    ("Sấm Sét", "jet-09.webp", None, [], [(-0.423, 0.009, 0.05)], 0),
    ("Hổ Lửa", "jet-10.webp", None, [], [(-0.395, 0.01, 0.04)], 0),
    ("Cá Đuối", "jet-11.webp", None, [], [(-0.4, 0.0, 0.05)], 0),
    ("Vàng Kim", "jet-12.webp", None, [], [(-0.44, 0.0, 0.045)], 0),
    ("Vòng Lửa", "jet-13.webp", None, [], [(-0.37, 0.006, 0.056)], 0),
    ("Băng Giá", "jet-14.webp", None, [], [(-0.4, -0.141, 0.04), (-0.38, 0.0, 0.044), (-0.403, 0.152, 0.039)], 0),
    # high-tech craft, then mecha of space, drawn by klein on the MSI laptop
    ("Bóng Ma Neon", "jet-15.webp", None, [], [(-0.45, 0.0, 0.036)], 0, "Ion"),
    ("Tứ Phong", "jet-16.webp", None, [(-0.285, -0.342, 0.1), (0.315, -0.342, 0.1), (-0.285, 0.333, 0.1), (0.315, 0.333, 0.1)], [(-0.38, 0.0, 0.05)], 0, "Ion"),
    ("Pháo Từ", "jet-17.webp", None, [], [(-0.45, -0.15, 0.045), (-0.45, 0.171, 0.045)], 0, "Ion"),
    ("Mũi Lao", "jet-19.webp", None, [], [(-0.43, -0.004, 0.045), (-0.43, -0.094, 0.025), (-0.43, 0.1, 0.025)], 0),
    ("Song Đao", "jet-20.webp", None, [], [(-0.44, -0.198, 0.05), (-0.44, 0.204, 0.05), (-0.43, 0.0, 0.026)], 0, "Acid"),
    ("Chiến Giáp Sao", "jet-21.webp", None, [], [(-0.235, -0.075, 0.03), (-0.245, 0.0, 0.03), (-0.235, 0.073, 0.03)], 0, "Ion"),
    ("Ưng Cơ Giáp", "jet-22.webp", None, [], [(-0.36, -0.092, 0.042), (-0.36, 0.117, 0.042)], 0),
    ("Long Cơ Giáp", "jet-23.webp", None, [], [(-0.31, -0.152, 0.045), (-0.31, 0.163, 0.045)], 0, "Acid"),
    ("Bọ Giáp Titan", "jet-24.webp", None, [], [(-0.225, -0.07, 0.028), (-0.225, 0.046, 0.028), (-0.195, -0.012, 0.045)], 0),
    ("Càng Thép", "jet-25.webp", None, [], [(-0.27, -0.163, 0.058), (-0.27, 0.156, 0.058)], 0),
    ("Tinh Vân", "jet-26.webp", None, [], [(-0.36, -0.114, 0.042), (-0.36, 0.113, 0.042)], 0, "Ion"),
    ("Hộ Vệ Vòng Sao", "jet-27.webp", None, [], [(-0.43, -0.26, 0.045), (-0.43, 0.25, 0.045)], 0, "Void"),
    ("Kỵ Sĩ Hư Không", "jet-28.webp", None, [], [(-0.27, -0.083, 0.036), (-0.27, 0.098, 0.036)], 0, "Void"),
]


def key_out(rgb: np.ndarray) -> np.ndarray:
    """RGBA with the magenta background removed. No plane has pink or purple on
    it, so "red and blue both above green" is the background's share of a pixel."""
    px = rgb.astype(np.float32)
    border = np.concatenate([px[:6].reshape(-1, 3), px[-6:].reshape(-1, 3), px[:, :6].reshape(-1, 3), px[:, -6:].reshape(-1, 3)])
    key = np.median(border, 0)
    share = np.minimum(px[..., 0], px[..., 2]) - px[..., 1]
    alpha = 1 - np.clip(share / (min(key[0], key[2]) - key[1]), 0, 1)
    alpha = np.clip((alpha - 0.08) / 0.84, 0, 1)
    # take the background's colour back out of the half-covered edge pixels
    a = np.maximum(alpha, 1 / 255)[..., None]
    clean = np.clip((px - (1 - a) * key) / a, 0, 255)
    return np.dstack([clean, alpha * 255]).astype(np.uint8)


def lone(img: np.ndarray) -> Image.Image:
    """Only the shape in the middle of the picture, cropped to it: drops specks
    and Gemini's sparkle mark in the corner of the sheet."""
    solid = img[..., 3] > 0
    ys, xs = np.nonzero(img[..., 3] > 200)
    mid = np.argmin((ys - img.shape[0] / 2) ** 2 + (xs - img.shape[1] / 2) ** 2)
    on = Image.fromarray(solid.astype(np.uint8) * 255).copy()  # writable
    ImageDraw.floodfill(on, (int(xs[mid]), int(ys[mid])), 128)
    shape = Image.fromarray(img * (np.asarray(on) == 128)[..., None])
    return shape.crop(shape.getbbox())


def source(path: Path) -> Path:
    """The blocks put together from faces (faces.py), else the redraw of a Gemini
    sheet in the game's first style (restyle_klein.py), when there is one."""
    for kind in ("faces-", "klein-"):
        redrawn = path.with_name(path.name.replace("gemini-", kind))
        if redrawn.exists():
            return redrawn
    return path


def cut(path: Path, cell: int | None, cols: int, rows: int, spill: float = 0) -> Image.Image:
    """One object cut out: the n-th of a sheet, or a transparent picture of its own.
    It may reach over the border of its cell by `spill` of the cell's size."""
    img = Image.open(source(path))
    if cell is None:
        return lone(np.asarray(img.convert("RGBA")))
    w, h = img.width / cols, img.height / rows
    x, y = cell % cols, cell // cols
    left, top, right, bottom = x - spill, y - spill, x + 1 + spill, y + 1 + spill
    box = (max(round(left * w), 0), max(round(top * h), 0), min(round(right * w), img.width), min(round(bottom * h), img.height))
    if img.mode == "RGBA":  # faces.py's sheets are on transparency already
        return lone(np.asarray(img.crop(box)))
    return lone(key_out(np.asarray(img.convert("RGB").crop(box))))


def resize(img: Image.Image, size: tuple[int, int]) -> Image.Image:
    """Premultiplied, so transparent pixels do not bleed colour into the edge."""
    return img.convert("RGBa").resize(size, Image.Resampling.LANCZOS).convert("RGBA")


def place(img: Image.Image, side: int, k: float, stand: bool) -> Image.Image:
    """`img` scaled by `k` in a square cell: centred, or standing on its lower edge."""
    img = resize(img, (round(img.width * k), round(img.height * k)))
    out = Image.new("RGBA", (side, side))
    out.paste(img, ((side - img.width) // 2, side - img.height - 2 if stand else (side - img.height) // 2))
    return out


def fit(img: Image.Image, side: int, stand: bool = False) -> Image.Image:
    return place(img, side, (side - 4) / max(img.size), stand)


def block(img: Image.Image, side: int, body: float) -> Image.Image:
    """A block whose body fills the middle 3/4 of a square cell each way (the game
    knows its real proportions); moss and vines hang over into the margin. The body
    is every column and row at least `body` as solid as the most solid one."""
    solid = np.asarray(img.getchannel("A")) > 127
    spans = []
    for along in (0, 1):  # columns, then rows
        n = solid.sum(along)
        on = np.flatnonzero(n > body * n.max())
        spans.append((int(on[0]), int(on[-1]) + 1))
    (x0, x1), (y0, y1) = spans
    mx, my = (x1 - x0) / 6, (y1 - y0) / 6
    box = (x0 - mx, y0 - my, x1 + mx, y1 + my)
    return resize(img.crop(tuple(round(v) for v in box)), (side, side))


def tint(img: Image.Image, colour: tuple[int, int, int], amount: float) -> Image.Image:
    flat = Image.new("RGB", img.size, colour)
    return Image.merge("RGBA", [*Image.blend(img.convert("RGB"), flat, amount).split(), img.getchannel("A")])


def pack(name: str, cells: list[Image.Image], tinted: tuple[tuple[int, int, int], float] | None, across: int = 0, under: dict[int, Image.Image] | None = None) -> None:
    """All cells in one row, or `across` in each of several rows, none tinted. The
    tinted cells in `under` are made from the pictures there."""
    side = cells[0].width
    across = across or len(cells)
    rows = 2 if tinted else -(-len(cells) // across)
    atlas = Image.new("RGBA", (GAP + across * (side + GAP), GAP + rows * (side + GAP)))
    for i, c in enumerate(cells):
        x = GAP + i % across * (side + GAP)
        atlas.paste(c, (x, GAP + i // across * (side + GAP)))
        if tinted:
            atlas.paste(tint((under or {}).get(i, c), *tinted), (x, 2 * GAP + side))
    out = ROOT / "web" / "assets" / f"{name}.webp"
    atlas.save(out, quality=90, method=6)
    print(f"{out.relative_to(ROOT)}: {atlas.width}x{atlas.height}, {out.stat().st_size // 1024} KB")


def planes() -> None:
    cells = [fit(cut(ART / "planes" / sheet, cell, 3, 2), 256) for _, sheet, cell, *_ in PLANES]
    # the planes, then the shadow of each
    pack("planes", cells + [tint(c, (42, 37, 33), 1.0) for c in cells], None, 14)

    def spots(items: list[tuple]) -> str:
        return "&[" + ", ".join("(" + ", ".join(f"{v:.3f}" for v in s) + ")" for s in items) + "]"

    rows = "".join(f"    Plane {{ name: \"{label}\", fans: {spots(fans)}, jets: {spots(jets)}, fire: Fire::{(fire or ['Orange'])[0]}, flap: {flap:.3f} }},\n"
                   for label, _, _, fans, jets, flap, *fire in PLANES)
    (ROOT / "crates" / "client" / "src" / "plane_art.rs").write_text(f"""//! The planes of web/assets/planes.webp, in its order, and what moves on them.
//! Generated by art-direction/cutout/gemini_atlas.py: don't edit by hand.

use crate::planes::Fire;

/// A plane seen from above, nose toward +x. Lengths are fractions of its cell,
/// measured from the centre.
pub struct Plane {{
    pub name: &'static str,
    /// Fans seen from above: (x, y, radius).
    pub fans: &'static [(f64, f64, f64)],
    /// Exhausts with a flame: (x, y, half width).
    pub jets: &'static [(f64, f64, f64)],
    /// What its exhausts burn.
    pub fire: Fire,
    /// How far its wings beat, as a fraction of their span.
    pub flap: f64,
}}

pub const PLANES: [Plane; {len(PLANES)}] = [
{rows}];
""", encoding="utf-8")


def boss() -> None:
    """A sheet for each boss: nine poses, standing on the lower edge of their cells."""
    # the leopard is longer than its cell when seen from the side
    # the last four never had a Gemini sheet: klein_boss.py draws them, and cut()
    # takes its klein-<name>.webp in place of the gemini- one
    for name, spill in (("boss", 0), ("crab", 0), ("leopard", 0.1), ("mole", 0), ("beetle", 0), ("hippo", 0), ("scorpion", 0)):
        # the pixel art redraw, with eight more frames (klein_boss_pixel.py), when there is one
        pixel = ART / "boss" / f"pixel-{name}.webp"
        if pixel.exists():
            poses = [cut(pixel, n, 6, 3, spill) for n in range(17)]
        else:
            poses = [cut(ART / "boss" / f"gemini-{name}.webp", n, 3, 3, spill) for n in range(9)]
        k = (320 - 4) / max(max(p.size) for p in poses)
        pack(name, [place(p, 320, k, True) for p in poses], ((255, 255, 255), 0.75))


# the C4's red wire, up to its black outline, and the hole in its loop, in pixels of the cut-out
WIRE = [(327, 147), (329, 133), (336, 117), (348, 103), (362, 93), (378, 89), (395, 90), (412, 95), (426, 105), (436, 118), (442, 133), (445, 150), (444, 167), (439, 184), (432, 198), (421, 207), (415, 205), (414, 170), (375, 130), (356, 148)]
LOOP = [(368, 121), (373, 115), (385, 111), (398, 111), (410, 117), (418, 129), (421, 144), (421, 167), (416, 170), (392, 142)]


def greened(img: Image.Image) -> Image.Image:
    """The C4's orange sticks in green; its red wire and button keep their colour."""
    h, s, v = (np.asarray(c).astype(float) for c in img.convert("RGB").convert("HSV").split())
    deg = h * 360 / 255
    # the sticks run from 8 degrees in the shade to 55 in the light, the wire up to 23
    # where it shines: wire and button are told apart by where they are. Inside the
    # wire's loop, where the sticks show again, its edge is a dark red.
    where = Image.new("L", img.size, 2)
    pen = ImageDraw.Draw(where)
    pen.polygon(WIRE, fill=70)
    pen.polygon(LOOP, fill=10)
    pen.ellipse((240, 288, 312, 360), fill=70)
    orange = np.clip((deg - np.asarray(where)) / 5, 0, 1) * np.clip((62 - deg) / 6, 0, 1) * np.clip((s - 40) / 50, 0, 1)
    green = Image.merge("HSV", [Image.fromarray(np.clip(c, 0, 255).astype(np.uint8)) for c in ((150 - deg * 0.85) * 255 / 360, s * 0.95, v * (0.55 + 0.27 * np.clip(deg / 45, 0, 1)))])
    out = np.asarray(img.convert("RGB")) * (1 - orange[..., None]) + np.asarray(green.convert("RGB")) * orange[..., None]
    return Image.merge("RGBA", [*Image.fromarray(out.round().astype(np.uint8)).split(), img.getchannel("A")])


def bombs() -> None:
    """Four of the skins (orb_paint.py paints the orbs), the boss's lava bomb and the one planes drop."""
    cells = [cut(ART / "bombs" / "gemini-bombs.webp", n, 3, 2) for n in range(6)]
    c4 = fit(cells[3], 128, True)
    cells[3] = greened(cells[3])
    # red over green is brown: the C4 flashes as it did in orange
    pack("bombs", [fit(c, 128, True) for c in cells], ((255, 40, 30), 0.6), under={3: c4})


def toy(theme: str, name: str) -> None:
    """A theme's toy set (toy_paint.py; arcane_paint.py's, once painted with the brush,
    are still in art-direction/arcane/), its cells ready to pack: the sheet `name`
    (`<theme>-brush`, or Christmas Eve's own). The second row is the first in other
    colours."""
    sheet = Image.open(ART / "toy" / f"{theme}.webp").convert("RGBA")
    pack(name, [sheet.crop((n * 160, v * 160, (n + 1) * 160, (v + 1) * 160)) for v in (0, 1) for n in range(9)], None, 9)


def tiles(theme: str, body: float = 0.8, spill: float = 0, lone: tuple[int, ...] = (), extra: tuple[int, ...] = (), framed: tuple[int, ...] = ()) -> None:
    """A map's scenery: five blocks (three walls, two crates), then four floor things.
    The cells in `lone` are pictures on their own, fitted like the floor things; those
    in `extra`, among the floor things, are blocks (faces.py EXTRA); those in `framed`
    were painted with their margin, as the game has it: a round tower is not as solid
    at its sides as `block` looks for."""
    path = ART / theme / f"gemini-{theme}.webp"

    def cell(n: int) -> Image.Image:
        if n in framed:
            img = Image.open(source(path))
            side = img.width // 3
            return resize(img.crop((n % 3 * side, n // 3 * side, (n % 3 + 1) * side, (n // 3 + 1) * side)), (160, 160))
        c = cut(path, n, 3, 3, spill)
        return fit(c, 160) if n in lone or (n >= 5 and n not in extra) else block(c, 160, body)

    pack(theme, [cell(n) for n in range(9)], None)


def backdrops() -> None:
    """The page around the board, a picture for each map with the name of its file."""
    out = ROOT / "web" / "assets" / "bg"
    out.mkdir(exist_ok=True)
    for path in sorted((ART / "backdrops").glob("*.webp")):
        img = ImageOps.fit(Image.open(path).convert("RGB"), (1920, 1080), Image.Resampling.LANCZOS)
        vivid = ImageStat.Stat(img.convert("HSV")).mean[1]
        if vivid > 95:  # never livelier than the board in front of it
            img = ImageEnhance.Color(img).enhance(95 / vivid)
        for quality in range(86, 40, -4):
            img.save(out / path.name, quality=quality, method=6)
            size = (out / path.name).stat().st_size
            if size <= 250_000:
                break
        print(f"web/assets/bg/{path.name}: quality {quality}, {size // 1000} KB")


if __name__ == "__main__":
    # the maps' bot heroes are in the heroes' sheet now (klein_heroes.py, hero_atlas.py)
    sheets = {"planes": planes, "boss": boss, "bombs": bombs, "backdrops": backdrops,
              # the lake's blocks stand low in their cells, and frames and handles stick out of them
              "jungle": partial(tiles, "jungle"), "lake": partial(tiles, "lake", 0.7, 0.1, (0, 1, 2), (7,)), "desert": partial(tiles, "desert", 0.7, 0.1),
              # klein-meadow.webp only: no Gemini picture of the meadow
              "meadow": partial(tiles, "meadow", 0.7, 0.1, framed=(0,)), "frost": partial(tiles, "frost", 0.7, 0.1),
              "workshop": partial(tiles, "workshop", 0.7, 0.1), "lava": partial(tiles, "lava", 0.7, 0.1),
              # toy_paint.py's only: never drawn by Gemini or klein
              "christmas": partial(toy, "christmas", "christmas")}
    # the toy sets, each on maps of its own
    sheets |= {f"{t}-brush": partial(toy, t, f"{t}-brush") for t in ("meadow", "frost", "workshop", "lava", "jungle", "lake", "desert")}
    for name in sys.argv[1:] or sheets:
        sheets[name]()
