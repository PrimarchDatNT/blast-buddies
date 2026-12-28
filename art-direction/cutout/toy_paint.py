"""The scenery of the toy maps (themes `<name>-brush`) and of Christmas Eve, in the
manner of the old bomb arcades: every block is a thing, plump and round, in bright candy
colours, smooth and shiny, lit from the upper left, with a clean outline in a dark of
its own colour. The power-ups are painted alike (item_icons.py). Drawn by code alone.

    python3 art-direction/cutout/toy_paint.py [THEME...]     # art-direction/toy/<theme>.webp
    python3 art-direction/cutout/gemini_atlas.py christmas meadow-brush frost-brush ...

Needs numpy and Pillow. A sheet is two rows of nine cells of 160 px, as the game holds
them: three walls, two crates, four floor things, and under each block (`v` = 1) the
same thing in other colours and with other details, so that a board full of them is not
all alike. The body of a block fills the middle
3/4 of its cell, and leaves, snow and handles may hang over into the margin. The lake's
walls are its water lilies, and its third floor thing is its mossy crate.

Walls stand as wide as their cell: stone, ice, iron, plants, buildings. Crates are a
little smaller, and things one can break: wood, clay, sweets, a mushroom, a present.
No block is of one colour: it shows what it is made of (`grain`, `specks`, rust, moss) and
has something on it that belongs to its place, in a second and a third colour.
"""
import math
import random
import sys
from inspect import signature
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[1] / "toy"
CELL = 160
K = 8                    # painted at 8 px to a pixel of the board
W, D, F = 46.0, 65.0, 19.0     # a wall: its width, its height on screen, its front
CW, CD, CF = 38.4, 53.4, 15.0  # a crate's
WHITE = (255, 255, 255)


def H(s):
    return tuple(int(s[i:i + 2], 16) for i in (1, 3, 5))


def C(*s):
    """A colour: its middle, its light, its shade and its outline."""
    return tuple(H(x) for x in s)


def mix(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


WOOD = C("#f0a83c", "#ffd982", "#c0701f", "#6b3410")
YWOOD = C("#ffc62e", "#ffee92", "#d98a12", "#7a4208")
PLANK = C("#d98a45", "#ffc584", "#a35a2a", "#5a2a14")
BARK = C("#b8703a", "#e6a566", "#7c4322", "#4a2412")
STONE = C("#c9b8a4", "#f4e9d8", "#93806f", "#54463f")
GREY = C("#b4bccb", "#eef3fa", "#7a859c", "#3d4560")
LEAF = C("#3fbf35", "#b2f25c", "#148a3a", "#0a4a2a")
DLEAF = C("#1fa04c", "#7fe07a", "#0b6b45", "#063d30")
LIME = C("#86d92e", "#dcff86", "#3f9c22", "#1f5a1c")
RED = C("#f8413c", "#ff9c80", "#c01840", "#6c0f30")
ORANGE = C("#ff9526", "#ffd484", "#e0601a", "#78300c")
YELLOW = C("#ffd02a", "#fff6a4", "#f39a14", "#854708")
CREAM = C("#fff0d2", "#ffffff", "#e6bd92", "#75482f")
SNOW = C("#eef8ff", "#ffffff", "#a9cbf2", "#42639f")
ICE = C("#7fd8ff", "#e4fbff", "#3a9df0", "#1c5aa8")
DICE = C("#4aa8ff", "#b9ecff", "#246ce0", "#153f98")
BLUE = C("#3a92f5", "#9be0ff", "#1f56cc", "#152c70")
TEAL = C("#25c6bd", "#a6fff0", "#0f8898", "#0a4252")
PURPLE = C("#b45cf0", "#efbcff", "#7430c4", "#3c1468")
BASALT = C("#6d5a92", "#b3a0d8", "#443366", "#221638")
IRON = C("#5f7096", "#a9bfe0", "#37446a", "#1c2340")
PINK = C("#ff86b0", "#ffd2e2", "#e04c8c", "#7c1f50")
SAND = C("#f5c37c", "#ffe9b8", "#cf8d48", "#7a4a22")
CLAY = C("#e07a45", "#ffbd8c", "#a94828", "#5c2214")
CHOC = C("#c07a3e", "#eab06e", "#8a4a22", "#4c230f")
BRICK = C("#e0603f", "#ff9f7a", "#a83a30", "#5a1a1e")
BONE = C("#fff3da", "#ffffff", "#dcb98c", "#6b4a34")


def ring(cx, cy, rx, ry=None, a=0.0, n=64):
    ry = rx if ry is None else ry
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    out = []
    for k in range(n):
        x, y = rx * math.cos(k * math.tau / n), ry * math.sin(k * math.tau / n)
        out.append((cx + x * c - y * s, cy + x * s + y * c))
    return out


def star(cx, cy, r, q=.55, a0=-90, n=5):
    return [(cx + (r if k % 2 == 0 else r * q) * math.cos(math.radians(a0 + k * 180 / n)),
             cy + (r if k % 2 == 0 else r * q) * math.sin(math.radians(a0 + k * 180 / n))) for k in range(2 * n)]


def curve(pts, n=14):
    """A smooth closed outline through the points."""
    out = []
    m = len(pts)
    for i in range(m):
        a, b, c, d = (pts[(i + j) % m] for j in (-1, 0, 1, 2))
        for k in range(n):
            t = k / n
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t
                                   + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def shift(m, dx, dy):
    """The mask moved, in pixels of the board, with nothing coming in at the edges."""
    out = Image.new("L", m.size, 0)
    out.paste(m, (round(dx * K), round(dy * K)))
    return out


def fat(m, r):
    """The mask grown by r all around, with round corners."""
    r *= K
    return m.filter(ImageFilter.GaussianBlur(r * .62)).point(lambda v: 255 if v > 26 else 0)


def num(m):
    return np.asarray(m, np.float32)[..., None] / 255


def both(a, b):
    return ImageChops.multiply(a, b)


def less(a, b):
    return ImageChops.subtract(a, b)


def union(*ms):
    out = ms[0]
    for m in ms[1:]:
        out = ImageChops.lighter(out, m)
    return out


class Toy:
    """A cell to paint in, in pixels of the board from the upper left of its body."""

    def __init__(self, w, h):
        self.w, self.h, self.mx, self.my = w, h, w / 6, h / 6
        self.size = (round(w * 4 / 3 * K), round(h * 4 / 3 * K))
        self.px = np.zeros((self.size[1], self.size[0], 3), np.float32)
        self.al = np.zeros((self.size[1], self.size[0], 1), np.float32)

    # shapes
    def poly(self, pts, soft=0.0):
        m = Image.new("L", self.size, 0)
        ImageDraw.Draw(m).polygon([((x + self.mx) * K, (y + self.my) * K) for x, y in pts], fill=255)
        if soft:
            m = m.filter(ImageFilter.GaussianBlur(soft * K)).point(lambda v: 255 if v > 127 else 0)
        return m

    def ell(self, cx, cy, rx, ry=None, a=0.0):
        return self.poly(ring(cx, cy, rx, ry, a))

    def rect(self, x0, y0, x1, y1, r=0.0):
        m = Image.new("L", self.size, 0)
        ImageDraw.Draw(m).rounded_rectangle([(x0 + self.mx) * K, (y0 + self.my) * K, (x1 + self.mx) * K, (y1 + self.my) * K], r * K, fill=255)
        return m

    def line(self, pts, w):
        m = Image.new("L", self.size, 0)
        d = ImageDraw.Draw(m)
        q = [((x + self.mx) * K, (y + self.my) * K) for x, y in pts]
        d.line(q, fill=255, width=round(w * K), joint="curve")
        for x, y in (q[0], q[-1]):
            d.ellipse([x - w * K / 2, y - w * K / 2, x + w * K / 2, y + w * K / 2], fill=255)
        return m

    # paint
    def lay(self, m, col, a=1.0, clip=None):
        k = num(both(m, clip) if clip else m) * a
        self.px = self.px * (1 - k) + np.asarray(col, np.float32) * k
        self.al = self.al * (1 - k) + k
        return self

    def glint(self, x, y, rx, ry, a=0.0, al=.9, clip=None):
        return self.lay(self.ell(x, y, rx, ry, a).filter(ImageFilter.GaussianBlur(K * .12)), WHITE, al, clip)

    def puff(self, m, cols, edge=1.5, deep=.3):
        """A round thing: light above, shade below and most along the lower right, with
        a little light thrown back at its rim."""
        base, lit, dark, line = (np.array(c, np.float32) for c in cols)
        box = m.getbbox()
        if box is None:
            return m
        if edge:
            self.lay(fat(m, edge), line)
        x0, y0, x1, y1 = box
        t = np.clip((np.arange(self.size[1], dtype=np.float32) - y0) / (y1 - y0), 0, 1)[:, None, None]
        px = base + (lit - base) * np.clip(1 - t / .6, 0, 1) * .8 + (dark - base) * np.clip((t - .55) / .45, 0, 1) * .5
        px = np.broadcast_to(px, self.px.shape).copy()
        k = min(x1 - x0, y1 - y0) / K * deep

        def beyond(s):
            return 1 - num(shift(m, -s * .75, -s).filter(ImageFilter.GaussianBlur(abs(s) * K * .5)))
        px += (dark - px) * np.clip(beyond(k) * 1.1, 0, 1) * .8
        px += (lit - px) * np.clip(beyond(-k * .5), 0, 1) * .65
        px += (lit - px) * np.clip(beyond(k * .25) - .3, 0, 1) * .45
        self.lay(m, px)
        return m

    def prism(self, top, h, cols, edge=1.5, bend=False, lid=None):
        """A flat-topped thing h tall: `top` is its upper face, in the colours of `lid`
        or its own. A bent front is that of a drum."""
        base, lit, dark, line = (np.array(c, np.float32) for c in cols)
        sil = top
        for s in np.arange(.5, h + .01, .5):
            sil = ImageChops.lighter(sil, shift(top, 0, s))
        front = less(sil, top)
        self.lay(fat(sil, edge), line)
        x0, y0, x1, y1 = sil.getbbox()
        ty0, ty1 = top.getbbox()[1], top.getbbox()[3]
        rows = np.arange(self.size[1], dtype=np.float32)[:, None, None]
        across = np.clip((np.arange(self.size[0], dtype=np.float32) - x0) / (x1 - x0), 0, 1)[None, :, None]
        t = np.clip((rows - (y1 - h * K * 1.15)) / (h * K * 1.15), 0, 1)
        px = base + (dark - base) * (.5 + .45 * t)
        px = np.broadcast_to(px, self.px.shape).copy()
        if bend:
            px += (lit - px) * np.exp(-((across - .27) / .13) ** 2) * .6
            px += (dark - px) * np.clip((across - .55) / .45, 0, 1) * .7
        else:
            px += (dark - px) * np.clip((across - .86) / .14, 0, 1) * .5
            px += (base - px) * np.clip((.1 - across) / .1, 0, 1) * .45
        self.lay(front, px)
        # a line of light where the front meets the ground's glow
        b2, l2, d2, _ = (np.array(c, np.float32) for c in (lid or cols))
        g = np.clip(((rows - ty0) / (ty1 - ty0) + across) / 2, 0, 1)
        px = l2 + (b2 - l2) * np.clip(g * 1.5, 0, 1)
        rim = num(less(top, shift(top, 1.3, 1.3)).filter(ImageFilter.GaussianBlur(K * .4)))
        low = num(less(top, shift(top, -1.4, -1.4)).filter(ImageFilter.GaussianBlur(K * .5)))
        px = px + (np.float32(255) - px) * rim * .75 + (d2 - px) * low * .4
        self.lay(top, px)
        # the edge between the two faces catches the light
        lip = both(less(top, shift(top, 0, -.9)).filter(ImageFilter.GaussianBlur(K * .15)), top)
        self.lay(lip, l2, .85)
        return top, front

    def clump(self, lobes, cols, edge=1.5):
        """Leaves in round tufts, those in front over those behind."""
        ms = [self.ell(*b) for b in sorted(lobes, key=lambda b: b[1])]
        sil = union(*ms)
        self.lay(fat(sil, edge), cols[3])
        for m in ms:
            self.lay(shift(m, .7, 1.4).filter(ImageFilter.GaussianBlur(K * .5)), cols[2], .8, sil)
            self.puff(m, cols, 0, .34)
        return sil

    def groove(self, pts, w, cols, clip=None):
        """A cut in a face: dark, with light on its lower lip."""
        m = self.line(pts, w)
        self.lay(shift(m, .5, .6), cols[1], .7, clip)
        return self.lay(m, mix(cols[2], cols[3], .45), .9, clip)

    def out(self):
        a = np.maximum(self.al, 1e-4)
        im = np.concatenate([np.clip(self.px / a, 0, 255), self.al * 255], 2).astype(np.uint8)
        return Image.fromarray(im, "RGBA").convert("RGBa").resize((CELL, CELL), Image.Resampling.LANCZOS).convert("RGBA")


def wall():
    return Toy(W, D)


def crate():
    return Toy(CW, CD)


def flat():
    return Toy(40.0, 40.0)


# ---------------------------------------------------------------- shared things


def slab(t, cols, r=6.0, lid=None):
    """A whole wall of one stuff."""
    return t.prism(t.rect(1, 0, W - 1, W - 1.5, r), F, cols, lid=lid)


def box(t, cols, r=3.0, lid=None, x=2.4, y=1.5, h=17.0):
    """A whole crate, a little wider than the cell's body so that it fills its square."""
    return t.prism(t.rect(-x, -y, CW + x, CD - h, r), h, cols, lid=lid)


def pits(t, cols, spots, clip):
    for x, y, rx, ry in spots:
        t.lay(t.ell(x + .4, y + .5, rx, ry), cols[1], .8, clip)
        t.lay(t.ell(x, y, rx, ry), mix(cols[0], cols[2], .7), .9, clip)


def planks(t, cols, top, front, x0, x1, y0, y1, bottom, n=4):
    for k in range(1, n):
        x = x0 + (x1 - x0) * k / n
        t.groove([(x, y0 - 1), (x, y1)], .8, cols, top)
        t.groove([(x, y1), (x, bottom)], .8, cols, front)


def beam(t, m, cols, clip=None):
    """A lath nailed onto a face."""
    m = both(m, clip) if clip else m
    t.lay(both(fat(m, .8), clip) if clip else fat(m, .8), cols[3], .85)
    t.puff(m, cols, 0, .12)


def nail(t, x, y, cols, r=1.1):
    t.lay(t.ell(x, y, r), cols[3], .8)
    t.glint(x - .3, y - .3, r * .35, r * .35)


def framed(t, cols, lath, cross=True, n=4):
    """A wooden crate with laths round its lid, and a cross on it."""
    top, front = box(t, cols)
    x0, y0, x1, y1, b = -2.4, -1.5, CW + 2.4, CD - 17, CD
    planks(t, cols, top, front, x0, x1, y0, y1, b, n)
    if cross:
        beam(t, t.line([(x0 + 4, y0 + 4), (x1 - 4, y1 - 4)], 5), lath, top)
        beam(t, t.line([(x1 - 4, y0 + 4), (x0 + 4, y1 - 4)], 5), lath, top)
    beam(t, less(top, t.rect(x0 + 5, y0 + 5, x1 - 5, y1 - 5, 1.5)), lath, top)
    for x in (x0, x1 - 5):
        beam(t, t.rect(x, y1 + 1, x + 5, b + 2), lath, front)
    for x in (x0 + 2.5, x1 - 2.5):
        for y in (y0 + 2.5, y1 - 2.5):
            nail(t, x, y, lath)
        nail(t, x, y1 + 8.5, lath)
    return top, front


def drum(t, cols, lid=None, rx=21.0, ry=15.0, h=26.0, cy=13.5):
    top = t.ell(CW / 2, cy, rx, ry)
    return t.prism(top, h, cols, bend=True, lid=lid)


def hoop(t, cols, front, cy, rx, ry, w):
    """A band round a drum, whose lid has its middle at cy."""
    m = less(t.ell(CW / 2, cy + w, rx + .1, ry), t.ell(CW / 2, cy, rx + .6, ry))
    m = both(m, front)
    t.lay(both(fat(m, .7), front), cols[3], .85)
    t.puff(m, cols, 0, .1)


def cap(t, top, cols=SNOW, drips=(), y=0.0):
    """Snow lying on a face down to y, running over its edge at `drips`: (x, down to, half width)."""
    m = top
    for x, long, w in drips:
        m = union(m, t.rect(x - w, y - 8, x + w, long, w))
    t.puff(m, cols, 1.2, .16)
    return m


def flake(t, cx, cy, r, w, col, a=1.0, clip=None):
    m = None
    for k in range(6):
        c, s = math.cos(math.radians(60 * k + 30)), math.sin(math.radians(60 * k + 30))
        p = t.line([(cx, cy), (cx + r * c, cy + r * s)], w)
        for q in (-1, 1):
            c2, s2 = math.cos(math.radians(60 * k + 30 + q * 50)), math.sin(math.radians(60 * k + 30 + q * 50))
            p = union(p, t.line([(cx + r * .55 * c, cy + r * .55 * s), (cx + r * .55 * c + r * .34 * c2, cy + r * .55 * s + r * .34 * s2)], w * .85))
        m = p if m is None else union(m, p)
    if a:
        t.lay(m, col, a, clip)
    return m


def bow(t, cx, cy, s, cols):
    for q in (-1, 1):
        t.puff(t.poly(curve([(cx, cy), (cx + q * s * .7, cy - s * .75), (cx + q * s * 1.25, cy - s * .2), (cx + q * s * .8, cy + s * .4)])), cols, 1.1, .25)
        t.lay(t.ell(cx + q * s * .72, cy - s * .16, s * .24, s * .16, q * -15), cols[2], .9)
    t.puff(t.ell(cx, cy, s * .34, s * .32), cols, 1.1)


def daisy(t, cx, cy, r, petal=WHITE, heart=YELLOW, line=(70, 100, 60), n=6):
    ms = [t.ell(cx + r * .62 * math.cos(k * math.tau / n + .3), cy + r * .62 * math.sin(k * math.tau / n + .3), r * .44) for k in range(n)]
    m = union(*ms)
    t.lay(fat(m, .7), line)
    t.lay(m, petal)
    t.puff(t.ell(cx, cy, r * .34), heart, 0)


def hazard(t, front, y0, y1):
    band = both(t.rect(-2, y0, W + 2, y1), front)
    t.lay(band, H("#ffd02a"))
    for k in range(-1, 6):
        x = k * 10.5
        t.lay(t.poly([(x, y1 + 1), (x + 5.2, y1 + 1), (x + 11, y0 - 1), (x + 5.8, y0 - 1)]), H("#33364e"), 1, band)
    t.lay(both(t.rect(-2, y0, W + 2, y0 + 1.3), front), WHITE, .45)
    t.lay(both(t.rect(W - 7, y0, W + 2, y1), front), H("#7a3a10"), .3)


def gem(t, x, y, w, h, a, cols):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    p = [(-w, 0), (-w, -h * .68), (0, -h), (w, -h * .68), (w, 0)]
    q = [(x + u * c - v * s, y + u * s + v * c) for u, v in p]
    m = t.poly(q, .3)
    t.lay(fat(m, 1.4), cols[3])
    mid = (x + .15 * w * c + h * .56 * s, y + .15 * w * s - h * .56 * c)
    foot = (x + .15 * w * c, y + .15 * w * s)
    t.lay(m, cols[0])
    t.lay(t.poly([q[0], q[1], mid, foot]), cols[1], .9, m)
    t.lay(t.poly([q[1], q[2], mid]), WHITE, .85, m)
    t.lay(t.poly([q[2], q[3], mid]), cols[1], .6, m)
    t.lay(t.poly([mid, q[3], q[4], foot]), cols[2], .85, m)


def moss(t, m, clip=None):
    m = both(m, clip) if clip else m
    t.puff(m, LIME, 1.1, .25)


def frond(t, x, y, long, a, cols, w=8.0, fall=14.0):
    """A palm leaf from (x, y), drooping."""
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    up, dn = [], []
    for k in range(13):
        q = k / 12
        px, py = x + long * q * c, y + long * q * s + fall * q * q
        wide = w * math.sin(math.pi * min(q * .92 + .08, 1)) ** .7 * .5
        zig = 1 if k % 2 else .72
        up.append((px + wide * s * zig, py - wide * abs(c) * .8 - wide * .3))
        dn.append((px - wide * s * zig, py + wide * zig))
    m = t.poly(up + dn[::-1], .25)
    t.puff(m, cols, 1.2, .3)
    t.lay(t.line([(x + long * q * c, y + long * q * s + fall * q * q) for q in (.08, .3, .55, .8)], .9), cols[2], .8, m)


def tier(t, y, half, h, cols):
    """A storey of a fir: its hem in round scallops."""
    n = 5
    pts = [(23, y - h)]
    pts += [(23 + half * .55, y - h * .42), (23 + half, y)]
    for k in range(n):
        x = 23 + half - 2 * half * (k + .5) / n
        pts += [(x + half * .1, y + 3.4), (x - half * .1, y + 3.4)]
        if k < n - 1:
            pts += [(23 + half - 2 * half * (k + 1) / n, y + .6)]
    pts += [(23 - half, y), (23 - half * .55, y - h * .42)]
    return t.puff(t.poly(pts, .7), cols, 1.4, .22)


def lantern(paper, band):
    t = crate()
    top = t.rect(-1.6, 0, 40, 36.4, 7)
    _, front = t.prism(top, 17, paper)
    whole = union(top, front)
    t.lay(t.ell(19.2, 18, 15, 13).filter(ImageFilter.GaussianBlur(K * 4)), H("#ffd45e"), .8, top)
    t.lay(t.ell(19.2, 46, 15, 6).filter(ImageFilter.GaussianBlur(K * 3)), H("#ffc04a"), .85, front)
    beam(t, less(top, t.rect(2.4, 4, 36, 32.4, 4)), band, top)
    for x in (-1.6, 17.2, 36):
        beam(t, t.rect(x, 37.4, x + 4, 56), band, front)
    beam(t, t.rect(-3, 49.6, 42, 56), band, front)
    return t, whole


LAMP = C("#fff0b8", "#fffdee", "#f2bd6a", "#6a3318")


def lotus(t, cx, cy, r, cols):
    for a in (-78, 78, -52, 52, -26, 26, 0):
        c, s = math.sin(math.radians(a)), math.cos(math.radians(a))
        long = r * (1 - abs(a) / 300)
        w = r * .3
        tip = (cx + long * c, cy - long * s)
        mid = (cx + long * .5 * c, cy - long * .5 * s)
        t.puff(t.poly(curve([(cx, cy + r * .1), (mid[0] - w * s, mid[1] - w * c), tip, (mid[0] + w * s, mid[1] + w * c)])), cols, .9, .25)


# ---------------------------------------------------------------- what things are made of


def grain(t, clip, cols, seed=1, n=9, a=.45, up=False):
    """The grain of wood on a face: long wavering lines and a knot or two."""
    r = random.Random(seed)
    x0, y0, x1, y1 = (v / K for v in clip.getbbox())
    x0, x1, y0, y1 = x0 - t.mx, x1 - t.mx, y0 - t.my, y1 - t.my
    for _ in range(n):
        if up:
            x, y, long = r.uniform(x0, x1), r.uniform(y0 - 4, y1), r.uniform(5, 14)
            p = [(x + r.uniform(-.3, .3), y + long * k / 4) for k in range(5)]
        else:
            x, y, long = r.uniform(x0 - 4, x1), r.uniform(y0, y1), r.uniform(6, 17)
            p = [(x + long * k / 4, y + r.uniform(-.3, .3)) for k in range(5)]
        t.lay(t.line(p, r.uniform(.45, .8)), cols[2] if r.random() < .7 else cols[1], a, clip)


def specks(t, clip, colours, seed=1, n=26, size=(.4, 1.2), a=.6):
    """Grit in stone, sand and rock."""
    r = random.Random(seed)
    x0, y0, x1, y1 = (v / K for v in clip.getbbox())
    for _ in range(n):
        s = r.uniform(*size)
        t.lay(t.ell(r.uniform(x0, x1) - t.mx, r.uniform(y0, y1) - t.my, s * r.uniform(1, 1.7), s), r.choice(colours), a, clip)


def patch(t, clip, col, spots, a=.5, soft=2.0):
    """Stains of another colour with soft edges: rust, warm light, damp."""
    for x, y, rx, ry in spots:
        t.lay(t.ell(x, y, rx, ry).filter(ImageFilter.GaussianBlur(K * soft)), col, a, clip)


def blades(t, xs, y, cols=LEAF, h=7.0):
    """Tufts of grass at the foot of a thing."""
    for k, x in enumerate(xs):
        for a in (-26, 24, 0):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            g = h * (1 if a == 0 else .78) * (1 + .15 * (k % 2))
            t.puff(t.poly([(x - 1.5 + a * .03, y), (x + g * s, y - g * c), (x + 1.5 + a * .03, y)], .15), cols, .8)


def crack(t, pts, cols, clip, w=1.1):
    t.groove(pts, w, cols, clip)


def ladybird(t, x, y, a=0):
    t.puff(t.ell(x, y - 2, 1.7, 1.5), IRON, .7)
    t.puff(t.ell(x, y, 2.8, 2.6), RED, .8)
    t.lay(t.line([(x, y - 2.4), (x, y + 2.4)], .5), RED[3])
    for q in (-1, 1):
        t.lay(t.ell(x + q * 1.4, y + .3, .6), RED[3])


BIRCH = C("#f3ead9", "#ffffff", "#c2b09c", "#5a4a44")
COLD = C("#aab4c4", "#e8eef8", "#717d95", "#3e465c")
GOLD = C("#ffc93a", "#fff3a8", "#dc8a12", "#7a4208")
RUST = H("#c8703c")
RIPE = C("#ff9a2e", "#ffdc8c", "#e2581a", "#7e2c0c")


# ---------------------------------------------------------------- walls


def w_stone(v=0):
    t = wall()
    cols = STONE if v == 0 else COLD
    top, front = slab(t, cols, 8)
    whole = union(top, front)
    patch(t, whole, H("#d8a878") if v == 0 else H("#8fa6d0"), [(12, 28, 9, 6), (36, 36, 8, 5), (30, 58, 9, 4)], .55)
    specks(t, whole, [cols[1], cols[2], mix(cols[2], cols[3], .4)], 3 + v, 34)
    if v == 0:
        crack(t, [(30, -1), (28, 8), (33, 14), (30, 22)], cols, top)
        crack(t, [(33, 14), (39, 17)], cols, top)
        crack(t, [(12, 46), (15, 53), (12, 60)], cols, front)
        moss(t, union(t.ell(3, 3, 10, 6), t.ell(12, 0, 7, 4), t.ell(1, 11, 4, 7)))
        ladybird(t, 21, 31)
        daisy(t, 6, 3.6, 5)
    else:
        crack(t, [(0, 24), (9, 26), (14, 33), (23, 34)], cols, top)
        crack(t, [(34, 45), (32, 54), (36, 62)], cols, front)
        moss(t, union(t.ell(40, 3, 9, 6), t.ell(31, 0, 7, 3.6), t.ell(45, 11, 3.6, 7)))
        moss(t, union(t.ell(36, 45, 8, 3.4), t.ell(41, 49, 4, 5), t.ell(31, 47, 3, 3.6)))
        daisy(t, 14, 15, 5.4, H("#ffd84a"), ORANGE, ORANGE[3])
        daisy(t, 21, 20, 4, H("#ffd84a"), ORANGE, ORANGE[3])
    blades(t, (5, 14, 35, 42) if v == 0 else (4, 24, 41), 65.6)
    return t


BLOSSOM = C("#ff9fc4", "#ffe0ee", "#e2609a", "#8a2a5c")


def w_tree(v=0):
    t = wall()
    m = t.puff(t.poly([(16, 44), (30, 44), (31, 58), (35, 64.5), (11, 64.5), (15, 58)], 1), BARK)
    grain(t, m, BARK, 2, 7, .8, True)
    lobes = [(23, 7, 13, 11), (9, 18, 11, 10), (37, 18, 11, 10), (23, 22, 14, 12), (7.5, 33, 10, 10), (38.5, 33, 10, 10), (23, 38, 14, 12), (12, 45, 9, 8), (34, 45, 9, 8)]
    if v == 0:
        sil = t.clump(lobes, LEAF)
        patch(t, sil, H("#ffe24a"), [(16, 6, 9, 5), (8, 15, 5, 4), (34, 14, 6, 4)], .35)
        for x, y in ((14, 14), (33, 9), (24, 26), (8, 34), (38, 29), (19, 45), (33, 44)):
            t.puff(t.ell(x, y, 3.2), RED, .9)
            t.puff(t.ell(x + 1.6, y - 3.2, 1.7, .9, -30), LIME, .5)
            t.glint(x - .9, y - 1, .9, .7)
    else:
        sil = t.clump(lobes, BLOSSOM)
        patch(t, sil, H("#fff2c8"), [(16, 6, 9, 5), (8, 15, 5, 4), (34, 14, 6, 4)], .5)
        for x, y, a in ((3, 26, -40), (43, 25, 30), (15, 51, 20), (32, 3, -20), (27, 32, 25)):
            t.puff(t.ell(x, y, 4, 2, a), LIME, .9)
        for x, y in ((14, 13), (32, 11), (22, 24), (8, 34), (37, 34), (21, 42), (33, 47)):
            daisy(t, x, y, 5, WHITE, YELLOW, BLOSSOM[2], 5)
    t.glint(16, 3, 4, 1.7, -22, .7, sil)
    blades(t, (9, 37), 65.6)
    return t


def w_stump(v=0):
    t = wall()
    bark = C("#b06a30", "#eaa862", "#74401c", "#472210") if v == 0 else BIRCH
    for x, a in ((6, 24), (40, -24), (23, 0)):
        t.puff(t.ell(x, 60, 7, 4.5, a), bark)
    top = t.ell(W / 2, 19, 21.5, 17.5)
    lid = C("#ffd07a", "#fff0bc", "#eba040", "#5a3420")
    _, front = t.prism(top, 26, bark, bend=True, lid=lid)
    if v == 0:
        grain(t, front, bark, 5, 22, .8, True)
        for x in (8, 17, 28, 37):
            t.groove([(x, 38 - abs(x - 23) * .25), (x + .8, 57 - abs(x - 23) * .25)], 1.1, bark, front)
    else:
        for x, y, w in ((4, 39, 5), (15, 45, 8), (30, 42, 7), (40, 47, 5), (8, 53, 6), (24, 55, 8), (37, 56, 5), (22, 39, 4)):
            t.lay(t.ell(x, y, w * .62, .95), H("#4a3c3a"), .9, front)
    ringed = less(t.ell(W / 2, 19, 21.5, 17.5), t.ell(W / 2, 19, 19.6, 15.8))
    t.lay(ringed, bark[0] if v == 0 else H("#d8c6ae"), .85)
    for r in (.7, .47, .24):
        t.lay(less(t.ell(W / 2, 19, 21.5 * r, 17.5 * r), t.ell(W / 2, 19, 21.5 * r - 1, 17.5 * r - .9)), H("#cc7c28"), .85)
    t.groove([(23, 19), (33, 26)], .9, lid, top)
    if v == 0:
        moss(t, union(t.ell(5, 27, 6, 4), t.ell(2.5, 34, 3.4, 6)))
        for x, y, r in ((37, 50, 6), (43, 56, 4)):     # shelf mushrooms on its side
            t.puff(t.ell(x, y, r, r * .56), RIPE, 1)
            t.lay(t.ell(x, y + r * .3, r * .8, r * .2), CREAM[1], .9)
    else:
        t.puff(t.line([(42, 62), (40, 50), (43, 40), (39, 30), (41, 20)], 1.6), LEAF, .8)
        for x, y, a in ((37, 54, 30), (44.5, 46, -30), (37, 38, 40), (43.5, 31, -20), (38, 22, 30)):
            t.puff(t.ell(x, y, 3.4, 2.2, a), LEAF, .9)
        t.puff(t.ell(9, 8, 5, 3, 35), LIME, 1)
    blades(t, (3, 21), 66)
    return t


def fish(t, cx, cy, s, cols, a=0.0, al=1.0):
    c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
    q = lambda p: [(cx + (x * c - y * d) * s, cy + (x * d + y * c) * s) for x, y in p]
    tail = t.poly(q([(4, 0), (10, -5), (8.6, 0), (10, 5)]), .4)
    fin = t.poly(q([(-2, -4), (3, -7.5), (4, -3)]), .3)
    t.puff(union(tail, fin), (cols[2], cols[0], cols[2], cols[3]), .9)
    m = t.puff(t.poly(curve(q([(-8.5, 0), (-3, -4.8), (3, -3.6), (6, 0), (3, 3.6), (-3, 4.8)]))), cols, 1)
    t.lay(t.poly(q([(-1, -6), (1.4, -6), (1.4, 6), (-1, 6)])), WHITE, .9, m)
    x, y = q([(-5, -1)])[0]
    t.lay(t.ell(x, y, 1.3 * s), WHITE)
    t.lay(t.ell(x, y, .75 * s), IRON[3])


def w_ice(v=0):
    t = wall()
    top, front = slab(t, ICE, 6)
    whole = union(top, front)
    patch(t, whole, H("#b18cff"), [(36, 38, 12, 9), (40, 60, 9, 6)], .38, 3)
    patch(t, whole, H("#6ff0e0"), [(8, 34, 10, 9), (10, 60, 9, 5)], .5, 3)
    t.lay(less(t.rect(5, 4, W - 5, W - 5.5, 4), t.rect(6.2, 5.2, W - 6.2, W - 6.7, 3.4)), WHITE, .6)
    if v == 0:
        flake(t, 23.7, 23, 13, 2.6, ICE[2], .55, top)
        flake(t, 23, 22, 13, 2.6, WHITE, 1, top)
    else:   # a fish caught in it
        fish(t, 23.5, 23, 1.5, ORANGE, -12)
        t.lay(top, H("#a9e8ff"), .3)
        for x, y, r in ((10, 13, 1.5), (13, 9, 1), (37, 33, 1.6), (33, 37, 1)):
            t.lay(less(t.ell(x, y, r), t.ell(x, y, r - .5)), WHITE, .95)
        t.lay(t.poly([(30, 0), (37, 0), (17, 46), (10, 46)]), WHITE, .28, top)
    t.lay(t.line([(45, 30), (37, 34), (34, 40)], .8), WHITE, .8, top)
    t.glint(9, 54, 2, 6, 18, .75, front)
    t.glint(14, 54, 1, 6, 18, .6, front)
    t.glint(10, 6.6, 5, 1.6, -10, .95)
    m = union(*[t.ell(x, 64, 5, 2.6) for x in (3, 11, 36, 43)])
    t.puff(m, SNOW, .9)
    return t


def w_snow(v=0):
    t = wall()
    top, front = t.prism(t.poly(curve([(1, 12), (6, 2), (15, 1), (23, -1), (33, 1), (41, 2), (45.4, 12), (45, 25), (45.4, 37), (39, 45), (28, 44), (18, 46), (7, 45), (.6, 37), (1.4, 25)])), F, SNOW)
    patch(t, top, H("#ffd9ec"), [(12, 10, 10, 6)], .6, 3)
    patch(t, union(top, front), H("#8fb0ff"), [(38, 38, 9, 7), (36, 58, 11, 6)], .45, 3)
    specks(t, union(top, front), [WHITE, H("#8fc4ff")], 6, 20, (.35, .7), .9)
    if v == 0:   # a sprig of pine and berries dropped on it, and tracks
        for k in range(4):
            x, y = 26 + k * 3.6, 18 - k * 2.6
            for a in (-100, 25):
                c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
                t.puff(t.line([(x, y), (x + 7 * c, y + 7 * s)], 2), DLEAF, .8, .2)
        t.puff(t.line([(24, 19.5), (39, 8.6)], 1.6), BARK, .7)
        for x, y in ((23, 18), (26, 22.4), (21.4, 22.6)):
            t.puff(t.ell(x, y, 2.5), RED, .9)
            t.glint(x - .7, y - .8, .7, .6)
        for x, y in ((10, 27), (15.5, 33), (10, 39)):
            t.lay(union(t.ell(x, y, 1.9, 1.6), *[t.ell(x - 1.9 + d * 1.9, y - 2.4, .8) for d in range(3)]), H("#86aee8"), .85, top)
    else:   # crystals grown out of it
        gem(t, 13, 33, 4, 19, -16, ICE)
        gem(t, 32, 33, 4.4, 21, 15, C("#b99cff", "#ece0ff", "#7f5ce0", "#3f2a8a"))
        gem(t, 22.5, 35, 5.6, 29, 0, DICE)
        t.puff(t.poly(curve([(6, 36), (13, 31), (23, 33), (33, 31), (40, 36), (33, 40), (13, 40)])), SNOW, 0)
    flake(t, 34, 55, 4.4, 1.2, WHITE, .95, front)
    flake(t, 12, 56, 3.2, 1, WHITE, .8, front)
    t.glint(12, 6, 6, 2, -14, .95, top)
    return t


def w_igloo(v=0):
    t = wall()
    m = t.poly(curve([(0, 60), (-1, 34), (4, 14), (14, 3), (23, 0), (32, 3), (42, 14), (47, 34), (46, 60), (36, 64.5), (10, 64.5)]))
    # its flag
    t.puff(t.rect(22, -10, 24, 4, .8), PLANK, .9)
    t.puff(t.poly([(24, -10), (35, -6.6), (24, -2.6)], .4), RED if v == 0 else YELLOW, 1)
    t.puff(m, C("#d3efff", "#ffffff", "#7fb8ee", "#2f5c9e"), 1.5, .22)
    patch(t, m, H("#c3a8ff"), [(41, 38, 6, 13)], .4, 3)
    patch(t, m, H("#8ff0e8"), [(4, 40, 5, 12)], .5, 3)
    for y, k in ((16, .8), (30, .96), (44, 1.02)):
        t.lay(less(t.ell(23, y - 2, 25 * k, 8), t.ell(23, y - 3.3, 25.5 * k, 8)), H("#6fa8e2"), .9, m)
    for x0, y0, x1, y1 in ((23, 2, 23, 11), (12, 14, 10, 27), (34, 14, 36, 27), (23, 20, 23, 33), (4, 30, 3, 43), (42, 30, 43, 43)):
        t.lay(t.line([(x0, y0), (x1, y1)], 1.2), H("#6fa8e2"), .9, m)
    t.puff(union(t.ell(23, 47, 13.5, 13), t.rect(9.5, 47, 36.5, 64.5, 2)), SNOW, 1.4, .2)
    hole = union(t.ell(23, 48.5, 9, 9), t.rect(14, 48.5, 32, 64, 1))
    if v == 0:   # somebody is in
        t.lay(hole, H("#a8461c"))
        t.lay(t.ell(23, 58, 10, 12).filter(ImageFilter.GaussianBlur(K * 2)), H("#ffc83c"), 1, hole)
        t.lay(t.ell(23, 62, 6, 8).filter(ImageFilter.GaussianBlur(K * 1.5)), H("#fff3b0"), 1, hole)
    else:
        t.puff(hole, PLANK, 1, .12)
        grain(t, hole, PLANK, 3, 9, .7, True)
        for x in (19.5, 26.5):
            t.groove([(x, 40), (x, 65)], .8, PLANK, hole)
        t.puff(t.ell(29, 54, 1.3), GOLD, .7)
        t.puff(less(t.ell(23, 47.5, 4.6), t.ell(23, 47.5, 2.6)), DLEAF, .8)
        t.puff(t.ell(23, 51.4, 1.6), RED, .7)
    t.glint(9, 15, 2.6, 5.4, 36, .9, m)
    return t


def scuffs(t, clip, seed, n=7):
    r = random.Random(seed)
    for _ in range(n):
        x, y = r.uniform(4, 40), r.uniform(3, 60)
        t.lay(t.line([(x, y), (x + r.uniform(2, 6), y - r.uniform(.6, 2))], .5), WHITE, .7, clip)


def w_steel(v=0):
    t = wall()
    cols = GREY if v == 0 else C("#6f9ad8", "#c2deff", "#42639f", "#1c2c58")
    top, front = slab(t, cols, 5)
    whole = union(top, front)
    if v == 0:
        patch(t, whole, RUST, [(3, 3, 7, 5), (44, 40, 6, 7), (42, 48, 6, 4), (6, 47, 5, 3)], .75, 1.6)
        patch(t, whole, H("#8fd0ff"), [(28, 12, 12, 7)], .4, 3)
    else:   # blue, for a wall of copper passed for a crate
        patch(t, whole, RUST, [(4, 41, 5, 5), (43, 4, 6, 4)], .7, 1.6)
    hazard(t, front, 50, 60)
    t.lay(less(t.rect(6, 5, W - 6, W - 6.5, 4), t.rect(7.3, 6.3, W - 7.3, W - 7.8, 3)), cols[2], .8)
    scuffs(t, top, 4 + v)
    if v == 0:
        t.prism(t.ell(23, 21, 8.5, 7.5), 3, IRON, 1)
        t.puff(t.ell(23, 21, 5, 4.2), C("#38e0ff", "#d8ffff", "#1296d8", "#0c3a66"), .9)
        t.glint(21.4, 19.6, 1.6, .9, -20)
    else:   # a pressure gauge
        t.prism(t.ell(23, 21, 11, 10), 2.6, GOLD, 1.1)
        t.lay(t.ell(23, 21, 8.4, 7.6), CREAM[1])
        for k in range(7):
            a = math.radians(150 + k * 40)
            t.lay(t.line([(23 + 6.2 * math.cos(a), 21 + 5.6 * math.sin(a)), (23 + 7.4 * math.cos(a), 21 + 6.7 * math.sin(a))], 1), RED[0] if k > 4 else IRON[3])
        t.lay(t.line([(23, 21), (27.6, 16.6)], 1.3), RED[0])
        t.lay(t.ell(23, 21, 1.4), IRON[3])
    for x in (7, 39):
        for y in (6.5, 38):
            t.puff(t.ell(x, y, 2.3, 2.1), GOLD if v == 0 else IRON, .7)
    t.glint(16, 9, 5, 1.2, -4, .8, top)
    return t


def w_machine(v=0):
    t = wall()
    cols = TEAL if v == 0 else C("#fff0cf", "#ffffff", "#e0b987", "#6e452c")
    top, front = slab(t, cols, 6)
    t.lay(both(t.rect(-2, 46, 48, 66), front), (ORANGE if v == 0 else PURPLE)[0], .95)
    t.lay(both(t.rect(-2, 58, 48, 66), front), (ORANGE if v == 0 else PURPLE)[2], .7)
    t.lay(both(t.rect(-2, 46.4, 48, 48), front), WHITE, .5)
    t.puff(t.rect(8, 6, 38, 27, 4), IRON, 1.2, .1)
    if v == 0:
        t.lay(t.rect(10.5, 8.5, 35.5, 24.5, 2.5), H("#0d3a4e"))
        for x in (16, 22, 28):
            t.lay(t.line([(x, 9), (x, 24)], .4), H("#2f8a8a"), .7)
        t.lay(t.line([(12, 18), (17, 18), (20, 11.5), (24.5, 22.5), (28, 15), (30, 18), (34, 18)], 1.7), H("#7dff9a"))
    else:   # a face on its screen
        t.lay(t.rect(10.5, 8.5, 35.5, 24.5, 2.5), H("#2a2f6e"))
        for x in (17, 29):
            t.lay(t.rect(x - 1.8, 11.6, x + 1.8, 17, 1.6), H("#6ff6ff"))
        t.lay(less(t.ell(23, 17.6, 4.6, 4), t.rect(10, 10, 36, 18.4)), H("#6ff6ff"))
    t.glint(14, 10.6, 3, .9, -8, .6)
    for x, c in ((12, RED), (20, YELLOW), (28, LIME)):
        t.puff(t.ell(x, 35.6, 2.9, 2.6), c, .9)
        t.glint(x - .8, 34.6, .9, .7)
    t.puff(t.rect(33.5, 33, 38, 38.4, 1), CREAM if v == 0 else BLUE, .9)
    for y in (50, 54, 58):
        t.lay(t.rect(12, y, 34, y + 1.9, .9), (ORANGE if v == 0 else PURPLE)[3], .9, front)
    for x in (6.6, 39.4):
        t.puff(t.ell(x, 55, 1.6), GREY, .7)
    return t


def w_gear(v=0):
    t = wall()
    base = IRON if v == 0 else C("#4f9a80", "#a2e6c8", "#2c6656", "#143a34")
    top, front = slab(t, base, 5)
    patch(t, top, RUST, [(43, 42, 7, 6), (3, 40, 4, 5)], .6, 1.6)
    hazard(t, front, 50, 60)
    scuffs(t, top, 8 + v)

    def cog(cx, cy, r, n, cols, hub):
        g = union(t.ell(cx, cy, r * .76, r * .73), *[t.poly([(cx + r * math.cos(a + d) * q, cy + r * .96 * math.sin(a + d) * q) for d, q in ((-1.36 / n, 1), (1.36 / n, 1), (2.1 / n, .7), (-2.1 / n, .7))], .4) for a in (k * math.tau / n for k in range(n))])
        t.prism(g, 2.4, cols, 1.1)
        t.lay(t.ell(cx, cy, r * .37, r * .35), cols[3])
        t.puff(t.ell(cx, cy + .4, r * .28, r * .26), hub, 0)
    if v == 0:
        cog(31, 30, 11.5, 8, C("#ff8a5a", "#ffd0b0", "#d04a2c", "#6c1f18"), GREY)
        cog(17.5, 17, 14.5, 8, YELLOW, RED)
        t.glint(11, 9.5, 3.2, 1.2, -35, .9)
    else:
        cog(15, 29, 11.5, 8, GREY, YELLOW)
        cog(29, 17, 14.5, 8, C("#ff8a5a", "#ffd0b0", "#d04a2c", "#6c1f18"), GREY)
        t.glint(23, 9.5, 3.2, 1.2, -35, .9)
    return t


def molten(t, pts, clip, w=3.6):
    t.lay(t.line(pts, w * 2.4).filter(ImageFilter.GaussianBlur(K * 1.6)), H("#ff5a2a"), .55, clip)
    t.lay(t.line(pts, w), H("#c22a1c"), 1, clip)
    t.lay(t.line(pts, w * .64), H("#ff8a1e"), 1, clip)
    t.lay(t.line(pts, w * .26), H("#fff2a0"), 1, clip)


COAL = C("#54536a", "#a09fb8", "#302f44", "#17162a")


def w_basalt(v=0):
    t = wall()
    cols = BASALT if v == 0 else COAL
    top, front = slab(t, cols, 8)
    whole = union(top, front)
    specks(t, whole, [cols[1], cols[2], H("#d08ab0") if v == 0 else H("#7f86c8")], 5 + v, 34, (.4, 1.3), .55)
    if v == 0:
        for pts in ([(5, 13), (15, 17), (20, 27), (32, 30), (42, 25)], [(20, 27), (15, 38), (18, 47), (14, 56), (17, 62)], [(15, 17), (22, 7), (21, -2)], [(32, 30), (35, 44), (32, 52)]):
            molten(t, pts, whole)
    else:   # brimful, and running over the edge
        t.lay(t.rect(4, 5, 42, 40, 14).filter(ImageFilter.GaussianBlur(K * 2.5)), H("#ff5a2a"), .6, top)
        pool = t.poly(curve([(6, 24), (8, 12), (18, 9), (28, 11), (38, 8), (41, 20), (38, 33), (27, 36), (16, 35), (8, 35)]))
        runs = [(13, 53, 2.6), (34, 60, 4)]
        pool = union(pool, *[t.rect(x - w, 26, x + w, y, w) for x, y, w in runs])
        t.lay(fat(pool, 1.4), COAL[3])
        t.puff(pool, ORANGE, 0, .1)
        for x, y, w in runs:
            t.lay(t.rect(x - w * .4, 36, x + w * .1, y - w, w * .2), YELLOW[1], .8)
        for x, y, u in ((14, 15, 3), (33, 24, 4.6), (22, 30, 2.6), (24, 12.6, 1.6)):     # crust adrift on it
            t.puff(t.poly(ring(x, y, u, u * .72, 14, 6), .8), COAL, .8)
    t.glint(9, 6.5, 4, 1.5, -20, .6, top)
    t.glint(36, 5, 4, 1.3, 8, .45, top)
    for x, y, rx in ((4, 63, 4), (11, 64.4, 3), (42, 63, 4.4)):
        t.puff(t.ell(x, y, rx, rx * .7), cols, 1)
    return t


def w_volcano(v=0):
    t = wall()
    rock = C("#a5645a", "#eca894", "#6a3444", "#30152a") if v == 0 else C("#5f8a86", "#aee0d0", "#345460", "#142a38")
    band = (H("#e0a070"), H("#7c3f58")) if v == 0 else (H("#8fc49a"), H("#3a5a78"))
    m = t.poly(curve([(-1, 60), (0, 44), (5, 28), (8, 13), (38, 13), (41, 28), (46, 44), (47, 60), (37, 65), (9, 65)]))
    t.puff(m, rock, 1.5, .25)
    for y, c in ((30, band[0]), (39, band[1]), (49, band[0]), (57, band[1])):   # layers of old lava
        t.lay(t.line([(x, y + 2.4 * math.sin(x * .33 + y) + (x - 23) ** 2 * -.006) for x in range(-4, 52, 3)], 2.4), c, .6, m)
    specks(t, m, [rock[1], rock[2]], 9, 26, (.4, 1.1), .6)
    for x, long, w in ((12.5, 33, 3.2), (23.5, 44, 4.2), (34, 28, 3)):
        d = t.rect(x - w, 12, x + w, long, w)
        t.lay(fat(d, 2).filter(ImageFilter.GaussianBlur(K)), H("#ff6a2a"), .5, m)
        t.lay(fat(d, .9), H("#a81e22"), 1, m)
        t.puff(d, ORANGE, 0, .25)
        t.lay(t.rect(x - w * .3, 14, x + w * .15, long - w, w * .2), H("#fff0a0"), .85, m)
    t.puff(t.ell(23, 11.5, 18, 10.5), rock)
    t.lay(t.ell(23, 11, 14.2, 7.4), H("#d8361c"))
    t.puff(t.ell(23, 11.8, 12.6, 6), YELLOW, 0)
    t.puff(t.ell(17, 5.5, 3.8, 3.5), ORANGE, 1)
    t.puff(t.ell(29, 3, 2.8, 2.6), YELLOW, 1)
    if v:
        for x, y in ((5, 57), (39, 60)):
            t.puff(t.ell(x, y, 4, 2.8), LIME, .9)
    return t


def w_crystal(v=0):
    t = wall()
    big, mid, small = (PURPLE, C("#6f8cff", "#cfdcff", "#3a4fd0", "#1c2470"), PINK) if v == 0 else (C("#2fd6a0", "#c4ffe4", "#0f8f78", "#07443f"), C("#46d0f0", "#d4faff", "#1a86c8", "#0c3a66"), C("#ffd84a", "#fff8c0", "#e89a1c", "#7a4208"))
    t.puff(t.poly(curve([(0, 58), (4, 46), (14, 41), (32, 41), (42, 46), (46, 58), (37, 65), (9, 65)])), COAL, 1.5, .25)
    t.lay(t.ell(23, 48, 20, 9).filter(ImageFilter.GaussianBlur(K * 2.4)), big[0], .5, t.ell(23, 53, 23, 12))
    gem(t, 11, 52, 5.5, 31, -20, mid)
    gem(t, 36, 52, 5.5, 29, 20, mid)
    gem(t, 23, 53, 8.2, 54, 0, big)
    gem(t, 14.5, 59, 4.6, 19, -10, small)
    gem(t, 32.5, 59, 4.6, 17, 10, small)
    for x in (5.5, 23, 42):
        t.puff(t.ell(x, 61, 5.5, 3.6), COAL, 1.1)
    for x, y in ((3, 22), (43, 14), (35, 3)):
        t.lay(union(t.poly(star(x, y, 3.4, .22, -90, 4))), WHITE, .95)
    return t


def w_temple(v=0):
    t = wall()
    cols = GREY if v == 0 else C("#dcc08c", "#fff0c8", "#a5835a", "#55401f")
    top, front = slab(t, cols, 6)
    whole = union(top, front)
    patch(t, whole, H("#7fc07a"), [(8, 38, 8, 7), (38, 10, 9, 7), (34, 60, 11, 4)], .55, 2.6)
    specks(t, whole, [cols[1], cols[2]], 11 + v, 30)
    t.groove([(23, 56), (23, 64)], 1, cols, front)
    t.groove([(1, 56), (45, 56)], 1, cols, front)
    t.lay(t.line([(-1 + k * 4, 49.6 if k % 2 else 52.8) for k in range(13)], 1.5), H("#e8653a") if v == 0 else TEAL[0], .9, front)
    crack(t, [(40, 30), (37, 37), (41, 44)], cols, top)
    if v == 0:   # a spiral painted in the cut, round a jade
        p = [(22 + r * math.cos(a), 23 + r * .92 * math.sin(a)) for a, r in ((k * .3, 4 + k * .5) for k in range(20))]
        t.groove(p, 2.6, cols, top)
        t.lay(t.line(p, 1.3), H("#ffb43c"), .95, top)
        t.puff(t.ell(22, 23, 3.8), TEAL, 1)
        t.glint(20.8, 21.8, 1.2, .8, -30)
    else:   # a gold sun with a face
        for k in range(8):
            a = k * math.tau / 8
            t.puff(t.poly([(22 + 9 * math.cos(a - .22), 22 + 8.4 * math.sin(a - .22)), (22 + 15 * math.cos(a), 22 + 14 * math.sin(a)), (22 + 9 * math.cos(a + .22), 22 + 8.4 * math.sin(a + .22))], .3), RED, .8)
        t.puff(t.ell(22, 22, 9, 8.4), GOLD, 1)
        for x in (18.6, 25.4):
            t.lay(t.ell(x, 20.6, 1.2, 1.7), GOLD[3])
        t.lay(less(t.ell(22, 23, 4, 3.6), t.rect(10, 10, 34, 23.8)), GOLD[3])
    moss(t, union(t.ell(38, 2, 11, 6), t.ell(45, 9, 4.5, 8), t.ell(29, 1, 6, 3.6), t.ell(43, 16, 3, 5)))
    moss(t, union(t.ell(2, 42, 5.5, 5), t.ell(8, 45, 6, 4.2), t.ell(3, 48, 4, 5)))
    daisy(t, 39, 3, 5.4, H("#ffb0cc") if v == 0 else H("#fff0f8"), YELLOW, PINK[3])
    blades(t, (16, 42), 65.8)
    t.glint(11, 5.5, 5, 1.5, -8, .85, top)
    return t


def w_palm(v=0):
    t = wall()
    trunk = PLANK if v == 0 else C("#9ac24a", "#dcf08c", "#5c8a2c", "#2c4a18")
    for k in range(5):
        y = 61 - k * 7.4
        t.puff(t.ell(23, y, 9 - k * .7, 5.2), trunk, 1.3)
        t.lay(less(t.ell(23, y + 1.6, 7.6 - k * .7, 3.2), t.ell(23, y + .4, 7.8 - k * .7, 3.2)), trunk[3], .4)
    back, fore = (DLEAF, LEAF) if v == 0 else (LEAF, LIME)
    for a, long, fall in ((-150, 26, 14), (-30, 26, 14), (-90, 19, 0)):
        frond(t, 23, 18, long, a, back, 13, fall)
    for a, long, fall in ((172, 28, 22), (8, 28, 22), (125, 23, 17), (55, 23, 17), (-125, 23, 6), (-55, 23, 6)):
        frond(t, 23, 16, long, a, fore, 14, fall)
    if v == 0:
        for x, y in ((18.5, 24), (27.5, 24), (23, 28)):
            t.puff(t.ell(x, y, 4.6), CHOC, 1.1)
            for d in (-1.2, 1.2):
                t.lay(t.ell(x + d, y - .4, .6), CHOC[3])
            t.lay(t.ell(x, y + 1.4, .6), CHOC[3])
    else:   # a hand of bananas
        for x, a in ((16.5, 24), (20.6, 9), (25.4, -9), (29.5, -24)):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            t.puff(t.poly(curve([(x - 2.6, 21), (x + 2.6, 21), (x + 2.8 - s * 9, 29), (x - s * 15, 36), (x - 2.6 - s * 7, 29)])), YELLOW, 1, .25)
            t.lay(t.ell(x - s * 14.6, 35.4, 1, .9), CHOC[3])
        t.puff(t.ell(23, 20, 7, 3), LIME, 1)
    blades(t, (12, 34), 66)
    return t


def w_totem(v=0):
    t = wall()
    cols = STONE if v == 0 else C("#b8703a", "#eeb274", "#7c4322", "#421e0e")
    top, front = slab(t, cols, 7)
    whole = union(top, front)
    if v == 0:
        specks(t, whole, [cols[1], cols[2]], 21, 34)
    else:
        grain(t, whole, cols, 22, 26, .7, True)
    paint = (RED, BLUE, YELLOW) if v == 0 else (TEAL, ORANGE, CREAM)
    t.puff(t.rect(3, 15, 43, 23, 4), cols, 1.2, .2)
    t.lay(t.line([(5, 21), (9, 17), (13, 21), (17, 17), (21, 21), (25, 17), (29, 21), (33, 17), (37, 21), (41, 17)], 1.6), paint[0][0], 1)
    for q in (-1, 1):   # war paint on the cheeks
        for k, c in enumerate((paint[0], paint[1])):
            t.lay(t.line([(23 + q * 19, 38 + k * 4), (23 + q * 11, 40 + k * 4)], 2.2), c[0], .95, whole)
    for x in (13, 33):
        t.puff(t.ell(x, 30, 7, 6.2), CREAM if v == 0 else YELLOW, 1.3)
        t.lay(t.ell(x + (1 if x < 23 else -1), 31, 3.1, 3.4), cols[3])
        t.glint(x - .4, 29.4, 1.1, 1.1)
    t.puff(t.poly([(23, 25), (28.5, 42), (17.5, 42)], 1.2), paint[1] if v == 0 else paint[0], 1.2)
    t.lay(t.rect(8, 47, 38, 59, 5), cols[3], 1, whole)
    t.lay(t.rect(10, 50, 36, 57.4, 3), RED[2], 1, whole)
    for k in range(4):
        t.puff(t.rect(10 + k * 6.7, 48.5, 15.6 + k * 6.7, 54.5, 1.2), CREAM, 0, .15)
    if v == 0:
        frond(t, 23, 6, 21, -172, LEAF, 9, 7)
        frond(t, 23, 6, 21, -8, LEAF, 9, 7)
        daisy(t, 23, 5, 7.6, H("#ff7fb0"), YELLOW, PINK[3])
    else:   # a crown of feathers
        for a, c in ((-62, TEAL), (62, TEAL), (-34, RED), (34, RED), (0, YELLOW)):
            s, d = math.sin(math.radians(a)), math.cos(math.radians(a))
            t.puff(t.ell(23 + 11 * s, 10 - 11 * d, 3.6, 8.6, a), c, 1)
            t.lay(t.line([(23 + 5 * s, 10 - 5 * d), (23 + 17 * s, 10 - 17 * d)], .8), c[2], .8)
        t.puff(t.ell(23, 11, 5, 3.6), GOLD, 1)
    blades(t, (4, 42), 65.8)
    return t


def w_sandstone(v=0):
    t = wall()
    cols = SAND if v == 0 else C("#e59a68", "#ffd2a8", "#b8623c", "#6a2c18")
    top, front = slab(t, cols, 5)
    whole = union(top, front)
    for y, c in ((50, H("#e08a4c")), (59, H("#fbe0a8"))) if v == 0 else ((50, H("#f8c890")), (59, H("#a85038"))):   # layers in the stone
        t.lay(t.line([(x, y + 1.1 * math.sin(x * .4)) for x in range(-3, 51, 3)], 3), c, .6, front)
    specks(t, whole, [cols[1], cols[2], WHITE], 31 + v, 40, (.35, .9))
    t.lay(less(t.rect(5, 4, W - 5, W - 5.5, 3.5), t.rect(6.3, 5.3, W - 6.3, W - 6.8, 2.6)), cols[2], .6)
    for x, y in ((8.4, 7.4), (37.6, 7.4), (8.4, 37.4), (37.6, 37.4)):
        t.puff(t.ell(x, y, 1.9), TEAL if v == 0 else GOLD, .7)
    if v == 0:
        t.puff(t.ell(23, 21.5, 8.2, 7.6), C("#ff8a2a", "#ffe07a", "#e04a1c", "#7c2a0c"), 1, .2)
        for k in range(8):
            a = k * math.tau / 8
            t.puff(t.line([(23 + 11.2 * math.cos(a), 21.5 + 10.4 * math.sin(a)), (23 + 13.8 * math.cos(a), 21.5 + 12.8 * math.sin(a))], 2.2), TEAL if k % 2 else RED, .6)
        t.glint(20, 18, 2.7, 1.5, -30, .85)
    else:   # a scarab in blue and gold
        for q in (-1, 1):
            t.puff(t.poly(curve([(23 + q * 4, 17), (23 + q * 15, 10), (23 + q * 16, 17), (23 + q * 11, 25), (23 + q * 4, 26)])), GOLD, 1, .2)
            for y0 in (31, 27):
                t.lay(t.line([(23 + q * 5, y0), (23 + q * 11, y0 + 4)], 1.5), BLUE[3], 1, top)
        t.puff(t.ell(23, 25, 7.4, 9), BLUE, 1.1)
        t.lay(t.line([(23, 19), (23, 33.6)], .9), BLUE[3])
        t.puff(t.ell(23, 14.6, 4.8, 3.6), BLUE, 1)
        t.puff(t.ell(23, 8.6, 2.8), RED, .9)
        t.glint(20, 22, 1.4, 2.6, 20)
    t.groove([(1, 54.5), (45, 54.5)], .9, cols, front)
    t.groove([(15, 46), (15, 54)], .9, cols, front)
    t.groove([(30, 55), (30, 64)], .9, cols, front)
    return t


def spines(t, x, y, s=1.2):
    t.lay(t.line([(x - s, y - s * .8), (x + s, y + s * .8)], .7), CREAM[1], .95)
    t.lay(t.line([(x + s, y - s * .8), (x - s, y + s * .8)], .7), CREAM[1], .95)


def w_cactus(v=0):
    t = wall()
    base = t.puff(t.poly(curve([(0, 57), (8, 49), (23, 47), (38, 49), (46, 57), (38, 64.5), (8, 64.5)])), SAND, 1.5, .2)
    specks(t, base, [SAND[1], SAND[2], CLAY[0]], 41, 22, (.4, 1), .8)
    for x, y, r, c in ((7, 60, 3.4, STONE), (39, 60.6, 4, CLAY), (33, 63, 2.4, STONE)):
        t.puff(t.ell(x, y, r, r * .74), c, .9)
    if v == 0:
        t.puff(union(t.line([(14, 40), (4.5, 37), (4.5, 24)], 9.5), t.line([(32, 34), (41.5, 31), (41.5, 16)], 9.5)), LEAF, 1.5, .1)
        body = t.rect(12, -6, 34, 58, 11)
        t.puff(body, LEAF, 1.5, .25)
        for x in (18, 23, 28):
            t.lay(t.line([(x, 1 + abs(x - 23) * .7), (x, 53)], 1.1), LEAF[2], .75, body)
        for x in (15.4, 20.5, 25.5):
            t.lay(t.line([(x, 4 + abs(x - 23) * .7), (x, 50)], .9), LIME[1], .55, body)
        for x, y in ((20.5, 14), (25.6, 22), (20.5, 32), (25.6, 41), (15, 24), (31, 33), (4.5, 30), (41.5, 23)):
            spines(t, x, y)
        t.glint(16, 6, 1.7, 5, 14, .85, body)
        daisy(t, 23, -4.5, 6.4, H("#ff6fa8"), YELLOW, PINK[3])
        daisy(t, 41.5, 11.5, 4.4, H("#ffd84a"), ORANGE, ORANGE[3])
        t.puff(t.ell(4.5, 18.4, 2.6, 3), RED, .9)
    else:   # a prickly pear, in fruit
        cols = C("#4fc08a", "#c2f5c4", "#23806c", "#0f4440")
        for x, y, rx, ry, a in ((23, 45, 12, 13.5, 0), (9, 27, 9, 11.5, -24), (37, 26, 9, 11.5, 24), (23, 19, 10, 13, 0)):
            t.puff(t.ell(x, y, rx, ry, a), cols, 1.4, .24)
            for d, e in ((-.45, -.3), (.4, -.42), (0, .1), (-.4, .5), (.45, .42)):
                spines(t, x + rx * d, y + ry * e, 1)
        for x, y, a in ((18, 5.4, -14), (28, 5, 14), (1.6, 16.6, -40), (10, 14.4, -10), (44.6, 15.4, 40), (36, 13.4, 8)):
            t.puff(t.ell(x, y, 2.8, 3.7, a), C("#ff4f7e", "#ffb0b8", "#c01c5c", "#6a0f3c"), .9)
            t.glint(x - .8, y - 1.2, .7, .9)
    return t


def w_tent(v=0):
    t = wall()
    m = t.poly([(23, -3), (31, 6), (39, 24), (47, 60), (45, 64.5), (1, 64.5), (-1, 60), (7, 24), (15, 6)], 1)
    a_, b_ = (TEAL, ORANGE) if v == 0 else (RED, BLUE)
    t.puff(m, CREAM, 1.5, .14)
    for a, b in ((-30, -15), (-5, 5), (15, 30)):
        t.lay(t.poly([(23, -4), (23 + b * 1.02, 66), (23 + a * 1.02, 66)]), a_[0], 1, m)
    # a woven border along the hem and another higher up
    for y, w in ((55, 5), (27, 3.4)):
        t.lay(both(t.rect(-4, y, 50, y + w), m), b_[0], .95)
        z = [(-4 + k * 2.6, y + (w - .8 if k % 2 else .8)) for k in range(22)]
        t.lay(t.line(z, 1), CREAM[1], 1, both(t.rect(-4, y, 50, y + w), m))
    t.lay(t.poly([(23, -4), (52, 66), (34, 66)]), a_[3], .22, m)
    t.lay(t.poly([(23, 22), (34, 64), (12, 64)], .5), H("#5c3a2c"))
    t.lay(t.ell(23, 63, 7, 13).filter(ImageFilter.GaussianBlur(K * 1.6)), H("#e08a3c"), .8, t.poly([(23, 26), (32, 64), (14, 64)], .5))
    for q in (-1, 1):
        t.puff(t.poly([(23, 22), (23 + q * 11.5, 64), (23 + q * 15.5, 64)], .5), YELLOW, 1, .2)
    t.puff(t.rect(22.2, -10, 23.8, 0, .8), PLANK, .8)
    t.puff(t.poly([(23.6, -10), (33, -7), (23.6, -4)], .4), b_, .9)
    t.puff(t.ell(23, -2.6, 3.4, 3), YELLOW, 1.1)
    t.glint(16, 18, 1.1, 6, 19, .8, m)
    return t


def w_fir(v=0):
    t = wall()
    m = t.puff(t.rect(17.5, 52, 28.5, 64.5, 2), BARK)
    grain(t, m, BARK, 3, 6, .8, True)
    cols = DLEAF if v == 0 else C("#5cc23e", "#d2f884", "#238a3c", "#0d4a2c")
    for n, (y, half, h) in enumerate(((52, 22.5, 25), (37, 19.5, 24), (22, 15.5, 23))):
        m = tier(t, y, half, h, cols)
        if v == 0:
            for x, dy, r in ((-half * .72, -2, 4.4), (half * .1, -h * .42, 4.6), (half * .66, -4, 4)):
                t.puff(both(t.ell(23 + x, y + dy, r * 1.35, r * .7), m), SNOW, 0, .2)
        g = [(23 - half * .8 + half * 1.6 * k / 10, y - h * .4 + 6 * math.sin(math.pi * k / 10) - (3 if n % 2 else -1) * (k / 10 - .5)) for k in range(11)]
        t.lay(both(fat(t.line(g, 1.3), .5), m), GOLD[3], .9)
        t.lay(t.line(g, 1.5), GOLD[0], 1, m)
        for x, q in g[1::2]:
            t.lay(t.ell(x, q, 1), GOLD[1], 1, m)
    for x, y, c in ((9, 53, RED), (22, 54.5, YELLOW), (36, 52.5, BLUE), (13, 39, PURPLE), (30, 40, RED), (17, 25, BLUE), (28.5, 24, PINK)):
        if v and c in (YELLOW, PURPLE, PINK):
            bow(t, x, y, 3.4, RED)
            continue
        t.puff(t.ell(x, y, 3), c, .9)
        t.puff(t.rect(x - .9, y - 4, x + .9, y - 2.6, .3), GOLD, .5)
        t.glint(x - .9, y - 1, .9, .8)
    t.puff(t.poly(star(23, -1.5, 8), .3), YELLOW, 1.3)
    t.glint(20.6, -3, 1.2, 1.7, 30)
    return t


def w_chimney(v=0):
    t = wall()
    cols = BRICK if v == 0 else COLD
    top, front = t.prism(t.rect(2, 3, W - 2, W - 2, 4), F, cols)
    r = random.Random(5)
    for k, y in enumerate((44, 50, 56, 62)):    # no two bricks alike
        for x in range(-8 + 6 * (k % 2), 46, 12):
            t.lay(t.rect(x, y, x + 12, y + 6), r.choice([cols[1], cols[2], H("#f08a4c") if v == 0 else H("#8f9ccc"), cols[0]]), .55, front)
    for y in (50, 56, 62):
        t.lay(t.rect(0, y - .5, W, y + .6), CREAM[0], .95, front)
    for k, y in enumerate((44, 50, 56)):
        for x in range(4 + 6 * (k % 2), 46, 12):
            t.lay(t.rect(x, y, x + 1.1, y + 6), CREAM[0], .95, front)
    m = cap(t, t.rect(0, -1, W, W - 4, 8), SNOW, ((5, 49, 4), (15, 46.5, 4), (26, 51, 4.6), (36, 46, 4), (42, 48.5, 3.6)), 40)
    patch(t, m, H("#c0a8ff"), [(41, 32, 5, 10), (24, 39, 14, 3)], .35, 2.4)
    if v == 0:
        t.lay(fat(t.rect(11, 9, 35, 31, 4), 1.2), SNOW[3])
        t.lay(t.rect(11, 9, 35, 31, 4), H("#57222a"))
        t.lay(t.ell(23, 30, 13, 8).filter(ImageFilter.GaussianBlur(K * 2.2)), H("#ff8a2c"), .85, t.rect(12.5, 14, 33.5, 31, 3))
        for x, c in ((17, RED), (29, LEAF)):
            t.puff(t.poly(curve([(x - 3.4, 21), (x + 3.4, 21), (x + 3.4, 29), (x + 7, 32.5), (x + 4.5, 36.5), (x - 2, 36), (x - 3.6, 31)])), c, 1.1)
            for d in (24, 28):
                t.lay(t.ell(x, d + 1, .9), CREAM[1])
            t.puff(t.rect(x - 4.4, 18.5, x + 4.4, 23, 1.8), CREAM, 1)
        t.puff(t.line([(9, 9), (16, 12.4), (23, 13.4), (30, 12.4), (37, 9)], 3), DLEAF, .9, .2)
        for x, y in ((12, 10.6), (23, 13.6), (34, 10.6)):
            t.puff(t.ell(x, y, 1.9), RED, .7)
    else:   # a wreath
        for k in range(14):
            a = k * math.tau / 14
            t.puff(t.ell(23 + 11 * math.cos(a), 21 + 10.4 * math.sin(a), 4.6, 3.4, math.degrees(a) + 60), DLEAF if k % 2 else LEAF, .9)
        for k in range(6):
            a = k * math.tau / 6 + .5
            t.puff(t.ell(23 + 11 * math.cos(a), 21 + 10.4 * math.sin(a), 2.1), RED if k % 2 else GOLD, .7)
        bow(t, 23, 32.5, 7, RED)
    t.glint(9, 3.6, 6, 1.7, -5, .95, m)
    return t


def w_snowman(v=0):
    t = wall()
    scarf, hat = (RED, IRON) if v == 0 else (LEAF, RED)
    for x, q in ((3, -1), (43, 1)):
        t.puff(union(t.line([(23 + q * 14, 40), (x, 29)], 2.2), t.line([(x - q * 4, 32), (x + q * 1, 34.5)], 1.7)), BARK, 1)
    body = t.puff(t.ell(23, 47, 21, 18), SNOW, 1.5, .26)
    patch(t, body, H("#b9a4ff"), [(38, 54, 7, 9)], .4, 3)
    for y, c in ((45, BLUE), (54, ORANGE)):
        t.puff(t.ell(23, y, 2.2, 2.1), c, .8)
        t.glint(22.4, y - .7, .6, .5)
    head = t.puff(t.ell(23, 22, 15.5, 14.5), SNOW, 1.5, .26)
    for x in (17, 29):
        t.lay(t.ell(x, 20.5, 2.1, 2.7), H("#22264a"))
        t.glint(x - .6, 19.5, .7, .8)
        t.lay(t.ell(x + (-3.6 if x < 23 else 3.6), 26, 2.6, 1.7), H("#ff8aa8"), .85, head)
    t.puff(t.poly([(22, 22.6), (22.6, 26.6), (35, 27.2)], .6), ORANGE, 1)
    wrap = t.puff(t.poly(curve([(8, 32), (23, 37.5), (38, 32), (39.5, 36.5), (23, 43), (6.5, 36.5)])), scarf, 1.3, .3)
    end = t.puff(t.poly([(31, 38), (37.5, 36), (39.5, 51), (32.5, 52)], .8), scarf, 1.3, .3)
    for x in (11, 18, 26, 33):
        t.lay(t.line([(x, 30), (x + 1.4, 44)], 2), CREAM[1], .9, less(wrap, end))
    for y in (42.4, 47.4):
        t.lay(t.line([(30, y + .5), (41, y - .6)], 1.9), CREAM[1], .9, end)
    if v == 0:
        t.puff(t.ell(23, 10.5, 16, 4.4), hat, 1.4)
        t.puff(t.poly([(12.5, -7), (33.5, -7), (32, 10), (14, 10)], 1.4), hat, 1.4, .25)
        t.lay(t.poly([(13.6, 3.6), (32.4, 3.6), (32, 9.6), (14, 9.6)], .4), RED[0])
        for q in (-1, 1):
            t.puff(t.ell(29 + q * 2.6, 5.4, 3, 1.7, q * -30), DLEAF, .7)
        t.puff(t.ell(29, 7, 1.6), YELLOW, .7)
        t.glint(16.5, -2.5, 1.2, 3.4, 5, .7)
    else:   # Santa's hat
        t.puff(t.poly(curve([(9, 11), (13, 0), (22, -7.5), (34, -6), (41, 4), (38, 7), (33, 3), (36, 11), (23, 9)])), hat, 1.3, .25)
        t.puff(t.ell(40.4, 7, 3.8), SNOW, 1.1)
        t.puff(t.rect(6.6, 7, 39, 14, 3.4), SNOW, 1.2, .2)
    t.glint(12, 40, 3, 5, 30, .8, body)
    return t


# ---------------------------------------------------------------- crates


def woody(t, top, front, cols, seed=1):
    grain(t, top, cols, seed, 16, .6, True)
    grain(t, front, cols, seed + 50, 12, .7, True)


def open_box(t, cols, lath, inside=H("#4a2412")):
    """A crate without a lid; returns the hole in its top, for its load."""
    top, front = framed(t, cols, lath, cross=False)
    hole = t.rect(2.4, 3.4, 36, 31.6, 3)
    t.lay(fat(hole, .9), lath[3])
    t.lay(hole, inside)
    grain(t, less(front, t.rect(-3, 30, 3, 60)), cols, 7, 10, .6)
    return front


def c_wood(v=0):
    t = crate()
    if v == 0:
        framed(t, WOOD, C("#d98838", "#ffc878", "#a3581e", "#6b3410"))
        grain(t, union(t.rect(4, 38, 34, 53)), WOOD, 3, 9, .55)
        grain(t, t.rect(4, 4, 34, 31), WOOD, 4, 12, .4)
        for x, y, a in ((14.5, 42, -30), (23.5, 42, 30)):   # a leaf burnt into its front
            t.lay(t.ell(x, y + 3, 5.6, 2.9, a), H("#3f9a3a"), .95)
        t.lay(t.line([(19.2, 51), (19.2, 44)], 1.3), H("#3f9a3a"))
        moss(t, union(t.ell(37, 0, 5, 3.6), t.ell(40, 5, 2.6, 4.6)))
    else:   # carrots for the market
        open_box(t, WOOD, C("#6fae4a", "#c8ec8c", "#3f7a2e", "#23441c"))
        for x, y, a in ((9, 9, 20), (29, 8, -20), (19, 11, 0), (12, 20, 10), (27, 20, -12), (19, 25, 0)):
            s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
            for d in (-26, 0, 26):
                q = math.radians(a + d)
                t.puff(t.ell(x + 5.4 * math.sin(q), y - 5.4 * math.cos(q), 1.7, 4, a + d), LEAF, .8)
            t.puff(t.poly(curve([(x - 3.8 * c, y - 3.8 * s), (x + 3.8 * c, y + 3.8 * s), (x + 2.6 * c - 6 * s, y + 6 * c + 2.6 * s), (x - 10.5 * s, y + 10.5 * c), (x - 2.6 * c - 6 * s, y + 6 * c - 2.6 * s)])), RIPE, .9)
            t.lay(t.line([(x - 2 - 3 * s, y + 3 * c), (x + .6 - 3 * s, y + 3.3 * c)], .6), RIPE[2])
        beam(t, t.rect(2.6, 31.6, 35.8, 36.4), C("#6fae4a", "#c8ec8c", "#3f7a2e", "#23441c"))
    return t


def c_mushroom(v=0):
    t = crate()
    cols, spot = (RED, CREAM) if v == 0 else (C("#4a86f5", "#a8dcff", "#2a48c4", "#161f66"), YELLOW)
    m = t.puff(t.poly(curve([(8, 34), (30.4, 34), (33, 47), (29, 54), (9.5, 54), (5.5, 47)])), CREAM, 1.5, .24)
    t.lay(t.ell(19.2, 35.5, 14, 4.5), C("#e8b088", "#ffffff", "#c88a64", "#75482f")[0], .9, m)
    for x in (13.6, 24.8):
        t.lay(t.ell(x, 44.6, 1.4, 2.1), CREAM[3])
        t.glint(x - .4, 43.9, .5, .6)
        t.lay(t.ell(x + (-2.6 if x < 19 else 2.6), 48.2, 1.9, 1.2), H("#ff9aa4"), .85, m)
    if v == 0:
        t.lay(less(t.ell(19.2, 46, 2.8, 2.6), t.rect(10, 40, 30, 46.8)), CREAM[3])
    else:
        t.lay(t.ell(19.2, 48.4, 1.4, 1.7), CREAM[3])
    cap_ = t.puff(t.poly(curve([(-3.6, 28), (0, 10), (10, -2), (19.2, -4.5), (28.4, -2), (38.4, 10), (42, 28), (34, 36), (19.2, 38.5), (4.4, 36)])), cols, 1.5, .26)
    patch(t, cap_, H("#ffb03c") if v == 0 else H("#b46cff"), [(9, 8, 8, 6)] if v == 0 else [(33, 28, 9, 9)], .5, 3)
    t.lay(less(t.ell(19.2, 26, 23, 12.4), t.ell(19.2, 24.4, 23.6, 12.4)), CREAM[1], .5, cap_)
    for x, y, rx, ry in ((18, 12, 6.4, 5.6), (3.5, 21, 3.6, 5), (32, 22, 5.6, 5), (15, 29.5, 4.4, 3.2), (32, 4.5, 3, 2.6), (39.5, 32, 2.4, 2.4)):
        t.puff(both(t.ell(x, y, rx, ry), cap_), spot, 0, .2)
    t.glint(8, 5.5, 5, 2.2, -42, .85)
    blades(t, (4, 34), 54.8, LEAF, 6)
    return t


def c_bucket(v=0):
    t = crate()
    cols, band = (ORANGE, BLUE) if v == 0 else (RED, YELLOW)
    m = t.puff(t.poly([(-1, 14), (39.4, 14), (34.4, 50), (29, 54), (9.4, 54), (4, 50)], 1), cols, 1.5, .2)
    b = both(t.poly([(-3, 27), (42, 27), (42, 37), (-3, 37)]), m)
    t.lay(b, band[0])
    t.lay(both(t.rect(27, 26, 42, 38), b), band[2], .6)
    for k in range(6):
        t.lay(t.poly(star(2 + k * 7, 32, 2.4, .5)), WHITE, .95, b)
    for y in (27, 37):
        t.lay(t.line([(-3, y), (42, y)], .9), WHITE, .8, m)
    t.puff(less(t.ell(19.2, 14, 21.8, 11.5), t.ell(19.2, 14, 17.8, 8.2)), GREY, 1.4, .1)
    m = t.puff(t.poly(curve([(1.4, 14), (6, 4), (14, .5), (21, -4), (30, 1), (37, 13), (29, 20.5), (19.2, 22.4), (9.4, 20.5)])), SNOW, 1.2, .26)
    patch(t, m, H("#b9a4ff"), [(29, 14, 7, 5)], .4, 2.6)
    if v == 0:   # the shovel left in it
        t.puff(t.line([(27, 8), (35, -5)], 2.4), PLANK, .9, .2)
        t.puff(t.line([(31.4, -7), (38.4, -3)], 2.6), RED, .9, .2)
        t.puff(t.ell(26.6, 9, 4, 1.8, -15), SNOW, 0)
    else:   # a snowman's carrot and coals
        t.puff(t.poly([(12, 7), (13, 12), (27, 13)], .6), ORANGE, .9)
        for x in (10, 19):
            t.puff(t.ell(x, 4.6, 1.6, 1.8), IRON, .6)
    t.glint(11, 3.4, 3.4, 1.4, -25, .95, m)
    t.puff(t.line([(0, 17), (3, 28), (11, 38.5), (19.2, 41.4), (27.4, 38.5), (35.4, 28), (38.4, 17)], 1.7), GREY, 1)
    t.puff(t.line([(14.6, 40.6), (23.8, 40.6)], 3.2), PLANK, .9, .2)
    t.glint(7.6, 45, 1.2, 4, -9, .7)
    return t


def c_snowcrate(v=0):
    """Mostly wood: all white, it passed for the snow block, which is a wall."""
    t = crate()
    cols, lath = (PLANK, WOOD) if v == 0 else (C("#c85a4a", "#ff9f84", "#8f2f34", "#4c1420"), CREAM)
    framed(t, cols, lath, cross=v == 0)
    grain(t, t.rect(4, 38, 34, 53), cols, 5, 8, .6)
    if v == 0:   # herrings, by the stencil
        fish(t, 19.6, 46, .92, BLUE)
    else:
        grain(t, t.rect(4, 4, 34, 31), cols, 6, 12, .5)
        flake(t, 19.2, 23, 8, 2.1, CREAM[1], .95)
        t.puff(t.rect(12.6, 41.6, 25.8, 50, 1.4), CREAM, .9, .1)
        t.lay(union(t.ell(17.6, 45, 1.9), t.ell(20.8, 45, 1.9), t.poly([(16, 45.8), (22.4, 45.8), (19.2, 49)])), RED[0])
    m = cap(t, t.rect(-3.6, -4, 42, 7, 5), SNOW, ((1.5, 17, 3.6), (9.5, 11.5, 3.6), (18.5, 14.5, 4.2), (28, 11, 3.8), (37, 19, 4)), 6)
    t.glint(8, -.6, 6, 1.5, -5, .95, m)
    return t


def c_ycrate(v=0):
    t = crate()
    if v == 0:
        lath = C("#e8952a", "#ffd074", "#b4600f", "#6e3a08")
        framed(t, YWOOD, lath)
        grain(t, t.rect(4, 38, 34, 53), YWOOD, 3, 9, .6)
        t.puff(t.rect(8, 40.6, 30.4, 51.4, 1.4), CREAM, .9, .1)
        for x in (14, 24.4):    # this way up
            t.lay(union(t.poly([(x, 42), (x + 3.6, 45.8), (x - 3.6, 45.8)]), t.rect(x - 1.2, 45, x + 1.2, 49.8)), RED[0])
        for x, y in ((-2.4, -1.5), (35.8, -1.5), (-2.4, 31.4), (35.8, 31.4)):   # iron corners
            beam(t, t.rect(x, y, x + 5, y + 5, 1), GREY)
    else:   # tools in it
        open_box(t, C("#3f9ee8", "#a8e0ff", "#2262b8", "#132f66"), YWOOD, H("#1c2a4c"))
        hole = t.rect(2.4, 3.4, 36, 31.6, 3)
        t.puff(t.line([(9, 29), (16, 12)], 3.6), RED, .9, .2)
        t.puff(t.poly([(8, 7), (22, 11), (20.6, 16), (6.6, 12)], .8), GREY, 1)
        t.puff(t.line([(29, 30), (24, 13)], 3.8), GREY, 1, .16)
        t.puff(less(t.ell(23, 9, 5.4), t.poly([(20.4, 2), (25, 2), (24, 9), (22, 9)])), GREY, 1, .2)
        t.puff(t.line([(33, 28), (32, 15)], 2.8), YELLOW, .9, .2)
        t.puff(t.line([(32, 14), (31.6, 7)], 1.7), GREY, .8)
        for x, y in ((14, 25), (20, 28)):
            t.puff(t.poly(ring(x, y, 2.9, 2.9, 10, 6)), GOLD, .8)
            t.lay(t.ell(x, y, 1.2), GOLD[3])
        beam(t, t.rect(2.6, 31.6, 35.8, 36.4), YWOOD)
    return t


def c_barrel(v=0):
    t = crate()
    cols, band = (RED, CREAM) if v == 0 else (C("#58c848", "#ccff94", "#238a3c", "#0f4a2a"), YELLOW)
    top, front = drum(t, cols)
    mid = both(less(t.ell(19.2, 28.6, 21.4, 15), t.ell(19.2, 18.4, 21.8, 15)), front)
    t.lay(mid, band[0], 1)
    t.lay(both(t.rect(28, 10, 44, 56).filter(ImageFilter.GaussianBlur(K * 2)), mid), band[2], .75)
    patch(t, front, RUST if v == 0 else H("#ffe24a"), [(3, 45, 4, 4), (35, 47, 5, 3)], .7, 1.4)
    for cy in (18.4, 28.6):
        hoop(t, GREY, front, cy, 21, 15, 2.2)
    t.lay(less(t.ell(19.2, 13.5, 17.5, 12), t.ell(19.2, 13.5, 16.3, 11)), cols[3], .7)
    t.puff(t.ell(12, 9.5, 3.8, 3), GREY, 1)
    t.puff(t.ell(26.5, 18, 2.2, 1.7), GOLD, .9)
    if v == 0:
        t.puff(t.poly([(19.2, 31), (27, 44), (11.4, 44)], .8), YELLOW, 1.1, .12)
        t.lay(t.line([(19.2, 36), (19.2, 39.6)], 1.8), IRON[3])
        t.lay(t.ell(19.2, 42.2, 1), IRON[3])
    else:   # slime, and leaking
        drip = union(t.ell(24, 17, 9, 5), t.rect(23, 18, 27.6, 38, 2.3), t.rect(29, 17, 32.4, 32, 1.7), t.rect(18, 20, 21, 30, 1.5))
        t.puff(drip, C("#d6ff3c", "#fbffc0", "#8fd01c", "#3f6a10"), 1, .2)
        t.puff(t.ell(12.4, 38.6, 5.4), PURPLE, 1, .2)
        t.lay(union(*[t.poly([(12.4, 38.6), (12.4 + 4.4 * math.cos(a), 38.6 + 4.4 * math.sin(a)), (12.4 + 4.4 * math.cos(a + 1), 38.6 + 4.4 * math.sin(a + 1))]) for a in (-2.07, .02, 2.12)]), YELLOW[0])
    t.glint(9, 3.8, 5, 1.2, -18, .8, top)
    return t


def c_ore(v=0):
    t = crate()
    open_box(t, PLANK, C("#8c93a8", "#dfe6f4", "#5a627c", "#2c3248"), H("#3a1c1c"))
    hole = t.rect(2.4, 3.4, 36, 31.6, 3)
    if v == 0:
        for x, y, r, c in ((9, 10, 6, COAL), (20, 8, 6.4, GOLD), (30, 11, 5.6, COAL), (8.5, 21, 6, GOLD), (19, 20, 7, COAL), (30, 21.5, 6.2, GOLD), (14, 27.5, 5.4, COAL), (25, 28, 5.6, GOLD)):
            m = t.poly(ring(x, y, r, r * .86, 20, 7), .7)
            t.lay(both(fat(m, .8), hole), H("#2a1216"), .9)
            t.puff(both(m, hole), c, 0, .3)
            t.glint(x - r * .3, y - r * .35, r * .24, r * .16, -30, .85)
        gem(t, 20, 27, 3.4, 12, 14, C("#38d6e8", "#d8ffff", "#1290c0", "#0c4466"))
        t.puff(t.line([(8, 51), (31, 41)], 2.2), WOOD, .9, .2)    # the miner's pick on its front
        t.puff(t.poly(curve([(23, 36.6), (30, 38.4), (35, 45), (34, 50), (30, 43.6), (25, 40.4)])), GREY, .9)
    else:
        for x, y, w, h, a, c in ((9, 18, 4, 14, -14, C("#38d6e8", "#d8ffff", "#1290c0", "#0c4466")), (29, 17, 4, 14, 14, PINK), (19, 17, 4.6, 16, 0, LIME), (12, 29, 4, 13, 8, YELLOW), (26, 29, 4, 13, -8, PURPLE)):
            gem(t, x, y, w, h, a, c)
        t.puff(t.poly([(19.2, 39), (25, 45), (19.2, 51.4), (13.4, 45)], .4), C("#38d6e8", "#d8ffff", "#1290c0", "#0c4466"), 1)
        t.glint(17.6, 43.4, 1.8, .9, -45)
    beam(t, t.rect(2.6, 31.8, 35.8, 36.4), C("#8c93a8", "#dfe6f4", "#5a627c", "#2c3248"))
    return t


def c_egg(v=0):
    t = crate()
    cols, spot, mark = (TEAL, C("#ffe07a", "#fff8c8", "#f0a83a", "#0a4252"), H("#0f8898")) if v == 0 else (C("#ff7a8a", "#ffd0c8", "#d63a68", "#6a1238"), C("#fff0d8", "#ffffff", "#ffc49a", "#6a1238"), H("#c8305c"))
    m = t.puff(t.poly(curve([(19.2, -8), (32.4, 4), (39.6, 24), (35, 43), (19.2, 51), (3.4, 43), (-1.2, 24), (6, 4)])), cols, 1.5, .24)
    for x, y, rx, ry, a in ((17, 9, 5.6, 4.6, 0), (32, 18, 5, 6, 20), (6.5, 24, 5, 6, -10), (21, 28, 5.6, 4.8, 0), (33, 35, 4, 4.6, 30)):
        t.puff(both(t.ell(x, y, rx, ry, a), m), spot, 0, .2)
    for x, y in ((11, 14), (25, 17), (14, 22), (30, 27), (9, 35), (25, 5)):    # scales
        t.lay(less(t.ell(x, y, 2.4, 2), t.ell(x, y - 1, 2.6, 2)), mark, .9, m)
    if v:    # it is about to hatch
        z = [(19, -9), (22, -2), (17.6, 2), (23, 6), (20, 10)]
        t.lay(t.line(z, 1.7), cols[3], 1, m)
    t.glint(9, 8, 2.2, 5, 34, .9, m)
    # its nest
    r = random.Random(7 + v)
    t.puff(t.poly(curve([(-3, 44), (8, 46.6), (19.2, 48), (30.4, 46.6), (41.4, 44), (39, 52), (28, 55.4), (10.4, 55.4), (-.6, 52)])), C("#d89a48", "#ffdc94", "#9c5e24", "#54290e"), 1.2, .25)
    for _ in range(26):
        x, y, a = r.uniform(-1, 38), r.uniform(46.4, 53), r.uniform(-.5, .5)
        t.lay(t.line([(x - 4, y - 4 * a), (x + 4, y + 4 * a)], .95), H(r.choice(["#ffe0a0", "#a86428", "#f2bc66", "#7c4418"])), .95, t.ell(19.2, 49.6, 22, 6.4))
    return t


def c_bamboo(v=0):
    t = crate()
    cols, rope = (LIME, RED) if v == 0 else (C("#f0cc5a", "#fff4b0", "#c08a28", "#6a4410"), TEAL)
    low = tuple(mix(a, b, .35) for a, b in zip(cols[:3], (cols[2], cols[0], cols[3]))) + (cols[3],)
    t.lay(fat(t.rect(-2.4, -1.5, 40.8, 53.4, 3), 1.5), cols[3])
    for k in range(5):
        x = -2.2 + k * 8.65
        t.puff(t.rect(x, -1.5, x + 8.2, 37, 3.4), cols, 0, .24)
        t.puff(t.rect(x, 36.4, x + 8.2, 53.4, 2), low, 0, .24)
        for y in (6 + (k * 7) % 11, 25 + (k * 5) % 7, 45 + (k * 3) % 4):
            t.lay(t.rect(x, y, x + 8.2, y + 1.1), H("#8a5a24"), .9)
            t.lay(t.rect(x, y + 1.1, x + 8.2, y + 1.9), cols[1], .9)
        # the cut ends, pale and hollow
        t.lay(t.ell(x + 4.1, 37.4, 4, 2.6), cols[3])
        t.lay(t.ell(x + 4.1, 37.2, 3.4, 2.1), CREAM[0])
        t.lay(t.ell(x + 4.1, 37.3, 1.7, 1), H("#8a5a24"))
    for y in (12, 27, 45):
        beam(t, t.rect(-3, y, 41.4, y + 4.4, 1.6), rope)
        for x in range(-1, 41, 5):
            t.lay(t.line([(x, y + .6), (x + 1.8, y + 3.8)], .8), rope[1], .8)
    if v == 0:
        for x, y, a in ((3, 4, -30), (13, 1, 35), (14, 9, 60)):
            t.puff(t.ell(x, y, 5.4, 2.4, a), LEAF, .9)
        daisy(t, 8.4, 5.6, 7, H("#ff8ac0"), YELLOW, PINK[3], 5)
    else:
        for x, y, a in ((29, 2, -30), (39, 7, 60), (29, 10, 20)):
            t.puff(t.ell(x, y, 5.4, 2.4, a), LEAF, .9)
        daisy(t, 34, 5, 6.4, H("#ff9a3c"), YELLOW, ORANGE[3], 5)
    return t


def c_leafbarrel(v=0):
    t = crate()
    cols = WOOD if v == 0 else C("#b06a42", "#eeb080", "#74402a", "#401c12")
    top, front = drum(t, cols)
    grain(t, front, cols, 13, 18, .7, True)
    for x in (4, 11.5, 19.2, 27, 34.5):
        t.groove([(x, 22), (x, 56)], .8, cols, front)
    for cy in (21.5, 33.6):
        hoop(t, GREY if v == 0 else GOLD, front, cy, 21, 15, 3.4)
    if v == 0:
        t.lay(less(t.ell(19.2, 13.5, 17.5, 12), t.ell(19.2, 13.5, 16.2, 10.9)), cols[3], .7)
        m = t.puff(t.poly(curve([(4, 19), (8, 7), (20, -1), (35, 1), (34, 13), (25, 22), (12, 24)])), LEAF, 1.3, .22)
        t.lay(t.line([(5, 19.6), (16, 11.5), (32, 3)], 1.2), LEAF[1], .95, m)
        for a, b in (((13, 13.6), (12, 5.6)), ((20, 9.2), (20, 1.6)), ((15, 12.4), (22, 19.6)), ((22, 8.2), (30, 13))):
            t.lay(t.line([a, b], .8), LEAF[1], .8, m)
        daisy(t, 9.4, 20, 6.4, H("#ffd84a"), ORANGE, ORANGE[3], 5)
        t.puff(t.ell(19.2, 43, 4.6, 4), RED, 1)      # a berry painted on it
        for a in (-40, 0, 40):
            t.puff(t.ell(19.2 + 3 * math.sin(math.radians(a)), 38.4 - 1.2 * math.cos(math.radians(a)), 1.3, 2.6, a), LEAF, .6)
    else:   # full of fruit
        t.lay(t.ell(19.2, 13.5, 17.6, 12), cols[3])
        for x, y, r, c in ((9, 13, 6.4, C("#ff9a4a", "#ffe08a", "#e84a4a", "#7a1c28")), (29, 13, 6.4, LIME), (19, 18, 7, C("#b04ad0", "#f0b8ff", "#6c2494", "#34104c")), (13, 5, 5.4, YELLOW), (25, 5, 5.6, C("#ff5a7a", "#ffc0b8", "#c8204c", "#6a0f30"))):
            t.puff(t.ell(x, y, r, r * .92), c, 1.1)
            t.glint(x - r * .35, y - r * .4, r * .26, r * .18, -30)
            t.puff(t.ell(x + 1.6, y - r * .9, 2, 1, -30), LEAF, .5)
    return t


def lit_lantern(band, trim, v):
    t, whole = lantern(LAMP, band)
    for x in (-1.6, 36.4):    # gilt corners
        for y in (0, 32.6):
            t.puff(t.rect(x, y, x + 4, y + 4, 1.2), GOLD, .8)
    t.lay(t.line([(1, 52.6), (37.6, 52.6)], 1.1), GOLD[0], .95)
    for x in (8.2, 30.2):     # tassels
        t.puff(t.rect(x - 1.2, 40, x + 1.2, 48.6, 1), trim, .8)
        t.puff(t.ell(x, 40, 1.9), GOLD, .7)
    return t


def c_lantern(v=0):
    t = lit_lantern(RED if v == 0 else PURPLE, TEAL if v == 0 else YELLOW, v)
    if v == 0:
        m = union(t.rect(17.4, 3, 21, 33), t.rect(1, 16.4, 37, 20))
        beam(t, m, RED, t.rect(2, 3.6, 36.4, 32.8, 4))
        t.puff(t.ell(19.2, 18.2, 5), GOLD, 1.1)
        t.puff(t.ell(19.2, 18.2, 2.2), TEAL, .7)
    else:   # koi on its paper
        fish(t, 19.6, 13, 1, RED, 18)
        fish(t, 19, 24, 1, ORANGE, 190)
    return t


def c_lotuslantern(v=0):
    t = lit_lantern(TEAL if v == 0 else BLUE, PINK if v == 0 else ORANGE, v)
    if v == 0:
        t.puff(t.ell(12, 26, 7, 2.6, -6), LEAF, .8)
        t.puff(t.ell(27, 26, 7, 2.6, 6), LEAF, .8)
        lotus(t, 19.2, 25, 13, PINK)
    else:   # the moon over the water
        t.lay(t.rect(5.4, 6.6, 33, 29.8, 2.4), H("#5a6ad8"), .85)
        t.lay(t.rect(5.4, 23, 33, 29.8, 2.4), H("#2fa8c0"), .9)
        t.puff(t.ell(23, 14, 5.4), YELLOW, .7)
        for x, y in ((10, 11), (13, 18), (30, 20)):
            t.lay(t.poly(star(x, y, 1.9, .4, -90, 4)), WHITE)
        lotus(t, 14, 28, 7.4, PINK)
    return t


def c_mossy(v=0):
    t = crate()
    cols = PLANK if v == 0 else C("#a98a6a", "#e6cfae", "#6f5642", "#38281e")
    framed(t, cols, WOOD if v == 0 else C("#8fb04a", "#dcf094", "#587a2a", "#2c4414"))
    grain(t, t.rect(4, 38, 34, 53), cols, 9, 9, .6)
    patch(t, t.rect(-2, 36, 40, 53), H("#5fae5a"), [(34, 50, 9, 4), (5, 51, 6, 3)], .6, 1.8)
    moss(t, union(t.ell(33, 0, 9.5, 5.6), t.ell(40, 6, 4, 7), t.ell(24, -1, 5, 3.4)))
    moss(t, union(t.ell(1, 34, 5.6, 4.4), t.ell(-1, 40, 3.4, 5.6), t.ell(8, 36, 4.6, 3)))
    if v == 0:
        daisy(t, 34, 1, 5.4)
        t.puff(t.ell(31, 44, 4, 2.3), RIPE, .9)
        t.puff(t.ell(35, 48, 3, 1.8), RIPE, .8)
    else:   # a snail has moved in
        t.puff(t.poly(curve([(8, 21), (14, 17.4), (26, 18), (31, 13), (34, 14.6), (31, 21), (20, 23)])), CREAM, 1)
        t.puff(t.ell(18.4, 13.4, 7.6), PINK, 1.1)
        t.lay(less(t.ell(18.4, 13.4, 4.8), t.ell(18.8, 13.8, 3.6)), PINK[2])
        t.lay(t.ell(18.8, 13.8, 1.5), PINK[2])
        for x in (30, 34):
            t.puff(t.line([(31.6, 14.6), (x, 8.4)], 1), CREAM, .6)
            t.lay(t.ell(x, 8, 1.2), IRON[3])
    return t


def c_plank(v=0):
    t = crate()
    cols, iron = (PLANK, GOLD) if v == 0 else (C("#2fa8a0", "#a4f0dc", "#16706e", "#083c40"), C("#f08a4a", "#ffd0a0", "#b8502a", "#5c2212"))
    top, front = box(t, cols, 4)
    grain(t, top, cols, 15, 20, .6)
    grain(t, front, cols, 16, 12, .6)
    for y in (8, 17.5, 27):
        t.groove([(-3, y), (42, y)], .9, cols, top)
    t.groove([(-3, 45), (42, 45)], .9, cols, front)
    for x in (3.5, 28.5):
        beam(t, t.rect(x, -3, x + 6.4, 37), iron, top)
        beam(t, t.rect(x, 36.4, x + 6.4, 56), iron, front)
        for y in (3, 31, 45):
            t.puff(t.ell(x + 3.2, y, 1.7), RED if v == 0 else GOLD, .7)
    if v == 0:   # a red cloth over it
        cloth = t.poly([(12.4, -2), (26, -2), (26, 26), (19.2, 31), (12.4, 26)], .4)
        t.puff(cloth, C("#e0406a", "#ff9ab0", "#a01c50", "#560c30"), 1, .12)
        for y in (4, 22):
            t.lay(t.line([(12, y), (26.4, y)], 1.4), GOLD[0], 1, cloth)
        t.puff(t.poly([(19.2, 7.4), (23, 13), (19.2, 18.6), (15.4, 13)], .3), TEAL, .9)
    else:
        t.puff(t.ell(19.2, 13.6, 6.4), GOLD, 1)
        t.lay(t.poly(star(19.2, 13.8, 4.6, .5)), RED[0])
    t.puff(t.rect(14, 32.5, 24.4, 44.6, 3), GREY if v == 0 else GOLD, 1.3, .2)
    t.lay(union(t.ell(19.2, 37, 1.9), t.poly([(18.3, 37.6), (20.1, 37.6), (20.8, 41.8), (17.6, 41.8)])), IRON[3])
    return t


def c_pot(v=0):
    t = crate()
    cols, a_, b_, lip = (CLAY, CREAM, TEAL, YELLOW) if v == 0 else (C("#2f9fd0", "#a4ecff", "#17609c", "#0b2c56"), GOLD, C("#fff0d2", "#ffffff", "#e6bd92", "#75482f"), RED)
    m = t.puff(t.poly(curve([(8, 8), (30.4, 8), (39, 19), (41.4, 31), (35, 46), (28, 53.6), (10.4, 53.6), (3.4, 46), (-3, 31), (-.6, 19)])), cols, 1.5, .24)
    specks(t, m, [cols[1], cols[2]], 51 + v, 24, (.35, .8), .6)

    def belt(y0, y1, c):
        t.lay(less(t.ell(19.2, y1 - 6, 26, 8), t.ell(19.2, y0 - 6, 26, 8)), c, .95, m)
    belt(18.6, 21, a_[0])
    belt(23.4, 37, mix(cols[2], cols[3], .25))
    belt(39.4, 42.6, a_[0])
    belt(45, 47.4, lip[0])
    sag = lambda x: 4 * (1 - ((x - 19.2) / 22) ** 2)
    if v == 0:
        z = [(-3 + k * 4.45, 26.6 + (4.6 if k % 2 else -1.4) + sag(-3 + k * 4.45)) for k in range(11)]
        t.lay(t.line(z, 2.4), b_[0], 1, m)
        for k in range(5):
            x = 1.4 + k * 8.9
            t.lay(t.ell(x, 32 + sag(x), 1.3), YELLOW[0], 1, m)
    else:
        for k in range(5):
            x = 1.4 + k * 8.9
            t.lay(t.ell(x, 28.6 + sag(x), 3.4), b_[0], 1, m)
            t.lay(t.ell(x, 28.6 + sag(x), 1.7), RED[0], 1, m)
    t.lay(t.poly([(32, 8), (45, 8), (45, 56), (26, 56), (35, 40), (37, 24)]).filter(ImageFilter.GaussianBlur(K * 1.6)), cols[2], .5, m)
    for q in (-1, 1):   # handles
        h = t.line([(19.2 + q * 13, 10), (19.2 + q * 20, 9), (19.2 + q * 20.6, 17)], 3)
        t.puff(h, a_ if v else cols, 1, .2)
    t.puff(t.ell(19.2, 5.4, 15.6, 8.6), cols, 1.5, .2)
    t.lay(less(t.ell(19.2, 5.4, 15, 8), t.ell(19.2, 5.2, 13, 6.6)), lip[0], .95)
    t.lay(t.ell(19.2, 5, 11.2, 5.2), cols[3])
    t.lay(t.ell(19.2, 6.6, 9.6, 3.6), H("#34120e") if v == 0 else H("#071c3c"))
    t.glint(5, 24, 1.8, 6, 16, .8, m)
    return t


def c_present(v=0):
    t = crate()
    if v == 0:
        cols, band = RED, GOLD
    else:
        cols, band = C("#2fae5a", "#a4f0a0", "#137a48", "#07402c"), RED
    top, front = box(t, cols, 3.5)
    whole = union(top, front)
    if v == 0:
        for x, y in ((5, 6), (10, 28), (30, 5), (32, 27), (6, 45), (31, 46), (28, 11), (3, 14)):
            flake(t, x, y, 3, .9, H("#ffe0d0"), .95, whole)
    else:
        for k in range(-4, 6):
            t.lay(t.poly([(k * 11, 56), (k * 11 + 4, 56), (k * 11 + 34, -4), (k * 11 + 30, -4)]), H("#fff4d8"), .8, whole)
    beam(t, union(t.rect(-5, 13.5, CW + 5, 21.5), t.rect(15, -5, 23.4, CD - 17)), band, top)
    beam(t, t.rect(15, 34, 23.4, CD + 3), band, front)
    edge = CREAM if v else RED
    for x in (16.6, 21.8):
        t.lay(t.line([(x, -4), (x, 58)], .7), edge[1] if v else H("#c8601c"), .8, whole)
    bow(t, 19.2, 15.5, 11.5, band)
    if v == 0:
        for q in (-1, 1):
            t.puff(t.ell(19.2 + q * 4.6, 22.6, 4.4, 2.2, q * 30), DLEAF, .8)
        for x, y in ((17.4, 23.6), (21.2, 23.4)):
            t.puff(t.ell(x, y, 1.7), RED, .7)
    else:   # its label
        t.puff(t.poly([(26, 25), (36, 22), (38, 29), (28, 32)], .5), CREAM, .9, .1)
        t.lay(t.poly(star(32.4, 27, 2.4, .5)), RED[0])
    return t


def c_ginger(v=0):
    t = crate()
    ice, tiles = (SNOW, None) if v == 0 else (C("#ff9cc4", "#ffe0ee", "#e2649c", "#8a2a5c"), None)
    m = t.puff(t.rect(-.5, 20, 38.9, 53.6, 2.5), CHOC, 1.5, .14)
    specks(t, m, [CHOC[1], CHOC[2]], 61, 30, (.35, .8), .7)
    t.lay(t.line([(x, 51.2 + (1 if k % 2 else -.6)) for k, x in enumerate(range(0, 40, 3))], 1.8), WHITE, 1, m)
    for x in (1.4, 37):     # candy canes at the corners
        cane = t.rect(x - 1.8, 34, x + 1.8, 54, 1.6)
        t.puff(cane, CREAM, .9, .15)
        for y in range(34, 56, 5):
            t.lay(t.line([(x - 3, y + 2), (x + 3, y - 1)], 1.8), RED[0], 1, cane)
    t.puff(union(t.ell(19.2, 39, 6.2, 6), t.rect(13, 39, 25.4, 53.6, 1)), CREAM, 1.1, .2)
    t.puff(union(t.ell(19.2, 40, 4.2, 4), t.rect(15, 40, 23.4, 53.6, .6)), C("#3fae5c", "#a8f09c", "#1c7a48", "#0c3f2a") if v == 0 else C("#8a5ae0", "#dcc0ff", "#5a34a8", "#2c1660"), 0, .2)
    t.lay(t.ell(22, 46.5, .9), YELLOW[0])
    for x in (8, 30.4):
        t.puff(t.rect(x - 3.4, 38, x + 3.4, 45.4, 1.2), YELLOW, 1.1, .2)
        t.lay(t.line([(x, 38.6), (x, 44.8)], .9), CHOC[3])
        t.lay(t.line([(x - 3, 41.8), (x + 3, 41.8)], .9), CHOC[3])
    roof = t.poly([(19.2, -7), (43.6, 28), (41, 34), (-2.6, 34), (-5.2, 28)], 1.4)
    r = union(roof, *[t.ell(-1 + k * 6.75, 33, 3.6, 4.6 if k % 2 else 3.2) for k in range(7)])
    t.puff(r, ice, 1.5, .16)
    if v:
        g = random.Random(3)
        for _ in range(34):     # sprinkles
            x, y, a = g.uniform(-3, 41), g.uniform(-3, 32), g.uniform(0, math.pi)
            t.lay(t.line([(x, y), (x + 1.7 * math.cos(a), y + 1.7 * math.sin(a))], .9), g.choice([WHITE, YELLOW[0], TEAL[0], PURPLE[0]]), 1, roof)
    for x, y, c in ((19.2, 4, RED), (12, 14.5, LEAF), (26.4, 14.5, YELLOW), (5, 25.5, YELLOW), (19.2, 24, BLUE), (33.4, 25.5, RED)):
        t.puff(t.ell(x, y, 3), c, .9)
        t.lay(t.line([(x - 1.6, y + 1.2), (x + 1.6, y - 1.2)], .8), WHITE, .7)
    return t


# ---------------------------------------------------------------- things on the floor


def f_daisies():
    t = flat()
    for x, y, r in ((12, 25, 9.5), (28, 28, 8), (22, 11, 8)):
        daisy(t, x, y, r)
    return t


def f_grass(cols=LEAF):
    t = flat()
    for x, a, h in ((20, 0, 32), (13, -20, 26), (27, 20, 26), (8, -40, 19), (32, 40, 19)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        bx = 20 + (x - 20) * .45
        t.puff(t.poly(curve([(bx - 3.4, 36), (bx - 3 + h * .5 * s, 36 - h * .5 * c), (bx + h * s, 36 - h * c), (bx + 3 + h * .5 * s, 36 - h * .5 * c), (bx + 3.4, 36)])), cols, 1.2)
    return t


def f_clover():
    t = flat()
    t.puff(t.line([(20, 20), (22, 30), (28, 37)], 2.4), LEAF, 1.1)
    for a in (-90, 0, 90, 180):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        x, y = 20 + 9 * c, 18 + 9 * s
        t.puff(union(t.ell(x + 3.4 * s, y + 3.4 * c, 5.6), t.ell(x - 3.4 * s, y - 3.4 * c, 5.6), t.ell(20 + 5 * c, 18 + 5 * s, 4)), LEAF, 1.2, .25)
    return t


def f_pebbles(cols=GREY):
    t = flat()
    for x, y, rx, ry in ((14, 17, 11, 8.6), (29, 22, 9, 7.4), (17, 30, 7, 5.4)):
        t.puff(t.ell(x, y, rx, ry), cols, 1.4)
        t.glint(x - rx * .3, y - ry * .4, rx * .3, ry * .2, -15, .8)
    return t


def f_snowheap():
    t = flat()
    t.puff(t.poly(curve([(2, 29), (8, 18), (18, 12), (30, 17), (38, 29), (28, 34), (12, 34)])), SNOW, 1.4)
    return t


def f_flake():
    t = flat()
    m = flake(t, 20, 20, 17, 3.6, WHITE, 0)
    t.lay(fat(m, 1.5), ICE[2])
    t.lay(m, WHITE)
    return t


def f_cone():
    t = flat()
    m = t.poly(curve([(20, 4), (30, 12), (32, 24), (20, 37), (8, 24), (10, 12)]))
    t.puff(m, CHOC, 1.4)
    for k in range(4):
        for j in range(4):
            x, y = 9 + j * 7.4 + (3.7 if k % 2 else 0), 11 + k * 6.6
            t.lay(less(t.ell(x, y, 4, 4.4), t.ell(x, y - 1.3, 4, 4.4)), CHOC[3], .85, m)
    return t


def f_icecrystal():
    t = flat()
    gem(t, 20, 36, 8, 33, 0, ICE)
    return t


def f_grate():
    t = flat()
    t.puff(t.rect(3, 3, 37, 37, 5), GREY, 1.4, .1)
    for y in (10, 17, 24, 31):
        t.lay(t.rect(8, y - 1.8, 32, y + 1.8, 1.8), GREY[3])
    return t


def f_nut():
    t = flat()
    m = less(t.poly(ring(20, 20, 17, 17, 15, 6), .8), t.ell(20, 20, 7.4))
    t.puff(m, GREY, 1.4, .16)
    return t


def f_puddle():
    t = flat()
    t.puff(t.poly(curve([(4, 24), (10, 14), (22, 12), (34, 17), (36, 27), (24, 32), (12, 31)])), C("#5b6a8c", "#93a8cc", "#3d4866", "#2a3350"), .9)
    t.glint(15, 18, 5, 1.6, -12, .6)
    return t


def f_bolt():
    t = flat()
    t.puff(t.line([(18, 20), (32, 32)], 7.4), GREY, 1.4, .14)
    for k in range(3):
        x, y = 21.6 + k * 4.4, 23 + k * 3.8
        t.lay(t.line([(x + 2.6, y - 3), (x - 2.6, y + 3)], 1.2), GREY[3], .8)
    t.puff(t.poly(ring(12.5, 14.5, 9.5, 9.5, 10, 6), .8), GREY, 1.4)
    return t


def f_bone():
    t = flat()
    m = union(t.line([(11, 27), (29, 13)], 6.4), t.ell(7.4, 25, 4.8), t.ell(12, 32, 4.8), t.ell(28, 8, 4.8), t.ell(32.6, 15, 4.8))
    t.puff(m, BONE, 1.4, .2)
    return t


def f_rock(cols=BASALT):
    t = flat()
    t.puff(t.poly([(3, 32), (9, 16), (21, 8), (33, 17), (37, 32), (28, 36), (11, 36)], 1.6), cols, 1.5)
    t.glint(15, 16, 5, 2.2, -38, .55)
    return t


def f_ember():
    t = flat()
    gem(t, 20, 36, 8, 32, 0, ORANGE)
    return t


def f_fern():
    t = flat()
    for a in range(0, 360, 60):
        c, s = math.cos(math.radians(a - 90)), math.sin(math.radians(a - 90))
        w = 5.4
        t.puff(t.poly(curve([(20, 20), (20 + 9 * c - w * s, 20 + 9 * s + w * c), (20 + 19 * c, 20 + 19 * s), (20 + 9 * c + w * s, 20 + 9 * s - w * c)])), LEAF, 1.2)
        t.lay(t.line([(20, 20), (20 + 14 * c, 20 + 14 * s)], 1), LEAF[1], .9)
    return t


def f_hibiscus():
    t = flat()
    for a in (35, 155):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        t.puff(t.ell(20 + 14 * c, 20 + 14 * s, 7.6, 4.4, a), LEAF, 1.2)
    for k in range(5):
        a = math.radians(-90 + k * 72)
        t.puff(t.ell(20 + 8.4 * math.cos(a), 19 + 8.4 * math.sin(a), 7.4), PINK, 1.1, .25)
    t.puff(t.ell(20, 19, 4), YELLOW, 1)
    return t


def f_shrooms():
    t = flat()
    for x, y, r in ((26, 21, 11), (11, 27, 8)):
        t.puff(t.rect(x - r * .34, y, x + r * .34, y + r * 1.1, r * .3), CREAM, 1.2)
        m = union(both(t.ell(x, y, r, r * .95), t.rect(0, -9, 40, y + 1)), t.ell(x, y, r, r * .3))
        t.puff(m, ORANGE, 1.3)
        for u, v, q in ((-.4, -.35, .2), (.3, -.55, .17), (.5, -.05, .15)):
            t.lay(t.ell(x + u * r, y + v * r, q * r), CREAM[1], 1, m)
    return t


def f_monstera():
    t = flat()
    m = t.poly(curve([(20, 37), (5, 28), (4, 13), (14, 4), (20, 8), (26, 4), (36, 13), (35, 28)]))
    for y in (13, 21, 29):
        for q in (-1, 1):
            m = less(m, t.line([(20 + q * 10, y), (20 + q * 21, y - 2.5)], 2.6))
    t.puff(m, LEAF, 1.4, .2)
    t.lay(t.line([(20, 10), (20, 35)], 1.4), LEAF[1])
    for y in (17, 25):
        for q in (-1, 1):
            t.lay(t.line([(20, y + 2), (20 + q * 11, y - 1.5)], 1), LEAF[1], .9, m)
    return t


def pad(t, cx, cy, r, notch, cols=LEAF):
    a, b = math.radians(notch - 14), math.radians(notch + 14)
    m = less(t.ell(cx, cy, r), t.poly([(cx, cy), (cx + 2 * r * math.cos(a), cy + 2 * r * math.sin(a)), (cx + 2 * r * math.cos(b), cy + 2 * r * math.sin(b))]))
    m = m.filter(ImageFilter.GaussianBlur(K * .5)).point(lambda v: 255 if v > 127 else 0)
    t.puff(m, cols, 1.2, .12)
    t.lay(less(t.ell(cx, cy, r * .93), t.ell(cx, cy, r * .85)), cols[1], .55, m)
    for k in range(1, 8):
        g = math.radians(notch + 45 * k)
        t.lay(t.line([(cx, cy), (cx + r * .74 * math.cos(g), cy + r * .74 * math.sin(g))], .9), cols[1], .75, m)
    return m


def p_pink(v=0):
    t = flat()
    pad(t, 19, 21, 21, 20)
    lotus(t, 19, 27, 15, PINK if v == 0 else C("#a07cf8", "#e4d4ff", "#6a44d0", "#33206e"))
    t.puff(t.ell(19, 25.5, 3.6, 2.6), YELLOW, .9)
    return t


def p_white(v=0):
    t = flat()
    pad(t, 20, 20, 21.5, -140, LIME)
    lotus(t, 23, 27, 12.5, C("#fff4fb", "#ffffff", "#e6b4dc", "#7a4a80") if v == 0 else C("#ffdc6a", "#fff8cc", "#f0a030", "#7a4208"))
    t.puff(t.ell(23, 25.6, 3, 2.2), YELLOW, .9)
    return t


def p_three(v=0):
    t = flat()
    pad(t, 28, 10, 12.5, -60, LIME)
    pad(t, 9, 16, 12.5, 200)
    pad(t, 23, 30, 13.5, 70)
    if v == 0:
        t.puff(t.poly(curve([(21, 23), (17.6, 17), (21, 8), (24.4, 17)])), PINK, 1.1)
    else:   # a frog on the biggest
        t.puff(t.ell(23, 29, 8, 6.4), LIME, 1.1)
        for x in (18.6, 27.4):
            t.puff(t.ell(x, 23.6, 3), LIME, 1)
            t.lay(t.ell(x, 23.4, 1.4), LIME[3])
        t.lay(less(t.ell(23, 29, 4.6, 3), t.rect(15, 20, 32, 29.8)), LIME[3])
    return t


def f_pad():
    t = flat()
    pad(t, 20, 20, 18, -30)
    return t


def f_rope():
    t = flat()
    for r in (17.5, 12.4, 7.4):
        m = less(t.ell(20, 20, r), t.ell(20, 20, r - 4.4))
        t.puff(m, SAND, 1.2, .1)
        n = int(r * 1.3)
        for k in range(n):
            a = k * math.tau / n
            t.lay(t.line([(20 + (r - .8) * math.cos(a), 20 + (r - .8) * math.sin(a)), (20 + (r - 3.6) * math.cos(a + .16), 20 + (r - 3.6) * math.sin(a + .16))], .9), SAND[2], .9)
    return t


def f_dragonfly():
    t = flat()
    for x, y, a in ((10, 12, 14), (30, 12, -14), (11.5, 20, -12), (28.5, 20, 12)):
        t.puff(t.ell(x, y, 9.4, 3.8, a), C("#c4f4ff", "#ffffff", "#7cc8f0", "#1c5aa8"), 1.1, .2)
    t.puff(t.line([(20, 14), (20, 36)], 3.4), BLUE, 1.2, .12)
    t.puff(t.ell(20, 13, 3.6, 4.6), BLUE, 1.2)
    t.puff(t.ell(20, 6.6, 4.2, 3.6), TEAL, 1.2)
    return t


def f_ballcactus():
    t = flat()
    m = t.puff(t.ell(20, 22, 16, 14.5), LEAF, 1.4)
    for k in (-10, -5, 0, 5, 10):
        t.lay(t.line([(20 + k * .5, 9), (20 + k * 1.15, 22), (20 + k * .6, 35)], 1), LEAF[2], .8, m)
    daisy(t, 20, 8, 6.4, H("#ff86b0"), YELLOW, PINK[3])
    return t


def f_skull():
    t = flat()
    for q in (-1, 1):
        t.puff(t.poly(curve([(20 + q * 7, 14), (20 + q * 15, 13), (20 + q * 17, 4), (20 + q * 20, 12), (20 + q * 14, 19), (20 + q * 7, 19)])), SAND, 1.2)
    t.puff(t.poly(curve([(20, 7), (29, 11), (30, 20), (25.4, 27), (25, 35), (20, 37), (15, 35), (14.6, 27), (10, 20), (11, 11)])), BONE, 1.4)
    for x in (15.2, 24.8):
        t.lay(t.ell(x, 19, 3, 3.6), BONE[3])
    for x in (18, 22):
        t.lay(t.ell(x, 31.4, 1, 1.5), BONE[3])
    return t


def f_tumble():
    t = flat()
    m = t.puff(t.ell(20, 21, 16, 14.8), SAND, 1.4)
    r = random.Random(4)
    for _ in range(11):
        a, b = r.uniform(5, 15), r.uniform(3, 14)
        e, g = ring(20, 21, a, b, r.uniform(0, 180)), ring(20, 21, a - 1.1, b - 1.1, 0)
        ang = r.uniform(0, 180)
        t.lay(less(t.ell(20, 21, a, b, ang), t.ell(20, 21, a - 1.1, max(b - 1.1, .5), ang)), SAND[2] if r.random() < .6 else SAND[3], .75, m)
    return t


def f_cane():
    t = flat()
    m = t.line([(13, 17), (13.4, 11), (18, 6.6), (24, 7), (28, 11.6), (27.6, 17), (22, 36)], 6.6)
    t.puff(m, CREAM, 1.4, .12)
    for x0, y0, x1, y1 in ((9, 14, 17, 12), (13, 5, 18, 11), (24, 2, 23, 11), (32, 9, 24, 13), (32, 18, 23, 16), (30, 25, 21, 21), (28, 33, 18, 28)):
        t.lay(t.line([(x0, y0), (x1, y1)], 2.8), RED[0], .95, m)
    return t


def f_holly():
    t = flat()
    for q in (-1, 1):
        pts = [(20, 22)]
        up = [(20 + q * (4 + 3.6 * k), 22 - 4 - (4.6 if k % 2 else 1) - k * 1.8) for k in range(4)]
        dn = [(20 + q * (4 + 3.6 * k), 22 + 4 + (3 if k % 2 else -.4) - k * 2.4) for k in range(4)]
        m = t.poly(pts + up + [(20 + q * 19, 9)] + dn[::-1], .6)
        t.puff(m, DLEAF, 1.3)
        t.lay(t.line([(20, 22), (20 + q * 15, 12)], 1), DLEAF[1], .8, m)
    for x, y in ((15.6, 25), (24.4, 25), (20, 31)):
        t.puff(t.ell(x, y, 4.7), RED, 1.2)
        t.glint(x - 1.4, y - 1.6, 1.2, 1)
    return t


def f_cookie():
    t = flat()
    m = t.puff(t.poly(star(20, 21, 19, .58), 1.2), CHOC, 1.4, .15)
    s = t.poly(star(20, 21, 14.6, .58), 1)
    t.lay(less(s, t.poly(star(20, 21, 12.4, .58), 1)), WHITE, 1, m)
    return t


def f_twig():
    t = flat()
    t.puff(t.line([(6, 34), (34, 8)], 2.4), BARK, 1)
    for k in range(5):
        x, y = 9 + k * 5.2, 31.4 - k * 4.8
        for a in (-95, 5):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            t.puff(t.line([(x, y), (x + 9 * c, y + 9 * s)], 2.8), DLEAF, 1, .2)
    t.puff(t.line([(30, 11.6), (36, 5.6)], 2.8), DLEAF, 1, .2)
    return t


SETS = {
    "meadow": (w_stone, w_tree, w_stump, c_wood, c_mushroom, f_daisies, f_grass, f_clover, f_pebbles),
    "frost": (w_ice, w_snow, w_igloo, c_bucket, c_snowcrate, f_snowheap, f_flake, f_cone, f_icecrystal),
    "workshop": (w_steel, w_machine, w_gear, c_ycrate, c_barrel, f_grate, f_nut, f_puddle, f_bolt),
    "lava": (w_basalt, w_volcano, w_crystal, c_ore, c_egg, f_ember, f_rock, f_bone, lambda: f_pebbles(BASALT)),
    "jungle": (w_temple, w_palm, w_totem, c_bamboo, c_leafbarrel, f_fern, f_hibiscus, f_shrooms, f_monstera),
    "lake": (p_pink, p_white, p_three, c_lantern, c_lotuslantern, f_pad, f_rope, c_mossy, f_dragonfly),
    "desert": (w_sandstone, w_cactus, w_tent, c_plank, c_pot, f_ballcactus, f_skull, lambda: f_pebbles(SAND), f_tumble),
    "christmas": (w_fir, w_chimney, w_snowman, c_present, c_ginger, f_cane, f_holly, f_cookie, f_twig),
}


def sheet(name):
    out = Image.new("RGBA", (9 * CELL, 2 * CELL))
    for n, draw in enumerate(SETS[name]):
        for v in (0, 1):
            pic = draw(v) if "v" in signature(draw).parameters else draw()
            out.paste(pic.out(), (n * CELL, v * CELL))
    OUT.mkdir(exist_ok=True)
    out.save(OUT / f"{name}.webp", lossless=True, method=4)
    return name


if __name__ == "__main__":
    with Pool(4) as pool:
        for done in pool.imap(sheet, sys.argv[1:] or list(SETS)):
            print(f"art-direction/toy/{done}.webp")
