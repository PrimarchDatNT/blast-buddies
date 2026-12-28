"""Every map's scenery in one painted style, after the look of hand-painted 2D
animation: broad brush strokes one can see, hard planes of light instead of smooth
gradients, warm light from the top left against blue and violet shadows, a cool
light caught on the shadow edge, and an outline in a dark of the block's own colour,
uneven like a brush's, in place of the even black one. Drawn by code alone: each face
is laid out in flat shapes, then repainted stroke by stroke (`Face.brush`), a large
brush first and a smaller one only where the large one missed the drawing.

    python3 art-direction/cutout/arcane_paint.py [THEME...]        # art-direction/arcane/<theme>.webp
    python3 art-direction/cutout/gemini_atlas.py meadow frost workshop lava jungle lake desert christmas

Needs numpy and Pillow. gemini_atlas.py takes these sheets before the older faces-,
klein- and gemini- ones; delete a theme's sheet here to go back to those. A sheet is a
row of nine cells of 160 px, as the game holds them: three walls, two crates, four
floor things, a block's body filling the middle 3/4 of its cell. The lake's walls are
its water lilies, and its third floor thing is its mossy crate.

Walls are cool or stone and crates warm wood, metal, paper or cloth, so the two never
pass for each other. The volcano's copper crate has its flame stamped in dark metal:
painted in fire colours it looked like a cell that burns. The desert's rock is cracked
into slabs: rings and layers looked like a log.
"""
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[1] / "arcane"
CELL = 160


W = 480
FW = round(W * 19 / 46.08)   # a wall's front
FC = round(W * 15 / 38.4)    # a crate's front


def hexc(s):
    return tuple(int(s[i:i + 2], 16) for i in (1, 3, 5))


def mix(a, b, t):
    return tuple(int(round(x + (y - x) * t)) for x, y in zip(a, b))


def wob(pts, amp, rng, step=26, close=True):
    """The outline of a polygon as a hand would draw it."""
    out = []
    n = len(pts)
    for i in range(n if close else n - 1):
        (x0, y0), (x1, y1) = pts[i], pts[(i + 1) % n]
        k = max(1, int(math.hypot(x1 - x0, y1 - y0) / step))
        for j in range(k):
            t = j / k
            out.append((x0 + (x1 - x0) * t + rng.uniform(-amp, amp), y0 + (y1 - y0) * t + rng.uniform(-amp, amp)))
    if not close:
        out.append(pts[-1])
    return out


def box(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


class Face:
    def __init__(self, w, h, col, seed):
        self.w, self.h = w, h
        self.im = Image.new("RGB", (w, h), col)
        self.d = ImageDraw.Draw(self.im)
        self.rng = np.random.default_rng(seed)

    def poly(self, pts, col, amp=3):
        self.d.polygon(wob(pts, amp, self.rng), fill=col)
        return self

    def rect(self, x0, y0, x1, y1, col, amp=3):
        return self.poly(box(x0, y0, x1, y1), col, amp)

    def disc(self, cx, cy, r, col, amp=2, ry=None):
        n = max(10, int(r / 3))
        ry = ry or r
        pts = [(cx + r * math.cos(t), cy + ry * math.sin(t)) for t in np.linspace(0, 2 * math.pi, n, endpoint=False)]
        self.d.polygon([(x + self.rng.uniform(-amp, amp), y + self.rng.uniform(-amp, amp)) for x, y in pts], fill=col)
        return self

    def stroke(self, pts, col, wd, amp=1.5):
        """A line that swells and thins like a loaded brush."""
        p = wob(pts, amp, self.rng, 14, False)
        n = len(p)
        for i in range(n - 1):
            t = i / max(1, n - 1)
            r = wd * (0.45 + 0.55 * math.sin(math.pi * min(1, 0.12 + t * 0.95))) * self.rng.uniform(0.85, 1.1) / 2
            for k in range(5):
                x = p[i][0] + (p[i + 1][0] - p[i][0]) * k / 5
                y = p[i][1] + (p[i + 1][1] - p[i][1]) * k / 5
                self.d.ellipse([x - r, y - r, x + r, y + r], fill=col)
        return self

    def glow(self, cx, cy, r, col, a=0.6, ry=None):
        y, x = np.mgrid[0:self.h, 0:self.w].astype(np.float32)
        d = np.hypot((x - cx) / r, (y - cy) / (ry or r))
        k = (np.clip(1 - d, 0, 1) ** 1.6 * a)[..., None]
        px = np.asarray(self.im, np.float32)
        px = 255 - (255 - px) * (1 - k * np.array(col, np.float32) / 255)
        self.put(px)
        return self

    def put(self, px):
        self.im = Image.fromarray(np.clip(px, 0, 255).astype(np.uint8))
        self.d = ImageDraw.Draw(self.im)

    def brush(self, sizes=(104, 58, 30), vary=0.075, hue=7, keep=44, angle=None):
        """Repaints the face stroke by stroke, large brush to small, a small brush only
        where the large one missed the drawing (after Hertzmann, 1998)."""
        src = np.asarray(self.im.filter(ImageFilter.GaussianBlur(1.5)), np.float32)
        out = self.im.filter(ImageFilter.GaussianBlur(14))
        d = ImageDraw.Draw(out)
        lum = np.asarray(self.im.convert("L").filter(ImageFilter.GaussianBlur(5)), np.float32)
        gy, gx = np.gradient(lum)
        for li, r in enumerate(sizes):
            cur = np.asarray(out, np.float32)
            err = np.abs(cur - src).sum(-1)
            step = max(4, int(r * 0.55))
            spots = [(x, y) for y in range(0, self.h, step) for x in range(0, self.w, step)]
            self.rng.shuffle(spots)
            for x, y in spots:
                x = int(np.clip(x + self.rng.integers(-step, step + 1), 0, self.w - 1))
                y = int(np.clip(y + self.rng.integers(-step, step + 1), 0, self.h - 1))
                if li and err[y, x] < keep:
                    continue
                g = math.hypot(gx[y, x], gy[y, x])
                if g > 1.2:
                    a = math.atan2(gy[y, x], gx[y, x]) + math.pi / 2
                else:
                    a = (angle if angle is not None else -0.6) + self.rng.normal(0, 0.35)
                q = (1, .55, .25, .2)[li]
                warm = self.rng.normal(0, hue) * q
                c = src[y, x] * (1 + self.rng.normal(0, vary) * q) + np.array([warm, 0, -warm])
                ln = r * self.rng.uniform(0.8, 1.7) * (0.75 if g > 1.2 else 1)
                ca, sa = math.cos(a), math.sin(a)
                # bristles: slivers side by side, each a shade off its neighbour
                nb = 5 if r > 50 else 4 if r > 16 else 3
                for b in range(nb):
                    o = (b - (nb - 1) / 2) * r / nb
                    s0, s1 = -ln / 2 * self.rng.uniform(0.7, 1.1), ln / 2 * self.rng.uniform(0.7, 1.1)
                    cc = tuple(int(np.clip(v * (1 + (b - (nb - 1) / 2) * 0.022), 0, 255)) for v in c)
                    d.line([(x + ca * s0 - sa * o, y + sa * s0 + ca * o), (x + ca * s1 - sa * o, y + sa * s1 + ca * o)],
                           fill=cc, width=max(2, int(r / nb) + 1))
        self.im = out
        self.d = ImageDraw.Draw(out)
        return self


def light(face, lit, dark, k=0.5):
    """Hard planes: a warm wedge at the top left, a cool one at the bottom right."""
    w, h = face.w, face.h
    px = np.asarray(face.im, np.float32)
    for pts, col, a in (([(0, 0), (w * .74, 0), (w * .5, h * .3), (w * .26, h * .52), (0, h * .8)], lit, k * .55),
                        ([(0, 0), (w * .46, 0), (w * .3, h * .2), (w * .1, h * .3), (0, h * .5)], lit, k * .62),
                        ([(w, h * .2), (w, h), (w * .2, h), (w * .5, h * .8), (w * .76, h * .5)], dark, k * .62),
                        ([(w, h * .58), (w, h), (w * .56, h), (w * .8, h * .82)], dark, k * .7)):
        m = Image.new("L", (w, h), 0)
        ImageDraw.Draw(m).polygon(wob(pts, 9, face.rng, 40), fill=255)
        m = (np.asarray(m.filter(ImageFilter.GaussianBlur(3)), np.float32) / 255 * a)[..., None]
        px = px * (1 - m) + np.array(col, np.float32) * m
    face.put(px)
    return face


def shade(face, tone, k, bounce=None):
    """The front lies in coloured shadow, deepest under the lid."""
    px = np.asarray(face.im, np.float32)
    y = np.linspace(0, 1, face.h, dtype=np.float32)[:, None, None]
    mul = np.array(tone, np.float32) / 255
    a = k * (1.0 - 0.45 * y)
    px = px * (1 - a) + px * mul * a
    if bounce:
        px += np.array(bounce, np.float32) * (np.clip(y - .55, 0, 1) * 0.55)
    face.put(px)
    return face


def compose(top, front, ink, rim, over=None, seed=0, cut=9, bounce=(74, 150, 170)):
    """The two faces as one chipped block on a cell whose middle 3/4 it fills. `over`
    draws on the whole cell afterwards, past the block's edge."""
    rng = np.random.default_rng(seed + 77)
    bw, bh = W, W + front.h
    mx, my = bw // 6, bh // 6
    cell = Image.new("RGBA", (bw + 2 * mx, bh + 2 * my), (0, 0, 0, 0))
    body = Image.new("RGB", (bw, bh))
    body.paste(top.im, (0, 0))
    body.paste(front.im, (0, W))
    d = ImageDraw.Draw(body)
    f = Face(bw, bh, ink, seed)
    f.im, f.d = body, d
    # the lip between the faces: light caught on the edge, then the dark under it
    f.stroke([(6, W + 5), (bw - 6, W + 5)], ink, 15, 2)
    a = rng.uniform(.5, .66)
    f.stroke([(14, W - 9), (bw * a, W - 8)], rim, 12, 2)
    f.stroke([(bw * (a + .08), W - 8), (bw * .93, W - 7)], mix(rim, ink, .35), 7, 2)
    # corners knocked off, an edge that is not a ruler's
    c = [cut + rng.uniform(0, 10) for _ in range(8)]
    sil = [(c[0], 2), (bw - c[1], 2), (bw - 2, c[2]), (bw - 2, bh - c[3]), (bw - c[4], bh - 2), (c[5], bh - 2), (2, bh - c[6]), (2, c[7])]
    sil = wob(sil, 2.4, rng, 34)
    m = Image.new("L", (bw, bh), 0)
    ImageDraw.Draw(m).polygon(sil, fill=255)
    # outline in a dark of the block's own colour, heavy below and right
    loop = sil + [sil[0]]
    for (x0, y0), (x1, y1) in zip(loop, loop[1:]):
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        wd = 13 + 9 * (cx > bw * .97) + 9 * (cy > bh * .97)
        d.line([(x0, y0), (x1, y1)], fill=ink, width=int(wd * 1.35))
        d.ellipse([x0 - wd * .6, y0 - wd * .6, x0 + wd * .6, y0 + wd * .6], fill=ink)
    # rim light inside the lit edges, broken
    f.stroke([(24, 17), (bw * .58, 15)], rim, 11, 1.5)
    f.stroke([(bw * .66, 16), (bw * .84, 17)], mix(rim, ink, .25), 7, 1.5)
    f.stroke([(16, 26), (15, W * .5)], rim, 10, 1.5)
    f.stroke([(16, W * .6), (16, W * .78)], mix(rim, ink, .3), 6, 1.5)
    f.stroke([(bw - 17, W * .5), (bw - 16, W * .93)], bounce, 8, 1.5)
    f.stroke([(bw * .5, bh - 17), (bw * .95, bh - 16)], mix(bounce, ink, .3), 8, 1.5)
    cell.paste(body, (mx, my), m)
    if over:
        over(cell, mx, my, rng)
    return cell


def small(cell, side=160):
    return cell.convert("RGBa").resize((side, side), Image.Resampling.LANCZOS).convert("RGBA")


def thing(draw, seed, side=160, S=480):
    """A floor thing: `draw(face, mask_draw)` paints it and its silhouette."""
    f = Face(S, S, (0, 0, 0), seed)
    m = Image.new("L", (S, S), 0)
    draw(f, ImageDraw.Draw(m))
    im = f.im.convert("RGBA")
    im.putalpha(m)
    return small(im, side)


H = hexc
# ------------------------------------------------------------ workshop
INKW = H("#15131f")
IRON, IRON_L, IRON_D = H("#3a4a5c"), H("#7d9aa6"), H("#1f2438")
BRASS, BRASS_L, BRASS_D = H("#b9822f"), H("#ffd98a"), H("#5e3222")
TEAL = H("#4ff0d0")


def rivet(f, x, y, r=13, c=(BRASS, BRASS_L, BRASS_D)):
    f.disc(x + 4, y + 6, r + 3, INKW, 1).disc(x, y, r, c[0], 1).disc(x + 3, y + 4, r * .6, c[2], 1).disc(x - 3, y - 4, r * .55, c[1], 1)


def iron_top(seed):
    f = Face(W, W, IRON, seed)
    light(f, IRON_L, IRON_D, .85)
    f.brush()
    b = 58
    for x0, y0, x1, y1, c in ((0, 0, W, b, BRASS), (0, 0, b, W, BRASS), (W - b, 0, W, W, mix(BRASS, BRASS_D, .45)), (0, W - b, W, W, mix(BRASS, BRASS_D, .3))):
        f.rect(x0, y0, x1, y1, c, 2)
    return f


def frame_done(f, b=58):
    f.stroke([(b, b), (W - b, b)], INKW, 13).stroke([(b, b), (b, W - b)], INKW, 13)
    f.stroke([(b, W - b), (W - b, W - b)], INKW, 9).stroke([(W - b, b), (W - b, W - b)], INKW, 9)
    f.stroke([(b + 12, W - b - 12), (W - b - 12, W - b - 12)], mix(IRON_L, IRON, .3), 6)
    for x in (30, W - 30):
        for y in (30, W - 30):
            rivet(f, x, y)


def hazard(seed):
    f = Face(W, FW, H("#241f2c"), seed)
    for i in range(-3, 6):
        x = i * 118 + 20
        f.poly([(x, FW), (x + 58, FW), (x + 58 + FW, 0), (x + FW, 0)], H("#e0a437"), 4)
    f.brush((26, 14, 8), .05, 5, 24)
    # paint worn off
    for _ in range(5):
        x, y = f.rng.uniform(20, W - 20), f.rng.uniform(30, FW - 20)
        f.poly([(x, y), (x + 26, y - 9), (x + 34, y + 6), (x + 8, y + 12)], H("#3a3340"), 3)
    return shade(f, H("#6a62a8"), .72, (30, 60, 66))


def w_wall0():
    f = iron_top(1)
    f.brush((34, 20), .04, 4, 34)
    frame_done(f)
    f.stroke([(120, 330), (190, 262), (215, 240)], IRON_L, 7).stroke([(150, 345), (190, 306)], IRON_L, 5)
    f.stroke([(300, 160), (345, 128)], IRON_D, 7)
    return compose(f, hazard(2), INKW, BRASS_L, seed=1)


def w_wall1():
    f = Face(W, W, H("#4d6070"), 5)
    light(f, H("#a7bfc0"), H("#262c48"), .85)
    f.brush()
    for k in range(4):
        y = 92 + k * 44
        f.stroke([(270, y), (410, y)], INKW, 17).stroke([(272, y + 14), (408, y + 14)], H("#93b4b8"), 6)
    f.stroke([(40, 300), (440, 300)], INKW, 10).stroke([(44, 312), (430, 312)], H("#9cc0c2"), 6)
    for x, y in ((44, 44), (436, 44), (44, 436), (436, 436)):
        rivet(f, x, y, 12)
    f.stroke([(80, 215), (140, 150)], H("#c4dad6"), 9)
    g = Face(W, FW, H("#4a5a70"), 6)
    light(g, H("#6f8a98"), H("#22243c"), .6)
    g.brush((44, 24))
    shade(g, H("#6a62a8"), .7)
    # two sight glasses of glowing fluid
    for cx in (150, 330):
        g.rect(cx - 66, 40, cx + 66, FW - 40, INKW, 2)
        g.rect(cx - 52, 54, cx + 52, FW - 54, H("#0f5a60"), 2)
        g.rect(cx - 52, 92, cx + 52, FW - 54, H("#26c4ae"), 5)
        g.rect(cx - 40, 112, cx + 6, FW - 62, TEAL, 5)
        g.stroke([(cx - 34, 66), (cx - 34, FW - 74)], H("#eafff6"), 9)
        g.stroke([(cx - 66, 36), (cx + 66, 36)], BRASS, 12).stroke([(cx - 66, FW - 38), (cx + 66, FW - 38)], BRASS_D, 12)
    for cx in (150, 330):
        g.glow(cx, FW * .55, 150, TEAL, .55)
    return compose(f, g, INKW, H("#e6f1dc"), seed=2)


def cog(f, cx, cy, r, cols, teeth=8, hole=.36):
    base, lit, dark = cols
    def gear(dx, dy, rr, col):
        pts = []
        for i in range(teeth):
            a = 2 * math.pi * i / teeth + .2
            w = math.pi / teeth
            for da, q in ((-w * .95, .78), (-w * .55, 1), (w * .55, 1), (w * .95, .78)):
                pts.append((cx + dx + rr * q * math.cos(a + da), cy + dy + rr * q * math.sin(a + da)))
        f.d.polygon(pts, fill=col)
    gear(9, 13, r + 12, INKW)
    gear(0, 0, r + 10, INKW)
    gear(0, 0, r, dark)
    gear(-5, -6, r * .93, base)
    f.poly([(cx - r * .8, cy + r * .1), (cx - r * .55, cy - r * .55), (cx + r * .1, cy - r * .8), (cx - r * .1, cy - r * .3), (cx - r * .35, cy)], lit, 5)
    f.disc(cx, cy, r * hole + 9, INKW, 1).disc(cx + 3, cy + 4, r * hole, mix(INKW, dark, .4), 1)


def w_wall2():
    f = iron_top(9)
    f.brush((34, 20), .04, 4, 34)
    frame_done(f)
    cog(f, W / 2, W / 2, 128, (BRASS, BRASS_L, BRASS_D))
    return compose(f, hazard(12), INKW, BRASS_L, seed=3)


WOOD, WOOD_L, WOOD_D = H("#b5672f"), H("#ffc070"), H("#5a2a3a")
INKC = H("#2a1220")


def planks(w, h, seed, n, cols, vertical=False, L=.85):
    base, lit, dark = cols
    f = Face(w, h, base, seed)
    span = w if vertical else h
    s = span / n
    for i in range(n):
        c = mix(base, (lit if f.rng.random() < .5 else dark), f.rng.uniform(.05, .3))
        f.rect(*((i * s, 0, i * s + s, h) if vertical else (0, i * s, w, i * s + s)), c, 0)
    light(f, lit, dark, L)
    f.brush((56, 34, 20), .09, 8, 40, math.pi / 2 if vertical else 0)
    for i in range(n):
        for _ in range(2):
            c = (i + f.rng.uniform(.25, .8)) * s
            a, b = sorted(f.rng.uniform(.05, .95, 2) * (h if vertical else w))
            f.stroke([(c, a), (c, b)] if vertical else [(a, c), (b, c)], mix(base, dark, .6), 5, 2)
    for i in range(1, n):
        c = i * s
        f.stroke([(c, 0), (c, h)] if vertical else [(0, c), (w, c)], INKC, 12, 2)
        q = f.rng.uniform(.3, .7)
        f.stroke([(c + 11, 8), (c + 11, h * q)] if vertical else [(8, c + 11), (w * q, c + 11)], lit, 6, 1.5)
    return f


def straps(f, cols, s=92):
    base, lit, dark = cols
    w, h = f.w, f.h
    for sx, sy in ((0, 0), (1, 0), (0, 1), (1, 1)):
        X = lambda v: v if not sx else w - v
        Y = lambda v: v if not sy else h - v
        t = 44
        L = [(0, 0), (s + 20, 0), (s + 12, t), (t, t), (t, s + 12), (0, s + 20)]
        p = [(X(a), Y(b)) for a, b in L]
        f.poly([(a + 7, b + 10) for a, b in p], INKC, 2)
        f.poly(p, mix(base, dark, .5 * (sx + sy) / 2), 2)
        f.stroke([p[2], p[3], p[4]], INKC, 9, 1)
        f.disc(X(24), Y(24), 9, INKC, 1).disc(X(24) - 2, Y(24) - 2, 6, lit, 1)


def w_crate0():
    f = planks(W, W, 21, 4, (WOOD, WOOD_L, WOOD_D), True)
    cog(f, W / 2, W / 2, 96, (H("#4a2030"), H("#7c3a3c"), H("#36142a")), 8, .4)
    straps(f, (BRASS, BRASS_L, BRASS_D))
    g = planks(W, FC, 22, 2, (WOOD, mix(WOOD, WOOD_L, .5), WOOD_D), False, .5)
    shade(g, H("#8a5aa0"), .6, (44, 20, 10))
    for x in (0, W - 54):
        g.rect(x, 0, x + 54, FC, mix(BRASS, BRASS_D, .45), 2)
        g.stroke([(x + (54 if x == 0 else 0), 0), (x + (54 if x == 0 else 0), FC)], INKC, 9)
        rivet(g, x + 27, 46, 9); rivet(g, x + 27, FC - 44, 9)
    return compose(f, g, INKC, H("#ffe0a0"), seed=4)


def w_crate1():
    C, CL, CD = H("#d0503a"), H("#ffa877"), H("#6a1e48")
    f = Face(W, W, C, 25)
    light(f, CL, CD, .9)
    f.brush()
    i = 66
    f.stroke([(i, i), (W - i, i)], mix(CD, C, .2), 12).stroke([(i, i), (i, W - i)], mix(CD, C, .2), 12)
    f.stroke([(i, W - i), (W - i, W - i)], CL, 10).stroke([(W - i, i), (W - i, W - i)], CL, 8)
    for y in (150, 330):
        f.rect(170, y - 20, 310, y + 20, INKC, 4)
        f.stroke([(178, y + 24), (302, y + 24)], CL, 8)
    f.stroke([(104, 220), (170, 110)], H("#ffd2a8"), 10).stroke([(112, 262), (136, 220)], H("#ffd2a8"), 7)
    straps(f, (IRON, IRON_L, IRON_D), 70)
    g = Face(W, FC, C, 26)
    g.brush((44, 24))
    for k in range(5):
        x = 20 + k * 96
        g.rect(x, 24, x + 58, FC - 22, mix(C, CL, .35), 3)
        g.stroke([(x + 60, 24), (x + 60, FC - 22)], CD, 12)
    shade(g, H("#8a4a98"), .62, (46, 14, 20))
    return compose(f, g, INKC, H("#ffdcb0"), seed=5)


def w_things():
    def grate(f, m):
        m.polygon(wob(box(40, 40, 440, 440), 5, f.rng), fill=255)
        f.rect(0, 0, 480, 480, INKW).rect(58, 58, 422, 422, H("#66788a")).poly([(58, 58), (422, 58), (300, 200), (58, 400)], H("#9db3b8"))
        for k in range(4):
            f.stroke([(118 + k * 82, 110), (118 + k * 82, 372)], INKW, 36, 2)
    def nut(f, m):
        hx = lambda r, dx=0, dy=0: [(240 + dx + r * math.cos(a), 240 + dy + r * math.sin(a)) for a in np.arange(6) * math.pi / 3 + .2]
        m.polygon(hx(190), fill=255)
        m.ellipse([172, 172, 308, 308], fill=0)
        f.rect(0, 0, 480, 480, INKW).poly(hx(164), H("#4e5c74")).poly([hx(164)[k] for k in (2, 3, 4, 5)], H("#94a9b2"))
        f.disc(240, 240, 88, INKW)
    def crack(f, m):
        p = [(250, 40), (205, 130), (262, 210), (215, 290), (270, 360), (236, 440)]
        for (a, b), (c, d), w in zip(p, p[1:], (14, 26, 30, 22, 12)):
            m.line([(a, b), (c, d)], fill=170, width=w)
        m.line([(262, 210), (335, 180)], fill=150, width=12)
        f.rect(0, 0, 480, 480, H("#2b2a40"))
    def screw(f, m):
        body = [(90, 300), (130, 190), (200, 205), (400, 262), (425, 300), (385, 322), (190, 318), (140, 350)]
        m.polygon([(x + (x - 250) * .12, y + (y - 270) * .3) for x, y in body], fill=255)
        f.rect(0, 0, 480, 480, INKW).poly(body, H("#5b6a80")).poly([(100, 290), (132, 205), (200, 215), (390, 268), (200, 262)], H("#a9bcc0"))
        for k in range(5):
            f.stroke([(215 + k * 40, 215 + k * 11), (205 + k * 40, 312)], INKW, 11, 1)
    return [thing(t, 60 + k) for k, t in enumerate((grate, nut, crack, screw))]


# ------------------------------------------------------------ meadow
INKG = H("#10262e")
LEAF = [H("#123c3c"), H("#1f6242"), H("#3f8f3c"), H("#86c043"), H("#e4ec7a")]


def leaves(f, x0, y0, x1, y1, n, size, tone, jit=.16):
    """Clumps of leaves back to front, colour by how much light reaches them."""
    pts = [(f.rng.uniform(x0, x1), f.rng.uniform(y0, y1)) for _ in range(n)]
    pts = sorted(pts, key=lambda p: tone(*p) + f.rng.uniform(-.25, .25))
    for x, y in pts:
        t = float(np.clip(tone(x, y) + f.rng.normal(0, jit), 0, 1)) * (len(LEAF) - 1.001)
        i = int(t)
        c = mix(LEAF[i], LEAF[i + 1], round(t - i, 1))
        a = f.rng.uniform(-math.pi, 0) if f.rng.random() < .8 else f.rng.uniform(0, math.pi)
        s = size * f.rng.uniform(.7, 1.25)
        ca, sa = math.cos(a), math.sin(a)
        f.d.polygon([(x + ca * s * u - sa * s * v, y + sa * s * u + ca * s * v) for u, v in ((-.6, 0), (-.1, .36), (.8, 0), (-.1, -.36))], fill=c)


def hedge(seed, flower):
    f = Face(W, W, LEAF[1], seed)
    tone = lambda x, y: (1.0 if x * .8 + y < W * .62 else .66 if x * .7 + y < W * 1.12 else .40) - .16 * y / W
    leaves(f, -10, -10, W + 10, W + 10, 560, 50, tone)
    if flower:
        for x, y in ((130, 140), (330, 110), (250, 270), (110, 350), (370, 360)):
            x, y = x + f.rng.uniform(-20, 20), y + f.rng.uniform(-20, 20)
            f.disc(x + 6, y + 9, 30, LEAF[0], 3)
            for k in range(5):
                a = k * 2 * math.pi / 5 + x
                f.disc(x + 18 * math.cos(a), y + 18 * math.sin(a), 15, flower if (math.cos(a) + math.sin(a)) < .4 else mix(flower, H("#7a5ab0"), .4), 2)
            f.disc(x, y, 9, H("#ffb43c"), 1)
    g = Face(W, FW, LEAF[0], seed + 1)
    leaves(g, -10, 0, W + 10, FW + 10, 300, 46, lambda x, y: .30 - .24 * y / FW - .1 * x / W, .09)
    shade(g, H("#7a80c0"), .4)

    def over(cell, mx, my, rng):
        o = Face(cell.width, cell.height, (0, 0, 0), seed + 5)
        o.im = cell
        o.d = ImageDraw.Draw(cell)
        for k in range(84):
            side = rng.integers(0, 4)
            t = rng.random()
            bh = W + FW
            x, y, l = ((mx + t * W, my + 4, .95 - .4 * t), (mx + 4, my + t * bh, .85 - .7 * t), (mx + W - 4, my + t * bh, .42 - .3 * t),
                       (mx + t * W, my + W + rng.uniform(-6, 26), .8 - .45 * t))[side]
            i = float(np.clip(l + rng.normal(0, .1), 0, 1)) * 3.99
            c = mix(LEAF[int(i)], LEAF[int(i) + 1], i % 1)
            a = {0: -math.pi / 2, 1: math.pi, 2: 0, 3: math.pi / 2}[int(side)] + rng.normal(0, .6)
            s = 40 * rng.uniform(.7, 1.2)
            ca, sa = math.cos(a), math.sin(a)
            p = [(x + ca * s * u - sa * s * v, y + sa * s * u + ca * s * v) for u, v in ((-.6, 0), (-.1, .38), (.85, 0), (-.1, -.38))]
            o.d.line(p + [p[0]], fill=INKG, width=9)
            o.d.polygon(p, fill=c)
    return compose(f, g, INKG, H("#dff08a"), over, seed)


def stone(seed):
    S, SL, SD = H("#7d8894"), H("#e8e2c4"), H("#34345c")
    f = Face(W, W, S, seed)
    f.poly([(0, 0), (W, 0), (W * .82, W * .24), (W * .2, W * .2)], mix(S, SL, .45)).poly([(0, 0), (W * .2, W * .2), (W * .16, W * .8), (0, W)], mix(S, SL, .3))
    f.poly([(W, 0), (W, W), (W * .8, W * .8), (W * .82, W * .24)], mix(S, SD, .5)).poly([(0, W), (W * .16, W * .8), (W * .8, W * .8), (W, W)], mix(S, SD, .35))
    light(f, SL, SD, .55)
    f.brush()
    f.stroke([(330, 60), (300, 150), (340, 215), (318, 280)], SD, 11).stroke([(343, 218), (330, 285)], SL, 6)
    f.stroke([(80, 120), (150, 78)], H("#fff6dc"), 10)
    g = Face(W, FW, S, seed + 1)
    g.poly([(0, 0), (190, 0), (150, FW), (0, FW)], mix(S, SL, .2)).poly([(330, 0), (W, 0), (W, FW), (365, FW)], mix(S, SD, .4))
    g.brush((60, 30))
    g.stroke([(190, 0), (165, 90), (178, FW)], SD, 11)
    shade(g, H("#6e74b8"), .68, (26, 44, 24))
    def over(cell, mx, my, rng):
        # grass on its back edge, moss hanging over the front
        d = ImageDraw.Draw(cell)
        for k in range(24):
            t = k / 23
            x, y = mx + 70 + t * 330, my + 130 + 40 * math.sin(k * 1.7)
            h = rng.uniform(80, 150)
            dx = rng.normal((t - .5) * 90, 18)
            i = float(np.clip(.95 - .6 * t + rng.normal(0, .12), 0, 1)) * 3.99
            c = mix(LEAF[int(i)], LEAF[int(i) + 1], i % 1)
            p = [(x - 24, y), (x + dx * .5 - 12, y - h * .55), (x + dx, y - h), (x + dx * .5 + 16, y - h * .5), (x + 24, y)]
            d.line(p, fill=INKG, width=9)
            d.polygon(p, fill=c)
    def moss(cell, mx, my, rng):
        over(cell, mx, my, rng)
        d = ImageDraw.Draw(cell)
        for k in range(30):
            x, y = mx + 50 + rng.uniform(0, 370), my + 120 + rng.uniform(0, 56)
            a, s = rng.uniform(.3, 2.8), rng.uniform(26, 46)
            ca, sa = math.cos(a), math.sin(a)
            i = float(np.clip(.62 - .5 * (x - mx) / W + rng.normal(0, .08), 0, 1)) * 3.99
            d.polygon([(x + ca * s * u - sa * s * v, y + sa * s * u + ca * s * v) for u, v in ((-.6, 0), (-.1, .4), (.8, 0), (-.1, -.4))], fill=mix(LEAF[int(i)], LEAF[int(i) + 1], i % 1))
    return compose(f, g, H("#1a1a33"), SL, moss, seed, 20)


def straw():
    S, SL, SD = H("#d99a34"), H("#ffe58c"), H("#7a3440")
    def bale(w, h, seed, L, n):
        f = Face(w, h, S, seed)
        light(f, SL, SD, L)
        f.brush((64, 36), .09, 9, 40, .1)
        base = np.asarray(f.im).copy()
        for _ in range(n // 2):
            x, y = f.rng.uniform(0, w), f.rng.uniform(0, h)
            a, l = f.rng.normal(0, .45), f.rng.uniform(30, 90)
            c = tuple(int(v) for v in base[int(y), int(x)])
            f.stroke([(x, y), (x + l * math.cos(a), y + l * math.sin(a))], mix(c, SL if f.rng.random() < .55 else SD, f.rng.uniform(.25, .6)), 11, 1)
        return f
    f, g = bale(W, W, 41, .9, 130), bale(W, FC, 42, .5, 60)
    shade(g, H("#94589c"), .58, (40, 20, 6))
    R, RL = H("#8a2f3a"), H("#f0705a")
    for x in (128, 322):
        f.rect(x - 2, 0, x + 44, W, INKC, 2).rect(x + 4, 0, x + 34, W, R, 2).stroke([(x + 11, 6), (x + 11, W * .7)], RL, 8)
        g.rect(x - 2, 0, x + 44, FC, INKC, 2).rect(x + 4, 0, x + 34, FC, mix(R, INKC, .35), 2)
    return compose(f, g, INKC, H("#fff0b0"), seed=7)


def m_crate():
    f = planks(W, W, 31, 4, (WOOD, WOOD_L, WOOD_D), False)
    f.poly([(60, 20), (120, 20), (430, 420), (420, 460), (360, 460), (52, 70)], INKC, 3).poly([(70, 30), (112, 30), (420, 428), (412, 450), (368, 450), (62, 66)], mix(WOOD, WOOD_L, .35), 3)
    f.stroke([(84, 40), (330, 360)], WOOD_L, 9)
    straps(f, (BRASS, BRASS_L, BRASS_D), 80)
    g = planks(W, FC, 32, 2, (WOOD, mix(WOOD, WOOD_L, .5), WOOD_D), False, .5)
    shade(g, H("#8a5aa0"), .6, (44, 20, 10))
    for x in (0, W - 54):
        g.rect(x, 0, x + 54, FC, mix(WOOD, WOOD_D, .4), 2)
        g.stroke([(x + (54 if x == 0 else 0), 0), (x + (54 if x == 0 else 0), FC)], INKC, 9)
        rivet(g, x + 27, 46, 9); rivet(g, x + 27, FC - 44, 9)
    return compose(f, g, INKC, H("#ffe0a0"), seed=6)


def m_things():
    def daisies(f, m):
        f.rect(0, 0, 480, 480, INKG)
        for x, y, r in ((130, 290, 1), (250, 160, 1.1), (360, 310, .95)):
            for w, dr in ((16, 1), (0, 0)):
                for k in range(8):
                    a = k * math.pi / 4
                    px, py, q = x + 58 * r * math.cos(a), y + 58 * r * math.sin(a), 30 * r + w
                    if dr: m.ellipse([px - q, py - q, px + q, py + q], fill=255)
                    else: f.disc(px, py, 28 * r, H("#fff8e6") if math.cos(a) + math.sin(a) < .5 else H("#b3a7dc"), 2)
            m.ellipse([x - 50, y - 50, x + 50, y + 50], fill=255)
            f.disc(x, y, 30 * r, H("#c86a20"), 2).disc(x - 6, y - 7, 20 * r, H("#ffc33f"), 2)
    def grass(f, m):
        f.rect(0, 0, 480, 480, INKG)
        for k, (dx, h) in enumerate(((-150, 230), (150, 220), (-85, 320), (95, 310), (5, 380))):
            p = [(240 + dx * .25 - 34, 420), (240 + dx, 420 - h), (240 + dx * .25 + 34, 420)]
            m.line(p + [p[0]], fill=255, width=26); m.polygon(p, fill=255)
            f.poly(p, LEAF[1 + (k + 1) // 2] if k < 4 else LEAF[3], 2).poly([p[0], p[1], (240 + dx * .3, 420)], LEAF[2 + k // 2] if k < 4 else LEAF[4], 2)
    def shroom(f, m):
        f.rect(0, 0, 480, 480, H("#2a1024"))
        cap = [(60, 270), (90, 150), (180, 70), (290, 65), (385, 140), (420, 270), (330, 300), (150, 300)]
        stem = [(180, 280), (300, 280), (322, 420), (165, 420)]
        for p in (cap, stem):
            m.polygon(p, fill=255); m.line(p + p[:1], fill=255, width=30, joint="curve")
        f.poly(stem, H("#a58cae")).poly([(180, 280), (235, 280), (225, 420), (165, 420)], H("#f6e2c4"))
        f.poly(cap, H("#a02348")).poly([(60, 270), (90, 150), (180, 70), (290, 65), (330, 110), (240, 190), (200, 290), (150, 300)], H("#e8453c")).poly([(100, 200), (120, 140), (190, 90), (220, 95), (150, 160)], H("#ff9a6a"))
        for x, y, r in ((170, 200, 30), (290, 140, 26), (320, 235, 22)):
            f.disc(x, y, r, H("#fff0d8"), 2)
    def pebbles(f, m):
        f.rect(0, 0, 480, 480, H("#1a1a33"))
        for x, y, r, s in ((170, 280, 115, .72), (320, 230, 82, .74), (300, 350, 58, .7)):
            m.ellipse([x - r - 14, y - r * s - 14, x + r + 14, y + r * s + 14], fill=255)
            f.disc(x, y, r, H("#5a6488"), 4, r * s).disc(x - r * .12, y - r * .14, r * .8, H("#929ca4"), 4, r * s * .75).disc(x - r * .28, y - r * .26, r * .42, H("#e8e2c4"), 3, r * s * .36)
    return [thing(t, 80 + k) for k, t in enumerate((daisies, grass, shroom, pebbles))]


def workshop():
    return [small(b) for b in (w_wall0(), w_wall1(), w_wall2(), w_crate0(), w_crate1())] + w_things()


def meadow():
    return [small(b) for b in (hedge(101, None), hedge(104, H("#fff4ea")), stone(107), m_crate(), straw())] + m_things()


WHITE = (255, 255, 255)


def leaf(d, x, y, a, s, col, ink=None, wide=.4):
    ca, sa = math.cos(a), math.sin(a)
    p = [(x + ca * s * u - sa * s * v, y + sa * s * u + ca * s * v) for u, v in ((-.55, 0), (-.1, wide), (.85, 0), (-.1, -wide))]
    if ink:
        d.line(p + [p[0], p[1]], fill=ink, width=10)
    d.polygon(p, fill=col)


def leafcol(t):
    i = float(np.clip(t, 0, 1)) * 3.99
    return mix(LEAF[int(i)], LEAF[int(i) + 1], i % 1)


# ---------------------------------------------------------------- frost
INKF = H("#16244e")


def ice(cols, seed, crack):
    B, L, D = cols
    f = Face(W, W, B, seed)
    f.poly([(0, 0), (W, 0), (W * .8, W * .2), (W * .2, W * .2)], mix(B, L, .7)).poly([(0, 0), (W * .2, W * .2), (W * .2, W * .8), (0, W)], mix(B, L, .45))
    f.poly([(W, 0), (W, W), (W * .8, W * .8), (W * .8, W * .2)], mix(B, D, .5)).poly([(0, W), (W * .2, W * .8), (W * .8, W * .8), (W, W)], mix(B, D, .35))
    light(f, L, D, .8)
    f.brush()
    for q in ([(120, 340), (300, 130), (350, 130), (150, 370)], [(210, 372), (366, 190), (382, 200), (240, 380)]):
        f.poly(q, mix(L, B, .25), 4)
    f.stroke([(98, 100), (380, 98)], L, 10).stroke([(98, 102), (97, 300)], L, 9)
    f.stroke([(384, 180), (384, 384), (200, 385)], D, 8)
    g = Face(W, FW, mix(B, D, .35), seed + 1)
    g.poly([(0, 0), (170, 0), (90, FW), (0, FW)], B).poly([(300, 0), (W, 0), (W, FW), (380, FW)], mix(B, D, .7))
    g.brush((60, 30))
    g.poly([(60, 20), (104, 20), (66, FW - 24), (22, FW - 24)], mix(B, L, .6)).poly([(128, 20), (142, 20), (104, FW - 24), (90, FW - 24)], mix(B, L, .5))
    shade(g, H("#7a7cd0"), .5, (10, 50, 60))
    if crack:
        for k, (pts, w) in enumerate((([(0, 250), (90, 205), (150, 262), (240, 190), (300, 235), (400, 160), (480, 190)], 13), ([(150, 262), (175, 340), (150, 400)], 8), ([(300, 235), (330, 320), (400, 350)], 8), ([(240, 190), (225, 110)], 7))):
            f.stroke([(x + 5, y + 8) for x, y in pts], D, w + 9)
            f.stroke(pts, H("#7df3ff"), w + 5).stroke(pts, WHITE, w * .55)
        f.glow(240, 220, 250, H("#3fd0ff"), .5, 150)
        g.stroke([(0, 90), (120, 120), (210, 70), (330, 118), (480, 80)], H("#7df3ff"), 12).stroke([(0, 90), (120, 120), (210, 70), (330, 118), (480, 80)], WHITE, 6)
        g.glow(230, 95, 230, H("#3fd0ff"), .45, 90)
    return compose(f, g, INKF, H("#f4ffff"), seed=seed, cut=16, bounce=H("#8fe9ff"))


def snow():
    S, L, D = H("#c9d6f0"), H("#fffaf0"), H("#7484c4")
    f = Face(W, W, S, 205)
    f.poly([(0, 0), (W, 0), (W, W * .3), (W * .55, W * .5), (W * .3, W * .86), (0, W)], mix(S, L, .75), 6)
    f.poly([(W, W * .5), (W, W), (W * .3, W), (W * .6, W * .8)], mix(S, D, .45), 6)
    f.poly([(W * .42, W * .66), (W * .6, W * .5), (W * .86, W * .56), (W * .8, W * .72), (W * .55, W * .8)], mix(S, L, .5), 5)
    light(f, L, D, .5)
    f.brush()
    f.stroke([(W * .42, W * .7), (W * .56, W * .83), (W * .82, W * .75)], mix(S, D, .7), 10)
    g = Face(W, FW, mix(S, D, .55), 206)
    g.brush((60, 30))
    shade(g, H("#8a88d4"), .4)
    x = 14
    while x < W - 40:
        w, h = g.rng.uniform(44, 70), g.rng.uniform(.6, .95) * FW
        p = [(x, 20), (x + w, 20), (x + w / 2, h)]
        g.poly([(a + 7, b + 6) for a, b in p], INKF, 1).poly(p, H("#8fd4f2"), 1).poly([p[0], (x + w * .5, 20), p[2]], H("#eafcff"), 1)
        x += w + g.rng.uniform(4, 16)
    lip = [(0, 0), (W, 0)] + [(x, 44 + 14 * math.sin(x / 38)) for x in range(W, -1, -20)]
    g.poly([(a, b + 9 if b else 0) for a, b in lip], mix(D, INKF, .2), 1).poly(lip, mix(S, L, .5), 1)
    return compose(f, g, INKF, WHITE, seed=207, cut=24, bounce=H("#8fe9ff"))


def bow(f, cx, cy, s, cols):
    B, L, D = cols
    for sgn in (-1, 1):
        tail = [(cx, cy), (cx + sgn * .5 * s, cy + .95 * s), (cx + sgn * .72 * s, cy + .72 * s), (cx + sgn * .98 * s, cy + .8 * s), (cx + sgn * .2 * s, cy)]
        loop = [(cx, cy), (cx + sgn * .55 * s, cy - .72 * s), (cx + sgn * 1.12 * s, cy - .6 * s), (cx + sgn * 1.18 * s, cy + .12 * s), (cx + sgn * .62 * s, cy + .3 * s)]
        for p, c in ((tail, mix(B, D, .45)), (loop, B if sgn < 0 else mix(B, D, .25))):
            f.d.line(p + p[:2], fill=INKC, width=22, joint="curve")
            f.poly(p, c, 2)
        f.poly([(cx + sgn * .1 * s, cy - .06 * s), (cx + sgn * .56 * s, cy - .58 * s), (cx + sgn * .98 * s, cy - .5 * s), (cx + sgn * .6 * s, cy - .3 * s)], L if sgn < 0 else mix(L, B, .4), 3)
        f.poly([(cx + sgn * .35 * s, cy), (cx + sgn * 1.0 * s, cy - .22 * s), (cx + sgn * 1.04 * s, cy + .08 * s), (cx + sgn * .62 * s, cy + .2 * s)], D, 3)
    f.disc(cx, cy, .3 * s, INKC, 1).disc(cx, cy, .23 * s, B, 2).disc(cx - .05 * s, cy - .07 * s, .12 * s, L, 1)


def gift(paper, rib, seed):
    B, L, D = paper
    R, RL, RD = rib
    f = Face(W, W, B, seed)
    light(f, L, D, .9)
    f.brush()
    for k in range(9):
        x, y = 60 + (k * 173) % 400, 50 + (k * 97) % 390
        for a in (0, 1.05, 2.1):
            f.stroke([(x - 22 * math.cos(a), y - 22 * math.sin(a)), (x + 22 * math.cos(a), y + 22 * math.sin(a))], mix(B, L, .75), 7, 1)
    def band(g, v, k, h):
        for a, b, c in ((-50, 50, INKC), (-38, 38, mix(R, INKC, k)), (-30, -6, mix(RL, INKC, k)), (18, 38, mix(RD, INKC, k))):
            g.rect(*((240 + a, 0, 240 + b, h) if v else (0, 240 + a, W, 240 + b)), c, 2)
    band(f, False, 0, W); band(f, True, 0, W)
    bow(f, W / 2, W / 2 - 6, 128, rib)
    g = Face(W, FC, mix(B, D, .3), seed + 1)
    g.brush((60, 30))
    shade(g, H("#8a5ab4"), .55, (30, 14, 34))
    g.stroke([(0, 46), (W, 46)], INKC, 12).stroke([(8, 34), (W * .7, 34)], mix(B, L, .4), 7)
    band(g, True, .3, FC)
    return compose(f, g, INKC, H("#fff0c8"), seed=seed, bounce=H("#6fc4e8"))


def f_things():
    def heap(f, m):
        m.ellipse([50, 120, 430, 390], fill=255); f.rect(0, 0, 480, 480, INKF).disc(240, 255, 172, H("#a9bae6"), 5, 116).disc(215, 235, 130, H("#fffaf0"), 6, 80)
    def flake(f, m):
        f.rect(0, 0, 480, 480, H("#2f6fc4"))
        segs = []
        for k in range(6):
            a = k * math.pi / 3 + math.pi / 6
            e = lambda r, b=a: (240 + r * math.cos(b), 240 + r * math.sin(b))
            segs.append((e(0), e(200)))
            for s in (-.38, .38):
                segs.append((e(105), e(170, a + s)))
        for p, q in segs:
            m.line([p, q], fill=255, width=50); m.ellipse([q[0] - 25, q[1] - 25, q[0] + 25, q[1] + 25], fill=255)
        for p, q in segs:
            f.stroke([p, q], H("#dffaff") if q[0] + q[1] < 500 else H("#8fd8f6"), 34, 1)
    def cone(f, m):
        def l(d):
            for r in range(8):
                y = 92 + r * 42; half = 118 * math.sin(math.pi * (r + 1.6) / 10.4); n = 3 + (r % 2)
                for k in sorted(range(n), key=lambda q: -abs(q - (n - 1) / 2)):
                    x = 240 + (k - (n - 1) / 2) * half * 2 / n; w = half / n * 1.5
                    t = .95 - (x - 120) / 300 - r * .04
                    p = [(x - w, y - 8), (x - w * .5, y - 40), (x + w * .5, y - 40), (x + w, y - 8), (x, y + 42)]
                    d.polygon(p, fill=mix(WOOD_D, WOOD_L, float(np.clip(t, 0, 1)) * .85)); d.line(p + [p[0]], fill=INKC, width=11, joint="curve")
        on_ink(f, m, l)
    def gem(f, m):
        p = [(240, 40), (360, 200), (240, 440), (120, 200)]
        m.polygon(p, fill=255); m.line(p + p[:2], fill=255, width=30)
        f.rect(0, 0, 480, 480, INKF).poly(p, H("#3f86dc")).poly([p[0], (240, 440), p[3]], H("#9fe4ff")).poly([p[0], (270, 200), (215, 210), p[3]], WHITE)
    return [thing(t, 220 + k) for k, t in enumerate((heap, flake, cone, gem))]


def frost():
    A = (H("#52b4dc"), H("#e6ffff"), H("#2c62b4")); S = (H("#3f62c8"), H("#b4d4ff"), H("#2a2478"))
    return [small(b) for b in (ice(A, 201, False), snow(), ice(S, 203, True),
            gift((H("#c42a48"), H("#ff9a86"), H("#5e1450")), (H("#e0a02c"), H("#fff0a8"), H("#8a4426")), 211),
            gift((H("#1f8a6c"), H("#a8f0b0"), H("#143a5c")), (H("#d23a40"), H("#ffa890"), H("#6e1844")), 213))] + f_things()


# ---------------------------------------------------------------- volcano
INKL = H("#120a1c")
ROCK, ROCK_L, ROCK_D = H("#46365e"), H("#a893b8"), H("#1c1232")
HOT, WARM, DEEP = H("#fff0a0"), H("#ff8a30"), H("#d42a3c")


def rock(w, h, seed, cuts, L=.85):
    f = Face(w, h, ROCK, seed)
    for p, t in cuts:
        f.poly([(x * w, y * h) for x, y in p], mix(ROCK, ROCK_L if t > 0 else ROCK_D, abs(t)), 5)
    light(f, ROCK_L, ROCK_D, L)
    return f.brush()


SLABS = [([(0, 0), (.45, 0), (.38, .4), (0, .5)], .35), ([(.45, 0), (1, 0), (1, .36), (.62, .44), (.38, .4)], .12),
         ([(0, .5), (.38, .4), (.46, .72), (.3, 1), (0, 1)], -.15), ([(.62, .44), (1, .36), (1, 1), (.7, 1), (.46, .72)], -.4)]


def veins(f, lines, k=1.0):
    for pts, w in lines:
        f.stroke(pts, INKL, w + 16, 3)
    for pts, w in lines:
        f.stroke(pts, DEEP, w + 6, 2).stroke(pts, WARM, w, 2)
    for pts, w in lines:
        f.stroke(pts, HOT, w * .45, 1)
    for pts, w in lines:
        for x, y in pts[1:-1]:
            f.glow(x, y, 150 * k, H("#ff5a20"), .5)


def l_wall0():
    f = rock(W, W, 301, SLABS)
    veins(f, [([(215, -5), (182, 192), (222, 345), (145, 485)], 24), ([(182, 192), (0, 240)], 18), ([(182, 192), (300, 212), (485, 172)], 22), ([(222, 345), (300, 212)], 14)])
    g = rock(W, FW, 302, [([(0, 0), (.3, 0), (.36, 1), (0, 1)], .2), ([(.66, 0), (1, 0), (1, 1), (.7, 1)], -.4)], .4)
    shade(g, H("#7a5ac0"), .5)
    veins(g, [([(145, -5), (168, 90), (150, 205)], 20), ([(168, 90), (330, 120), (345, 205)], 15)], .8)
    return compose(f, g, INKL, H("#d8c4e8"), seed=303, cut=18, bounce=H("#ff7a3a"))


def l_wall1():
    f = rock(W, W, 304, SLABS)
    f.disc(246, 254, 164, INKL, 6).disc(240, 244, 150, mix(ROCK, ROCK_D, .4), 7).disc(242, 250, 126, INKL, 5)
    f.disc(244, 254, 114, DEEP, 4).disc(240, 248, 94, WARM, 7).disc(228, 236, 58, HOT, 8)
    for x, y, r in ((290, 292, 20), (190, 300, 15), (300, 210, 13)):
        f.disc(x, y, r + 5, DEEP, 1).disc(x - 2, y - 3, r, HOT, 1)
    f.stroke([(110, 200), (150, 125), (230, 96)], ROCK_L, 11)
    f.glow(240, 248, 270, H("#ff5a20"), .55)
    g = rock(W, FW, 305, [([(.55, 0), (1, 0), (1, 1), (.7, 1)], -.4)], .4)
    shade(g, H("#7a5ac0"), .5)
    for x, w, h in ((250, 62, 150), (322, 36, 96), (196, 26, 70)):
        g.poly([(x - w / 2 - 8, 0), (x + w / 2 + 8, 0), (x + w / 2 + 4, h), (x, h + 20), (x - w / 2 - 4, h)], INKL, 2).poly([(x - w / 2, 0), (x + w / 2, 0), (x + w / 2 - 3, h - 6), (x, h + 8), (x - w / 2 + 3, h - 6)], DEEP, 2)
        g.poly([(x - w / 2, 0), (x + w * .28, 0), (x + w * .1, h * .8), (x - w * .3, h * .85)], WARM, 2).stroke([(x - w * .18, 2), (x - w * .15, h * .7)], HOT, w * .24)
    g.glow(260, 40, 210, H("#ff5a20"), .55, 150)
    return compose(f, g, INKL, H("#d8c4e8"), seed=306, cut=18, bounce=H("#ff7a3a"))


def l_wall2():
    f = rock(W, W, 307, SLABS)
    C, CL, CD = H("#a83ad8"), H("#ffb8f4"), H("#4a1a8a")
    f.glow(240, 270, 240, H("#c03aff"), .55)
    for a, l, w in ((-150, 150, 44), (-30, 160, 46), (-122, 235, 58), (-58, 240, 58), (-90, 300, 66)):
        r = math.radians(a); ux, uy = math.cos(r), math.sin(r); vx, vy = -uy, ux
        bx, by = 240 + ux * 10, 372
        P = lambda u, v: (bx + ux * u + vx * v, by + uy * u + vy * v)
        p = [P(0, -w * .5), P(l * .7, -w * .62), P(l, 0), P(l * .7, w * .62), P(0, w * .5)]
        f.d.line(p + p[:2], fill=INKL, width=22, joint="curve")
        lit_neg = (-vx - vy) < 0
        f.poly(p, C, 2).poly([P(0, -w * .5), P(l * .7, -w * .62), P(l, 0), P(l * .66, -w * .1), P(0, 0)] if lit_neg else [P(0, w * .5), P(l * .7, w * .62), P(l, 0), P(l * .66, w * .1), P(0, 0)], CL, 2)
        f.poly([P(0, w * .5), P(l * .7, w * .62), P(l * .66, w * .2), P(0, w * .12)] if lit_neg else [P(0, -w * .5), P(l * .7, -w * .62), P(l * .66, -w * .2), P(0, -w * .12)], CD, 2)
    f.poly([(120, 372), (180, 352), (300, 350), (366, 376), (340, 410), (150, 412)], mix(ROCK, ROCK_D, .5), 5)
    g = rock(W, FW, 308, [([(0, 0), (.4, 0), (.3, 1), (0, 1)], .2), ([(.6, 0), (1, 0), (1, 1), (.72, 1)], -.45)], .4)
    g.stroke([(192, 0), (150, 95), (160, 198)], INKL, 12).stroke([(300, 0), (330, 80), (346, 198)], INKL, 11)
    shade(g, H("#7a5ac0"), .55, (40, 10, 60))
    return compose(f, g, INKL, H("#e8c8f8"), seed=309, cut=18, bounce=H("#c86aff"))


def l_crate0():
    f = Face(W, W, INKC, 311)
    pts = sorted([(100 + 70 * (k % 5) + f.rng.uniform(-14, 14), 105 + 66 * (k // 5) + f.rng.uniform(-14, 14)) for k in range(25)], key=lambda p: p[1])
    for x, y in pts:
        r = f.rng.uniform(40, 54)
        p = [(x + r * f.rng.uniform(.82, 1.1) * math.cos(t), y + r * f.rng.uniform(.82, 1.1) * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 7)[:-1] + .3]
        t = 1 - (x + y) / 900
        f.d.line(p + p[:2], fill=INKC, width=14); f.poly(p, mix(H("#b8401c"), H("#ff9a2c"), t), 1)
        f.poly([(x, y), p[2], p[3], p[4]], mix(H("#ff9a2c"), H("#fff09a"), t), 2)
    f.glow(220, 220, 250, H("#ff8a20"), .4)
    b = 66
    for k, r in enumerate(((0, 0, W, b), (0, 0, b, W), (W - b, 0, W, W), (0, W - b, W, W))):
        f.rect(*r, mix(WOOD, (WOOD_L, WOOD_L, WOOD_D, WOOD_D)[k], .4), 2)
    f.stroke([(b, b), (W - b, b)], INKC, 14).stroke([(b, b), (b, W - b)], INKC, 14).stroke([(W - b, b), (W - b, W - b)], INKC, 12).stroke([(b, W - b), (W - b, W - b)], INKC, 12)
    straps(f, (BRASS, BRASS_L, BRASS_D), 74)
    g = planks(W, FC, 312, 2, (WOOD, mix(WOOD, WOOD_L, .5), WOOD_D), False, .5)
    shade(g, H("#8a5aa0"), .55, (60, 24, 6))
    for x in (0, W - 54):
        g.rect(x, 0, x + 54, FC, mix(BRASS, BRASS_D, .45), 2)
        g.stroke([(x + (54 if x == 0 else 0), 0), (x + (54 if x == 0 else 0), FC)], INKC, 9)
        rivet(g, x + 27, 46, 9); rivet(g, x + 27, FC - 44, 9)
    return compose(f, g, INKC, H("#ffe0a0"), seed=313, bounce=H("#ff8a4a"))


def l_crate1():
    C, CL, CD = H("#c87440"), H("#ffdca4"), H("#6a2a48")
    f = Face(W, W, C, 314)
    light(f, CL, CD, .9)
    f.brush()
    i = 60
    f.stroke([(i, i), (W - i, i)], INKC, 11).stroke([(i, i), (i, W - i)], INKC, 11).stroke([(i, W - i), (W - i, W - i)], CL, 9).stroke([(W - i, i), (W - i, W - i)], mix(C, CL, .5), 8)
    p = [(240, 92), (292, 170), (340, 210), (346, 300), (300, 368), (240, 384), (180, 368), (136, 306), (142, 226), (184, 246), (196, 160)]
    f.d.line(p + p[:2], fill=INKC, width=26, joint="curve")
    f.poly(p, H("#6e3040"), 2).poly([(236, 160), (276, 230), (306, 290), (270, 362), (210, 362), (176, 312), (186, 268), (216, 282)], H("#4a1e34"), 3)
    f.stroke([(200, 176), (190, 262), (148, 238), (144, 306), (184, 366)], CL, 9)
    for x in (30, W - 30):
        for y in (30, W - 30):
            rivet(f, x, y, 12, (C, CL, CD))
    f.stroke([(90, 190), (130, 108)], H("#fff0d0"), 10)
    g = Face(W, FC, mix(C, CD, .25), 315)
    g.brush((60, 30))
    for x in (120, 240, 360):
        g.rect(x - 22, 18, x + 22, FC - 18, INKC, 2).rect(x - 14, 24, x + 14, FC - 24, C, 2).stroke([(x - 8, 28), (x - 8, FC - 30)], CL, 8)
    shade(g, H("#8a4a98"), .58, (50, 18, 8))
    for x in (34, W - 34):
        rivet(g, x, 46, 10, (C, CL, CD)); rivet(g, x, FC - 44, 10, (C, CL, CD))
    return compose(f, g, INKC, H("#fff0c8"), seed=316, bounce=H("#ff8a4a"))


def l_things():
    def ember(f, m):
        p = [(240, 40), (350, 230), (330, 380), (240, 440), (150, 380), (130, 230)]
        m.polygon(p, fill=255); f.rect(0, 0, 480, 480, INKC).poly([(240 + (x - 240) * .85, 250 + (y - 250) * .87) for x, y in p], DEEP).poly([(240, 120), (290, 290), (240, 390), (180, 330)], WARM)
    def ash(f, m):
        p = [(40, 330), (110, 220), (190, 190), (250, 110), (330, 190), (400, 240), (445, 330), (330, 385), (140, 380)]
        m.polygon(wob(p, 5, f.rng), fill=255); f.rect(0, 0, 480, 480, INKL).poly([(240 + (x - 240) * .9, 260 + (y - 260) * .88) for x, y in p], H("#5e5268")).poly([(90, 300), (190, 210), (248, 140), (262, 240), (190, 320)], H("#a89cae"))
        for x, y in ((300, 300), (210, 345), (350, 330)): f.disc(x, y, 11, WARM, 1)
    def stones(f, m):
        f.rect(0, 0, 480, 480, INKL)
        for x, y, r, s in ((170, 280, 115, .72), (320, 230, 82, .74), (300, 350, 58, .7)):
            m.ellipse([x - r - 14, y - r * s - 14, x + r + 14, y + r * s + 14], fill=255)
            f.disc(x, y, r, H("#4a3a5e"), 4, r * s).disc(x - r * .12, y - r * .14, r * .8, H("#8a7690"), 4, r * s * .75).disc(x - r * .28, y - r * .26, r * .42, H("#e8cdb8"), 3, r * s * .36)
    def gem(f, m):
        p = [(240, 40), (340, 130), (340, 330), (240, 440), (140, 330), (140, 130)]
        m.polygon(p, fill=255); m.line(p + p[:2], fill=255, width=26); f.rect(0, 0, 480, 480, INKC).poly(p, H("#c8481c")).poly([p[0], (240, 440), p[4], p[5]], H("#ff9a2c")).poly([p[0], (215, 160), p[5]], HOT)
    return [thing(t, 330 + k) for k, t in enumerate((ember, ash, stones, gem))]


def lava():
    return [small(b) for b in (l_wall0(), l_wall1(), l_wall2(), l_crate0(), l_crate1())] + l_things()


# ---------------------------------------------------------------- jungle
INKJ = H("#14202c")
TS, TS_L, TS_D = H("#74887a"), H("#ece4b4"), H("#2c3c5a")


def temple(seed):
    f = Face(W, W, TS, seed)
    f.poly([(0, 0), (W, 0), (W * .84, W * .16), (W * .16, W * .16)], mix(TS, TS_L, .55)).poly([(0, 0), (W * .16, W * .16), (W * .16, W * .84), (0, W)], mix(TS, TS_L, .35))
    f.poly([(W, 0), (W, W), (W * .84, W * .84), (W * .84, W * .16)], mix(TS, TS_D, .5)).poly([(0, W), (W * .16, W * .84), (W * .84, W * .84), (W, W)], mix(TS, TS_D, .4))
    light(f, TS_L, TS_D, .7)
    f.brush()
    q = 78
    f.stroke([(q, q), (W - q, q)], TS_D, 11).stroke([(q, q), (q, W - q)], TS_D, 11).stroke([(q, W - q), (W - q, W - q)], mix(TS, TS_L, .7), 9).stroke([(W - q, q), (W - q, W - q)], mix(TS, TS_L, .5), 8)
    for a, b in (((0, 170), (q, 176)), ((300, 0), (296, q)), ((W, 260), (W - q, 256)), ((190, W), (194, W - q))):
        f.stroke([a, b], INKJ, 11)
    return f


def temple_front(seed, face=False):
    g = Face(W, FW, mix(TS, TS_D, .15), seed)
    g.poly([(0, 0), (170, 0), (170, 96), (0, 96)], mix(TS, TS_L, .2)).poly([(320, 96), (W, 96), (W, FW), (320, FW)], mix(TS, TS_D, .4))
    g.brush((60, 30))
    if not face:
        g.stroke([(0, 98), (W, 98)], INKJ, 12)
        for a, b in (((165, 0), (165, 98)), ((350, 0), (350, 98)), ((80, 98), (80, FW)), ((262, 98), (262, FW))):
            g.stroke([a, b], INKJ, 11)
    shade(g, H("#6a78c0"), .6, (14, 46, 24))
    return g


def mossy(seed, vines=False, spots=((40, 40), (430, 430))):
    def over(cell, mx, my, rng):
        d = ImageDraw.Draw(cell)
        for sx, sy in spots:
            for k in range(34):
                x, y = mx + sx + rng.normal(0, 52), my + sy + rng.normal(0, 40)
                leaf(d, x, y, rng.uniform(0, 6.3), rng.uniform(26, 44), leafcol(.85 - .6 * (sx + sy) / 960 + rng.normal(0, .12)))
        if vines:
            for pts in ([(20, 60), (110, 100), (180, 40), (300, 90), (380, 30), (468, 90), (440, 220), (478, 330)], [(4, 180), (60, 280), (20, 400), (110, 480), (90, 600), (160, 660)], [(470, 420), (380, 470), (330, 560), (390, 640)]):
                n = 60
                xs = np.interp(np.linspace(0, len(pts) - 1, n), range(len(pts)), [p[0] for p in pts]); ys = np.interp(np.linspace(0, len(pts) - 1, n), range(len(pts)), [p[1] for p in pts])
                p = [(mx + x, my + y) for x, y in zip(xs, ys)]
                d.line(p, fill=INKG, width=26, joint="curve"); d.line(p, fill=LEAF[2], width=13, joint="curve")
                for k in range(3, n, 6):
                    x, y = p[k]
                    leaf(d, x, y, rng.uniform(0, 6.3), 58, leafcol(.95 - .8 * (x + y - mx - my) / 1000), INKG, .42)
            for x, y in ((180, 60), (60, 300), (400, 470)):
                x, y = x + mx, y + my
                for w, c in ((9, INKG), (0, None)):
                    for k in range(5):
                        a = k * 1.2566 + x
                        px, py, r = x + 24 * math.cos(a), y + 24 * math.sin(a), 20 + w
                        d.ellipse([px - r, py - r, px + r, py + r], fill=c or (H("#ffd0e0") if math.cos(a) + math.sin(a) < .4 else H("#c86aa8")))
                d.ellipse([x - 12, y - 12, x + 12, y + 12], fill=H("#ffcf4a"))
    return over


def j_wall0():
    f = temple(401)
    p = [(240 + (16 + 13.5 * t) * math.cos(t * 1.25), 240 + (16 + 13.5 * t) * math.sin(t * 1.25)) for t in np.linspace(0, 8.4, 40)]
    f.stroke([(x + 6, y + 8) for x, y in p], TS_L, 16, 1).stroke(p, INKJ, 20, 1)
    return compose(f, temple_front(402), INKJ, TS_L, mossy(403, spots=((36, 36), (440, 60), (30, 460))), 403, 18)


def j_wall1():
    return compose(temple(404), temple_front(405), INKJ, TS_L, mossy(406, True, ((440, 440),)), 406, 18)


def j_wall2():
    f = temple(407)
    f.poly([(150, 150), (330, 150), (330, 330), (150, 330)], mix(TS, TS_D, .3), 3).poly([(240, 150), (330, 240), (240, 330), (150, 240)], mix(TS, TS_L, .45), 3)
    f.stroke([(240, 150), (330, 240), (240, 330), (150, 240), (240, 150)], INKJ, 12, 1)
    f.disc(240, 240, 34, INKJ, 1).disc(240, 240, 25, H("#1fbf9c"), 1).disc(234, 233, 11, H("#d0fff0"), 1).glow(240, 240, 130, H("#30f0c0"), .5)
    g = temple_front(408, True)
    for x in (150, 330):
        g.poly([(x - 60, 40), (x + 60, 40), (x + 48, 92), (x - 48, 92)], INKJ, 2).poly([(x - 34, 54), (x + 34, 54), (x + 26, 82), (x - 26, 82)], H("#35e0b4"), 2).glow(x, 68, 90, H("#30f0c0"), .5)
    g.poly([(206, 60), (274, 60), (290, 118), (190, 118)], mix(TS, TS_L, .3), 2)
    g.poly([(70, 128), (410, 128), (384, 184), (96, 184)], INKJ, 2)
    for k in range(6):
        g.rect(112 + k * 44, 132, 146 + k * 44, 164, mix(TS_L, TS, .3), 2)
    return compose(f, g, INKJ, TS_L, mossy(409, spots=((40, 30), (450, 40))), 409, 18, H("#40d8b0"))


BAM, BAM_L, BAM_D = H("#d09a34"), H("#fff09a"), H("#74402c")


def poles(w, h, seed, n, vertical):
    f = Face(w, h, BAM, seed)
    s = (w if vertical else h) / n
    for i in range(n):
        for a, b, c in ((0, 1, mix(BAM, BAM_D, .25)), (.1, .6, BAM), (.18, .42, mix(BAM, BAM_L, .5))):
            f.rect(*((i * s + a * s, 0, i * s + b * s, h) if vertical else (0, i * s + a * s, w, i * s + b * s)), c, 2)
    light(f, BAM_L, BAM_D, .6)
    f.brush((40, 24, 16), .06, 6, 34)
    for i in range(n):
        for _ in range(1 if n < 4 and not vertical else 2):
            t = f.rng.uniform(.12, .88) * (h if vertical else w)
            f.stroke([(i * s + 6, t), (i * s + s - 6, t)] if vertical else [(t, i * s + 6), (t, i * s + s - 6)], BAM_D, 11, 1)
        if i: f.stroke([(i * s, 0), (i * s, h)] if vertical else [(0, i * s), (w, i * s)], INKC, 13, 1)
    return f


def j_crate0():
    f = poles(W, W, 411, 5, True)
    for y in (96, 384):
        f.rect(0, y - 34, W, y + 34, INKC, 2).rect(0, y - 24, W, y + 22, H("#8a5236"), 2).stroke([(8, y - 14), (W * .8, y - 14)], H("#e8a868"), 9)
    g = poles(W, FC, 412, 2, False)
    shade(g, H("#8a5aa0"), .55, (40, 24, 6))
    for x in (96, 384):
        g.rect(x - 30, 0, x + 30, FC, INKC, 2).rect(x - 20, 0, x + 20, FC, H("#6e3c34"), 2)
    return compose(f, g, INKC, H("#fff4b4"), seed=413)


def bigleaf(d, x0, y0, x1, y1, w, seed):
    ux, uy = (x1 - x0), (y1 - y0); L = math.hypot(ux, uy); ux, uy = ux / L, uy / L; vx, vy = -uy, ux
    out = [[], []]
    for s, sg in ((0, -1), (1, 1)):
        for t in np.linspace(0, 1, 15):
            q = w * math.sin(math.pi * min(1, t * .9 + .07)) * (1 if int(t * 14) % 2 else .72)
            out[s].append((x0 + ux * L * t + vx * q * sg, y0 + uy * L * t + vy * q * sg))
    p = out[0] + out[1][::-1]
    d.line(p + p[:2], fill=INKG, width=20, joint="curve")
    d.polygon(out[0] + [(x1, y1), (x0, y0)], fill=LEAF[3]); d.polygon(out[1] + [(x1, y1), (x0, y0)], fill=LEAF[1])
    for t in np.linspace(.18, .82, 5):
        a = (x0 + ux * L * t, y0 + uy * L * t)
        d.line([a, (a[0] + ux * 40 - vx * w * .62, a[1] + uy * 40 - vy * w * .62)], fill=LEAF[4], width=7)
        d.line([a, (a[0] + ux * 40 + vx * w * .62, a[1] + uy * 40 + vy * w * .62)], fill=LEAF[2], width=7)
    d.line([(x0 - ux * 20, y0 - uy * 20), (x1, y1)], fill=LEAF[4], width=10)


def j_crate1():
    f = planks(W, W, 414, 4, (WOOD, WOOD_L, WOOD_D), False)
    f.rect(0, 210, W, 268, INKC, 2).rect(0, 220, W, 256, H("#c8965a"), 2).stroke([(8, 228), (W * .8, 228)], H("#ffe2a8"), 9)
    straps(f, (BRASS, BRASS_L, BRASS_D), 70)
    bigleaf(f.d, 84, 392, 404, 88, 104, 1)
    g = planks(W, FC, 415, 2, (WOOD, mix(WOOD, WOOD_L, .5), WOOD_D), False, .5)
    shade(g, H("#8a5aa0"), .58, (40, 24, 10))
    for x in (0, W - 54):
        g.rect(x, 0, x + 54, FC, mix(BRASS, BRASS_D, .45), 2)
        g.stroke([(x + (54 if x == 0 else 0), 0), (x + (54 if x == 0 else 0), FC)], INKC, 9)
        rivet(g, x + 27, 46, 9); rivet(g, x + 27, FC - 44, 9)
    return compose(f, g, INKC, H("#ffe0a0"), seed=416)


def on_ink(f, m, layer):
    """What `layer` painted on the face from nothing, given an ink edge."""
    a = Image.new("RGBA", (480, 480), (0, 0, 0, 0)); layer(ImageDraw.Draw(a))
    al = a.getchannel("A").point(lambda v: 255 if v > 100 else 0)
    fat = al.filter(ImageFilter.MaxFilter(23))
    m.bitmap((0, 0), fat, fill=255)
    im = Image.new("RGB", (480, 480), INKG); im.paste(a.convert("RGB"), (0, 0), al)
    f.im, f.d = im, ImageDraw.Draw(im)


def j_things():
    def fern(f, m):
        def l(d):
            for k in (3, 4, 2, 5, 1, 6, 0, 7):
                a = k * math.pi / 4 + .3
                t = .74 - .5 * (math.cos(a) * .6 + math.sin(a) * .6)
                for sd, dt in ((1, -.2), (-1, .06)):
                    p = [(240, 240)]
                    for u in range(1, 8):
                        r, w = u * 27, 40 * math.sin(math.pi * min(1, u / 8 + .12))
                        for rr, q in ((r - 8, w), (r + 2, w * .45)):
                            p.append((240 + rr * math.cos(a) - sd * q * math.sin(a), 240 + rr * math.sin(a) + sd * q * math.cos(a)))
                    p.append((240 + 208 * math.cos(a), 240 + 208 * math.sin(a)))
                    d.polygon(p, fill=leafcol(t + dt))
        on_ink(f, m, l)
    def hibiscus(f, m):
        def l(d):
            for a in (.5, 3.7): leaf(d, 240 + 130 * math.cos(a), 240 + 130 * math.sin(a), a, 150, LEAF[2 if a < 1 else 3], None, .32)
            for k in range(5):
                a = k * 1.2566 - 1.4; x, y = 240 + 92 * math.cos(a), 240 + 92 * math.sin(a); t = .5 - .5 * (math.cos(a) + math.sin(a)) / 1.4
                d.polygon(wob([(x + 78 * math.cos(q), y + 78 * math.sin(q)) for q in np.linspace(0, 6.28, 12)[:-1]], 5, f.rng), fill=mix(H("#c43a6a"), H("#ffa05a"), t))
                d.line([(240, 240), (240 + 120 * math.cos(a), 240 + 120 * math.sin(a))], fill=H("#8a1e50"), width=12)
            d.ellipse([205, 205, 275, 275], fill=H("#8a1e50")); d.line([(240, 240), (310, 150)], fill=H("#ffe07a"), width=20); d.ellipse([292, 128, 332, 168], fill=H("#fff0a8"))
        on_ink(f, m, l)
    def shrooms(f, m):
        def l(d):
            for x, y, s in ((330, 300, .8), (140, 320, .72), (235, 210, 1.1)):
                d.polygon([(x - 34 * s, y), (x + 34 * s, y), (x + 44 * s, y + 130 * s), (x - 46 * s, y + 130 * s)], fill=H("#a58cae")); d.polygon([(x - 34 * s, y), (x, y), (x - 8 * s, y + 130 * s), (x - 46 * s, y + 130 * s)], fill=H("#f6e2c4"))
                c = [(x - 120 * s, y + 10 * s), (x - 92 * s, y - 76 * s), (x - 20 * s, y - 124 * s), (x + 60 * s, y - 104 * s), (x + 118 * s, y + 6 * s), (x, y + 34 * s)]
                d.polygon(c, fill=H("#a83a3a")); d.polygon(c[:3] + [(x + 30 * s, y - 90 * s), (x - 10 * s, y + 20 * s)], fill=H("#ff8a30")); d.polygon([c[1], c[2], (x - 40 * s, y - 60 * s)], fill=H("#ffd070"))
                for dx, dy, r in ((-40, -30, 15), (30, -62, 13), (62, -14, 12)): d.ellipse([x + (dx - r) * s, y + (dy - r) * s, x + (dx + r) * s, y + (dy + r) * s], fill=H("#fff0d8"))
        on_ink(f, m, l)
    def monstera(f, m):
        def l(d):
            body = [(240, 60), (330, 74), (410, 160), (330, 180), (426, 250), (330, 262), (380, 350), (290, 330), (250, 430), (205, 330), (110, 360), (160, 265), (56, 262), (150, 188), (70, 150), (160, 80)]
            d.polygon(body, fill=LEAF[1]); d.polygon(body[:1] + [(250, 430)] + body[9:], fill=LEAF[3])
            for a, b in (((120, 130), 150), ((90, 250), 235), ((150, 330), 300)): d.line([a, (244, b)], fill=LEAF[4], width=10)
            for a, b in (((370, 150), 150), ((390, 245), 235), ((340, 325), 300)): d.line([a, (246, b)], fill=LEAF[2], width=10)
            d.line([(240, 70), (250, 420)], fill=LEAF[4], width=14)
        on_ink(f, m, l)
    return [thing(t, 420 + k) for k, t in enumerate((fern, hibiscus, shrooms, monstera))]


def jungle():
    return [small(b) for b in (j_wall0(), j_wall1(), j_wall2(), j_crate0(), j_crate1())] + j_things()


# ---------------------------------------------------------------- lake
def lily(kind):
    def go(f, m):
        def pad(d, cx, cy, r, notch):
            n = 40
            for k, (rr, off, c) in enumerate(((1, 0, LEAF[1]), (.92, -.02, LEAF[2]))):
                p = [(cx + r * rr * math.cos(notch + .2 + t * 5.88) + r * off, cy + r * rr * math.sin(notch + .2 + t * 5.88) + r * off) for t in np.linspace(0, 1, n)] + [(cx, cy)]
                d.polygon(p, fill=c)
            d.polygon([(cx, cy)] + [(cx + r * .86 * math.cos(t), cy + r * .86 * math.sin(t)) for t in np.linspace(max(notch - 6.28 + .3, -3.5), -1.0, 14)], fill=LEAF[3])
            for t in np.linspace(.5, 5.8, 7):
                a = notch + t; d.line([(cx, cy), (cx + r * .8 * math.cos(a), cy + r * .8 * math.sin(a))], fill=LEAF[4] if math.cos(a) + math.sin(a) < 0 else LEAF[1], width=8)
        def flower(d, x, y, s, cs):
            for ring, n, r in ((0, 9, 1), (1, 7, .7), (2, 5, .42)):
                for k in range(n):
                    a = 2 * math.pi * k / n + ring * .4 - 1.57
                    c = mix(cs[1], cs[0], .5 - .5 * (math.cos(a) + math.sin(a)) / 1.42 + ring * .16)
                    c = tuple(min(255, v) for v in c)
                    leaf(d, x + s * r * .5 * math.cos(a), y + s * r * .5 * math.sin(a), a, s * r * .86, c, INKC if ring == 0 else mix(cs[1], INKC, .25), .3)
            d.ellipse([x - s * .17, y - s * .17, x + s * .17, y + s * .17], fill=H("#ffcf4a"))
        def l(d):
            pink, white = (H("#ffd4e0"), H("#c03a8a")), (H("#fffdf0"), H("#8f8fd0"))
            if kind == 0: pad(d, 165, 195, 135, -2.2); pad(d, 290, 285, 158, .6); flower(d, 262, 262, 122, pink)
            elif kind == 1: pad(d, 240, 240, 208, .9); flower(d, 205, 225, 118, white)
            elif kind == 2: pad(d, 150, 170, 118, -2.4); pad(d, 330, 200, 106, -.4); pad(d, 235, 335, 118, 1.6); leaf(d, 238, 238, -1.2, 92, H("#c03a8a"), INKC, .34); leaf(d, 232, 238, -1.6, 82, H("#ffa8cc"), None, .24)
            else: pad(d, 240, 240, 200, -.5)
        on_ink(f, m, l)
    return go


def lantern(seed, lotus):
    # paper lit from inside: brightest at its heart, amber towards the frame
    def paper(g, x0, y0, x1, y1):
        cx, cy, r = (x0 + x1) / 2, (y0 + y1) / 2, max(x1 - x0, y1 - y0)
        y, x = np.mgrid[0:g.h, 0:g.w].astype(np.float32)
        t = np.clip(np.hypot(x - cx, (y - cy)) / r / .78, 0, 1)[..., None]
        c = np.array(H("#fffef4"), np.float32) * (1 - t ** 2.2) + np.array(H("#ffd27c"), np.float32) * t ** 2.2
        px = np.asarray(g.im, np.float32).copy(); a, b, c0, d0 = int(y0), int(y1), int(x0), int(x1); px[a:b, c0:d0] = c[a:b, c0:d0]; g.put(px)
    F, FL = H("#5a2e2c"), H("#c87a4a")
    f = Face(W, W, F, seed); paper(f, 0, 0, W, W); f.brush((90, 50), .012, 3, 30)
    g = Face(W, FC, F, seed + 1); paper(g, 0, 0, W, FC); g.brush((60, 30), .012, 3, 30)
    if lotus:
        for a in (-2.75, -.4, -2.3, -.85, -1.57):
            leaf(f.d, 240 + 46 * math.cos(a), 292 + 46 * math.sin(a), a, 118, H("#e0588c") if a > -1.7 else H("#ff9ab8"), H("#8a2a5a"), .3)
        f.stroke([(150, 318), (240, 334), (330, 318)], LEAF[2], 14)
        leaf(g.d, 240, 112, -1.57, 74, H("#ff9ab8"), H("#8a2a5a"), .3)
    b = 46
    for x0, y0, x1, y1 in ((0, 0, W, b), (0, 0, b, W), (W - b, 0, W, W), (0, W - b, W, W)):
        f.rect(x0, y0, x1, y1, F, 2)
    f.stroke([(b, b), (W - b, b)], INKC, 11).stroke([(b, b), (b, W - b)], INKC, 11).stroke([(b, W - b), (W - b, W - b)], INKC, 9).stroke([(W - b, b), (W - b, W - b)], INKC, 9)
    if not lotus:
        for q in ((240, b, 240, W - b), (b, 240, W - b, 240)):
            f.stroke([q[:2], q[2:]], INKC, 30, 1).stroke([q[:2], q[2:]], F, 17, 1)
    for x in (0, 156, 312, W - 12):
        g.rect(x - 14, 0, x + 26, FC, INKC, 2).rect(x - 5, 0, x + 17, FC, F, 1)
    g.rect(0, FC - 30, W, FC, F, 2)
    f.stroke([(20, 28), (300, 26)], FL, 11).stroke([(26, 30), (26, 280)], FL, 10)
    return compose(f, g, INKC, H("#ffd8a0"), seed=seed + 2, bounce=H("#e8a050"))


def mosscrate():
    G, GL, GD = H("#6e6a5c"), H("#d4ca9c"), H("#2c3448")
    f = planks(W, W, 451, 4, (G, GL, GD), True); straps(f, (IRON, IRON_L, IRON_D), 60)
    g = planks(W, FC, 452, 2, (G, mix(G, GL, .4), GD), False, .5); shade(g, H("#6a78b0"), .55, (10, 40, 26))
    return compose(f, g, INKJ, GL, mossy(453, spots=((60, 40), (420, 420), (440, 60))), 453, bounce=H("#40b890"))


def k_things():
    def rope(f, m):
        m.ellipse([40, 60, 440, 420], fill=255); m.ellipse([196, 200, 284, 276], fill=0)
        f.rect(0, 0, 480, 480, INKC)
        for r in (178, 132, 86):
            for t in np.linspace(0, 6.28, int(r / 4.4)):
                x, y = 240 + r * math.cos(t), 240 + r * .9 * math.sin(t); k = .5 - .36 * (math.cos(t) + math.sin(t))
                leaf(f.d, x, y, t + 2.1, 34, mix(WOOD_D, H("#ffd898"), float(np.clip(k, 0, 1))), None, .42)
    def fly(f, m):
        def l(d):
            for a, L, c in ((-2.75, 205, "#c8fff4"), (2.75, 175, "#7fd8e8"), (-.4, 205, "#8ee6ee"), (.4, 175, "#4aa0cc")):
                leaf(d, 240 + .5 * L * math.cos(a), 190 + .5 * L * math.sin(a), a, L * .74, H(c), None, .26)
            d.line([(240, 170), (240, 420)], fill=H("#1e5aa0"), width=34); d.line([(234, 170), (234, 400)], fill=H("#6ad0ff"), width=11); d.ellipse([200, 100, 280, 180], fill=H("#2a7ac0")); d.ellipse([206, 106, 244, 146], fill=H("#a8f0ff"))
        on_ink(f, m, l)
    return thing(lily(3), 460), thing(rope, 461), thing(fly, 462)


def lake():
    pad, rope, fly = k_things()
    return [thing(lily(k), 440 + k) for k in range(3)] + [small(lantern(444, False)), small(lantern(447, True)), pad, rope, small(mosscrate()), fly]


# ---------------------------------------------------------------- desert
SA, SA_L, SA_D = H("#d8904a"), H("#ffe8a8"), H("#8a3a4e")
CAC = [H("#143c48"), H("#1f7a5a"), H("#58b04a"), H("#cfe86a")]


def sandstone(seed, rings=False):
    f = Face(W, W, SA, seed)
    f.poly([(0, 0), (W, 0), (W * .8, W * .22), (W * .5, W * .3), (W * .2, W * .8), (0, W)], mix(SA, SA_L, .5), 6)
    f.poly([(W, W * .3), (W, W), (W * .3, W), (W * .74, W * .74)], mix(SA, SA_D, .35), 6)
    light(f, SA_L, SA_D, .7)
    f.brush()
    C = mix(SA_D, INKC, .35)
    if rings:
        for pts, wd in (([(0, 150), (120, 176), (196, 132), (300, 0)], 14), ([(196, 132), (262, 240), (236, 344), (300, 480)], 15), ([(262, 240), (380, 222), (480, 262)], 13)):
            f.stroke([(x + 6, y + 10) for x, y in pts], SA_L, wd * .8, 3).stroke(pts, C, wd, 3)
        f.poly([(60, 300), (130, 280), (170, 330), (110, 372), (64, 350)], mix(SA, SA_D, .3), 5).stroke([(66, 352), (112, 374), (168, 334)], SA_L, 8)
    g = Face(W, FW, mix(SA, SA_D, .1), seed + 1)
    g.poly([(0, 0), (150, 0), (176, 88), (0, 100)], mix(SA, SA_L, .4), 5).poly([(150, 0), (330, 0), (316, 100), (176, 88)], mix(SA, SA_L, .12), 5)
    g.poly([(316, 100), (W, 84), (W, FW), (352, FW)], mix(SA, SA_D, .5), 5).poly([(0, 100), (110, 94), (96, FW), (0, FW)], mix(SA, SA_L, .1), 5)
    g.brush((56, 28))
    for pts, wd in (([(150, 0), (176, 88)], 11), ([(0, 100), (110, 94), (176, 88), (316, 100), (480, 84)], 13), ([(330, 0), (316, 100), (352, 200)], 11), ([(110, 94), (96, 200)], 11)):
        g.stroke(pts, C, wd, 3)
    shade(g, H("#a060a8"), .55, (50, 26, 6))
    return f, g


def cactus_barrel(f, cx, cy, R, flower=True, shadow=True):
    if shadow:
        f.disc(cx + R * .42, cy + R * .5, R * .92, mix(SA, SA_D, .8), 4, R * .5)
    for k in range(-3, 4):
        x = cx + k * R * .29; hh = R * math.sqrt(max(.05, 1 - (k * .29) ** 2))
        f.disc(x, cy, R * .17 + 13, H("#0e2430"), 1, hh + 13)
    for k in range(-3, 4):
        x = cx + k * R * .29; hh = R * math.sqrt(max(.05, 1 - (k * .29) ** 2)); t = (3 - k) / 6
        w = R * .17
        f.poly([(x - w, cy), (x - w * .7, cy - hh * .8), (x, cy - hh), (x + w * .7, cy - hh * .8), (x + w, cy), (x + w * .7, cy + hh * .8), (x, cy + hh), (x - w * .7, cy + hh * .8)], mix(CAC[1], CAC[3], t * .75) if t > .3 else mix(CAC[0], CAC[1], .4 + t), 2)
        for y in np.linspace(-hh * .7, hh * .7, 4):
            f.stroke([(x - 9, cy + y - 7), (x + 9, cy + y + 5)], H("#fff4cc"), 6, 0)
    if flower:
        for k in range(8):
            a = k * .785; leaf(f.d, cx + 30 * math.cos(a), cy - R * .55 + 24 * math.sin(a), a, 54, H("#ffd84a") if math.cos(a) + math.sin(a) < .3 else H("#e8702a"), INKC, .34)
        f.disc(cx, cy - R * .55, 15, H("#c03a4a"), 1)


def d_wall1():
    f, g = sandstone(503)
    cactus_barrel(f, 240, 250, 150)
    return compose(f, g, INKC, SA_L, seed=505, cut=18, bounce=H("#e88a90"))


def d_wall2():
    f, g = sandstone(506)
    f.disc(262, 372, 120, mix(SA_D, INKC, .2), 4, 44)
    def limb(x0, y0, x1, y1, r):
        for c, q, o in ((H("#0e2430"), r + 12, 0), (CAC[1], r, 0), (CAC[2], r * .62, -r * .28), (CAC[3], r * .22, -r * .5)):
            f.d.line([(x0 + o, y0), (x1 + o, y1)], fill=c, width=int(q * 2))
            for x, y in ((x0, y0), (x1, y1)): f.d.ellipse([x + o - q, y - q, x + o + q, y + q], fill=c)
    limb(120, 250, 120, 180, 30); limb(120, 250, 220, 262, 26); limb(362, 214, 362, 140, 28); limb(260, 226, 362, 222, 24); limb(240, 370, 240, 92, 52)
    for x, y in ((226, 140), (258, 190), (222, 250), (256, 310), (118, 200), (364, 170), (232, 350)): f.stroke([(x - 10, y - 6), (x + 10, y + 6)], H("#fff4cc"), 7, 0)
    for k in range(6): a = k * 1.047; leaf(f.d, 240 + 16 * math.cos(a), 52 + 14 * math.sin(a), a, 34, H("#ff6a7a"), None, .4)
    f.disc(240, 52, 10, H("#ffe07a"), 1)
    return compose(f, g, INKC, SA_L, seed=508, cut=18, bounce=H("#e88a90"))


def d_crate0():
    P = (H("#c89a5c"), H("#fff0b8"), H("#6e4048"))
    f = planks(W, W, 511, 4, P, True)
    for a, b in (((40, 40), (440, 440)), ((440, 40), (40, 440))):
        f.d.line([a, b], fill=INKC, width=64); f.d.line([a, b], fill=mix(IRON, IRON_L, .15), width=42); f.stroke([(a[0], a[1] - 10), ((a[0] + b[0]) / 2, 230)], IRON_L, 11)
    rivet(f, 240, 240, 20, (IRON, IRON_L, IRON_D)); straps(f, (mix(IRON, IRON_L, .15), IRON_L, IRON_D), 96)
    g = planks(W, FC, 512, 2, (P[0], mix(P[0], P[1], .4), P[2]), False, .5)
    shade(g, H("#8a5aa0"), .55, (44, 20, 10))
    for x in (0, W - 62):
        g.rect(x, 0, x + 62, FC, mix(IRON, IRON_D, .25), 2); g.stroke([(x + (62 if x == 0 else 0), 0), (x + (62 if x == 0 else 0), FC)], INKC, 10)
        rivet(g, x + 31, 46, 10, (IRON, IRON_L, IRON_D)); rivet(g, x + 31, FC - 44, 10, (IRON, IRON_L, IRON_D))
    return compose(f, g, INKC, H("#fff4cc"), seed=513, bounce=H("#e88a90"))


def d_crate1():
    T, R, C = H("#1f9aa0"), H("#c23a3a"), H("#f4deb0")
    def weave(h, seed, rows):
        g = Face(W, h, R, seed)
        s = h / rows
        for k in range(rows):
            y = k * s; c = (R, C, T, H("#e8922c"))[k % 4]
            z = [(x, y + (s * .34 if (x // 80) % 2 else -s * .34)) for x in range(0, W + 80, 80)]
            g.d.polygon((z if k else [(0, 0), (W, 0)]) + [(W, h), (0, h)], fill=c)
            if k: g.d.line(z, fill=INKC, width=13, joint="curve")
        return g
    f = weave(W, 514, 5); light(f, H("#ffe8b0"), H("#4a1a5a"), .55); f.brush((24, 14, 8), .05, 5, 24)
    g = weave(FC, 515, 2); g.brush((24, 14, 8), .05, 5, 24); shade(g, H("#8a4a98"), .55, (44, 18, 14))
    for x in range(24, W, 48): g.stroke([(x, FC - 34), (x, FC)], C, 13)
    return compose(f, g, INKC, H("#fff0c8"), seed=516, bounce=H("#e88a90"))


def d_things():
    def cact(f, m):
        f.rect(0, 0, 480, 480, H("#0e2430")); cactus_barrel(f, 240, 240, 172, True, False)
        for k in range(-3, 4):
            x, q = 240 + k * 172 * .29, 172 * .17 + 15; hh = 172 * math.sqrt(max(.05, 1 - (k * .29) ** 2)) + 15
            m.ellipse([x - q, 240 - hh, x + q, 240 + hh], fill=255)
    def skull(f, m):
        def l(d):
            for s in (-1, 1):
                X = lambda x: 240 + s * x
                d.polygon([(X(60), 150), (X(150), 150), (X(196), 60), (X(214), 150), (X(150), 220), (X(60), 216)], fill=H("#c8986c") if s < 0 else H("#8a5a5e"))
            h = [(150, 130), (330, 130), (350, 220), (300, 300), (290, 420), (190, 420), (180, 300), (130, 220)]
            d.polygon(h, fill=H("#c0a8a8")); d.polygon([(150, 130), (270, 130), (246, 420), (190, 420), (180, 300), (130, 220)], fill=H("#fff2d0"))
            for x in (188, 292): d.ellipse([x - 32, 196, x + 32, 262], fill=INKC)
            d.polygon([(224, 330), (238, 330), (232, 390), (214, 386)], fill=INKC); d.polygon([(256, 330), (244, 330), (250, 390), (268, 386)], fill=INKC)
        on_ink(f, m, l)
    def stones(f, m):
        f.rect(0, 0, 480, 480, INKC)
        for x, y, r, s in ((170, 280, 115, .72), (320, 230, 82, .74), (300, 350, 58, .7)):
            m.ellipse([x - r - 14, y - r * s - 14, x + r + 14, y + r * s + 14], fill=255)
            f.disc(x, y, r, H("#8a4a50"), 4, r * s).disc(x - r * .12, y - r * .14, r * .8, H("#d49458"), 4, r * s * .75).disc(x - r * .28, y - r * .26, r * .42, H("#ffe8a8"), 3, r * s * .36)
    def weed(f, m):
        def l(d):
            d.ellipse([70, 70, 410, 410], fill=H("#5a2e34"))
            for k in range(46):
                a, r, b = f.rng.uniform(0, 6.28), f.rng.uniform(60, 166), f.rng.uniform(.9, 2.4)
                ox, oy = f.rng.uniform(-1, 1, 2) * (172 - r)
                t = np.linspace(a, a + b, 10); p = [(240 + ox + r * math.cos(q), 240 + oy + r * math.sin(q)) for q in t]
                k2 = 1 - (p[5][0] + p[5][1]) / 960
                d.line(p, fill=mix(H("#8a4a30"), H("#ffdc8c"), float(np.clip(k2 * 1.3 - .1, 0, 1))), width=12, joint="curve")
        on_ink(f, m, l)
    return [thing(t, 520 + k) for k, t in enumerate((cact, skull, stones, weed))]


def desert():
    a, b = sandstone(501, True)
    return [small(c) for c in (compose(a, b, INKC, SA_L, seed=502, cut=18, bounce=H("#e88a90")), d_wall1(), d_wall2(), d_crate0(), d_crate1())] + d_things()

# ------------------------------------------------------------ christmas
# the frost has the plain gifts: here the walls are a lit fir, a snowed-up chimney and
# a snowman, the crates gingerbread and a box dressed as Santa's coat
PINE = [H("#0f2f3c"), H("#17523f"), H("#2f7d45"), H("#6fb054"), H("#d6e08a")]
SN, SN_L, SN_D = H("#cfd6f2"), H("#fffaf0"), H("#7478c0")
BULBS = [(H("#ffc23c"), H("#fff6c8")), (H("#ff5a4a"), H("#ffd0b0")), (H("#4fc8ff"), H("#e4fbff")), (H("#ff8ad0"), H("#ffe6f4"))]


def needles(d, rng, x, y, a, s, t):
    """A twig of fir: slivers on both sides of a stem."""
    i = float(np.clip(t, 0, 1)) * 3.99
    c = mix(PINE[int(i)], PINE[int(i) + 1], i % 1)
    ca, sa = math.cos(a), math.sin(a)
    for k in range(6):
        u = k / 5
        px, py = x + ca * s * u, y + sa * s * u
        for sg in (-1, 1):
            b = a + sg * (.95 - .35 * u) + rng.normal(0, .1)
            l = s * (.55 - .25 * u)
            d.line([(px, py), (px + l * math.cos(b), py + l * math.sin(b))], fill=c, width=max(6, int(s * .13)))


def fir_cover(f, x0, y0, x1, y1, n, s, tone):
    pts = [(f.rng.uniform(x0, x1), f.rng.uniform(y0, y1)) for _ in range(n)]
    for x, y in sorted(pts, key=lambda p: tone(*p) + f.rng.uniform(-.22, .22)):
        needles(f.d, f.rng, x, y, f.rng.uniform(.2, 2.9), s * f.rng.uniform(.8, 1.2), tone(x, y) + f.rng.normal(0, .09))


def bulb(f, x, y, r, k):
    c, l = BULBS[k % 4]
    f.glow(x, y, r * 3.4, c, .55)
    f.disc(x, y, r + 7, PINE[0], 1).disc(x, y, r, c, 1).disc(x - r * .28, y - r * .3, r * .48, l, 1)


def star5(cx, cy, r, q=.46, a0=-math.pi / 2):
    return [(cx + (r if k % 2 == 0 else r * q) * math.cos(a0 + k * math.pi / 5), cy + (r if k % 2 == 0 else r * q) * math.sin(a0 + k * math.pi / 5)) for k in range(10)]


def x_fir():
    f = Face(W, W, PINE[1], 601)
    fir_cover(f, -10, -30, W + 10, W, 420, 62, lambda x, y: (.92 if x * .8 + y < W * .6 else .62 if x * .7 + y < W * 1.12 else .36) - .1 * y / W)
    g = Face(W, FW, PINE[0], 602)
    fir_cover(g, -10, -20, W + 10, FW, 200, 56, lambda x, y: .34 - .2 * y / FW - .1 * x / W)
    shade(g, H("#7a80c8"), .35)
    # the string of lights goes round the star on the lid and hangs across the front
    ring = [(240 + 172 * math.cos(a), 240 + 168 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 28)]
    f.stroke(ring, PINE[0], 12, 1)
    for k in range(8):
        a = k * math.pi / 4 + .39
        bulb(f, 240 + 172 * math.cos(a), 240 + 168 * math.sin(a), 21, k)
    f.glow(240, 236, 190, H("#ffc24a"), .55)
    f.d.polygon(star5(246, 246, 112), fill=INKC)
    f.d.line(star5(240, 238, 104) + [star5(240, 238, 104)[0]], fill=INKC, width=20, joint="curve")
    f.d.polygon(star5(240, 238, 104), fill=H("#e8962c"))
    p = star5(240, 238, 104)
    for k in range(5):  # each arm folded: one side lit
        f.d.polygon([(240, 238), p[2 * k], p[(2 * k + 9) % 10]], fill=H("#ffe27a") if k in (0, 4, 3) else H("#ffc648"))
    f.d.polygon([(240, 238), p[0], p[9]], fill=H("#fff8d0"))
    g.stroke([(0, 40), (120, 96), (240, 108), (360, 96), (W, 40)], PINE[0], 12, 1)
    for k, (x, y) in enumerate(((46, 66), (142, 106), (240, 118), (338, 106), (434, 66))):
        bulb(g, x, y, 21, k + 1)

    def over(cell, mx, my, rng):
        d = ImageDraw.Draw(cell)
        bh = W + FW
        for k in range(64):
            side, t = k % 3, rng.random()
            x, y, l, a = ((mx + t * W, my + 10, .9 - .4 * t, -math.pi / 2), (mx + 10, my + t * bh, .8 - .6 * t, math.pi), (mx + W - 10, my + t * bh, .4 - .25 * t, 0))[side]
            needles(d, rng, x, y, a + rng.normal(0, .5), 44 * rng.uniform(.8, 1.1), l + rng.normal(0, .08))
    return compose(f, g, H("#0c2230"), H("#e8f0a0"), over, 603)


def x_chimney():
    B, L, D = H("#6c6f96"), H("#b9b6cc"), H("#33305e")

    def stones(w, h, seed, rows, k):
        f = Face(w, h, D, seed)
        rh = h / rows
        for r in range(rows):
            x = -f.rng.uniform(0, 70)
            while x < w:
                bw = f.rng.uniform(96, 150)
                c = mix(mix(B, L if f.rng.random() < .5 else D, f.rng.uniform(.05, .35)), H("#8a6a94"), f.rng.uniform(0, .3))
                f.rect(x + 6, r * rh + 6, x + bw - 6, r * rh + rh - 6, c, 4)
                f.rect(x + 12, r * rh + 10, x + bw * .7, r * rh + 10 + rh * .24, mix(c, L, k), 3)
                x += bw
        return f
    f = stones(W, W, 611, 5, .5)
    light(f, L, D, .5)
    f.brush((44, 24, 14), .05, 5, 34)
    # a square flue, deep and dark, in a rim of cut stone; snow lies on the rim in heaps
    q = lambda i, dx=0, dy=0: [(i + dx, i + dy), (W - i + dx, i + dy), (W - i + dx, W - i + dy), (i + dx, W - i + dy)]
    f.poly(q(104), INKC, 3).poly(q(118), H("#171330"), 2)
    f.poly([(118, 118), (362, 118), (322, 176), (158, 176)], H("#4d4a78"), 3).poly([(118, 118), (158, 176), (158, 362), (118, 362)], H("#6a668e"), 3)
    f.stroke([(158, 176), (322, 176)], INKC, 8, 1).stroke([(158, 176), (158, 356)], INKC, 8, 1)
    f.stroke([(124, 146), (344, 146)], INKC, 5, 1).stroke([(138, 240), (138, 300)], INKC, 5, 1)
    for heap in ([(8, 8), (300, 8), (286, 60), (214, 92), (150, 78), (112, 126), (84, 200), (92, 262), (40, 292), (8, 280)],
                 [(476, 330), (476, 476), (250, 476), (262, 428), (330, 392), (384, 398), (402, 350), (440, 322)],
                 [(372, 10), (470, 10), (472, 96), (424, 104), (390, 62)]):
        f.poly([(x + 6, y + 13) for x, y in heap], D, 5).poly(heap, mix(SN, SN_D, .2), 5)
        cx, cy = sum(x for x, _ in heap) / len(heap), sum(y for _, y in heap) / len(heap)
        f.poly([(cx + (x - cx) * .84 - 7, cy + (y - cy) * .84 - 9) for x, y in heap], SN_L, 5)
    g = stones(W, FW, 612, 3, .35)
    g.brush((36, 20, 12), .05, 5, 30)
    shade(g, H("#7a74c8"), .55, (40, 26, 40))
    drip = [(0, 0), (W, 0)] + [(x, 40 + 18 * math.sin(x / 34) + 10 * math.sin(x / 15)) for x in range(W, -1, -16)]
    g.poly([(a, b + 11 if b else 0) for a, b in drip], D, 1).poly(drip, mix(SN, SN_L, .45), 1)
    # two stockings hung on its front
    for x, c, cl, cd in ((128, H("#d23a40"), H("#ff9a80"), H("#7a1c48")), (308, H("#2f8f5c"), H("#a8e08a"), H("#164a50"))):
        sock = [(x, 62), (x + 58, 62), (x + 58, 128), (x + 96, 146), (x + 98, 180), (x + 20, 182), (x, 158)]
        g.d.line(sock + sock[:2], fill=INKC, width=18, joint="curve")
        g.poly(sock, c, 2).poly([(x, 62), (x + 24, 62), (x + 22, 150), (x + 30, 176), (x + 20, 180), (x, 156)], cl, 2).poly([(x + 60, 166), (x + 62, 144), (x + 96, 148), (x + 96, 180)], cd, 2)
        g.d.rectangle([x - 14, 44, x + 72, 82], fill=INKC)
        g.rect(x - 7, 50, x + 65, 76, SN_L, 2).rect(x + 34, 50, x + 65, 76, SN, 2)
    return compose(f, g, H("#1c1838"), WHITE, seed=613, cut=18, bounce=H("#a8b4ff"))


def x_snowman():
    f = Face(W, W, SN, 621)
    f.poly([(0, 0), (W, 0), (W, W * .3), (W * .55, W * .5), (W * .3, W * .86), (0, W)], mix(SN, SN_L, .8), 6)
    f.poly([(W, W * .5), (W, W), (W * .3, W), (W * .6, W * .8)], mix(SN, SN_D, .5), 6)
    light(f, SN_L, SN_D, .45)
    f.brush()
    # his hat from above: the brim, the crown on it, a red band and holly
    f.disc(262, 262, 176, mix(SN_D, INKF, .3), 3, 166)
    f.disc(240, 236, 176, INKC, 3, 166).disc(240, 234, 162, H("#3d3560"), 3, 152)
    f.poly([(84, 220), (110, 130), (190, 86), (290, 84), (230, 112), (140, 160), (112, 250)], H("#7f7aa8"), 4)
    f.disc(246, 246, 118, INKC, 2, 112).disc(240, 236, 112, H("#c83a44"), 2, 106)
    f.poly([(134, 230), (150, 170), (200, 134), (230, 128), (180, 176), (158, 240)], H("#ff9478"), 3)
    f.disc(238, 228, 90, INKC, 2, 84).disc(236, 224, 82, H("#4c4272"), 2, 77)
    f.poly([(166, 220), (180, 176), (230, 150), (270, 152), (210, 190), (186, 240)], H("#8e88b6"), 3)
    for a, s in ((-.35, 1), (2.6, 1)):
        x, y = 330 + 34 * math.cos(a), 316 + 34 * math.sin(a)
        leaf(f.d, x, y, a, 96, PINE[3] if a > 0 else PINE[2], INKC, .5)
    for dx, dy in ((-14, -8), (14, -4), (0, 16)):
        f.disc(330 + dx, 316 + dy, 19, INKC, 1).disc(330 + dx, 316 + dy, 14, H("#e23c3c"), 1).disc(326 + dx, 311 + dy, 6, H("#ffc0a0"), 1)
    g = Face(W, FW, mix(SN, SN_D, .28), 622)
    g.poly([(0, 0), (150, 0), (110, FW), (0, FW)], mix(SN, SN_L, .5), 4).poly([(350, 0), (W, 0), (W, FW), (390, FW)], mix(SN, SN_D, .6), 4)
    g.brush((60, 30))
    shade(g, H("#9a96e0"), .3)
    for x in (152, 328):
        g.disc(x, 72, 27, INKC, 2).disc(x - 8, 63, 9, WHITE, 1)
    for k, (x, y) in enumerate(((132, 132), (172, 154), (216, 164), (264, 164), (308, 154), (348, 132))):
        g.disc(x, y, 11, INKC, 1)
    for x in (92, 388):
        g.glow(x, 118, 40, H("#ff6a7a"), .5)
        g.disc(x, 118, 20, H("#f0a0b4"), 2, 14)
    nose = [(222, 92), (258, 84), (338, 122), (258, 126), (226, 120)]
    g.d.line(nose + nose[:2], fill=INKC, width=16, joint="curve")
    g.poly(nose, H("#e8702a"), 1).poly([(222, 92), (258, 84), (330, 118), (250, 104)], H("#ffc070"), 1)
    return compose(f, g, INKF, WHITE, seed=623, cut=26, bounce=H("#a8b4ff"))


ICING, ICING_D = H("#fff4e4"), H("#c0a0c0")


def icing(f, pts, wd):
    """A squeezed line of sugar: its shadow, itself, light along it."""
    f.stroke([(x + 5, y + 8) for x, y in pts], H("#5a2430"), wd + 5, 1).stroke(pts, ICING_D, wd + 3, 1).stroke([(x - 2, y - 3) for x, y in pts], ICING, wd, 1)


def zigzag(x0, y0, x1, y1, n, amp):
    a = math.atan2(y1 - y0, x1 - x0)
    return [(x0 + (x1 - x0) * k / n - (amp if k % 2 else -amp) * math.sin(a), y0 + (y1 - y0) * k / n + (amp if k % 2 else -amp) * math.cos(a)) for k in range(n + 1)]


def x_ginger():
    G, GL, GD = H("#b8662c"), H("#f0b060"), H("#5e2638")
    f = Face(W, W, G, 631)
    light(f, GL, GD, .85)
    f.brush((104, 58, 30), .09, 8)
    for _ in range(26):  # crumb
        x, y = f.rng.uniform(40, 440, 2)
        f.disc(x, y, f.rng.uniform(4, 8), mix(G, GD, .45), 1)
    for a in ((52, 52, 428, 52), (428, 52, 428, 428), (428, 428, 52, 428), (52, 428, 52, 52)):
        icing(f, zigzag(*a, 11, 15), 21)
    # a gingerbread man on it
    man = lambda d, dx, dy, grow, c: ([d.ellipse([240 + dx - 62 - grow, 92 + dy - grow, 240 + dx + 62 + grow, 212 + dy + grow], fill=c)],
                                      [d.line([(240 + dx + a, 0 + dy + b), (240 + dx + e, dy + g)], fill=c, width=2 * (r + grow)) or [d.ellipse([240 + dx + p - r - grow, dy + q - r - grow, 240 + dx + p + r + grow, dy + q + r + grow], fill=c) for p, q in ((a, b), (e, g))]
                                       for a, b, e, g, r in ((0, 230, -92, 252, 30), (0, 230, 92, 252, 30), (0, 240, 0, 290, 48), (-20, 300, -58, 368, 32), (20, 300, 58, 368, 32))])
    man(f.d, 7, 10, 9, INKC); man(f.d, 0, 0, 9, INKC); man(f.d, 0, 0, 0, H("#8a4224")); man(f.d, -5, -6, -7, H("#d98a42"))
    for x in (216, 262):
        f.disc(x, 142, 9, INKC, 1)
    f.stroke([(206, 170), (236, 188), (270, 170)], ICING, 10, 1)
    for y, c in ((236, H("#e23c3c")), (280, H("#3fa05c"))):
        f.disc(238, y, 14, INKC, 1).disc(236, y - 2, 11, c, 1).disc(232, y - 6, 4, WHITE, 1)
    for q in ([(132, 236), (150, 262)], [(332, 262), (350, 236)], [(160, 346), (196, 366)], [(284, 366), (320, 346)]):
        f.stroke(q, ICING, 10, 1)
    g = Face(W, FC, G, 632)
    g.brush((44, 24), .09, 8)
    shade(g, H("#8a4a98"), .55, (44, 20, 10))
    drip = [(0, 0), (W, 0)] + [(x, 40 + 24 * abs(math.sin(x / 40))) for x in range(W, -1, -10)]
    g.poly([(a, b + 11 if b else 0) for a, b in drip], H("#4a1c34"), 1).poly(drip, mix(ICING, ICING_D, .25), 1)
    g.stroke([(10, 14), (W * .7, 14)], ICING, 14, 1)
    for k, x in enumerate((62, 180, 300, 418)):
        c = (H("#e23c3c"), H("#3fa05c"), H("#ffc23c"), H("#e23c3c"))[k]
        g.disc(x, 124, 25, INKC, 1).disc(x, 122, 19, mix(c, INKC, .15), 1).disc(x - 6, 115, 7, mix(c, WHITE, .7), 1)
    return compose(f, g, INKC, H("#ffe0a8"), seed=633)


def x_santa():
    R, RL, RD = H("#c8323c"), H("#ff8a6a"), H("#661a48")
    f = Face(W, W, R, 641)
    light(f, RL, RD, .9)
    f.brush()

    def fur(g, pts, r, seed):
        rng = np.random.default_rng(seed)
        ps = [(x + rng.uniform(-5, 5), y + rng.uniform(-5, 5), r * rng.uniform(.8, 1.15)) for x, y in wob(pts, 2, rng, 26, False)]
        for x, y, q in ps: g.disc(x + 4, y + 8, q + 7, INKC, 2)
        for x, y, q in ps: g.disc(x, y, q, mix(SN, SN_D, .35), 2)
        for x, y, q in ps: g.disc(x - 3, y - 5, q * .74, SN_L if x + y < 620 else SN, 2)
    # belt across, buckle in the middle
    f.rect(0, 188, W, 292, INKC, 2).rect(0, 200, W, 280, H("#33284a"), 2).stroke([(8, 212), (W * .62, 212)], H("#8078a4"), 9)
    b = [(156, 152), (324, 152), (324, 328), (156, 328)]
    f.poly([(x + 7, y + 10) for x, y in b], INKC, 2).poly([(x + (x - 240) * .12, y + (y - 240) * .12) for x, y in b], INKC, 2)
    f.poly(b, H("#d08a28"), 2).poly([(156, 152), (324, 152), (290, 186), (190, 190), (188, 300), (156, 328)], H("#ffe08a"), 2)
    f.rect(188, 186, 292, 294, INKC, 2).rect(200, 200, 280, 280, H("#33284a"), 2)
    f.stroke([(196, 240), (268, 240)], H("#ffc648"), 22, 1)
    fur(f, [(36, 30), (444, 30)], 27, 7); fur(f, [(444, 40), (446, 440)], 25, 8); fur(f, [(34, 440), (444, 446)], 27, 9); fur(f, [(32, 34), (32, 440)], 25, 10)
    g = Face(W, FC, mix(R, RD, .25), 642)
    g.brush((60, 30))
    shade(g, H("#8a4a98"), .5, (46, 14, 20))
    g.rect(212, 0, 268, FC, INKC, 2).rect(220, 0, 260, FC, H("#33284a"), 2)
    for x in (96, 384):
        g.disc(x + 3, 80, 26, INKC, 1).disc(x, 76, 19, H("#d08a28"), 1).disc(x - 5, 70, 9, H("#ffe08a"), 1)
    fur(g, [(20, FC - 26), (W - 20, FC - 26)], 25, 11)
    return compose(f, g, INKC, H("#ffd8c0"), seed=643, bounce=H("#a8b4ff"))


def x_things():
    def cane(f, m):
        path = [(300, 430), (268, 330), (238, 232)] + [(176 + 78 * math.cos(a) + 0, 176 + 74 * math.sin(a)) for a in np.linspace(.62, -3.0, 12)] + [(100, 214)]
        def l(d):
            p = wob(path, .5, f.rng, 9, False)
            for k, (x, y) in enumerate(p):
                red = (k // 5) % 2 == 0
                d.ellipse([x - 32, y - 32, x + 32, y + 32], fill=H("#d8323c") if red else H("#cfc4e4"))
            for k, (x, y) in enumerate(p):
                red = (k // 5) % 2 == 0
                d.ellipse([x - 24, y - 26, x + 8, y + 6], fill=H("#ff8a70") if red else WHITE)
        on_ink(f, m, l)

    def holly(f, m):
        def l(d):
            for a, c, c2 in ((.35, PINE[1], PINE[2]), (2.8, PINE[2], PINE[3]), (-1.5, PINE[2], PINE[4])):
                ca, sa = math.cos(a), math.sin(a)
                at = lambda u, v: (240 + ca * u * 200 - sa * v * 200, 262 + sa * u * 200 + ca * v * 200)
                up = [(.05, 0), (.2, .2), (.34, .13), (.5, .29), (.64, .14), (.82, .2), (1, 0)]
                d.polygon([at(u, v) for u, v in up] + [at(u, -v) for u, v in up[::-1]], fill=c)
                d.polygon([at(u, -v if a != 2.8 else v) for u, v in up], fill=c2)
                d.line([at(.1, 0), at(.92, 0)], fill=PINE[4], width=9)
            for x, y in ((206, 268), (276, 262), (240, 318)):
                d.ellipse([x - 46, y - 46, x + 46, y + 46], fill=INKC); d.ellipse([x - 36, y - 36, x + 36, y + 36], fill=H("#d8323c")); d.ellipse([x - 25, y - 28, x + 3, y], fill=H("#ffb098"))
        on_ink(f, m, l)

    def cookie(f, m):
        p, q = star5(240, 250, 205, .56), star5(240, 250, 150, .56)
        def l(d):
            d.line(p + p[:2], fill=H("#8a4224"), width=44, joint="curve"); d.polygon(p, fill=H("#8a4224"))
            p2 = [(x - 8, y - 10) for x, y in star5(240, 250, 192, .56)]
            d.line(p2 + p2[:2], fill=H("#d98a42"), width=26, joint="curve"); d.polygon(p2, fill=H("#d98a42"))
            d.line(q + q[:2], fill=ICING, width=17, joint="curve")
            for x, y, c in ((240, 250, "#e23c3c"), (240, 176, "#3fa05c"), (188, 296, "#ffc23c"), (292, 296, "#4fa8e0")):
                d.ellipse([x - 17, y - 17, x + 17, y + 17], fill=H(c))
        on_ink(f, m, l)

    def twig(f, m):
        def l(d):
            stems = (((70, 390), (420, 130), 1.0), ((190, 300), (230, 90), .7), ((250, 256), (430, 300), .7))
            for (x0, y0), (x1, y1), s in stems:
                a = math.atan2(y1 - y0, x1 - x0)
                n = int(15 * s)
                for k in range(n):
                    u = .12 + .88 * k / (n - 1)
                    x, y, ln = x0 + (x1 - x0) * u, y0 + (y1 - y0) * u, 92 * s * (1.15 - .55 * u)
                    for sg in (1, -1):
                        b = a + sg * (.78 + f.rng.normal(0, .08))
                        nx, ny = -math.sin(b) * 11, math.cos(b) * 11
                        lit = math.cos(b) + math.sin(b) < -.2
                        d.polygon([(x + nx, y + ny), (x + ln * math.cos(b), y + ln * math.sin(b)), (x - nx, y - ny)], fill=PINE[(3 if k % 2 else 4) if lit else (1 + k % 2)])
                d.line([(x0, y0), (x1, y1)], fill=H("#7a4632"), width=int(15 * s))
        on_ink(f, m, l)
    return [thing(t, 660 + k) for k, t in enumerate((cane, holly, cookie, twig))]


def christmas():
    return [small(b) for b in (x_fir(), x_chimney(), x_snowman(), x_ginger(), x_santa())] + x_things()


THEMES = {"meadow": meadow, "frost": frost, "workshop": workshop, "lava": lava, "jungle": jungle, "lake": lake, "desert": desert,
          "christmas": christmas}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name in sys.argv[1:] or THEMES:
        sheet = Image.new("RGBA", (9 * CELL, CELL))
        for n, cell in enumerate(THEMES[name]()):
            sheet.paste(cell, (n * CELL, 0))
        dest = OUT / f"{name}.webp"
        sheet.save(dest, lossless=True, method=6)
        print(f"{dest.relative_to(OUT.parents[1])}: {sheet.width}x{sheet.height}, {dest.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
