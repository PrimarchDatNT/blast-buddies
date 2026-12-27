"""Cuts the heroes out of generated pictures and packs them for the game.

    cvpy art-direction/cutout/hero_atlas.py refs  ~/Desktop/boomchar.png
    cvpy art-direction/cutout/hero_atlas.py build ~/Desktop/boomchar.png

The lineup is a 4x2 grid of front-facing heroes, in the game's order (Ộp, Lửa,
Bông, Bíp / Sao, Đào, Mochi, Cam), on any background: macOS Vision finds the
characters (mask.swift), then the checkerboard Gemini paints instead of real
transparency is cleared from the gaps (between the legs, inside the headphone
band) and from the soft edge.

`refs` puts each hero alone on a plain grey 768x768 picture, 560 px tall, in
art-direction/build/gen/src/: the references gen_states.py and klein_heroes.py
edit into the other states. `build` takes the first eight's front views from the
lineup and every other picture from art-direction/heroes/<hero>_<state>.webp or .png
(picked from what gen_states.py and klein_heroes.py made, same scale as the
references; the maps' bot heroes, from HEROES[8] on, have their front view there
too); a missing state falls back to the front view. It writes
web/assets/heroes.webp and crates/client/src/hero_art.rs (where each picture
sits in it).
"""

import os
import subprocess
import sys
from pathlib import Path

import cv2
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
BUILD = ROOT / "art-direction" / "build"
PICKED = ROOT / "art-direction" / "heroes"
NAMES = ["Ộp", "Lửa", "Bông", "Bíp", "Sao", "Đào", "Mochi", "Cam", "Hổ", "Báo", "Bò", "Gấu", "Chuột", "Rồng", "Moóc", "Vịt", "Chồn"]
# the first eight are in the lineup
LINEUP = 8
# (side, walk_side_a and walk_side_b, klein_heroes.py's side views in mid-stride,
# are no longer packed: a hero walking side on swings the legs of side_stand)
STATES = ["front", "back", "trapped", "cheer", "dizzy",
          "walk_front_a", "walk_front_b", "walk_back_a", "walk_back_b", "place", "blink",
          "kick_side", "throw", "frozen", "sad", "side_stand", "side_body", "side_legs", "side_legs_far"]
# made here from side_stand, not picked: see split_legs
DERIVED = ("side_body", "side_legs", "side_legs_far")
# where a hero's legs start in its standing side picture, as a fraction of its
# height from the top of its head: under the coat, shorts or belly
LEG_CUT = {0: .78, 1: .76, 2: .88, 3: .72, 4: .75, 5: .80, 6: .84, 7: .85, 8: .78, 9: .78, 10: .80, 11: .80,
           12: .78, 13: .82, 14: .82, 15: .85, 16: .82}
# the far leg, behind the body, in shade
FAR_SHADE = 0.7
# frames made as tall as the picture they are steps of, so a hero does not grow
# and shrink as it walks or blinks
# (side_stand is as tall as the side view it was drawn from, which is not packed:
# klein drew it up to 6% bigger)
AS_TALL = {"walk_front_a": "front", "walk_front_b": "front", "walk_back_a": "back", "walk_back_b": "back",
           "blink": "front", "side_stand": "side"}
# atlas pixels per lineup pixel: a hero about 165 px tall, sharp on 2x screens
ATLAS_SCALE = 0.34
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
    if len(boxes) != LINEUP:
        sys.exit(f"found {len(boxes)} characters, expected {LINEUP}")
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


def fill_holes(img: np.ndarray, mask: np.ndarray) -> np.ndarray:
    """Fills holes in the mask that are not the plain grey background: Vision cut
    the pink inside of the mouse's ear out. Background seen between an arm and the
    body stays a hole."""
    holes = (mask <= 127).astype(np.uint8)
    n, lab, stats, _ = cv2.connectedComponentsWithStats(holes, connectivity=4)
    h, w = mask.shape
    out = mask.copy()
    hsv = cv2.cvtColor(img, cv2.COLOR_BGR2HSV)
    for i in range(1, n):
        x, y, bw, bh, area = stats[i]
        if x == 0 or y == 0 or x + bw == w or y + bh == h or area < 20:
            continue
        region = lab == i
        sat, val = hsv[..., 1][region].mean(), hsv[..., 2][region].mean()
        if sat > 30 or val < 170:
            out[region] = 255
    return out


def state_cut(path: Path, k: float) -> np.ndarray:
    """One picked state picture, cut out and scaled by `k` (atlas px per its px)."""
    img = cv2.imread(str(path), cv2.IMREAD_COLOR)
    mask = fill_holes(img, foreground_mask(path))
    mask = cv2.GaussianBlur(cv2.erode(mask, np.ones((3, 3), np.uint8)), (3, 3), 0)
    ys, xs = np.nonzero(mask > 127)
    box = (int(xs.min()), int(ys.min()), int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))
    return shrink(biggest(img, mask, box), k)


def measure(cut: np.ndarray, state: str) -> dict:
    solid = cut[..., 3] > 128
    ys = np.nonzero(solid)[0]
    top, bottom = int(ys.min()), int(ys.max())
    tall = bottom - top
    if state in ("side_stand", "kick_side"):
        # side on: centre on the body and legs, the head sits forward
        band = solid[top + int(tall * 0.5):]
    elif state == "dizzy":
        band = solid
    else:
        # centre on the head (rows 10-40% down), not on tails, scarves or a waving arm
        band = solid[top + int(tall * 0.1): top + int(tall * 0.4)]
    return {"w": cut.shape[1], "h": cut.shape[0], "ax": float(np.median(np.nonzero(band)[1])),
            "ay": float(bottom), "top": float(top), "tall": float(tall)}


def split_legs(cut: np.ndarray, hero: int) -> tuple[np.ndarray, np.ndarray, np.ndarray, tuple[float, float]]:
    """A standing side picture cut in two, for a walk whose legs swing from the
    hip: the body without its legs, the legs, the legs in shade (the far one),
    each the size of the picture, and the hip they swing from (x, y).

    The legs are what lies below LEG_CUT and is joined to the feet, within a
    band of columns round them: a tail from the back stays on the body, and so
    does one lying on the ground behind (the feet are the run along the ground
    nearest the middle of the body). The legs start a little above where the
    body stops and the body fades out over that overlap, so no seam shows as
    the legs turn under it."""
    solid = cut[..., 3] > 128
    ys = np.nonzero(solid.any(1))[0]
    top, bottom = int(ys[0]), int(ys[-1])
    tall = bottom - top
    y0 = top + int(tall * LEG_CUT[hero])
    overlap = max(3, int(tall * 0.05))
    ground = solid[bottom - max(2, int(tall * 0.06)):bottom + 1].any(0)
    cols = np.nonzero(ground)[0]
    runs = np.split(cols, np.nonzero(np.diff(cols) > 2)[0] + 1)
    mid = float(np.median(np.nonzero(solid[top + tall // 2:])[1]))
    feet = min(runs, key=lambda r: 0.0 if r[0] <= mid <= r[-1] else min(abs(r[0] - mid), abs(r[-1] - mid)))
    pad = int(tall * 0.05)
    x0, x1 = max(0, int(feet[0]) - pad), min(solid.shape[1], int(feet[-1]) + pad + 1)
    below = np.zeros_like(solid)
    below[y0:, x0:x1] = solid[y0:, x0:x1]
    _, lab = cv2.connectedComponents(below.astype(np.uint8))
    joined = set(lab[bottom, feet[0]:feet[-1] + 1].tolist()) - {0}
    legs = np.isin(lab, list(joined))
    # soft masks: the legs whole from y0; the body fading out over the overlap
    rows = np.arange(solid.shape[0], dtype=np.float32)[:, None]
    fade = np.clip((y0 + overlap - rows) / overlap, 0.0, 1.0)
    leg_zone = cv2.dilate(legs.astype(np.uint8), np.ones((3, 3), np.uint8)).astype(bool)
    body_k = np.where(leg_zone, fade, 1.0)
    alpha = cut[..., 3].astype(np.float32)
    leg_a = np.where(leg_zone & (rows >= y0), alpha, 0.0)
    body = cut.copy()
    body[..., 3] = (alpha * body_k).astype(np.uint8)
    leg_img = cut.copy()
    leg_img[..., 3] = leg_a.astype(np.uint8)
    far = leg_img.copy()
    far[..., :3] = (far[..., :3].astype(np.float32) * FAR_SHADE).astype(np.uint8)
    xs = np.nonzero(legs[y0 + overlap // 2])[0]
    hip = (float(xs.mean()) if len(xs) else mid, float(y0 + overlap / 2))
    return body, leg_img, far, hip


def picked(hero: int, state: str) -> Path | None:
    """A picked picture: klein_heroes.py saves WebP, gen_states.py's picks are PNG."""
    return next((p for p in (PICKED / f"{hero}_{state}.webp", PICKED / f"{hero}_{state}.png") if p.exists()), None)


def tall(cut: np.ndarray) -> int:
    ys = np.nonzero((cut[..., 3] > 128).any(1))[0]
    return int(ys[-1] - ys[0])


def build(src: Path) -> None:
    crops = lineup(src)
    # atlas pixels per reference pixel, for each of the lineup's heroes and for the bots
    per_ref = [ATLAS_SCALE / ref_scale(c) for c in crops]
    bots = float(np.median(per_ref))
    rows = []  # per hero: list of (state, cut) for the pictures that exist
    hips = []  # per hero: where its legs swing from in side_stand, if it has one
    for i in range(len(NAMES)):
        if i < LINEUP:
            k, row = per_ref[i], [("front", shrink(crops[i], ATLAS_SCALE))]
        else:
            k, row = bots, [("front", state_cut(picked(i, "front"), bots))]
        for state in STATES[1:]:
            path = picked(i, state)
            if path is not None:
                row.append((state, state_cut(path, k)))
        have = dict(row)
        for n, (state, cut) in enumerate(row):
            like = AS_TALL.get(state)
            if like is not None and like not in have and picked(i, like) is not None:
                have[like] = state_cut(picked(i, like), k)
            if like in have:
                row[n] = (state, shrink(cut, tall(have[like]) / tall(cut)))
        stand = dict(row).get("side_stand")
        if stand is not None:
            body, legs, far, hip = split_legs(stand, i)
            row += [("side_body", body), ("side_legs", legs), ("side_legs_far", far)]
            hips.append(hip)
        else:
            hips.append(None)
        rows.append(row)

    width = max(sum(c.shape[1] + GAP for _, c in row) for row in rows) + GAP
    height = sum(max(c.shape[0] for _, c in row) + GAP for row in rows) + GAP
    sheet = np.zeros((height, width, 4), np.uint8)
    metas = []
    y = GAP
    for row, hip in zip(rows, hips):
        x, found = GAP, {}
        for state, cut in row:
            sheet[y:y + cut.shape[0], x:x + cut.shape[1]] = cut
            found[state] = {**measure(cut, state), "x": x, "y": y}
            x += cut.shape[1] + GAP
        if hip is not None:
            # placed like the standing picture they come from; the legs' anchor
            # and top are the hip they swing from
            stand = found["side_stand"]
            for state in DERIVED:
                found[state].update(ax=stand["ax"], ay=stand["ay"], top=stand["top"])
            for state in ("side_legs", "side_legs_far"):
                found[state].update(ax=hip[0], top=hip[1])
        y += max(c.shape[0] for _, c in row) + GAP
        metas.append([found.get(s, found["front"]) for s in STATES])
    # lossy WebP keeps the alpha exact and is a quarter the size of a PNG
    # BB_HERO_SHEET writes it elsewhere, to try it out without changing what a running server serves
    out_png = Path(os.environ.get("BB_HERO_SHEET", ROOT / "web" / "assets" / "heroes.webp"))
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
        "    /// Feet, inside the box: the point drawn at the hero's position;",
        "    /// for legs, the hip they swing from.",
        "    pub ax: f64,",
        "    pub ay: f64,",
        "    /// Top of the head, inside the box; for legs, the hip's height.",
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
        f"pub static ART: [[Art; {len(STATES)}]; {len(NAMES)}] = [",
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
    print(f"{out_png}: {sheet.shape[1]}x{sheet.shape[0]}, {kb:.0f} KB, scale {scale:.4f}")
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
