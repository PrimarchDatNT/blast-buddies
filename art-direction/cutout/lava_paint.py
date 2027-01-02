"""The volcano map's blocks (Hang Núi Lửa), painted in code with gradients like
frost_paint.py's and put together the same way: square boxes with an ink outline,
light from the top left. Rock is black obsidian with a purple sheen, cut into slabs
(a Voronoi diagram) that round off into their seams. Walls: slabs with pink-orange
lava glowing in the seams (wide in places, a hairline in others), slabs round a
bubbling lava pool with lava running down the front, and slabs with a cluster of
amethyst crystals. Crates: a wooden crate heaped with ore, with copper corners, and
a riveted copper box with a flame stamped in its lid. On the floor three grey stones
replace the klein sheet's two dark pebbles, which looked like a pair of eyes; the
other floor things are the klein sheet's.

    cvpy art-direction/cutout/lava_paint.py         # art-direction/lava/faces-lava.webp
    cvpy art-direction/cutout/gemini_atlas.py lava  # web/assets/lava.webp
"""
import math

import cv2
import numpy as np
from faces import SIDE, W, compose, front_height
from frost_paint import INK, WHITE, img_of, lay, linear, mix, radial, ramp, scale, shape
from gemini_atlas import cut, fit
from PIL import Image, ImageDraw, ImageFilter
from restyle_klein import ART


def ring(size, what, xy, width, blur=0.0, **kw):
    """The outline of a shape, as a mask."""
    m = Image.new("L", size, 0)
    getattr(ImageDraw.Draw(m), what)(xy, fill=None, outline=255, width=width, **kw)
    return m.filter(ImageFilter.GaussianBlur(blur)) if blur else m


# ---------------------------------------------------------------- rock

def noise(w, h, seed, cells=4):
    """Smooth random values 0..1 over the face."""
    rng = np.random.default_rng(seed)
    return np.clip(cv2.resize(rng.random((cells + 1, cells + 1)).astype(np.float32), (w, h), interpolation=cv2.INTER_CUBIC), 0, 1)


def slabs(w, h, nx, ny, seed, jitter=0.85):
    """Each pixel's slab, its distance to the seam round it, and how it faces the
    light (1 at its top left, -1 at its bottom right)."""
    rng = np.random.default_rng(seed)
    pts = np.array([((i + 0.5 + rng.uniform(-jitter, jitter) / 2) * w / nx, (j + 0.5 + rng.uniform(-jitter, jitter) / 2) * h / ny)
                    for j in range(-1, ny + 1) for i in range(-1, nx + 1)], np.float32)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    d = np.hypot(x[..., None] - pts[:, 0], y[..., None] - pts[:, 1])
    order = np.argsort(d, axis=-1)[..., :2]
    p1, p2 = pts[order[..., 0]], pts[order[..., 1]]
    # distance to the bisector of the two nearest seeds: the seam
    gap = np.maximum(np.hypot(*(p2 - p1).transpose(2, 0, 1)), 1)
    seam = ((x - p2[..., 0]) ** 2 + (y - p2[..., 1]) ** 2 - (x - p1[..., 0]) ** 2 - (y - p1[..., 1]) ** 2) / (2 * gap)
    size = min(w / nx, h / ny)
    lit = np.clip(-((x - p1[..., 0]) + (y - p1[..., 1])) / size, -1, 1)
    tone = rng.uniform(0.88, 1.1, len(pts)).astype(np.float32)[order[..., 0]]
    return seam, lit, tone


def rock(w, h, pal, nx, ny, seed, lava=None, angle=45.0):
    """Slabs of rock lit from the top left; `lava` (light, mid, dark) glows in the
    seams, else they are dark cracks."""
    light, mid, dark = pal
    seam, lit, tone = slabs(w, h, nx, ny, seed)
    base = linear(w, h, [(0, light), (0.5, mid), (1, dark)], angle)
    k = (tone * (1 + 0.28 * lit))[..., None]
    px = base * k
    # each slab rounds off into its seam
    px *= (1 - 0.45 * np.clip(1 - seam / 16, 0, 1))[..., None]
    if lava is None:
        a = np.clip(1 - (seam - 3) / 3, 0, 1)[..., None]
        px = px * (1 - a) + np.array(scale(dark, 0.45), np.float32) * a
        return img_of(px)
    hot, warm, deep = lava
    # wide in some places, a hairline in others
    seam = seam / (0.2 + 1.6 * noise(w, h, seed + 100))
    # glow spilled on the rock, then the lava in the seam
    px += np.array([110, 40, 0], np.float32) * np.exp(-seam / 22)[..., None]
    col = ramp(seam, [(0, mix(hot, WHITE, 0.6)), (3, hot), (7, warm), (11, deep)])
    a = np.clip(1 - (seam - 9) / 4, 0, 1)[..., None]
    return img_of(px * (1 - a) + col * a)


def pool(img, lava, cx, cy, r, crust):
    """A round pool of lava in a rim of crust, glowing on the rock round it."""
    hot, warm, deep = lava
    w, h = img.size
    img = lay(img, warm, shape(img.size, "ellipse", [cx - r * 1.5, cy - r * 1.5, cx + r * 1.5, cy + r * 1.5], blur=30), 0.55)
    img = lay(img, crust, shape(img.size, "ellipse", [cx - r - 22, cy - r - 22, cx + r + 22, cy + r + 22], blur=2))
    img = lay(img, INK, ring(img.size, "ellipse", [cx - r - 22, cy - r - 22, cx + r + 22, cy + r + 22], 7, blur=0.6))
    # hottest in the middle, darkening into the rim: a hole of lava, not a ball
    body = radial(w, h, cx / w, cy / h, r / max(w, h), [(0, mix(hot, WHITE, 0.5)), (0.35, hot), (0.75, warm), (1, deep)])
    img = lay(img, body, shape(img.size, "ellipse", [cx - r, cy - r, cx + r, cy + r], blur=1.5))
    img = lay(img, deep, ring(img.size, "ellipse", [cx - r, cy - r, cx + r, cy + r], 14, blur=4), 0.8)
    # bubbles: a bright ring with a dark dent under it
    for ox, oy, br in ((-0.36, -0.2, 0.17), (0.3, 0.28, 0.12), (0.4, -0.38, 0.08)):
        bx, by, b = cx + ox * r, cy + oy * r, br * r
        img = lay(img, deep, shape(img.size, "ellipse", [bx - b, by - b * 0.6, bx + b, by + b * 0.8], blur=3), 0.55)
        img = lay(img, mix(hot, WHITE, 0.7), ring(img.size, "ellipse", [bx - b, by - b, bx + b, by + b * 0.7], 6, blur=1), 0.9)
    return img


def drip(img, lava, x, length, wd):
    """Lava running down from the front's top edge."""
    hot, warm, deep = lava
    w, h = img.size
    img = lay(img, warm, shape(img.size, "rounded_rectangle", [x - wd, -20, x + wd, length + wd], radius=wd, blur=16), 0.6)
    body = linear(w, h, [(0, hot), (0.6, warm), (1, deep)], 90)
    img = lay(img, body, shape(img.size, "rounded_rectangle", [x - wd / 2, -20, x + wd / 2, length], radius=wd / 2, blur=1))
    return lay(img, mix(hot, WHITE, 0.6), shape(img.size, "line", [(x - wd * 0.15, 4), (x - wd * 0.15, length - wd)], width=5, blur=1), 0.9)


def crystals(img, pal, cx, cy, shards):
    """A cluster of crystals seen from above, leaning out from (cx, cy): each with a
    lit facet and a shaded one."""
    light, mid, dark = pal
    img = lay(img, mid, shape(img.size, "ellipse", [cx - 120, cy - 110, cx + 120, cy + 110], blur=40), 0.45)
    for ang, length, wd in shards:
        a = math.radians(ang)
        ux, uy, vx, vy = math.cos(a), math.sin(a), -math.sin(a), math.cos(a)
        base = (cx + ux * 14, cy + uy * 14)
        tip = (cx + ux * length, cy + uy * length)
        mid_pt = (cx + ux * length * 0.68, cy + uy * length * 0.68)
        left = (mid_pt[0] + vx * wd, mid_pt[1] + vy * wd)
        right = (mid_pt[0] - vx * wd, mid_pt[1] - vy * wd)
        lit_left = (vx + vy) < 0  # the side towards the top left takes the light
        img = lay(img, (0, 0, 0), shape(img.size, "polygon", [(p[0] + 10, p[1] + 14) for p in (base, left, tip, right)], blur=6), 0.35)
        img = lay(img, linear(*img.size, [(0, light), (1, mid)]), shape(img.size, "polygon", [base, left if lit_left else right, tip]))
        img = lay(img, linear(*img.size, [(0, mid), (1, dark)]), shape(img.size, "polygon", [base, right if lit_left else left, tip]))
        img = lay(img, INK, shape(img.size, "line", [base, left, tip, right, base], width=6, joint="curve", blur=0.5))
        img = lay(img, mix(light, WHITE, 0.7), shape(img.size, "line", [base, tip], width=4, blur=0.6), 0.8)
    return img


# ---------------------------------------------------------------- crates

def planks(w, h, pal, n, vertical, seed, angle=45.0):
    """Wooden planks side by side, each lit across its width, with grain lines."""
    light, mid, dark = pal
    rng = np.random.default_rng(seed)
    img = img_of(linear(w, h, [(0, light), (0.5, mid), (1, dark)], angle))
    span = w if vertical else h
    step = span / n
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    along = (x if vertical else y) % step / step
    k = 1.06 - 0.16 * along  # each plank rounds off away from the light
    tone = np.array([rng.uniform(0.92, 1.06) for _ in range(n + 1)], np.float32)[((x if vertical else y) // step).astype(int)]
    img = img_of(np.asarray(img, np.float32) * (k * tone)[..., None])
    for i in range(n):
        for _ in range(2):
            c = (i + rng.uniform(0.25, 0.75)) * step
            pts = [(c + 6 * math.sin(t / 40 + i), t) if vertical else (t, c + 6 * math.sin(t / 40 + i)) for t in range(0, max(w, h), 12)]
            img = lay(img, scale(dark, 0.8), shape((w, h), "line", pts, width=4, blur=0.8), 0.45)
    for i in range(1, n):
        c = i * step
        img = lay(img, scale(dark, 0.45), shape((w, h), "line", [(c, 0), (c, h)] if vertical else [(0, c), (w, c)], width=8, blur=0.6))
    return img


def rivet(img, x, y, r, metal):
    light, mid, dark = metal
    img = lay(img, (0, 0, 0), shape(img.size, "ellipse", [x - r + 3, y - r + 4, x + r + 3, y + r + 4], blur=2), 0.4)
    body = radial(*img.size, (x - r * 0.35) / img.width, (y - r * 0.35) / img.height, r * 1.5 / max(img.size), [(0, mix(light, WHITE, 0.5)), (0.5, mid), (1, dark)])
    img = lay(img, body, shape(img.size, "ellipse", [x - r, y - r, x + r, y + r]))
    return lay(img, INK, ring(img.size, "ellipse", [x - r, y - r, x + r, y + r], 3), 0.8)


def plate(img, box, metal):
    light, mid, dark = metal
    x0, y0, x1, y1 = box
    img = lay(img, (0, 0, 0), shape(img.size, "rectangle", [x0 + 4, y0 + 6, x1 + 4, y1 + 6], blur=3), 0.35)
    img = lay(img, linear(*img.size, [(0, light), (0.5, mid), (1, dark)]), shape(img.size, "rectangle", box))
    return lay(img, INK, ring(img.size, "rectangle", box, 5))


def flame(img, cx, cy, s, fire):
    """A flame emblem: a teardrop with a tongue, yellow at its heart."""
    hot, warm, deep = fire
    out = [(cx + s * x, cy + s * y) for x, y in ((0, -1), (0.32, -0.45), (0.62, -0.2), (0.6, 0.3), (0.32, 0.62), (0, 0.7), (-0.32, 0.62),
                                                  (-0.6, 0.3), (-0.55, -0.12), (-0.3, 0.05), (-0.2, -0.5))]
    inner = [(cx + s * x, cy + s * y) for x, y in ((0.02, -0.25), (0.28, 0.12), (0.22, 0.45), (0, 0.52), (-0.22, 0.45), (-0.26, 0.15))]
    body = linear(*img.size, [(0, hot), (0.45, warm), (1, deep)], 90)
    img = lay(img, body, shape(img.size, "polygon", out, blur=0.8))
    img = lay(img, INK, ring(img.size, "polygon", out, 7, blur=0.5))
    return lay(img, mix(hot, WHITE, 0.5), shape(img.size, "polygon", inner, blur=1))


def nuggets(img, box, ore, seed):
    """A heap of faceted ore filling `box`, each piece lit from the top left."""
    light, mid, dark = ore
    x0, y0, x1, y1 = box
    rng = np.random.default_rng(seed)
    img = lay(img, mid, shape(img.size, "rectangle", box, blur=24), 0.35)
    spots = [(x0 + (i + 0.5 + rng.uniform(-0.2, 0.2)) * (x1 - x0) / 3, y0 + (j + 0.5 + rng.uniform(-0.2, 0.2)) * (y1 - y0) / 3)
             for j in range(3) for i in range(3)]
    for cx, cy in spots:
        r = rng.uniform(0.17, 0.21) * (x1 - x0)
        n = 6
        pts = [(cx + r * rng.uniform(0.8, 1.05) * math.cos(t), cy + r * rng.uniform(0.8, 1.05) * math.sin(t))
               for t in np.linspace(0, 2 * math.pi, n, endpoint=False) + rng.uniform(0, 1)]
        img = lay(img, (40, 16, 6), shape(img.size, "polygon", [(x + 6, y + 9) for x, y in pts], blur=4), 0.5)
        body = radial(*img.size, (cx - r * 0.4) / img.width, (cy - r * 0.4) / img.height, r * 1.2 / max(img.size),
                      [(0, mix(light, WHITE, 0.4)), (0.35, light), (0.7, mid), (1, dark)])
        img = lay(img, body, shape(img.size, "polygon", pts))
        # a lit facet towards the top left
        img = lay(img, mix(light, WHITE, 0.6), shape(img.size, "polygon", [(cx, cy), pts[3], pts[4]], blur=1), 0.55)
        img = lay(img, INK, ring(img.size, "polygon", pts, 6, blur=0.5))
    return img


def wood_frame(img, wood, edge):
    """Four boards round the top's edge."""
    dark = wood[2]
    w, h = img.size
    board = planks(w, h, wood, 1, False, 9)
    m = ring((w, h), "rectangle", [0, 0, w, h], edge)
    img = lay(img, board, m)
    for box in ([edge, edge, w - edge, h - edge], [0, 0, w, h]):
        img = lay(img, scale(dark, 0.45), ring((w, h), "rectangle", box, 7))
    img = lay(img, WHITE, shape((w, h), "line", [(10, 12), (w - 10, 12)], width=5, blur=2), 0.35)
    return img


def corners(img, metal, s):
    w, h = img.size
    for x, y in ((0, 0), (w - s, 0), (0, h - s), (w - s, h - s)):
        img = plate(img, [x, y, x + s, y + s], metal)
        img = rivet(img, x + s / 2, y + s / 2, 11, metal)
    return img


def ore_crate(wood, ore, metal):
    fh = front_height(3)
    e = 62
    top = img_of(linear(W, W, [(0, (96, 56, 32)), (1, (50, 26, 16))]))
    top = nuggets(top, [e, e, W - e, W - e], ore, 5)
    top = wood_frame(top, wood, e)
    top = corners(top, metal, 66)
    front = planks(W, fh, wood, 3, False, 4, angle=80)
    for x in (0, W - 62):
        front = plate(front, [x, 0, x + 62, fh], metal)
        front = rivet(front, x + 31, 34, 10, metal)
        front = rivet(front, x + 31, fh - 34, 10, metal)
    return compose(top, front)


def metal_crate(metal, fire, ribs=3):
    """A riveted metal box: a raised panel on its lid with a flame stamped in it,
    and upright ribs on its front."""
    light, mid, dark = metal
    fh = front_height(3)
    top = img_of(linear(W, W, [(0, light), (0.5, mid), (1, dark)]))
    i = 54
    top = lay(top, linear(W, W, [(0, mix(light, mid, 0.5)), (1, mix(mid, dark, 0.5))]),
              shape((W, W), "rounded_rectangle", [i, i, W - i, W - i], radius=18, blur=2))
    top = lay(top, WHITE, shape((W, W), "line", [(i + 20, i), (W - i - 20, i)], width=7, blur=2), 0.55)
    top = lay(top, WHITE, shape((W, W), "line", [(i, i + 20), (i, W - i - 20)], width=7, blur=2), 0.45)
    top = lay(top, scale(dark, 0.6), shape((W, W), "line", [(i + 20, W - i), (W - i - 20, W - i)], width=7, blur=2), 0.55)
    top = lay(top, scale(dark, 0.6), shape((W, W), "line", [(W - i, i + 20), (W - i, W - i - 20)], width=7, blur=2), 0.55)
    top = lay(top, WHITE, shape((W, W), "ellipse", [W * 0.12, W * 0.1, W * 0.5, W * 0.32], blur=28), 0.3)
    for x, y in ((28, 28), (W - 28, 28), (28, W - 28), (W - 28, W - 28)):
        top = rivet(top, x, y, 13, metal)
    top = flame(top, W / 2, W / 2 + 10, 96, fire)
    front = img_of(linear(W, fh, [(0, mix(light, mid, 0.4)), (0.5, mid), (1, dark)], 80))
    step = W / (ribs + 1)
    for k in range(1, ribs + 1):
        x = k * step
        front = lay(front, (0, 0, 0), shape((W, fh), "rectangle", [x - 12, 18, x + 22, fh - 14], blur=4), 0.3)
        front = lay(front, linear(W, fh, [(0, light), (0.5, mid), (1, dark)], 0), shape((W, fh), "rectangle", [x - 16, 16, x + 16, fh - 18]))
        front = lay(front, INK, ring((W, fh), "rectangle", [x - 16, 16, x + 16, fh - 18], 4), 0.8)
    for x in (26, W - 26):
        for y in (30, fh - 30):
            front = rivet(front, x, y, 11, metal)
    return compose(top, front)


# ---------------------------------------------------------------- floor

def stones(pal):
    """Three small stones lying together (the floor's pebbles)."""
    light, mid, dark = pal
    s = 400
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    for cx, cy, rx, ry in ((150, 210, 92, 66), (262, 180, 70, 52), (240, 270, 52, 40)):
        layer = img_of(radial(s, s, (cx - rx * 0.4) / s, (cy - ry * 0.5) / s, rx * 1.7 / s, [(0, mix(light, WHITE, 0.3)), (0.45, mid), (1, dark)]))
        m = shape((s, s), "ellipse", [cx - rx, cy - ry, cx + rx, cy + ry])
        sh = shape((s, s), "ellipse", [cx - rx + 6, cy - ry + 10, cx + rx + 6, cy + ry + 10], blur=5)
        shadow = Image.new("RGBA", (s, s), (40, 20, 10, 255))
        shadow.putalpha(sh.point(lambda v: int(v * 0.35)))
        img.alpha_composite(shadow)
        piece = layer.convert("RGBA")
        piece.putalpha(m)
        img.alpha_composite(piece)
        edge = Image.new("RGBA", (s, s), (*INK, 255))
        edge.putalpha(ring((s, s), "ellipse", [cx - rx, cy - ry, cx + rx, cy + ry], 7))
        img.alpha_composite(edge)
    return img.crop(img.getbbox())


# ---------------------------------------------------------------- the sheet

# (lightest, middle, darkest) of each colour
OBSIDIAN = ((118, 88, 150), (52, 34, 74), (20, 12, 32))
CRUST = (36, 22, 52)
LAVA = ((255, 214, 120), (255, 92, 60), (196, 24, 74))
AMETHYST = ((236, 170, 255), (170, 80, 220), (80, 24, 120))
ORE = ((255, 214, 90), (246, 128, 22), (150, 44, 10))
HONEY = ((236, 172, 96), (196, 124, 60), (128, 72, 36))
COPPER = ((255, 206, 160), (214, 122, 66), (120, 58, 30))
FIRE = ((255, 236, 110), (255, 150, 30), (220, 50, 20))
GREY = ((206, 200, 196), (150, 142, 140), (86, 80, 82))


def main() -> None:
    fh = front_height(0)
    walls = [compose(rock(W, W, OBSIDIAN, 2, 2, 1, LAVA), rock(W, fh, OBSIDIAN, 3, 1, 2, LAVA, angle=80)),
             compose(pool(rock(W, W, OBSIDIAN, 2, 2, 3), LAVA, W / 2, W / 2, 118, CRUST),
                     drip(rock(W, fh, OBSIDIAN, 3, 1, 4, angle=80), LAVA, W * 0.62, fh * 0.6, 56)),
             compose(crystals(rock(W, W, OBSIDIAN, 2, 2, 5), AMETHYST, W / 2, W / 2 + 120,
                              [(-90, 250, 58), (-122, 200, 48), (-58, 210, 50), (-150, 130, 38), (-30, 145, 40)]),
                     rock(W, fh, OBSIDIAN, 3, 1, 6, angle=80))]
    crates = [ore_crate(HONEY, ORE, COPPER), metal_crate(COPPER, FIRE)]
    things = [fit(cut(ART / "lava" / "klein-lava.webp", n, 3, 3, 0.1), 640) for n in range(5, 9)]
    things[2] = fit(stones(GREY), 640)
    sheet = Image.new("RGBA", (3 * SIDE, 3 * SIDE))
    for n, c in enumerate(walls + crates + things):
        sheet.paste(c, (n % 3 * SIDE + (SIDE - c.width) // 2, n // 3 * SIDE + (SIDE - c.height) // 2))
    dest = ART / "lava" / "faces-lava.webp"
    sheet.save(dest, quality=92, method=6)
    print(f"{dest.relative_to(ART.parent)}: {sheet.width}x{sheet.height}, {dest.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
