"""Cuts the heroes out of generated pictures and packs them for the game.

    cvpy art-direction/cutout/hero_atlas.py refs  ~/Desktop/boomchar.png
    cvpy art-direction/cutout/hero_atlas.py build ~/Desktop/boomchar.png

The lineup is a 4x2 grid of front-facing heroes, in the game's order (Ộp, Lửa,
Bông, Bíp / Sao, Đào, Mochi, Cam), on any background: macOS Vision finds the
characters (mask.swift), then the checkerboard Gemini paints instead of real
transparency is cleared from the gaps (between the legs, inside the headphone
band) and from the soft edge.

`refs` puts each hero alone on a plain grey 768x768 picture, 560 px tall, in
art-direction/build/gen/src/: the references gen_states.py edits into the
other states. `build` takes the front views from the lineup and the other
states from art-direction/heroes/<hero>_<state>.png (picked from what
gen_states.py made, same scale as the references); a missing state falls back
to the front view. It writes web/assets/heroes.webp and
crates/client/src/hero_art.rs (where each picture sits in it).
"""

import subprocess
import sys
from pathlib import Path

import cv2
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
BUILD = ROOT / "art-direction" / "build"
PICKED = ROOT / "art-direction" / "heroes"
NAMES = ["Ộp", "Lửa", "Bông", "Bíp", "Sao", "Đào", "Mochi", "Cam"]
STATES = ["front", "side", "back", "trapped", "cheer", "dizzy"]
# atlas pixels per lineup pixel: a hero about 200 px tall, sharp on 2x screens
ATLAS_SCALE = 0.42
# game pixels a median hero stands tall, feet to the top of the head
GAME_HEIGHT = 56.0
# the references: a hero REF_TALL px tall on a REF_SIZE square, feet REF_FLOOR px above the bottom
REF_SIZE, REF_TALL, REF_FLOOR = 768, 560, 64
REF_GREY = (230, 230, 230)
GAP = 4


def foreground_mask(src: Path) -> np.ndarray:
    BUILD.mkdir(parents=True, exist_ok=True)
    tool = BUILD / "mask"
    if not tool.exists() or tool.stat().st_mtime < (HERE / "mask.swift").stat().st_mtime:
        subprocess.run(["swiftc", "-O", str(HERE / "mask.swift"), "-o", str(tool)], check=True)
    out = BUILD / "mask.png"
    subprocess.run([str(tool), str(src), str(out)], check=True, stdout=subprocess.DEVNULL)
    return cv2.imread(str(out), cv2.IMREAD_GRAYSCALE)


def clear_checker(img: np.ndarray, mask: np.ndarray) -> np.ndarray:
    """Zeroes the mask on painted checkerboard: light grey regions mixing
    ~218 grey and white squares. Eye whites and white clothes are smooth, so
    they never hold enough of both."""
    px = img.astype(np.int16)
    grey = px.mean(2)
    sat = px.max(2) - px.min(2)
    light = ((sat <= 12) & (grey >= 200)).astype(np.uint8)
    n, lab, stats, _ = cv2.connectedComponentsWithStats(light, connectivity=4)
    kill = np.zeros(mask.shape, bool)
    for i in range(1, n):
        area = stats[i][4]
        if area < 60:
            continue
        region = lab == i
        if (mask[region] > 0).mean() < 0.05:
            continue
        dark = ((np.abs(grey - 218) <= 10) & region).sum() / area
        white = ((grey >= 246) & region).sum() / area
        if dark >= 0.2 and white >= 0.2:
            kill |= region
    kill = cv2.dilate(kill.astype(np.uint8), np.ones((3, 3), np.uint8)).astype(bool)
    out = mask.copy()
    out[kill] = 0
    # pull the edge in a little: its pixels are half background
    out = cv2.erode(out, np.ones((5, 5), np.uint8))
    return cv2.GaussianBlur(out, (3, 3), 0)


def biggest(img: np.ndarray, mask: np.ndarray, box: tuple[int, int, int, int]) -> np.ndarray:
    """The picture inside `box` (x, y, w, h) plus a little margin, as RGBA,
    keeping only the largest shape (neighbours can poke into the box)."""
    x, y, w, h = box
    pad = 6
    x0, y0 = max(0, x - pad), max(0, y - pad)
    x1, y1 = min(img.shape[1], x + w + pad), min(img.shape[0], y + h + pad)
    part = mask[y0:y1, x0:x1]
    _, lab, stats, _ = cv2.connectedComponentsWithStats((part > 0).astype(np.uint8))
    keep = 1 + int(np.argmax(stats[1:, 4]))
    return np.dstack([img[y0:y1, x0:x1], np.where(lab == keep, part, 0).astype(np.uint8)])


def lineup(src: Path) -> list[np.ndarray]:
    """The eight heroes of the lineup, as RGBA crops at its resolution."""
    img = cv2.imread(str(src), cv2.IMREAD_COLOR)
    mask = clear_checker(img, foreground_mask(src))
    _, _, stats, _ = cv2.connectedComponentsWithStats((mask > 127).astype(np.uint8))
    boxes = [tuple(int(v) for v in s[:4]) for s in stats[1:] if s[4] > 2000]
    if len(boxes) != len(NAMES):
        sys.exit(f"found {len(boxes)} characters, expected {len(NAMES)}")
    row_h = mask.shape[0] / 2
    boxes.sort(key=lambda b: (int((b[1] + b[3] / 2) // row_h), b[0]))
    return [biggest(img, mask, b) for b in boxes]


def ref_scale(crop: np.ndarray) -> float:
    """Reference pixels per lineup pixel for this hero."""
    return REF_TALL / crop.shape[0]


def shrink(rgba: np.ndarray, k: float) -> np.ndarray:
    """Resizes with premultiplied alpha, so edges don't pick up dark fringes."""
    a = rgba[..., 3:4].astype(np.float32) / 255.0
    pre = np.concatenate([rgba[..., :3].astype(np.float32) * a, a * 255.0], axis=2)
    size = (max(1, round(rgba.shape[1] * k)), max(1, round(rgba.shape[0] * k)))
    small = cv2.resize(pre, size, interpolation=cv2.INTER_AREA if k < 1 else cv2.INTER_CUBIC)
    alpha = np.clip(small[..., 3:4], 0, 255) / 255.0
    rgb = np.where(alpha > 0, small[..., :3] / np.maximum(alpha, 1e-6), 0)
    return np.clip(np.concatenate([rgb, small[..., 3:4]], axis=2), 0, 255).astype(np.uint8)


def refs(src: Path) -> None:
    out = BUILD / "gen" / "src"
    out.mkdir(parents=True, exist_ok=True)
    for i, crop in enumerate(lineup(src)):
        big = shrink(crop, ref_scale(crop))
        h, w = big.shape[:2]
        a = big[..., 3:4].astype(np.float32) / 255.0
        canvas = np.full((REF_SIZE, REF_SIZE, 3), REF_GREY, np.float32)
        ox, oy = (REF_SIZE - w) // 2, REF_SIZE - REF_FLOOR - h
        canvas[oy:oy + h, ox:ox + w] = big[..., :3] * a + canvas[oy:oy + h, ox:ox + w] * (1 - a)
        cv2.imwrite(str(out / f"{i}_front.png"), canvas.astype(np.uint8))
    print(f"wrote {len(NAMES)} references to {out.relative_to(ROOT)}")


def state_cut(path: Path, k: float) -> np.ndarray:
    """One picked state picture, cut out and scaled by `k` (atlas px per its px)."""
    img = cv2.imread(str(path), cv2.IMREAD_COLOR)
    mask = foreground_mask(path)
    mask = cv2.GaussianBlur(cv2.erode(mask, np.ones((3, 3), np.uint8)), (3, 3), 0)
    ys, xs = np.nonzero(mask > 127)
    box = (int(xs.min()), int(ys.min()), int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))
    return shrink(biggest(img, mask, box), k)


def measure(cut: np.ndarray, state: str) -> dict:
    solid = cut[..., 3] > 128
    ys = np.nonzero(solid)[0]
    top, bottom = int(ys.min()), int(ys.max())
    tall = bottom - top
    if state == "side":
        # side on: centre on the body and legs, the head sits forward
        band = solid[top + int(tall * 0.5):]
    elif state == "dizzy":
        band = solid
    else:
        # centre on the head (rows 10-40% down), not on tails, scarves or a waving arm
        band = solid[top + int(tall * 0.1): top + int(tall * 0.4)]
    return {"w": cut.shape[1], "h": cut.shape[0], "ax": float(np.median(np.nonzero(band)[1])),
            "ay": float(bottom), "top": float(top), "tall": float(tall)}


def build(src: Path) -> None:
    rows = []  # per hero: list of (state, cut) for the pictures that exist
    for i, crop in enumerate(lineup(src)):
        row = [("front", shrink(crop, ATLAS_SCALE))]
        for state in STATES[1:]:
            path = PICKED / f"{i}_{state}.png"
            if path.exists():
                row.append((state, state_cut(path, ATLAS_SCALE / ref_scale(crop))))
        rows.append(row)

    width = max(sum(c.shape[1] + GAP for _, c in row) for row in rows) + GAP
    height = sum(max(c.shape[0] for _, c in row) + GAP for row in rows) + GAP
    sheet = np.zeros((height, width, 4), np.uint8)
    metas = []
    y = GAP
    for row in rows:
        x, found = GAP, {}
        for state, cut in row:
            sheet[y:y + cut.shape[0], x:x + cut.shape[1]] = cut
            found[state] = {**measure(cut, state), "x": x, "y": y}
            x += cut.shape[1] + GAP
        y += max(c.shape[0] for _, c in row) + GAP
        metas.append([found.get(s, found["front"]) for s in STATES])
    # lossy WebP keeps the alpha exact and is a quarter the size of a PNG
    out_png = ROOT / "web" / "assets" / "heroes.webp"
    cv2.imwrite(str(out_png), sheet, [cv2.IMWRITE_WEBP_QUALITY, 92])

    scale = GAME_HEIGHT / float(np.median([m[0]["tall"] for m in metas]))
    lines = [
        "//! Where each hero picture sits in web/assets/heroes.webp.",
        "//! Generated by art-direction/cutout/hero_atlas.py: don't edit by hand.",
        "",
        "/// One picture in the sheet, in sheet pixels.",
        "#[derive(Clone, Copy)]",
        "pub struct Art {",
        "    /// Top left corner and size of the picture's box.",
        "    pub x: f64,",
        "    pub y: f64,",
        "    pub w: f64,",
        "    pub h: f64,",
        "    /// Feet, inside the box: the point drawn at the hero's position.",
        "    pub ax: f64,",
        "    pub ay: f64,",
        "    /// Top of the head, inside the box.",
        "    pub top: f64,",
        "}",
        "",
        "// The pictures of each hero, in this order. A state without a picture of",
        "// its own repeats the front view.",
    ]
    lines += [f"pub const {s.upper()}: usize = {i};" for i, s in enumerate(STATES)]
    lines += [
        "",
        f"/// Game pixels per sheet pixel: a median hero is {GAME_HEIGHT:g} px tall.",
        f"pub const SCALE: f64 = {scale:.5f};",
        "",
        "#[rustfmt::skip]",
        f"pub const ART: [[Art; {len(STATES)}]; {len(NAMES)}] = [",
    ]
    for name, row in zip(NAMES, metas):
        lines.append(f"    // {name}: {', '.join(STATES)}")
        lines.append("    [")
        for m in row:
            lines.append(f"        Art {{ x: {m['x']}.0, y: {m['y']}.0, w: {m['w']}.0, h: {m['h']}.0, "
                         f"ax: {m['ax']:.1f}, ay: {m['ay']:.1f}, top: {m['top']:.1f} }},")
        lines.append("    ],")
    lines.append("];")
    (ROOT / "crates" / "client" / "src" / "hero_art.rs").write_text("\n".join(lines) + "\n", encoding="utf-8")
    kb = out_png.stat().st_size / 1024
    print(f"{out_png.relative_to(ROOT)}: {sheet.shape[1]}x{sheet.shape[0]}, {kb:.0f} KB, scale {scale:.4f}")
    for name, row, found in zip(NAMES, metas, rows):
        have = [s for s, _ in found]
        sizes = " ".join(f"{s}={row[STATES.index(s)]['tall'] * scale:.0f}" for s in have)
        print(f"  {name}: {sizes} px")


def main() -> None:
    if len(sys.argv) != 3 or sys.argv[1] not in ("refs", "build"):
        sys.exit(__doc__)
    src = Path(sys.argv[2]).expanduser()
    refs(src) if sys.argv[1] == "refs" else build(src)


if __name__ == "__main__":
    main()
