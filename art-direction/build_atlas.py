#!/usr/bin/env python3
"""Cut the generated sprite sheets in art-direction/ref/ into one game atlas.

    cvpy art-direction/build_atlas.py            # writes web/assets/atlas.{png,json}

Every sheet is an AI image of pixel art on grey paper: the paper and its
soft halo are removed, each grid cell becomes one sprite, and the sprite is
resampled to its real art-pixel grid (one atlas pixel per art pixel). The
manifest gives every sprite its atlas rect, a ground anchor and a draw
scale (game pixels per art pixel; a tile is 48 game pixels).

Heroes without their own sheets yet are recoloured copies of the frog, and
the frost and workshop themes are recoloured from the meadow tiles. Drop a
sheet with the same layout into ref/ (hero_<id>_walk.png, hero_<id>_turn.png,
hero_<id>_actions.png, tiles_<theme>.png) and it is used instead.
"""

import json
import sys
from pathlib import Path

import cv2
import numpy as np

ROOT = Path(__file__).resolve().parent
REF = ROOT / 'ref'
OUT = ROOT.parent / 'web' / 'assets'
DEBUG = ROOT / 'build'

HEROES = ['frog', 'fox', 'penguin', 'robot', 'cat', 'mole', 'bunny', 'capy']
# Stand-in colours (skin, outfit) for heroes that only exist as a recoloured frog.
HERO_TINTS = {
    'fox': ('#f08a3a', '#d8342c'),
    'penguin': ('#5d6f96', '#2fb9b0'),
    'robot': ('#c3cad6', '#5b86c4'),
    'cat': ('#b79ae8', '#eef0f6'),
    'mole': ('#9a6a4a', '#9b5de5'),
    'bunny': ('#f4eef2', '#7fe0b4'),
    'capy': ('#c99a62', '#ff8c2a'),
}
THEMES = ['meadow', 'frost', 'workshop']
DIRS = ['down', 'up', 'left', 'right']

# Draw scales, game px per art px.
HERO_SCALE = 1.3
OBJECT_SCALE = 1.25
CRATE_SCALE = 1.08
BOMB_SCALE = 1.08
FX_SCALE = 1.45
ITEM_SCALE = 1.4
TILE = 48
# The atlas stores every sprite SMOOTH times larger with its pixel stairs
# rounded off (see smooth_up); the game draws it with filtering on.
SMOOTH = 4
SMOOTH_SIGMA = 0.5
# Art-pixel size of the sheets in ref/, measured by eye on zoomed crops
# (auto-detection mixes up multiples of the pitch on stair-stepped outlines).
# Sheets not listed here are measured automatically.
PITCH = {'frog_walk': 10.24, 'frog_turn': 10.24, 'frog_actions': 10.24,
         'items': 18.25, 'bomb_fx': 7.10, 'tiles_meadow': 8.53}


# ---------------------------------------------------------------- paper removal

def border_flood(cond):
    n, lbl = cv2.connectedComponents(cond.astype(np.uint8), connectivity=4)
    edge = np.concatenate([lbl[0], lbl[-1], lbl[:, 0], lbl[:, -1]])
    return np.isin(lbl, np.unique(edge[edge > 0]))


def foreground(img):
    """Everything that is not paper or the soft shadow around the sprites."""
    lab = cv2.cvtColor(img, cv2.COLOR_BGR2LAB).astype(np.float32)
    L, A, B = lab[..., 0], lab[..., 1] - 128, lab[..., 2] - 128
    rough = (np.abs(A) <= 7) & (B >= -6) & (B <= 14) & (L >= 70) & (L <= 205)
    k = cv2.erode(border_flood(rough).astype(np.uint8), np.ones((9, 9), np.uint8)).astype(np.float32)
    den = cv2.GaussianBlur(k, (0, 0), 35) + 1e-4
    model = [cv2.GaussianBlur(lab[..., c] * k, (0, 0), 35) / den for c in range(3)]
    dL = L - model[0]
    dC = np.hypot(A - (model[1] - 128), B - (model[2] - 128))
    fg = ~border_flood((dC <= 9) & (dL <= 16) & (L >= 72))
    # specks and the white sparkle watermark
    n, lbl, stats, _ = cv2.connectedComponentsWithStats(fg.astype(np.uint8), connectivity=8)
    for i in range(1, n):
        a = stats[i, cv2.CC_STAT_AREA]
        comp = lbl == i
        if a < 40:
            fg[comp] = False
        elif a < 20000 and L[comp].mean() > 225 and np.hypot(A[comp], B[comp]).mean() < 8:
            fg[comp] = False
    return fg


# ---------------------------------------------------------------- pixel grid

def comb(profile, p, ph):
    idx = np.round(ph + np.arange(0, (len(profile) - ph) / p) * p).astype(int)
    idx = idx[idx < len(profile)]
    return profile[idx].mean() if len(idx) else 0.0


def sheet_pitch(img, fg):
    """Art-pixel size in image pixels: the smallest period whose comb lines up
    with the colour edges about as well as the best one (multiples of the
    true pitch line up equally well, fractions do not)."""
    g = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY).astype(np.float32)
    dx = (np.abs(np.diff(g, axis=1)) * fg[:, 1:]).sum(0)
    dy = (np.abs(np.diff(g, axis=0)) * fg[1:, :]).sum(1)
    dx, dy = dx / dx.mean(), dy / dy.mean()

    def score(p):
        return max(comb(dx, p, ph) for ph in np.arange(0, p, 0.5)) + max(comb(dy, p, ph) for ph in np.arange(0, p, 0.5))

    coarse = [(score(p), p) for p in np.arange(5.0, 24.0, 0.25)]
    top = max(s for s, _ in coarse)
    p0 = min(p for s, p in coarse if s >= 0.85 * top)
    best = max((score(p), p) for p in np.arange(p0 - 0.3, p0 + 0.3, 0.01))
    return float(best[1])


def resample(img, fg, rect, p):
    """One colour per art pixel inside rect: the median of each block's centre."""
    x0, y0, x1, y1 = rect
    g = cv2.cvtColor(img[y0:y1, x0:x1], cv2.COLOR_BGR2GRAY).astype(np.float32)
    m = fg[y0:y1, x0:x1]
    dx = (np.abs(np.diff(g, axis=1)) * m[:, 1:]).sum(0)
    dy = (np.abs(np.diff(g, axis=0)) * m[1:, :]).sum(1)
    ox = max(np.arange(0, p, 0.25), key=lambda ph: comb(dx, p, ph)) + 0.5
    oy = max(np.arange(0, p, 0.25), key=lambda ph: comb(dy, p, ph)) + 0.5
    ox -= p * np.ceil(ox / p)
    oy -= p * np.ceil(oy / p)
    cols = int(np.ceil((x1 - x0 - ox) / p))
    rows = int(np.ceil((y1 - y0 - oy) / p))
    out = np.zeros((rows, cols, 4), np.uint8)
    r = max(1, int(p * 0.22))
    H, W = fg.shape
    for j in range(rows):
        cy = int(y0 + oy + (j + 0.5) * p)
        if cy - r < 0 or cy + r >= H:
            continue
        for i in range(cols):
            cx = int(x0 + ox + (i + 0.5) * p)
            if cx - r < 0 or cx + r >= W:
                continue
            fm = fg[cy - r:cy + r + 1, cx - r:cx + r + 1].reshape(-1)
            if fm.mean() >= 0.5:
                blk = img[cy - r:cy + r + 1, cx - r:cx + r + 1].reshape(-1, 3)
                out[j, i, :3] = np.median(blk[fm], axis=0)
                out[j, i, 3] = 255
    return out


# ---------------------------------------------------------------- cells

def split_gaps(values, k):
    order = np.argsort(values)
    v = np.asarray(values)[order]
    if len(v) < k:
        raise ValueError(f'found {len(v)} sprites where {k} were expected')
    cuts = sorted(np.argsort(np.diff(v))[::-1][:k - 1] + 1)
    groups = np.split(order, cuts)
    return groups


def find_cells(fg, rows, cols):
    """Grid cells as (row, col, rect, mask) from the connected parts of fg."""
    n, lbl, stats, cent = cv2.connectedComponentsWithStats(fg.astype(np.uint8), connectivity=8)
    areas = stats[1:, cv2.CC_STAT_AREA]
    top = np.sort(areas)[::-1][:rows * cols]
    big = [i + 1 for i in range(n - 1) if areas[i] >= 0.12 * np.median(top)]
    cells = {}
    for r, grp in enumerate(split_gaps([cent[i][1] for i in big], rows)):
        row = [big[g] for g in grp]
        for c, cg in enumerate(split_gaps([cent[i][0] for i in row], cols)):
            cells[(r, c)] = [row[g] for g in cg]
    # loose parts (sparks, debris, confetti) join the nearest cell
    owner = {i: rc for rc, ids in cells.items() for i in ids}
    boxes = {rc: [stats[i] for i in ids] for rc, ids in cells.items()}
    reach = 0.06 * max(fg.shape)
    for i in range(1, n):
        if i in owner or stats[i, cv2.CC_STAT_AREA] < 40:
            continue
        cx, cy = cent[i]
        best, bd = None, reach
        for rc, bs in boxes.items():
            for s in bs:
                ddx = max(s[0] - cx, 0, cx - (s[0] + s[2]))
                ddy = max(s[1] - cy, 0, cy - (s[1] + s[3]))
                d = np.hypot(ddx, ddy)
                if d < bd:
                    best, bd = rc, d
        if best is not None:
            cells[best].append(i)
    out = []
    for (r, c), ids in sorted(cells.items()):
        m = np.isin(lbl, ids)
        ys, xs = np.nonzero(m)
        out.append((r, c, (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1), m))
    return out


def longest_run(flags):
    best, start, run = (0, 0), None, 0
    for i, f in enumerate(list(flags) + [False]):
        if f and start is None:
            start = i
        elif not f and start is not None:
            if i - start > best[1] - best[0]:
                best = (start, i)
            start = None
    return best


def tile_rect(mask, rect):
    """The square inside a floor tile cell, without its ragged halo."""
    x0, y0, x1, y1 = rect
    m = mask[y0:y1, x0:x1]
    r0, r1 = longest_run(m.mean(1) > 0.6)
    c0, c1 = longest_run(m.mean(0) > 0.6)
    return x0 + c0 + 3, y0 + r0 + 3, x0 + c1 - 3, y0 + r1 - 3


# ---------------------------------------------------------------- clean-up

def trim(a):
    ys, xs = np.nonzero(a[..., 3])
    if len(xs) == 0:
        return a[:1, :1]
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def peel_halo(a, passes=2):
    """Drop grey, not-dark edge pixels left from the paper's shadow."""
    for _ in range(passes):
        alpha = a[..., 3] > 0
        lab = cv2.cvtColor(a[..., :3], cv2.COLOR_BGR2LAB).astype(np.int16)
        chroma = np.hypot(lab[..., 1] - 128, lab[..., 2] - 128)
        greyish = (chroma < 10) & (lab[..., 0] > 70) & (lab[..., 0] < 175)
        pad = np.pad(alpha, 1)
        edge = alpha & ~(pad[:-2, 1:-1] & pad[2:, 1:-1] & pad[1:-1, :-2] & pad[1:-1, 2:])
        drop = edge & greyish
        if not drop.any():
            break
        a[drop] = 0
    return a


def drop_lonely(a, keep_small=False):
    alpha = (a[..., 3] > 0).astype(np.uint8)
    n, lbl, stats, _ = cv2.connectedComponentsWithStats(alpha, connectivity=8)
    if n <= 2:
        return a
    biggest = 1 + int(np.argmax(stats[1:, cv2.CC_STAT_AREA]))
    for i in range(1, n):
        if i != biggest and (stats[i, cv2.CC_STAT_AREA] <= (0 if keep_small else 3)):
            a[lbl == i] = 0
    return a


def quantize(sprites, k):
    """Share one palette of k colours across a sheet's sprites."""
    px = np.concatenate([s[s[..., 3] > 0][:, :3] for s in sprites.values()])
    lab = cv2.cvtColor(px.reshape(-1, 1, 3), cv2.COLOR_BGR2LAB).reshape(-1, 3).astype(np.float32)
    k = min(k, len(np.unique(px, axis=0)))
    crit = (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 40, 0.5)
    _, _, centers = cv2.kmeans(lab, k, None, crit, 3, cv2.KMEANS_PP_CENTERS)
    pal = cv2.cvtColor(centers.astype(np.uint8).reshape(-1, 1, 3), cv2.COLOR_LAB2BGR).reshape(-1, 3)
    for name, s in sprites.items():
        m = s[..., 3] > 0
        q = cv2.cvtColor(s[..., :3], cv2.COLOR_BGR2LAB).reshape(-1, 3).astype(np.float32)
        d = ((q[:, None, :] - centers[None]) ** 2).sum(-1)
        s2 = s.copy()
        s2[..., :3] = pal[d.argmin(1)].reshape(s.shape[:2] + (3,))
        s2[~m] = 0
        sprites[name] = s2
    return sprites


# ---------------------------------------------------------------- sheets

def cut_sheet(path, rows, cols, names, kind='sprite', palette=40):
    img = cv2.imread(str(path))
    fg = foreground(img)
    p = PITCH.get(path.stem) or sheet_pitch(img, fg)
    out = {}
    for r, c, rect, mask in find_cells(fg, rows, cols):
        name = names[r][c]
        if name is None:
            continue
        if kind == 'tile' and name.split('_', 1)[1].startswith(('grass', 'path', 'stones')):
            rr = tile_rect(mask, rect)
            a = resample(img, np.ones_like(fg), rr, p)
            a[..., 3] = 255
            out[name] = a
            continue
        a = resample(img, mask, rect, p)
        a = peel_halo(a)
        a = drop_lonely(a, keep_small=name.startswith('fx_'))
        out[name] = trim(a)
    print(f'  {path.name}: pitch {p:.2f}, {len(out)} sprites')
    return quantize(out, palette)


def grid(prefix, rows):
    return [[f'{prefix}{n}' if n else None for n in row] for row in rows]


# ---------------------------------------------------------------- recolouring

def hex_lab(h):
    bgr = np.uint8([[[int(h[5:7], 16), int(h[3:5], 16), int(h[1:3], 16)]]])
    return cv2.cvtColor(bgr, cv2.COLOR_BGR2LAB)[0, 0].astype(np.float32)


def recolour(a, classes):
    """classes: list of (mask_fn(h, s, v, lab) -> bool array, target lab, keep_shading)."""
    out = a.copy()
    m = a[..., 3] > 0
    hsv = cv2.cvtColor(a[..., :3], cv2.COLOR_BGR2HSV).astype(np.float32)
    lab = cv2.cvtColor(a[..., :3], cv2.COLOR_BGR2LAB).astype(np.float32)
    newlab = lab.copy()
    for pick, target, ref_l in classes:
        sel = m & pick(hsv[..., 0], hsv[..., 1], hsv[..., 2], lab)
        if not sel.any():
            continue
        dl = lab[..., 0][sel] - ref_l
        newlab[..., 0][sel] = np.clip(target[0] + dl * 0.95, 0, 255)
        newlab[..., 1][sel] = np.clip(target[1] + (lab[..., 1][sel] - 128) * 0.15, 0, 255)
        newlab[..., 2][sel] = np.clip(target[2] + (lab[..., 2][sel] - 128) * 0.15, 0, 255)
    out[..., :3] = cv2.cvtColor(newlab.astype(np.uint8), cv2.COLOR_LAB2BGR)
    out[~m] = 0
    return out


def is_green(h, s, v, lab):
    return (h >= 33) & (h <= 90) & (s >= 50)


def is_yellow(h, s, v, lab):
    return (h >= 8) & (h < 33) & (s >= 90) & (v >= 90)


def is_grey(h, s, v, lab):
    return (s < 40) & (v > 70) & (v < 235)


def is_wood(h, s, v, lab):
    return (h >= 5) & (h < 25) & (s >= 70) & (v < 230)


def tint_hero(frames, skin, coat):
    skin_lab, coat_lab = hex_lab(skin), hex_lab(coat)
    # the frog's main skin and coat lightness, so shading keeps its spread
    allpx = np.concatenate([f[f[..., 3] > 0][:, :3] for f in frames.values()]).reshape(-1, 1, 3)
    hsv = cv2.cvtColor(allpx, cv2.COLOR_BGR2HSV).reshape(-1, 3).astype(np.float32)
    lab = cv2.cvtColor(allpx, cv2.COLOR_BGR2LAB).reshape(-1, 3).astype(np.float32)
    g = is_green(hsv[:, 0], hsv[:, 1], hsv[:, 2], None)
    y = is_yellow(hsv[:, 0], hsv[:, 1], hsv[:, 2], None)
    gl, yl = np.median(lab[g, 0]), np.median(lab[y, 0])
    return {k: recolour(f, [(is_green, skin_lab, gl), (is_yellow, coat_lab, yl)]) for k, f in frames.items()}


def floorboards(size, seed):
    rng = np.random.default_rng(seed)
    base = np.array([82, 138, 196], np.float32)  # BGR warm wood
    a = np.zeros((size, size, 4), np.uint8)
    a[..., 3] = 255
    edges = np.linspace(0, size, 5).round().astype(int)  # four planks covering the whole tile
    for j in range(4):
        tone = base * rng.uniform(0.9, 1.08)
        y0, y1 = edges[j], edges[j + 1]
        a[y0:y1, :, :3] = np.clip(tone, 0, 255)
        for _ in range(3):  # grain streaks
            gy = rng.integers(y0 + 2, y1 - 1)
            gx = rng.integers(0, size - 10)
            a[gy, gx:gx + rng.integers(6, 16), :3] = np.clip(tone * 0.82, 0, 255)
        a[y1 - 1, :, :3] = np.clip(tone * 0.72, 0, 255)  # seam
        a[y0, :, :3] = np.clip(tone * 1.07, 0, 255)
        cut = rng.integers(8, size - 8)
        a[y0:y1, cut, :3] = np.clip(tone * 0.72, 0, 255)
        a[y0 + 2, (cut + 3) % size, :3] = np.clip(tone * 0.6, 0, 255)
    return a


def derive_theme(meadow, theme):
    """Stand-in tiles for a theme from the meadow set."""
    out = {}
    for name, a in meadow.items():
        short = name.split('_', 1)[1]
        if theme == 'frost':
            snow, ice, frost_pine = hex_lab('#e9f3fb'), hex_lab('#9fd4f2'), hex_lab('#5fa8b8')
            if short.startswith(('grass', 'path', 'stones')):
                gl = 150.0
                b = recolour(a, [(is_green, snow, gl), (is_wood, hex_lab('#cfe2f0'), 140.0), (is_grey, hex_lab('#b9d3e6'), 160.0)])
            elif short.startswith('pillar'):
                b = recolour(a, [(is_grey, ice, 160.0), (is_green, hex_lab('#f4fbff'), 150.0)])
            elif short.startswith(('bush', 'tallgrass')):
                b = recolour(a, [(is_green, frost_pine, 140.0)])
            else:
                b = recolour(a, [(is_green, snow, 150.0)])
        else:
            steel, rust, plush = hex_lab('#8f9bb0'), hex_lab('#c8743a'), hex_lab('#f2a0c8')
            if short.startswith('grass'):
                b = floorboards(a.shape[0], sum(map(ord, short)))
            elif short.startswith(('path', 'stones')):
                b = recolour(a, [(is_green, hex_lab('#c48a52'), 150.0), (is_grey, hex_lab('#8f9bb0'), 160.0)])
            elif short.startswith('pillar'):
                b = recolour(a, [(is_grey, steel, 160.0), (is_green, rust, 150.0)])
            elif short.startswith(('bush', 'tallgrass')):
                b = recolour(a, [(is_green, plush, 140.0)])
            elif short.startswith(('crate', 'break', 'hay')):
                b = recolour(a, [(is_wood, hex_lab('#4f8fd6'), 120.0)])  # painted toy crate
            else:
                b = a.copy()
        out[f'{theme}_{short}'] = b
    return out


# ---------------------------------------------------------------- hero frames

def anchor_feet(a):
    """Ground point of a hero frame: under the head's centre, at the feet."""
    alpha = a[..., 3] > 0
    ys, xs = np.nonzero(alpha)
    top, bottom = ys.min(), ys.max()
    head = alpha[top:top + max(3, int((bottom - top) * 0.45))]
    hy, hx = np.nonzero(head)
    return float(hx.mean()), float(bottom) + 0.5


def hero_frames(hero):
    """All frames of one hero (native art pixels), named like walk_down_0."""
    names_walk = [[f'walk_{d}_{f}' for f in range(4)] for d in DIRS]
    names_turn = [[f'stand_{d}' for d in DIRS]]
    names_act = [['idle_0', 'idle_1', 'cheer_0', 'cheer_1'],
                 ['place_0', 'place_1', 'trap_0', 'trap_1'],
                 ['dizzy_0', 'dizzy_1', 'flat', 'ghost']]
    src = {}
    for kind, (rows, cols, names) in {'walk': (4, 4, names_walk), 'turn': (1, 4, names_turn), 'actions': (3, 4, names_act)}.items():
        path = REF / f'hero_{hero}_{kind}.png'
        if hero == 'frog' and not path.exists():
            path = REF / f'frog_{kind}.png'
        if not path.exists():
            return None
        src.update(cut_sheet(path, rows, cols, names, palette=36))
    return src


# ---------------------------------------------------------------- atlas

def smooth_up(a, n, sigma, tile=False):
    """Upscale pixel art n times with round contours instead of stairs.

    Every colour region is scaled up with a gaussian of `sigma` art pixels
    and each output pixel takes the colour whose blurred region is
    strongest there. Colours stay the sprite's own (flat), thin dark
    outlines are favoured slightly so they survive, and the edges come out
    smooth once the browser filters the sprite down to screen size.
    Non-tile sprites gain a transparent border of 2 art pixels.
    """
    pad = 2
    a = np.pad(a, ((pad, pad), (pad, pad), (0, 0)), mode='edge' if tile else 'constant')
    h, w = a.shape[:2]
    key = a[..., 0].astype(np.int64) | (a[..., 1].astype(np.int64) << 8) | (a[..., 2].astype(np.int64) << 16)
    key[a[..., 3] == 0] = -1
    cols, lbl = np.unique(key, return_inverse=True)
    lbl = lbl.reshape(h, w)
    best = np.full((h * n, w * n), -1.0, np.float32)
    arg = np.zeros((h * n, w * n), np.int32)
    for k, c in enumerate(cols):
        up = cv2.resize((lbl == k).astype(np.float32), (w * n, h * n), interpolation=cv2.INTER_NEAREST)
        up = cv2.GaussianBlur(up, (0, 0), sigma * n)
        if c < 0:
            up *= 0.97
        elif 0.3 * ((c >> 16) & 255) + 0.59 * ((c >> 8) & 255) + 0.11 * (c & 255) < 60:
            up *= 1.08
        better = up > best
        best[better] = up[better]
        arg[better] = k
    out = np.zeros((h * n, w * n, 4), np.uint8)
    for k, c in enumerate(cols):
        if c >= 0:
            out[arg == k] = (c & 255, (c >> 8) & 255, (c >> 16) & 255, 255)
    if tile:
        out = out[pad * n:-pad * n, pad * n:-pad * n]
    return out


def pack(sprites, extrude=(), width=4096, gap=2):
    """Shelf-pack sprites. Names in `extrude` get their edge pixels repeated
    `gap` pixels outwards, so filtering at their borders never reads a
    neighbour (floor tiles stay seamless)."""
    order = sorted(sprites, key=lambda k: -sprites[k].shape[0])
    x = y = shelf = 0
    pos = {}
    for k in order:
        h, w = sprites[k].shape[:2]
        w2, h2 = w + 2 * gap, h + 2 * gap
        if x + w2 > width:
            x, y, shelf = 0, y + shelf, 0
        pos[k] = (x + gap, y + gap)
        x += w2
        shelf = max(shelf, h2)
    height = y + shelf
    sheet = np.zeros((height, width, 4), np.uint8)
    for k, (x, y) in pos.items():
        img = sprites[k]
        h, w = img.shape[:2]
        if k in extrude:
            sheet[y - gap:y + h + gap, x - gap:x + w + gap] = np.pad(img, ((gap, gap), (gap, gap), (0, 0)), mode='edge')
        else:
            sheet[y:y + h, x:x + w] = img
    return sheet, pos


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    DEBUG.mkdir(exist_ok=True)
    sprites, meta = {}, {}

    def add(name, a, scale, anchor, tile=False):
        sprites[name] = a
        meta[name] = {'s': scale, 'a': anchor, 'tile': tile}

    print('heroes')
    frog = hero_frames('frog')
    if frog is None:
        sys.exit('ref/frog_walk.png, frog_turn.png and frog_actions.png are needed')
    for hero in HEROES:
        frames = hero_frames(hero) if hero != 'frog' else frog
        if frames is None:
            frames = tint_hero(frog, *HERO_TINTS[hero])
            print(f'  {hero}: recoloured frog (no ref/hero_{hero}_*.png yet)')
        for k, a in frames.items():
            add(f'{hero}_{k}', a, [HERO_SCALE, HERO_SCALE], list(anchor_feet(a)))

    print('items, bombs, flames')
    items = cut_sheet(REF / 'items.png', 3, 4, [[f'item_{r * 4 + c}' for c in range(4)] for r in range(3)], palette=40)
    for k, a in items.items():
        add(k, a, [ITEM_SCALE, ITEM_SCALE], [a.shape[1] / 2, a.shape[0] / 2])
    fx_names = [[f'bomb_{f}' for f in range(4)]] + [[f'fx_{part}_{f}' for f in range(4)] for part in ('center', 'h', 'v', 'end')]
    fx = cut_sheet(REF / 'bomb_fx.png', 5, 4, fx_names, palette=40)
    for k, a in fx.items():
        if k.startswith('bomb'):
            add(k, a, [BOMB_SCALE, BOMB_SCALE], [a.shape[1] / 2 - 2, a.shape[0] - 1.0])
        else:
            add(k, a, [FX_SCALE, FX_SCALE], [a.shape[1] / 2, a.shape[0] / 2])

    print('tiles')
    tile_names = [['grass_0', 'grass_1', 'grass_2', 'path'],
                  ['pillar_0', 'pillar_1', 'crate', 'hay'],
                  ['break_0', 'break_1', 'break_2', 'break_3'],
                  ['tallgrass', 'stones', 'bush', None]]
    meadow = cut_sheet(REF / 'tiles_meadow.png', 4, 4, grid('meadow_', tile_names), kind='tile', palette=40)
    for theme in THEMES:
        path = REF / f'tiles_{theme}.png'
        if theme == 'meadow':
            tiles = meadow
        elif path.exists():
            tiles = cut_sheet(path, 4, 4, grid(f'{theme}_', tile_names), kind='tile', palette=40)
        else:
            tiles = derive_theme(meadow, theme)
            print(f'  {theme}: recoloured meadow (no ref/tiles_{theme}.png yet)')
        for k, a in tiles.items():
            h, w = a.shape[:2]
            short = k.split('_', 1)[1]
            if short.startswith(('grass', 'path', 'stones')):
                add(k, a, [TILE / w, TILE / h], [0, 0], tile=True)
            else:
                k_ = CRATE_SCALE if short.startswith(('crate', 'hay', 'break')) else OBJECT_SCALE
                add(k, a, [k_, k_], [w / 2, h - 0.5])

    if SMOOTH > 1:
        print(f'smoothing x{SMOOTH}')
        for k in sprites:
            m = meta[k]
            sprites[k] = smooth_up(sprites[k], SMOOTH, SMOOTH_SIGMA, tile=m['tile'])
            pad = 0 if m['tile'] else 2
            m['a'] = [(v + pad) * SMOOTH for v in m['a']]
            m['s'] = [v / SMOOTH for v in m['s']]
    sheet, pos = pack(sprites, extrude={k for k in sprites if meta[k]['tile']})
    cv2.imwrite(str(OUT / 'atlas.png'), sheet, [cv2.IMWRITE_PNG_COMPRESSION, 9])
    manifest = {'tile': TILE, 'smooth': SMOOTH > 1, 'sprites': {}}
    for k in sorted(sprites):
        h, w = sprites[k].shape[:2]
        x, y = pos[k]
        manifest['sprites'][k] = {'r': [int(x), int(y), int(w), int(h)],
                                  'a': [round(float(v), 2) for v in meta[k]['a']],
                                  's': [round(float(v), 4) for v in meta[k]['s']]}
    (OUT / 'atlas.json').write_text(json.dumps(manifest, separators=(',', ':')))
    preview = cv2.resize(sheet, None, fx=0.5, fy=0.5, interpolation=cv2.INTER_AREA)
    bg = np.full(preview.shape[:2] + (3,), (90, 90, 90), np.uint8)
    al = preview[..., 3:4] / 255.0
    cv2.imwrite(str(DEBUG / 'atlas_preview.png'), (preview[..., :3] * al + bg * (1 - al)).astype(np.uint8))
    print(f'atlas {sheet.shape[1]}x{sheet.shape[0]}, {len(sprites)} sprites -> {OUT / "atlas.png"}')


if __name__ == '__main__':
    main()
