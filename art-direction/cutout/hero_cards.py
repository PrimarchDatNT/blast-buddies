"""Makes the pictures on the hero cards of the menu, web/assets/cards/<n>.webp
(600x750, `n` as in bb_sim::HEROES).

    cvpy art-direction/cutout/hero_cards.py refs      # what Gemini is shown
    cvpy art-direction/cutout/hero_cards.py own [N..] # from our own hero art
    cvpy art-direction/cutout/hero_cards.py gemini    # from Gemini's sheets

`refs` writes art-direction/cards/ref-<1|2|3>.webp: the heroes of each sheet in
the grid the prompt asks for (PROMPTS-CARDS.md). `gemini` cuts the cards out of
art-direction/cards/gemini-<1|2|3>.<png|webp|jpg>, whichever are there; heroes
without a sheet keep the card they have. `own` sets the hero's own picture
(art-direction/heroes) before rays of its colour, for the cards Gemini has not
painted.
"""

import re
import sys

import cv2
import numpy as np

from hero_atlas import HERE, ROOT, foreground_mask, state_cut

ART = ROOT / "art-direction"
CARDS = ART / "cards"
OUT = ROOT / "web" / "assets" / "cards"
SIZE = (600, 750)
# the heroes of a sheet, row by row: three columns, two rows
SHEETS = [range(0, 6), range(6, 12), range(12, 17)]
COLS, ROWS = 3, 2
# the pose each hero strikes on its own card: all of them look at us
POSES = ["throw", "throw", "walk_front_b", "throw", "walk_front_a", "throw", "walk_front_a", "walk_front_a", "front",
         "throw", "walk_front_a", "walk_front_a", "front", "front", "front", "throw", "front"]


def hero_colors() -> list[tuple[int, int, int]]:
    """HERO_COLORS of the client, as BGR."""
    src = (ROOT / "crates/client/src/heroes.rs").read_text(encoding="utf-8")
    listed = re.search(r"HERO_COLORS[^=]*= \[(.*?)\];", src, re.S).group(1)
    return [tuple(int(h[i:i + 2], 16) for i in (4, 2, 0)) for h in re.findall(r"#([0-9a-f]{6})", listed)]


def picture(hero: int, state: str):
    found = [p for ext in ("webp", "png") if (p := ART / "heroes" / f"{hero}_{state}.{ext}").exists()]
    if not found:
        sys.exit(f"no picture {hero}_{state}")
    return found[0]


def over(img: np.ndarray, cut: np.ndarray, x: int, y: int) -> None:
    """Lays the RGBA picture `cut` onto `img` with its top left at (x, y)."""
    x0, y0 = max(x, 0), max(y, 0)
    x1, y1 = min(x + cut.shape[1], img.shape[1]), min(y + cut.shape[0], img.shape[0])
    part = cut[y0 - y:y1 - y, x0 - x:x1 - x].astype(np.float32)
    a = part[..., 3:4] / 255.0
    img[y0:y1, x0:x1] = part[..., :3] * a + img[y0:y1, x0:x1] * (1 - a)


def rays(color: tuple[int, int, int], seed: int) -> np.ndarray:
    """Rays of the hero's colour from behind it, brighter towards the middle,
    over a floor of a deeper shade."""
    w, h = SIZE
    base = np.array(color, np.float32)
    # dark coats get a brighter card, or the hero is lost on it
    if base.max() < 150:
        base = base * (190 / base.max())
    light = base + (255 - base) * 0.62
    deep = base * 0.62
    cx, cy = w / 2, h * 0.46
    ys, xs = np.mgrid[0:h, 0:w].astype(np.float32)
    dx, dy = xs - cx, ys - cy
    r = np.hypot(dx, dy) / np.hypot(w / 2, h / 2)
    turn = np.sin(np.arctan2(dy, dx) * 9 + seed * 0.7)
    ray = np.clip(turn * np.maximum(r, 0.02) * 60 + 0.5, 0, 1)[..., None]
    k = np.clip(r, 0, 1)[..., None]
    img = light * (1 - k) + base * k
    img = img * (1 - ray * 0.16) + 255 * ray * 0.16 * (1 - k * 0.5)
    # the floor it stands on
    ground = h * 0.83
    f = np.clip((ys - ground - (dx / w) ** 2 * 60) / 2 + 0.5, 0, 1)[..., None]
    img = img * (1 - f) + (deep * (1 - k * 0.35) + base * 0.25) * f
    # dots fading in from the lower corners, as on printed cards
    gx, gy = (xs % 18) - 9, (ys % 18) - 9
    dot = np.clip(np.clip(r - 0.62, 0, 1) * 11 - np.hypot(gx, gy) + 0.5, 0, 1)[..., None]
    return img * (1 - dot * 0.22) + deep * dot * 0.22


def own(hero: int, color: tuple[int, int, int]) -> np.ndarray:
    w, h = SIZE
    img = rays(color, hero)
    cut = state_cut(picture(hero, POSES[hero]), 1.0)
    k = min(h * 0.80 / cut.shape[0], w * 0.94 / cut.shape[1])
    cut = state_cut(picture(hero, POSES[hero]), k)
    x, floor = (w - cut.shape[1]) // 2, round(h * 0.93)
    # a soft shadow under its feet
    shadow = np.zeros((h, w), np.float32)
    cv2.ellipse(shadow, (w // 2, floor - 10), (round(cut.shape[1] * 0.36), 26), 0, 0, 360, 1, -1)
    shadow = cv2.GaussianBlur(shadow, (0, 0), 12)[..., None] * 0.42
    img = img * (1 - shadow)
    # a rim of light sets it off its card
    glow = np.zeros((h, w), np.float32)
    over_a = np.dstack([np.full(cut.shape[:2] + (3,), 255, np.uint8), cut[..., 3]])
    layer = np.zeros((h, w, 3), np.float32)
    over(layer, over_a, x, floor - cut.shape[0])
    glow = cv2.GaussianBlur(cv2.dilate(layer[..., 0], np.ones((9, 9))), (0, 0), 9)[..., None] / 255 * 0.75
    img = img * (1 - glow) + 255 * glow
    over(img, cut, x, floor - cut.shape[0])
    return np.clip(img, 0, 255).astype(np.uint8)


def write(hero: int, img: np.ndarray) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(OUT / f"{hero}.webp"), img, [cv2.IMWRITE_WEBP_QUALITY, 84])


def refs() -> None:
    CARDS.mkdir(parents=True, exist_ok=True)
    cw, ch = 640, 768
    for n, heroes in enumerate(SHEETS, 1):
        sheet = np.full((ROWS * ch, COLS * cw, 3), 236, np.float32)
        for k, hero in enumerate(heroes):
            cut = state_cut(picture(hero, POSES[hero]), 1.0)
            cut = state_cut(picture(hero, POSES[hero]), min(cw * 0.92 / cut.shape[1], ch * 0.84 / cut.shape[0]))
            cx, cy = (k % COLS) * cw + cw // 2, (k // COLS) * ch + round(ch * 0.94)
            over(sheet, cut, cx - cut.shape[1] // 2, cy - cut.shape[0])
        cv2.imwrite(str(CARDS / f"ref-{n}.webp"), sheet.astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 92])
        print(f"wrote cards/ref-{n}.webp: heroes {list(heroes)}")


def bands(line: np.ndarray, count: int) -> list[tuple[int, int]]:
    """Where the `count` cards lie along one side of a sheet: the stretches of
    `line` (True on the gaps between them) that hold no gap, else even parts."""
    runs, start = [], None
    for i, gap in enumerate([*line, True]):
        if not gap and start is None:
            start = i
        elif gap and start is not None:
            runs.append((start, i))
            start = None
    runs = [r for r in runs if r[1] - r[0] > len(line) / count * 0.6]
    if len(runs) == count:
        return runs
    return [(round(len(line) * i / count), round(len(line) * (i + 1) / count)) for i in range(count)]


def gemini() -> None:
    done = []
    for n, heroes in enumerate(SHEETS, 1):
        found = [p for ext in ("png", "webp", "jpg", "jpeg") if (p := CARDS / f"gemini-{n}.{ext}").exists()]
        if not found:
            print(f"no cards/gemini-{n}.*: heroes {list(heroes)} keep their cards")
            continue
        img = cv2.imread(str(found[0]), cv2.IMREAD_COLOR)
        # the prompt asks for white gaps between the cards
        white = (img.min(2) >= 243).astype(np.float32)
        cols, rows = bands(white.mean(0) > 0.97, COLS), bands(white.mean(1) > 0.97, ROWS)
        for k, hero in enumerate(heroes):
            (x0, x1), (y0, y1) = cols[k % COLS], rows[k // COLS]
            # past the soft edge, then the middle of it at the card's shape
            pad = round((x1 - x0) * 0.012)
            x0, x1, y0, y1 = x0 + pad, x1 - pad, y0 + pad, y1 - pad
            w, h = x1 - x0, y1 - y0
            tw, th = min(w, h * SIZE[0] / SIZE[1]), min(h, w * SIZE[1] / SIZE[0])
            x0, y0 = round(x0 + (w - tw) / 2), round(y0 + (h - th) / 2)
            card = img[y0:y0 + round(th), x0:x0 + round(tw)]
            write(hero, cv2.resize(card, SIZE, interpolation=cv2.INTER_AREA if tw > SIZE[0] else cv2.INTER_CUBIC))
            done.append(hero)
    print(f"cut {len(done)} cards out of Gemini's sheets: {done}")


def main() -> None:
    colors = hero_colors()
    match sys.argv[1:]:
        case ["refs"]:
            refs()
        case ["gemini"]:
            gemini()
        case ["own", *some]:
            for hero in [int(n) for n in some] or range(len(colors)):
                write(hero, own(hero, colors[hero]))
            print(f"wrote {OUT.relative_to(ROOT)}")
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
