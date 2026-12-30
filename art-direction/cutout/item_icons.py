"""The power-ups in the manner of the old bomb arcades: plump round shapes in candy
colours, smooth and shiny with a white glint, a clean outline in a dark of the shape's
own colour. Drawn by code alone.

    python3 art-direction/cutout/item_icons.py

Writes web/assets/items.webp and crates/client/src/item_art.rs. Needs numpy and Pillow.

An icon lies on the bare floor, with no badge behind it, among pebbles and flowers that
have an outline too. What sets it apart is a white line around it, a size that nearly
fills the cell, and a silhouette and a main colour no other icon has. It is drawn at
44 px in the game and at 16 on the HUD: a few big shapes, no fine detail.
"""
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
PAD = 60      # room around the 640 px square the icons are laid out in, for outlines
S = 640 + 2 * PAD
CELL = 160    # and kept this large
GAP = 4
WHITE = (255, 255, 255)
EDGE = 21     # the outline around every part
RIM = 15      # the white line around it all


def H(s):
    return tuple(int(s[i:i + 2], 16) for i in (1, 3, 5))


# a colour is its middle, its light, its shade and its outline
BLUE = (H("#2f8df5"), H("#8fdcff"), H("#1a4fd0"), H("#14286e"))
NAVY = (H("#3d55c8"), H("#8fb4ff"), H("#232a86"), H("#171a52"))
RED = (H("#ff4242"), H("#ff9a80"), H("#d01648"), H("#6e0f34"))
YELLOW = (H("#ffcf1f"), H("#fff59a"), H("#ff9612"), H("#8a4208"))
GREEN = (H("#4fd62f"), H("#c4ff7a"), H("#17a044"), H("#0d5230"))
PURPLE = (H("#c04cf5"), H("#f3b4ff"), H("#7a22cc"), H("#431070"))
ORANGE = (H("#ff9a26"), H("#ffdc84"), H("#f25a1c"), H("#7e2c0c"))
TEAL = (H("#1fc4c0"), H("#a0fff0"), H("#0e8298"), H("#0b4256"))
CREAM = (H("#fff4dc"), H("#ffffff"), H("#e8bf98"), H("#7a4a34"))
SILVER = (H("#c9dcf0"), H("#ffffff"), H("#8398c8"), H("#363f74"))
CORK = (H("#d9914e"), H("#ffd09a"), H("#a85c30"), H("#5e2e18"))


def curve(pts, n=14):
    """A closed outline through the points, round but at those with a third value."""
    out, k = [], len(pts)
    for i in range(k):
        p0, p1, p2, p3 = (pts[(i + j) % k] for j in (-1, 0, 1, 2))
        t1 = (0, 0) if len(p1) > 2 else ((p2[0] - p0[0]) / 2, (p2[1] - p0[1]) / 2)
        t2 = (0, 0) if len(p2) > 2 else ((p3[0] - p1[0]) / 2, (p3[1] - p1[1]) / 2)
        for s in range(n):
            t = s / n
            a, b, c, d = 2 * t**3 - 3 * t**2 + 1, t**3 - 2 * t**2 + t, -2 * t**3 + 3 * t**2, t**3 - t**2
            out.append(tuple(a * p1[q] + b * t1[q] + c * p2[q] + d * t2[q] for q in (0, 1)))
    return out


def ring(cx, cy, r, ry=None):
    return [(cx + r * math.cos(a), cy + (ry or r) * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 72, endpoint=False)]


def turn(pts, a, c=(320, 320)):
    ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
    return [(c[0] + (x - c[0]) * ca - (y - c[1]) * sa, c[1] + (x - c[0]) * sa + (y - c[1]) * ca) for x, y, *_ in pts]


def rope(pts, wd):
    """The outline mask of a thick line through the points."""
    m = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(m)
    q = [pts[0], *pts, pts[-1]]
    for p0, p1, p2, p3 in zip(q, q[1:], q[2:], q[3:]):
        for t in np.linspace(0, 1, 60):
            f = lambda i: .5 * (2 * p1[i] + (p2[i] - p0[i]) * t + (2 * p0[i] - 5 * p1[i] + 4 * p2[i] - p3[i]) * t * t + (3 * p1[i] - p0[i] - 3 * p2[i] + p3[i]) * t**3)
            x, y = f(0) + PAD, f(1) + PAD
            d.ellipse([x - wd / 2, y - wd / 2, x + wd / 2, y + wd / 2], fill=255)
    return m


def star(cx, cy, r, q=.55, a0=-math.pi / 2):
    return [(cx + (r if k % 2 == 0 else r * q) * math.cos(a0 + k * math.pi / 5), cy + (r if k % 2 == 0 else r * q) * math.sin(a0 + k * math.pi / 5)) for k in range(10)]


def fat(m, r):
    """The mask grown by r all around, with round corners."""
    return m.filter(ImageFilter.GaussianBlur(r * .62)).point(lambda v: 255 if v > 26 else 0)


def shape(pts, soft=0):
    """The mask of an outline, its corners rounded off by about `soft`."""
    m = pts
    if not isinstance(pts, Image.Image):
        m = Image.new("L", (S, S), 0)
        ImageDraw.Draw(m).polygon([(p[0] + PAD, p[1] + PAD) for p in pts], fill=255)
    if soft:
        m = m.filter(ImageFilter.GaussianBlur(soft)).point(lambda v: 255 if v > 127 else 0)
    return m.filter(ImageFilter.GaussianBlur(1.2))


def near(m, k):
    """The mask moved by (-k, -k) and blurred, as numbers 0..1: what is not in it is
    the lower right of the shape."""
    b = ImageChops.offset(m, int(-k * .8), int(-k)).filter(ImageFilter.GaussianBlur(k * .55))
    return np.asarray(b, np.float32)[..., None] / 255


class Icon:
    def __init__(self):
        self.im = np.zeros((S, S, 3), np.float32)
        self.mask = Image.new("L", (S, S), 0)

    def lay(self, m, col, a=1.0):
        """Paints a mask in one colour, or in the colours of a picture."""
        k = np.asarray(m, np.float32)[..., None] / 255 * a
        self.im = self.im * (1 - k) + np.asarray(col, np.float32) * k
        return self

    def part(self, pts, cols, soft=10, edge=EDGE, round_=.3, glints=(), inside=()):
        """One shape, lit from the upper left: light above, shade below, darkest along
        the lower right with a little light thrown back. `inside` paints (outline, colour)
        flat within it, `glints` are (x, y, rx, ry, angle) of white shine."""
        base, lit, dark, line = (np.array(c, np.float32) for c in cols)
        m = shape(pts, soft)
        x0, y0, x1, y1 = m.getbbox()
        if edge:
            ink = fat(m, edge).filter(ImageFilter.GaussianBlur(1.2))
            self.lay(ink, line)
            self.mask = ImageChops.lighter(self.mask, ink)
        t = np.clip((np.arange(S, dtype=np.float32) - y0) / (y1 - y0), 0, 1)[:, None, None]
        px = base + (lit - base) * np.clip(1 - t / .55, 0, 1) * .75 + (dark - base) * np.clip((t - .5) / .5, 0, 1) * .55
        px = np.broadcast_to(px, (S, S, 3)).copy()
        k = min(x1 - x0, y1 - y0) * round_
        low = 1 - near(m, k)
        px += (dark - px) * np.clip(low * 1.15, 0, 1) * .85
        px += (lit - px) * np.clip(1 - near(m, -k * .55), 0, 1) * .6
        back = np.clip((1 - near(m, k * .28)) - .25, 0, 1)
        px += (lit - px) * back * .5
        self.lay(m, px)
        for p, col in inside:
            self.lay(ImageChops.multiply(shape(p, 8), m), col)
        for x, y, rx, ry, a in glints:
            self.lay(ImageChops.multiply(shape(turn(ring(x, y, rx, ry), a, (x, y))), m), WHITE, .92)
        self.mask = ImageChops.lighter(self.mask, m)
        return self

    def done(self):
        """The icon with its white line, filling the cell."""
        rim = fat(self.mask, RIM).filter(ImageFilter.GaussianBlur(1.5))
        k = np.asarray(self.mask, np.float32)[..., None] / 255
        px = Image.fromarray(np.clip(255 * (1 - k) + self.im * k, 0, 255).astype(np.uint8)).convert("RGBA")
        px.putalpha(rim)
        x0, y0, x1, y1 = rim.getbbox()
        side = max(x1 - x0, y1 - y0)
        sq = Image.new("RGBA", (side, side), WHITE + (0,))
        sq.paste(px.crop((x0, y0, x1, y1)), ((side - x1 + x0) // 2, (side - y1 + y0) // 2))
        return sq.convert("RGBa").resize((CELL, CELL), Image.Resampling.LANCZOS).convert("RGBA")


def bomb():
    i = Icon()
    i.part(rope([(262, 200), (258, 138), (212, 104), (160, 116)], 32), CREAM, 0)
    i.part(star(124, 118, 92, .55, -1.2), YELLOW, 12, inside=[(star(124, 118, 46, .6, -1.2), WHITE)])
    i.part([(192, 176), (334, 176), (334, 260), (192, 260)], NAVY, 16)
    i.part(ring(264, 410, 206), NAVY, 0, glints=[(178, 326, 58, 34, -42), (132, 404, 17, 17, 0)])
    plus = [(-38, -122), (38, -122), (38, -38), (122, -38), (122, 38), (38, 38), (38, 122), (-38, 122), (-38, 38), (-122, 38), (-122, -38), (-38, -38)]
    return i.part([(486 + x, 180 + y) for x, y in plus], GREEN, 9, round_=.14, glints=[(468, 98, 10, 22, 0)]).done()


def flask():
    i = Icon()
    i.part([(262, 40), (378, 40), (390, 150), (250, 150)], CORK, 14)
    glass = curve([(258, 150, 1), (382, 150, 1), (384, 236), (490, 300), (538, 424), (478, 556), (320, 602), (162, 556), (102, 424), (150, 300), (256, 236)])
    level = curve([(60, 350, 1), (200, 326), (320, 356), (440, 330), (580, 350, 1), (580, 640, 1), (60, 640, 1)])
    deep = curve([(60, 520, 1), (320, 570), (580, 480, 1), (580, 640, 1), (60, 640, 1)])
    fire = curve([(330, 246, 1), (366, 340), (436, 402), (430, 506), (322, 560), (214, 506), (212, 410), (258, 384), (282, 330)])
    heart = curve([(330, 372, 1), (352, 428), (384, 466), (372, 518), (322, 538), (272, 518), (268, 468), (304, 434)])
    i.part(glass, (H("#c8f2ff"), WHITE, H("#8fcdf0"), H("#8a2a10")), 0,
           inside=[(level, H("#ff7a1f")), (deep, H("#f0481c")), (fire, H("#ffd426")), (heart, H("#fffbd0"))],
           glints=[(168, 408, 22, 62, 14), (196, 510, 15, 15, 0), (446, 306, 14, 26, -48)])
    return i.part([(232, 146), (408, 146), (408, 200), (232, 200)], CREAM, 14).done()


def runner():
    """The speed shoe: a low red trainer with a wing at its heel, leaning forward."""
    i = Icon()
    lean = lambda pts, soft=False: [(*q, *p[2:]) for q, p in zip(turn(pts, -9), pts)]
    for k, (tip, low) in enumerate((((96, 60), (250, 236)), ((40, 156), (222, 290)), ((34, 262), (206, 336)))):
        x0, y0 = tip
        x1, y1 = low
        i.part(curve(lean([(x0, y0), (x0 + 96, y0 + 14), (x1 + 60, y1 - 44), (x1 + 40, y1 + 34), (x0 + 62, y0 + 96)])), SILVER, 0, edge=17, round_=.16)
    i.part(curve(lean([(96, 520), (590, 520), (628, 566), (590, 612), (112, 612), (70, 566)])), CREAM, 0)
    i.part(curve(lean([(178, 292, 1), (330, 262, 1), (376, 330), (470, 384), (588, 412), (626, 480), (606, 540, 1), (96, 540, 1), (100, 430), (160, 380)])), RED, 12, round_=.18,
           inside=[(curve(lean([(498, 380), (640, 400), (660, 560, 1), (486, 560, 1), (470, 450)])), H("#fff4dc")),
                   (curve(lean([(170, 470), (330, 440), (460, 500), (330, 498)])), H("#fff59a"))],
           glints=[(176, 412, 13, 40, 22)])
    for k in range(2):
        x, y = 352 + k * 56, 316 + k * 40
        i.part(rope(turn([(x - 74, y + 30), (x + 14, y - 4)], -9), 26), CREAM, 0, edge=13)
    return i.done()


def needle():
    i = Icon()
    i.part(rope([(500, 140), (596, 216), (560, 336), (436, 356), (408, 452), (500, 524), (586, 486)], 54), RED, 0, round_=.1)
    i.part(curve([(462, 52), (570, 52), (590, 160), (470, 300), (84, 604), (40, 562), (346, 172)]), SILVER, 0, round_=.16,
           glints=[(330, 244, 15, 96, 47)])
    i.lay(shape(turn(ring(508, 130, 25, 46), 42, (508, 130))), SILVER[3])
    return i.part(rope([(396, 66), (452, 112), (510, 136)], 54), RED, 0, round_=.1).done()


def burst():
    i = Icon()
    arm = [(-58, -60), (-58, -174), (-136, -174), (0, -316), (136, -174), (58, -174), (58, -60)]
    p = [(320 + x, 320 + y) for k in range(4) for x, y in turn(arm, 90 * k, (0, 0))]
    i.part(p, PURPLE, 10, round_=.05, glints=[(278, 98, 12, 32, 45), (78, 286, 12, 26, 45)])
    return i.part(star(320, 325, 122, .57), YELLOW, 13, glints=[(292, 298, 11, 24, 40)]).done()


def boot():
    """The kicking shoe: a green boot swung up into a bomb."""
    i = Icon()
    i.part(ring(500, 196, 122), NAVY, 0, glints=[(452, 146, 34, 20, -42)])
    i.part(rope([(566, 96), (590, 56), (624, 44)], 26), CREAM, 0, edge=15)
    lean = lambda pts: [(*q, *p[2:]) for q, p in zip(turn(pts, -26, (300, 420)), pts)]
    i.part(curve(lean([(98, 520), (500, 512), (526, 554), (498, 602), (120, 606), (88, 564)])), CREAM, 0)
    i.part(curve(lean([(158, 226, 1), (344, 226, 1), (348, 322), (402, 368), (492, 394), (532, 468), (508, 530, 1), (106, 530, 1), (106, 430), (158, 342)])), GREEN, 12, round_=.2,
           inside=[(curve(lean([(408, 386), (500, 396), (560, 470), (540, 546, 1), (390, 546, 1), (380, 444)])), H("#fff4dc"))],
           glints=[(*turn([(186, 330)], -26, (300, 420))[0], 13, 42, -14)])
    for k in range(2):
        x, y = 342 + k * 38, 336 + k * 42
        i.part(rope(lean([(x - 84, y + 12), (x + 8, y - 8)]), 25), CREAM, 0, edge=13)
    return i.part(curve(lean([(154, 168), (352, 168), (376, 212), (352, 256), (154, 256), (130, 212)])), CREAM, 0).done()


def shield():
    i = Icon()
    out = [(320, 40), (440, 84), (566, 100), (566, 320), (478, 506), (320, 608), (162, 506), (74, 320), (74, 100), (200, 84)]
    i.part(curve(out), YELLOW, 0, round_=.1)
    inn = [(320 + (x - 320) * .76, 316 + (y - 316) * .76) for x, y in out]
    i.part(curve(inn), BLUE, 0, edge=14, round_=.2, glints=[(184, 208, 19, 46, 24)])
    return i.part(star(320, 322, 142, .56), YELLOW, 14, edge=15, glints=[(288, 288, 12, 26, 40)]).done()


def glove():
    i = Icon()
    m = rope([(262, 330), (190, 126)], 108)
    for a, b, w in (((330, 320), (330, 86), 112), ((404, 340), (468, 136), 106), ((260, 446), (100, 330), 108)):
        m = ImageChops.lighter(m, rope([a, b], w))
    m = ImageChops.lighter(m, shape(curve([(210, 300), (330, 270), (458, 310), (476, 420), (424, 520), (250, 520), (190, 440)])))
    i.part(m, ORANGE, 8, round_=.13, glints=[(172, 122, 14, 32, -18), (312, 82, 14, 32, 0), (82, 314, 24, 12, 35)])
    for a, b in (((258, 262), (272, 330)), ((400, 262), (382, 330))):
        i.lay(shape(rope([a, b], 20)), ORANGE[3])
    i.part(curve([(190, 484), (320, 496), (452, 484), (490, 542), (462, 604), (320, 614), (178, 604), (150, 542)]), CREAM, 0, glints=[(224, 522, 34, 11, 4)])
    return i.done()


def remote():
    i = Icon()
    i.part(rope([(436, 270), (496, 104)], 40), SILVER, 0)
    i.part(ring(504, 90, 58), YELLOW, 0, glints=[(484, 68, 17, 13, -30)])
    body = turn([(100, 220), (530, 220), (530, 604), (100, 604)], -6)
    i.part(body, TEAL, 40, round_=.13, glints=[(140, 316, 14, 42, 0), (140, 384, 13, 13, 0)])
    i.part(ring(316, 414, 146), CREAM, 0, edge=15, round_=.12)
    i.part(ring(316, 404, 108), RED, 0, edge=15, glints=[(272, 356, 38, 23, -38)])
    return i.done()


PINK = (H("#ff4fb0"), H("#ffc0ea"), H("#c51c8e"), H("#64104f"))
BONE = (H("#f4ecff"), WHITE, H("#b9a6dc"), H("#2f2147"))


def blink():
    """The jump: a whirl one steps into, a star flying out of it."""
    i = Icon()
    i.part(ring(290, 350, 258), PINK, 0, round_=.16, glints=[(120, 236, 18, 50, 38)])
    whirl = [(290 + (24 + 27 * a) * math.cos(a * 1.0 + .6), 350 + (24 + 27 * a) * math.sin(a * 1.0 + .6)) for a in np.linspace(0, 6.6, 26)]
    i.lay(shape(rope(whirl, 46)), H("#fff0fa"))
    i.lay(shape(ring(290, 350, 40)), PINK[3])
    return i.part(star(492, 158, 142, .5, -1.2), YELLOW, 14, glints=[(462, 124, 12, 28, 35)]).done()


def skull():
    """The trap: a grinning skull before crossed bones."""
    i = Icon()
    for a, b in (((82, 420), (558, 590)), ((558, 420), (82, 590))):
        i.part(rope([a, b], 54), BONE, 0, round_=.2)
        for x, y in (a, b):
            i.part(ring(x, y - 24, 40), BONE, 0, edge=16)
            i.part(ring(x, y + 24, 40), BONE, 0, edge=16)
    i.part([(208, 380), (432, 380), (420, 540), (220, 540)], BONE, 24)
    i.part(curve([(320, 40), (500, 96), (560, 250), (504, 400), (396, 452), (244, 452), (136, 400), (80, 250), (140, 96)]), BONE, 0, round_=.2, glints=[(170, 170, 22, 54, 32)])
    i.lay(shape([(214, 420), (426, 420), (418, 470), (222, 470)], 8), BONE[0])
    for d in (-1, 1):
        i.lay(shape(turn(ring(320 + d * 104, 282, 70, 80), d * 14, (320 + d * 104, 282))), BONE[3])
        i.lay(shape(ring(320 + d * 98, 296, 24)), H("#ff3b5c"))
    i.lay(shape([(320, 350), (352, 408), (288, 408)], 6), BONE[3])
    for x in (272, 320, 368):
        i.lay(shape(rope([(x, 468), (x, 526)], 15)), BONE[3])
    return i.done()


def jetpack():
    """The jetpack: two silver tanks with red caps on a strap, a flame under each."""
    i = Icon()
    for cx in (210, 430):
        flame = curve([(cx - 62, 456), (cx - 30, 560), (cx, 628), (cx + 30, 560), (cx + 62, 456)])
        core = curve([(cx - 30, 462), (cx - 12, 540), (cx, 584), (cx + 12, 540), (cx + 30, 462)])
        i.part(flame, ORANGE, 0, edge=14, round_=.25, inside=[(core, H("#fff3a0"))])
    i.part([(240, 250), (400, 250), (400, 346), (240, 346)], NAVY, 12, round_=.2)
    for cx in (210, 430):
        i.part([(cx - 52, 410), (cx + 52, 410), (cx + 66, 476), (cx - 66, 476)], NAVY, 10, edge=14)
        i.part(rope([(cx, 170), (cx, 420)], 164), SILVER, 0, round_=.22, glints=[(cx - 42, 240, 15, 52, 0)])
        i.part(rope([(cx, 128), (cx, 168)], 164), RED, 0, edge=14, round_=.3, glints=[(cx - 36, 118, 18, 10, 0)])
    return i.done()



def plane():
    """The plane: seen from above, nose to the upper right, swept teal wings and tail
    on a cream body, a blue cockpit and a red nose with a propeller."""
    i, a = Icon(), 32
    t = lambda pts: turn(pts, a)
    at = lambda x, y: t([(x, y)])[0]
    wing = [(290, 236), (74, 330), (46, 380), (80, 414), (320, 392), (560, 414), (594, 380), (566, 330), (350, 236)]
    tail = [(296, 470), (182, 528), (170, 566), (204, 584), (320, 566), (436, 584), (470, 566), (458, 528), (344, 470)]
    i.part(t(tail), TEAL, 14, round_=.25)
    i.part(t(wing), TEAL, 18, round_=.22, glints=[(*at(170, 334), 54, 11, a - 24)])
    i.part(rope(t([(320, 128), (320, 340), (320, 560)]), 124), CREAM, 0, round_=.22, glints=[(*at(290, 330), 12, 56, a)])
    i.part(t(ring(320, 232, 38, 58)), BLUE, 0, round_=.3, glints=[(*at(308, 212), 11, 18, a)])
    i.part(rope(t([(236, 78), (404, 78)]), 28), NAVY, 0, edge=14)
    i.part(t(ring(320, 104, 38)), RED, 0, edge=14, glints=[(*at(306, 92), 12, 9, 0)])
    return i.done()


def burrow():
    """The burrow: a spade stuck in a heap of earth, clods flying off."""
    i, a = Icon(), 24
    t = lambda pts: [(*q, *p[2:]) for q, p in zip(turn(pts, a, (320, 330)), pts)]
    at = lambda x, y: turn([(x, y)], a, (320, 330))[0]
    i.part(rope(t([(320, 70), (320, 330)]), 52), YELLOW, 0, round_=.2, glints=[(*at(308, 200), 8, 62, a)])
    i.part(rope(t([(250, 62), (390, 62)]), 58), RED, 0, round_=.2, glints=[(*at(292, 50), 28, 9, a)])
    i.part(curve(t([(212, 296, 1), (428, 296, 1), (432, 430), (384, 520), (320, 560), (256, 520), (208, 430)])), SILVER, 14, round_=.18,
           glints=[(*at(252, 372), 12, 46, a)])
    for x, y, r in ((112, 330, 38), (540, 300, 44), (500, 402, 30)):
        i.part(ring(x, y, r), CORK, 0, edge=15)
    i.part(curve([(44, 600, 1), (76, 520), (170, 452), (258, 474), (330, 430), (430, 452), (530, 500), (590, 556), (604, 600, 1)]), CORK, 14, round_=.16,
           glints=[(176, 492, 40, 14, -14)])
    for x, y, r in ((196, 556, 26), (350, 520, 32), (474, 562, 24)):
        i.lay(shape(ring(x, y, r)), CORK[2])
    return i.done()


# in the order of bb_sim::Item
ICONS = (bomb, flask, runner, needle, burst, boot, shield, glove, remote, blink, skull, jetpack, plane, burrow)


def main() -> None:
    sheet = Image.new("RGBA", (GAP + len(ICONS) * (CELL + GAP), CELL + 2 * GAP))
    for n, icon in enumerate(ICONS):
        sheet.paste(icon(), (GAP + n * (CELL + GAP), GAP))
    out = ROOT / "web" / "assets" / "items.webp"
    sheet.save(out, quality=92, method=6)
    (ROOT / "crates" / "client" / "src" / "item_art.rs").write_text(
        "//! Where each power-up icon sits in web/assets/items.webp.\n"
        "//! Generated by art-direction/cutout/item_icons.py: don't edit by hand.\n\n"
        "/// Side of each icon's square cell, in sheet pixels.\n"
        f"pub const CELL: f64 = {CELL}.0;\n\n"
        "/// Top left corner of the cell of the n-th item, in the order of `bb_sim::Item`.\n"
        "pub fn cell(n: usize) -> (f64, f64) {\n"
        f"    ({GAP}.0 + n as f64 * {CELL + GAP}.0, {GAP}.0)\n"
        "}\n",
        encoding="utf-8",
    )
    print(f"{out.relative_to(ROOT)}: {sheet.width}x{sheet.height}, {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
