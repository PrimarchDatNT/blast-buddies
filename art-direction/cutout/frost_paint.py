"""The frost map's blocks, painted in code with gradients and put together like
faces.py's: three walls (clear aqua ice, a pillow of snow with icicles, sapphire ice
with a glowing crack) and two gift boxes (ruby paper with snowflakes and a gold satin
ribbon, emerald paper with dots and a red ribbon). Light comes from the top left:
faces lighter towards it, a bevel round the ice, glints and sparkles, the gift
ribbons rounded across their width, the bow puffed and casting a shadow. Only the
bow is a picture, klein's white bow (frost/bow-white.webp), recoloured here; the
floor things are those of the klein sheet. Flat klein textures looked dull here.

    cvpy art-direction/cutout/frost_paint.py         # art-direction/frost/faces-frost.webp
    cvpy art-direction/cutout/gemini_atlas.py frost  # web/assets/frost.webp
"""
import math

import cv2
import numpy as np
from faces import INK as INK4
from faces import SIDE, W, compose, front_height
from gemini_atlas import cut, fit
from PIL import Image, ImageDraw, ImageFilter
from restyle_klein import ART

INK = INK4[:3]
WHITE = (255, 255, 255)
BOW = ART / "frost" / "bow-white.webp"


# ---------------------------------------------------------------- tools

def ramp(t, stops):
    pos = np.array([p for p, _ in stops], np.float32)
    cols = np.array([c for _, c in stops], np.float32)
    return np.stack([np.interp(t, pos, cols[:, ch]) for ch in range(3)], -1)


def linear(w, h, stops, angle=45.0):
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    a = math.radians(angle)
    p = x * math.cos(a) + y * math.sin(a)
    ends = [0, w * math.cos(a), h * math.sin(a), w * math.cos(a) + h * math.sin(a)]
    return ramp((p - min(ends)) / (max(ends) - min(ends)), stops)


def radial(w, h, cx, cy, r, stops):
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    d = np.hypot(x - cx * w, y - cy * h) / (r * max(w, h))
    return ramp(np.clip(d, 0, 1), stops)


def img_of(a):
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))


def mask(size, draw, blur=0.0):
    m = Image.new("L", size, 0)
    draw(ImageDraw.Draw(m))
    return m.filter(ImageFilter.GaussianBlur(blur)) if blur else m


def shape(size, what, *args, blur=0.0, **kw):
    """`mask` of one shape: an ImageDraw method's name, or a function that takes the
    Draw first (as `sparkle`)."""
    m = Image.new("L", size, 0)
    d = ImageDraw.Draw(m)
    (getattr(d, what) if isinstance(what, str) else lambda *a, **k: what(d, *a, **k))(*args, fill=255, **kw)
    return m.filter(ImageFilter.GaussianBlur(blur)) if blur else m


def lay(img, colour, m, alpha=1.0):
    """`colour` (an RGB triple or an h x w x 3 array) over `img` through mask `m`."""
    base = np.asarray(img.convert("RGB"), np.float32)
    k = np.asarray(m, np.float32)[..., None] / 255 * alpha
    col = np.broadcast_to(np.array(colour, np.float32), base.shape)
    return img_of(base * (1 - k) + col * k)


def mix(a, b, t):
    return tuple(int(x + (y - x) * t) for x, y in zip(a, b))


def scale(c, k):
    return tuple(int(min(255, v * k)) for v in c)


def sparkle(d, cx, cy, r, fill=255):
    q = r * 0.22
    d.polygon([(cx, cy - r), (cx + q, cy - q), (cx + r, cy), (cx + q, cy + q), (cx, cy + r), (cx - q, cy + q),
               (cx - r, cy), (cx - q, cy - q)], fill=fill)


# ---------------------------------------------------------------- ice

def ice_top(pal, crack=False):
    light, mid, dark = pal
    img = img_of(linear(W, W, [(0, light), (0.5, mid), (1, dark)]))
    # the bevelled table in the middle: the rim shows lighter at the top left and
    # darker at the bottom right than the table
    i = 58
    table = linear(W, W, [(0, mix(light, mid, 0.55)), (0.6, mid), (1, mix(mid, dark, 0.55))])
    img = lay(img, table, mask((W, W), lambda d: d.rounded_rectangle([i, i, W - i, W - i], 30, fill=255), 3))
    # depth pooled towards the bottom right
    img = lay(img, dark, mask((W, W), lambda d: d.ellipse([W * 0.42, W * 0.46, W * 1.05, W * 1.0], fill=255), 60), 0.45)
    # bevel edges
    img = lay(img, WHITE, mask((W, W), lambda d: d.line([(i + 26, i), (W - i - 26, i)], fill=255, width=8) or
                                d.line([(i, i + 26), (i, W - i - 26)], fill=255, width=8), 2), 0.55)
    img = lay(img, scale(dark, 0.7), mask((W, W), lambda d: d.line([(i + 26, W - i), (W - i - 26, W - i)], fill=255, width=8) or
                                         d.line([(W - i, i + 26), (W - i, W - i - 26)], fill=255, width=8), 2), 0.5)
    # frost along the outer edge
    img = lay(img, WHITE, mask((W, W), lambda d: d.rectangle([0, 0, W, W], outline=255, width=20), 10), 0.5)
    # a soft sheen and a crisp glint at the top left
    img = lay(img, WHITE, mask((W, W), lambda d: d.ellipse([W * 0.14, W * 0.12, W * 0.56, W * 0.38], fill=255), 30), 0.4)
    img = lay(img, WHITE, mask((W, W), lambda d: d.arc([i + 22, i + 22, i + 250, i + 250], 188, 262, fill=255, width=18), 1.2), 0.95)
    img = lay(img, WHITE, mask((W, W), lambda d: d.ellipse([i + 26, i + 150, i + 44, i + 168], fill=255), 1), 0.9)
    if crack:
        img = crack_on(img, fracture(W, W, 11, 0.62), dark)
    img = lay(img, WHITE, mask((W, W), lambda d: sparkle(d, W * 0.74, W * 0.72, 30), 0.8))
    return img


def ice_front(pal, fh, crack=False):
    light, mid, dark = pal
    img = img_of(linear(W, fh, [(0, mix(light, mid, 0.35)), (0.4, mid), (1, scale(dark, 0.9))], 75))
    i = 22
    img = lay(img, linear(W, fh, [(0, mid), (1, mix(mid, dark, 0.6))], 75),
              mask((W, fh), lambda d: d.rounded_rectangle([i, i, W - i, fh - i], 18, fill=255), 3))
    img = lay(img, WHITE, mask((W, fh), lambda d: d.line([(i + 16, i), (W - i - 16, i)], fill=255, width=6), 2), 0.55)
    img = lay(img, scale(dark, 0.7), mask((W, fh), lambda d: d.line([(i + 16, fh - i), (W - i - 16, fh - i)], fill=255, width=6), 2), 0.45)
    # light through the ice: two slanted streaks
    for x0, wd, a in ((0.12, 44, 0.32), (0.24, 16, 0.42)):
        streak = [(W * x0 + 40, i + 6), (W * x0 + 40 + wd, i + 6), (W * x0 + wd, fh - i - 6), (W * x0, fh - i - 6)]
        img = lay(img, WHITE, shape((W, fh), "polygon", streak, blur=3), a)
    if crack:
        img = crack_on(img, fracture(W, fh, 5, 0.5, branches=1), dark)
    return img


def fracture(w, h, seed, y0, branches=3):
    """A crack across the face: uneven steps from the left edge to the right, and a
    few short branches off it. Lines of (points, width)."""
    rng = np.random.default_rng(seed)
    x, y = -10.0, h * y0
    main = [(x, y)]
    while x < w + 10:
        x += rng.uniform(0.07, 0.16) * w
        y = float(np.clip(y + rng.uniform(-0.22, 0.22) * h, h * 0.2, h * 0.8))
        main.append((x, y))
    lines = [(main, 10)]
    for k in rng.choice(np.arange(1, len(main) - 1), size=min(branches, len(main) - 2), replace=False):
        bx, by = main[k]
        a = rng.uniform(-2.4, -0.7) if rng.random() < 0.5 else rng.uniform(0.7, 2.4)
        pts = [(bx, by)]
        for _ in range(2):
            bx += math.cos(a) * rng.uniform(0.06, 0.1) * w
            by += math.sin(a) * rng.uniform(0.06, 0.1) * h
            a += rng.uniform(-0.5, 0.5)
            pts.append((bx, by))
        lines.append((pts, 6))
    return lines


def crack_on(img, lines, dark):
    for pts, wd in lines:
        img = lay(img, scale(dark, 0.4), shape(img.size, "line", [(x + 3, y + 5) for x, y in pts], width=wd + 6, joint="curve", blur=2), 0.75)
    for pts, wd in lines:
        img = lay(img, (190, 240, 255), shape(img.size, "line", pts, width=wd * 3, joint="curve", blur=9), 0.5)
    for pts, wd in lines:
        img = lay(img, WHITE, shape(img.size, "line", pts, width=wd, joint="curve", blur=0.8))
    return img


# ---------------------------------------------------------------- snow

def snow_top(pal):
    """One soft pillow of packed snow filling the top, a small drift on it."""
    white, tint, shade = pal
    img = img_of(linear(W, W, [(0, tint), (1, shade)]))
    i = 30
    img = lay(img, shade, mask((W, W), lambda d: d.rounded_rectangle([i + 16, i + 24, W - i + 16, W - i + 24], 120, fill=255), 14), 0.9)
    pillow = radial(W, W, 0.3, 0.26, 0.9, [(0, white), (0.22, white), (0.62, tint), (1, mix(tint, shade, 0.75))])
    img = lay(img, pillow, mask((W, W), lambda d: d.rounded_rectangle([i, i, W - i, W - i], 120, fill=255), 3))
    # a drift on the pillow: its shadow, then its crown
    box = [W * 0.46, W * 0.5, W * 0.84, W * 0.76]
    img = lay(img, tint, mask((W, W), lambda d: d.ellipse([box[0] + 10, box[1] + 18, box[2] + 10, box[3] + 18], fill=255), 8), 0.9)
    img = lay(img, radial(W, W, 0.54, 0.54, 0.3, [(0, white), (0.4, white), (1, mix(tint, shade, 0.3))]), mask((W, W), lambda d: d.ellipse(box, fill=255), 2.5))
    for x, y, r in ((0.24, 0.3, 16), (0.7, 0.24, 11), (0.3, 0.7, 12)):
        img = lay(img, mix(tint, shade, 0.5), shape((W, W), sparkle, W * x, W * y, r, blur=0.5), 0.9)
    return img


def snow_front(pal, ice, fh):
    white, tint, shade = pal
    img = img_of(linear(W, fh, [(0, tint), (1, shade)], 80))
    # the snow's lip, a wavy band along the top, and icicles under it
    lip = int(fh * 0.24)
    pts = [(0, 0)] + [(x, lip + 10 * math.sin(x / 34)) for x in range(0, W + 1, 8)] + [(W, 0)]
    img = lay(img, white, mask((W, fh), lambda d: d.polygon(pts, fill=255), 1))
    img = lay(img, shade, mask((W, fh), lambda d: d.line(pts[1:-1], fill=255, width=10), 3), 0.5)
    light, mid, _ = ice
    fill = linear(W, fh, [(0, WHITE), (0.5, light), (1, mid)], 90)
    rng = np.random.default_rng(3)
    x = 26
    while x < W - 50:
        iw = int(rng.integers(34, 50))
        ih = int(fh * rng.uniform(0.55, 0.86))
        top = lip + 10 * math.sin((x + iw / 2) / 34) - 4
        poly = [(x, top), (x + iw, top), (x + iw / 2, ih)]
        img = lay(img, fill, shape((W, fh), "polygon", poly, blur=0.6))
        img = lay(img, WHITE, shape((W, fh), "line", [(x + iw * 0.3, top + 8), (x + iw * 0.46, ih - 14)], width=6, blur=0.8), 0.9)
        img = lay(img, INK, shape((W, fh), "line", [*poly, poly[0]], width=5, joint="curve", blur=0.6))
        x += iw + int(rng.integers(12, 30))
    return img


# ---------------------------------------------------------------- gifts

def snowflake(d, cx, cy, r, fill, width):
    for k in range(6):
        a = math.pi / 3 * k + math.pi / 6
        ex, ey = cx + r * math.cos(a), cy + r * math.sin(a)
        d.line([(cx, cy), (ex, ey)], fill=fill, width=width)
        mx, my = cx + r * 0.55 * math.cos(a), cy + r * 0.55 * math.sin(a)
        for s in (-1, 1):
            b = a + s * 0.75
            d.line([(mx, my), (mx + r * 0.32 * math.cos(b), my + r * 0.32 * math.sin(b))], fill=fill, width=width)


def star(d, cx, cy, r, fill):
    d.polygon([(cx + (r if k % 2 == 0 else r * 0.45) * math.cos(math.pi / 5 * k - math.pi / 2),
                cy + (r if k % 2 == 0 else r * 0.45) * math.sin(math.pi / 5 * k - math.pi / 2)) for k in range(10)], fill=fill)


def motifs(d, w, h, kind, off=0.0):
    step = 120
    for row, y in enumerate(range(-40, h + 80, step // 2 + 8)):
        for x in range(-60 + (row % 2) * step // 2, w + 80, step):
            px, py = x + off, y
            if kind == "flake":
                snowflake(d, px, py, 22, 255, 6)
            elif kind == "star":
                star(d, px, py, 20, 255)
            else:
                d.ellipse([px - 9, py - 9, px + 9, py + 9], fill=255)


def paper(w, h, pal, kind, angle=45.0, lit=True):
    light, mid, dark = pal
    img = img_of(linear(w, h, [(0, light), (0.5, mid), (1, dark)], angle))
    img = lay(img, mix(light, WHITE, 0.55), mask((w, h), lambda d: motifs(d, w, h, kind), 0.6), 0.45)
    if lit:
        img = lay(img, WHITE, mask((w, h), lambda d: d.ellipse([w * 0.02, h * 0.0, w * 0.5, h * 0.34], fill=255), 40), 0.22)
    return img


def ribbon(img, x0, x1, y0, y1, pal, vertical=True, shadow=True):
    """A satin ribbon in the box (x0, y0, x1, y1): rounded across its width."""
    light, mid, dark = pal
    w, h = img.size
    if shadow:
        sx, sy = (8, 10)
        img = lay(img, (0, 0, 0), mask((w, h), lambda d: d.rectangle([x0 + sx, y0 + sy, x1 + sx, y1 + sy], fill=255), 8), 0.28)
    span = (x1 - x0) if vertical else (y1 - y0)
    t = np.linspace(0, 1, round(span))
    across = ramp(t, [(0, scale(dark, 0.85)), (0.14, mid), (0.34, light), (0.52, mid), (0.86, mix(mid, dark, 0.5)), (1, scale(dark, 0.85))])
    full = np.zeros((h, w, 3), np.float32)
    if vertical:
        full[:, int(x0):int(x0) + len(t)] = across[None, :, :]
    else:
        full[int(y0):int(y0) + len(t), :] = across[:, None, :]
    img = lay(img, full, mask((w, h), lambda d: d.rectangle([x0, y0, x1, y1], fill=255)))
    edge = scale(dark, 0.6)
    lines = ([(x0, y0), (x0, y1)], [(x1, y0), (x1, y1)]) if vertical else ([(x0, y0), (x1, y0)], [(x0, y1), (x1, y1)])
    return lay(img, edge, mask((w, h), lambda d: [d.line(ln, fill=255, width=6) for ln in lines]))


def bow(pal, side):
    """The white bow klein drew (cut out of its background), puffed: lighter in the middle of each part, darker towards
    its outline, and lit from the top left."""
    b = Image.open(BOW)
    b = b.resize((side, round(b.height * side / b.width)), Image.Resampling.LANCZOS)
    a = np.asarray(b, np.float32)
    rgb, alpha = a[..., :3], a[..., 3]
    lum = rgb @ np.array([0.3, 0.59, 0.11], np.float32) / 255
    ink = lum < 0.35
    inside = ((~ink) & (alpha > 128)).astype(np.uint8)
    dist = cv2.distanceTransform(inside, cv2.DIST_L2, 5)
    puff = np.clip(dist / (side * 0.07), 0, 1) ** 0.6
    h, w = lum.shape
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    lightdir = 1 - (x / w + y / h) / 2  # 1 at the top left
    fold = np.clip((lum - 0.35) / 0.6, 0, 1)  # klein's grey folds stay darker
    t = np.clip(0.05 + 0.42 * puff + 0.42 * lightdir, 0, 1) * (0.6 + 0.4 * fold)
    light, mid, dark = pal
    col = ramp(t, [(0, scale(dark, 0.85)), (0.38, mid), (0.78, light), (1, mix(light, WHITE, 0.4))])
    col[ink] = INK
    out = np.dstack([col, alpha])
    bow_img = Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), "RGBA")
    # a soft shadow under it
    sh = Image.new("RGBA", (w + 40, h + 40), (0, 0, 0, 0))
    sa = Image.fromarray((alpha * 0.4).astype(np.uint8)).filter(ImageFilter.GaussianBlur(6))
    shadow = Image.new("RGBA", (w, h), (20, 10, 30, 255))
    shadow.putalpha(sa)
    sh.alpha_composite(shadow, (20 + 10, 20 + 14))
    sh.alpha_composite(bow_img, (20, 20))
    return sh


def gift(spec):
    paper_pal, kind, rib_pal, bow_pal = spec
    fh = front_height(3)
    rw = W * 0.18
    c0, c1 = W / 2 - rw / 2, W / 2 + rw / 2
    top = paper(W, W, paper_pal, kind)
    # the lid's rim: a lighter line round the top
    top = lay(top, WHITE, mask((W, W), lambda d: d.rectangle([0, 0, W, W], outline=255, width=14), 6), 0.25)
    top = ribbon(top, 0, W, c0, c1, rib_pal, vertical=False)
    top = ribbon(top, c0, c1, 0, W, rib_pal, vertical=True)
    top = top.convert("RGBA")
    b = bow(bow_pal, int(W * 0.62))
    top.alpha_composite(b, (W // 2 - b.width // 2, W // 2 - b.height // 2 - 4))
    # the front: the lid's overhang, then the box under it in its shadow
    light, mid, dark = paper_pal
    lid = int(fh * 0.3)
    front = paper(W, fh, (mix(light, mid, 0.3), mid, dark), kind, angle=80, lit=False)
    front = lay(front, (0, 0, 0), mask((W, fh), lambda d: d.rectangle([0, lid, W, lid + 34], fill=255), 12), 0.35)
    front = lay(front, (0, 0, 0), mask((W, fh), lambda d: d.rectangle([0, lid, W, fh], fill=255)), 0.12)
    front = ribbon(front, c0, c1, 0, fh, rib_pal, vertical=True, shadow=False)
    front = lay(front, INK, mask((W, fh), lambda d: d.line([(0, lid), (W, lid)], fill=255, width=8)))
    return compose(top.convert("RGB"), front.convert("RGB"))


# ---------------------------------------------------------------- the sheet

# (lightest, middle, darkest) of each colour
AQUA = ((214, 252, 255), (104, 210, 246), (44, 128, 214))
SAPPHIRE = ((150, 196, 255), (70, 118, 232), (36, 50, 150))
SNOW = ((255, 255, 255), (226, 236, 255), (170, 192, 240))
RUBY = ((255, 120, 128), (222, 36, 64), (132, 12, 40))
EMERALD = ((120, 230, 160), (26, 160, 98), (8, 84, 66))
GOLD = ((255, 236, 150), (240, 178, 40), (160, 92, 12))
RED = ((255, 128, 120), (226, 38, 52), (128, 12, 30))


def main() -> None:
    walls = [compose(ice_top(AQUA), ice_front(AQUA, front_height(0))),
             compose(snow_top(SNOW), snow_front(SNOW, AQUA, front_height(1))),
             compose(ice_top(SAPPHIRE, crack=True), ice_front(SAPPHIRE, front_height(2), crack=True))]
    gifts = [gift((RUBY, "flake", GOLD, GOLD)), gift((EMERALD, "dot", RED, RED))]
    things = [fit(cut(ART / "frost" / "klein-frost.webp", n, 3, 3, 0.1), 640) for n in range(5, 9)]
    sheet = Image.new("RGBA", (3 * SIDE, 3 * SIDE))
    for n, c in enumerate(walls + gifts + things):
        sheet.paste(c, (n % 3 * SIDE + (SIDE - c.width) // 2, n // 3 * SIDE + (SIDE - c.height) // 2))
    dest = ART / "frost" / "faces-frost.webp"
    sheet.save(dest, quality=92, method=6)
    print(f"{dest.relative_to(ART.parent)}: {sheet.width}x{sheet.height}, {dest.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
