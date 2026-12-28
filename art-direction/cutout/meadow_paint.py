"""The meadow maps' blocks (Đồng Cỏ Nắng, Đồi Chuột Chũi), painted in code with
gradients like frost_paint.py's and put together the same way: square boxes with an
ink outline, light from the top left. Walls: a stone pillar with a patch of moss
(the commonest), a tent striped red and cream and a tent striped green and cream,
seen from above as a square marquee roof with a pennant on its pole, and from the
front with a scalloped valance and the door's flaps tied back. Crates: a straw bale
bound with two ropes, a bunch of ripe rice lying on it and ears hanging over its
front, and a wicker basket heaped with apples, oranges, a pear and grapes. On the
floor three grey stones replace the klein sheet's two round pebbles (as on the
volcano map); the daisies, grass and mushroom are the klein sheet's.

    cvpy art-direction/cutout/meadow_paint.py         # art-direction/meadow/faces-meadow.webp
    cvpy art-direction/cutout/gemini_atlas.py meadow  # web/assets/meadow.webp
"""
import math

import numpy as np
from faces import SIDE, W, compose, front_height
from frost_paint import INK, WHITE, img_of, lay, linear, mask, mix, radial, scale, shape
from gemini_atlas import cut, fit
from lava_paint import GREY, noise, ring, stones
from PIL import Image
from restyle_klein import ART


def speckle(img, seed, amount=0.14, cells=40):
    n = noise(*img.size, seed, cells)
    return img_of(np.asarray(img, np.float32) * (1 - amount / 2 + amount * n)[..., None])


def bevel(img, box, light_a=0.55, dark=(0, 0, 0), dark_a=0.45, width=7, inset=18):
    x0, y0, x1, y1 = box
    img = lay(img, WHITE, shape(img.size, "line", [(x0 + inset, y0), (x1 - inset, y0)], width=width, blur=2), light_a)
    img = lay(img, WHITE, shape(img.size, "line", [(x0, y0 + inset), (x0, y1 - inset)], width=width, blur=2), light_a * 0.8)
    img = lay(img, dark, shape(img.size, "line", [(x0 + inset, y1), (x1 - inset, y1)], width=width, blur=2), dark_a)
    return lay(img, dark, shape(img.size, "line", [(x1, y0 + inset), (x1, y1 - inset)], width=width, blur=2), dark_a)


def blob(cx, cy, r, seed, n=28, wobble=0.18, squash=1.0):
    rng = np.random.default_rng(seed)
    k = rng.uniform(0, 2 * math.pi, 3)
    return [(cx + r * (1 + wobble * (math.sin(3 * t + k[0]) * 0.6 + math.sin(5 * t + k[1]) * 0.4)) * math.cos(t),
             cy + r * squash * (1 + wobble * (math.sin(3 * t + k[0]) * 0.6 + math.sin(5 * t + k[1]) * 0.4)) * math.sin(t))
            for t in np.linspace(0, 2 * math.pi, n, endpoint=False)]


# ---------------------------------------------------------------- stone pillar

def moss_on(img, moss, pts):
    light, mid, dark = moss
    w, h = img.size
    img = lay(img, (0, 0, 0), shape(img.size, "polygon", [(x + 6, y + 10) for x, y in pts], blur=6), 0.3)
    body = radial(w, h, 0.0, 0.0, 0.6, [(0, light), (0.6, mid), (1, dark)])
    img = lay(img, body, shape(img.size, "polygon", pts, blur=1))
    img = lay(img, scale(dark, 0.7), ring(img.size, "polygon", pts, 5, blur=0.6))
    return img


def stone_top(pal, moss, seed):
    light, mid, dark = pal
    img = speckle(img_of(linear(W, W, [(0, light), (0.5, mid), (1, dark)])), seed)
    i = 46
    inner = linear(W, W, [(0, mix(light, mid, 0.35)), (0.6, mid), (1, mix(mid, dark, 0.45))])
    img = lay(img, inner, shape((W, W), "rounded_rectangle", [i, i, W - i, W - i], radius=16, blur=2))
    img = speckle(img, seed + 1, 0.1, 60)
    img = bevel(img, (i, i, W - i, W - i), dark=scale(dark, 0.6))
    # a hairline crack and a chip off the corner
    crack = [(W - i, W * 0.56), (W * 0.8, W * 0.6), (W * 0.74, W * 0.7), (W * 0.66, W * 0.72)]
    img = lay(img, scale(dark, 0.5), shape((W, W), "line", crack, width=6, joint="curve", blur=0.6), 0.9)
    img = lay(img, WHITE, shape((W, W), "line", [(x + 3, y + 4) for x, y in crack], width=3, blur=0.6), 0.35)
    img = lay(img, WHITE, shape((W, W), "ellipse", [W * 0.12, W * 0.1, W * 0.5, W * 0.3], blur=30), 0.25)
    if moss:
        pts = [p for p in blob(0, 0, 175, seed, wobble=0.22)]
        img = moss_on(img, moss, pts)
    return img


def masonry(w, h, pal, rows, seed, moss=None):
    """Courses of stone blocks with mortar between them, each block lit from the top."""
    light, mid, dark = pal
    rng = np.random.default_rng(seed)
    img = img_of(linear(w, h, [(0, scale(dark, 0.7)), (1, scale(dark, 0.5))], 90))
    rh = h / rows
    for r in range(rows):
        x = -rng.uniform(40, 120) if r % 2 else -rng.uniform(0, 30)
        while x < w:
            bw = rng.uniform(140, 200)
            box = [x + 5, r * rh + 5, x + bw - 5, (r + 1) * rh - 5]
            t = rng.uniform(0.92, 1.08)
            body = linear(w, h, [(0, scale(light, t)), (0.5, scale(mid, t)), (1, scale(dark, t))], 75)
            img = lay(img, body, shape((w, h), "rounded_rectangle", box, radius=10, blur=1))
            img = lay(img, WHITE, shape((w, h), "line", [(box[0] + 10, box[1] + 3), (box[2] - 10, box[1] + 3)], width=5, blur=1.5), 0.45)
            img = lay(img, scale(dark, 0.6), shape((w, h), "line", [(box[0] + 10, box[3] - 2), (box[2] - 10, box[3] - 2)], width=5, blur=1.5), 0.4)
            x += bw
    img = speckle(img, seed + 5, 0.12, 50)
    if moss:
        pts = [(0, 0), (150, 0)] + [(150 - k * 15, 26 + 18 * math.sin(k * 1.3) + k * 3) for k in range(11)] + [(0, 70)]
        img = moss_on(img, moss, pts)
    return img


def pillar(pal, moss, seed):
    return compose(stone_top(pal, moss, seed), masonry(W, front_height(0), pal, 2, seed + 10, moss))


# ---------------------------------------------------------------- tent

def tent_top(c1, c2, flag):
    """A square marquee roof seen from above: four sloping facets meeting at the
    pole, striped from the pole to the eaves; the top and left facets in the light."""
    y, x = np.mgrid[0:W, 0:W].astype(np.float32)
    dx, dy = x - W / 2, y - W / 2
    theta = np.arctan2(dy, dx)
    stripe = (np.floor((theta + math.pi) / (2 * math.pi) * 16).astype(int)) % 2
    reach = np.maximum(np.abs(dx), np.abs(dy)) / (W / 2)  # 0 at the pole, 1 at the eaves
    a1 = np.array(c1[1], np.float32)
    a2 = np.array(c2[1], np.float32)
    col = np.where(stripe[..., None] == 0, a1, a2)
    top, left = (np.abs(dy) >= np.abs(dx)) & (dy < 0), (np.abs(dx) > np.abs(dy)) & (dx < 0)
    right, bottom = (np.abs(dx) > np.abs(dy)) & (dx >= 0), (np.abs(dy) >= np.abs(dx)) & (dy >= 0)
    light = np.select([top, left, right, bottom], [1.12, 1.0, 0.8, 0.68], 1.0)
    # each facet a little lighter up by the pole, and its cloth sagging between the stripes
    sag = 1 - 0.08 * np.abs(np.sin((theta + math.pi) / (2 * math.pi) * 16 * math.pi))
    px = col * (light * (1.08 - 0.16 * reach) * sag)[..., None]
    img = img_of(px)
    for cx, cy in ((0, 0), (W, 0), (0, W), (W, W)):
        img = lay(img, scale(c1[2], 0.5), shape((W, W), "line", [(W / 2, W / 2), (cx, cy)], width=7, blur=0.8), 0.85)
    img = lay(img, WHITE, shape((W, W), "line", [(W / 2, W / 2), (8, 8)], width=4, blur=1.5), 0.45)
    # the pole's knob and a pennant flying from it
    fl, fm, fd = flag
    px_, py_ = W / 2, W / 2
    img = lay(img, (0, 0, 0), shape((W, W), "ellipse", [px_ - 14 + 8, py_ - 14 + 10, px_ + 14 + 8, py_ + 14 + 10], blur=4), 0.35)
    img = lay(img, INK, shape((W, W), "line", [(px_, py_), (px_, py_ - 110)], width=10))
    pen = [(px_ + 4, py_ - 108), (px_ + 4, py_ - 58), (px_ + 96, py_ - 86)]
    img = lay(img, linear(W, W, [(0, fl), (1, fd)], 0), shape((W, W), "polygon", pen))
    img = lay(img, INK, ring((W, W), "polygon", pen, 6))
    knob = radial(W, W, (px_ - 6) / W, (py_ - 120) / W, 24 / W, [(0, mix(fl, WHITE, 0.5)), (0.5, fm), (1, fd)])
    img = lay(img, knob, shape((W, W), "ellipse", [px_ - 16, py_ - 128, px_ + 16, py_ - 96]))
    img = lay(img, INK, ring((W, W), "ellipse", [px_ - 16, py_ - 128, px_ + 16, py_ - 96], 5))
    knob = radial(W, W, (px_ - 6) / W, (py_ - 6) / W, 26 / W, [(0, mix(fl, WHITE, 0.5)), (0.5, fm), (1, fd)])
    img = lay(img, knob, shape((W, W), "ellipse", [px_ - 18, py_ - 18, px_ + 18, py_ + 18]))
    return lay(img, INK, ring((W, W), "ellipse", [px_ - 18, py_ - 18, px_ + 18, py_ + 18], 5))


def tent_front(c1, c2, fh):
    """The tent's wall: upright stripes, a scalloped valance along the top, and the
    door in the middle with its flaps tied back."""
    y, x = np.mgrid[0:fh, 0:W].astype(np.float32)
    n = 8
    k = (x / (W / n)).astype(int) % 2
    across = (x % (W / n)) / (W / n)
    col = np.where(k[..., None] == 0, np.array(c1[1], np.float32), np.array(c2[1], np.float32))
    px = col * ((1.08 - 0.16 * across) * (1.02 - 0.22 * y / fh))[..., None]
    img = img_of(px)
    # the door: dark inside, the flaps tied back either side
    dw, top = 92, fh * 0.3
    door = [(W / 2, top), (W / 2 + dw, fh + 4), (W / 2 - dw, fh + 4)]
    img = lay(img, linear(W, fh, [(0, (70, 46, 40)), (1, (30, 20, 20))], 90), shape((W, fh), "polygon", door))
    for s in (-1, 1):
        flap = [(W / 2, top), (W / 2 + s * dw * 0.55, fh * 0.62), (W / 2 + s * dw * 1.1, fh + 4), (W / 2 + s * dw * 0.4, fh + 4)]
        img = lay(img, linear(W, fh, [(0, c2[0]), (1, c2[2])], 90), shape((W, fh), "polygon", flap))
        img = lay(img, INK, ring((W, fh), "polygon", flap, 5))
        img = lay(img, linear(W, fh, [(0, (210, 170, 110)), (1, (150, 100, 50))], 90),
                  shape((W, fh), "ellipse", [W / 2 + s * dw * 0.55 - 10, fh * 0.62 - 8, W / 2 + s * dw * 0.55 + 10, fh * 0.62 + 8]))
    # the valance: scallops in turn of both colours
    vh = fh * 0.3
    sc = W / 10
    for i in range(10):
        c = c2 if i % 2 else c1
        box = [i * sc, -vh, (i + 1) * sc, vh]
        img = lay(img, (0, 0, 0), shape((W, fh), "chord", [box[0] + 4, box[1] + 10, box[2] + 4, box[3] + 10], 0, 180, blur=4), 0.3)
        img = lay(img, linear(W, fh, [(0, c[0]), (1, c[1])], 90), shape((W, fh), "chord", box, 0, 180))
        img = lay(img, INK, shape((W, fh), "arc", box, 0, 180, width=5))
    img = lay(img, linear(W, fh, [(0, c1[0]), (1, c1[1])], 90), shape((W, fh), "rectangle", [0, 0, W, 16]))
    return img


def tent(c1, c2, flag):
    return compose(tent_top(c1, c2, flag), tent_front(c1, c2, front_height(1)))


# ---------------------------------------------------------------- straw bale

def straw(img, pal, seed, along="y", count=1400, short=False):
    """Strands of straw in three tones, mostly running one way (or every way, for
    the cut end of a bale)."""
    light, mid, dark = pal
    w, h = img.size
    rng = np.random.default_rng(seed)

    def strokes(d):
        for _ in range(count // 3):
            x, y = rng.uniform(-20, w + 20), rng.uniform(-20, h + 20)
            ln = rng.uniform(8, 18) if short else rng.uniform(34, 80)
            a = rng.uniform(0, math.pi) if short else (rng.uniform(-0.22, 0.22) + (0 if along == "x" else math.pi / 2))
            d.line([(x, y), (x + ln * math.cos(a), y + ln * math.sin(a))], fill=255, width=3 if short else 5)

    img = lay(img, mix(light, WHITE, 0.5), mask((w, h), strokes, 0.4), 0.7)
    img = lay(img, mix(mid, dark, 0.5), mask((w, h), strokes, 0.4), 0.6)
    return lay(img, scale(dark, 0.75), mask((w, h), strokes, 0.4), 0.5)


def pillow(img, dark, a=0.5, edge=60):
    """Soft edges: the bale rounds off away from its middle."""
    return lay(img, dark, ring(img.size, "rectangle", [0, 0, *img.size], edge, blur=edge * 0.6), a)


def twine(img, x, pal, shadow=True):
    light, mid, dark = pal
    w, h = img.size
    tw = 22
    if shadow:
        img = lay(img, (90, 50, 0), shape((w, h), "rectangle", [x - tw / 2 + 5, 0, x + tw / 2 + 5, h], blur=4), 0.35)
    img = lay(img, linear(w, h, [(0, light), (1, mid)], 0), shape((w, h), "rectangle", [x - tw / 2, 0, x + tw / 2, h]))

    def hatch(d):
        for yy in range(-20, h + 20, 12):
            d.line([(x - tw / 2, yy + 8), (x + tw / 2, yy)], fill=255, width=3)
    img = lay(img, dark, mask((w, h), hatch, 0.5), 0.6)
    for xx in (x - tw / 2, x + tw / 2):
        img = lay(img, scale(dark, 0.6), shape((w, h), "line", [(xx, 0), (xx, h)], width=3))
    return img


def grain(img, cx, cy, ang, a, b, pal):
    """One rice grain: a small oval along its stem, lit from the top left."""
    light, mid, _ = pal
    pts = [(cx + a * math.cos(t) * math.cos(ang) - b * math.sin(t) * math.sin(ang),
            cy + a * math.cos(t) * math.sin(ang) + b * math.sin(t) * math.cos(ang)) for t in np.linspace(0, 2 * math.pi, 18, endpoint=False)]
    w, h = img.size
    body = radial(w, h, (cx - a * 0.4) / w, (cy - b * 0.6) / h, a * 1.4 / max(w, h), [(0, mix(light, WHITE, 0.4)), (0.4, light), (1, mid)])
    img = lay(img, body, shape(img.size, "polygon", pts))
    return lay(img, INK, ring(img.size, "polygon", pts, 4, blur=0.4))


def ear(img, base, angle, length, curl, pal, grains=10, size=1.0):
    """A rice ear: a stem bending over under the weight of its grains, which sit in
    turn either side of it along its outer two thirds."""
    pts, a = [base], angle
    x, y = base
    for _ in range(16):
        x += math.cos(a) * length / 16
        y += math.sin(a) * length / 16
        a += curl / 16
        pts.append((x, y))
    img = lay(img, (60, 40, 0), shape(img.size, "line", [(px + 5, py + 7) for px, py in pts], width=12, joint="curve", blur=4), 0.35)
    img = lay(img, INK, shape(img.size, "line", pts, width=int(13 * size), joint="curve"))
    img = lay(img, linear(*img.size, [(0, (236, 200, 90)), (1, (170, 126, 30))]), shape(img.size, "line", pts, width=int(7 * size), joint="curve"))
    for k in range(grains):
        t = 0.35 + 0.65 * k / max(grains - 1, 1)
        i = min(int(t * 16), 15)
        (x0, y0), (x1, y1) = pts[i], pts[i + 1]
        tang = math.atan2(y1 - y0, x1 - x0)
        side = 1 if k % 2 else -1
        nx, ny = -math.sin(tang) * side, math.cos(tang) * side
        gx, gy = x0 + nx * 10 * size, y0 + ny * 10 * size
        img = grain(img, gx, gy, tang + side * 0.5, 17 * size, 9.5 * size, pal)
    # the last grain at the tip
    tang = math.atan2(pts[-1][1] - pts[-2][1], pts[-1][0] - pts[-2][0])
    return grain(img, pts[-1][0] + math.cos(tang) * 10, pts[-1][1] + math.sin(tang) * 10, tang, 17 * size, 9.5 * size, pal)


def rice_bale(hay, rope, grain_pal):
    """A straw bale bound with two ropes, a bunch of rice ears tucked under the
    ropes on top, and ears hanging over its front edge."""
    fh = front_height(3)
    light, mid, dark = hay
    top = img_of(linear(W, W, [(0, light), (0.5, mid), (1, dark)]))
    top = straw(top, hay, 1, along="y", count=1000)
    top = pillow(top, scale(dark, 0.75))
    top = lay(top, WHITE, shape((W, W), "ellipse", [W * 0.1, W * 0.08, W * 0.55, W * 0.34], blur=34), 0.3)
    for x in (W * 0.3, W * 0.7):
        top = twine(top, x, rope)
    # a bunch of rice lying on top: stalks tied at the lower left, ears bowing over
    for ang, ln, curl in ((-1.3, 300, 0.9), (-0.95, 300, 1.0), (-0.6, 280, 1.1)):
        top = ear(top, (W * 0.2, W * 0.84), ang, ln, curl, grain_pal, grains=11, size=1.2)
    tie = [W * 0.2 - 4, W * 0.72 - 14, W * 0.2 + 40, W * 0.72 + 14]
    top = lay(top, linear(W, W, [(0, rope[0]), (1, rope[2])]), shape((W, W), "rounded_rectangle", tie, radius=10))
    top = lay(top, INK, ring((W, W), "rounded_rectangle", tie, 4))
    front = img_of(linear(W, fh, [(0, mix(light, mid, 0.5)), (1, dark)], 80))
    front = straw(front, hay, 2, short=True, count=1600)
    front = pillow(front, scale(dark, 0.7), 0.4, 34)
    for x in (W * 0.3, W * 0.7):
        front = twine(front, x, rope, shadow=False)
    # ears hanging over the front's top edge
    for x, ang, ln in ((W * 0.14, 1.75, 120), (W * 0.5, 1.45, 130), (W * 0.86, 1.65, 110)):
        front = ear(front, (x, -6), ang, ln, 0.5, grain_pal, grains=7, size=1.0)
    return compose(top, front)


# ---------------------------------------------------------------- fruit basket

def weave(w, h, pal, row, stake=40, angle=60):
    """Wicker: rows of cane woven through upright stakes, each cane swelling out
    where it passes in front of a stake and sinking where it goes behind."""
    light, mid, dark = pal
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    r = np.floor(y / row)
    v = (y % row) / row  # across a cane: 0 at its top
    phase = np.cos(math.pi * x / stake + math.pi * r)
    over = np.clip(phase, 0, 1)
    base = linear(w, h, [(0, light), (0.5, mid), (1, dark)], angle)
    round_ = 1.1 - 0.45 * (v - 0.35) ** 2 * 4  # each cane rounded, lit along its top
    k = (0.76 + 0.34 * over) * np.clip(round_, 0.55, 1.15)
    px = base * k[..., None]
    gap = np.clip(1 - np.minimum(v, 1 - v) * row / 2.5, 0, 1)  # dark seam between canes
    px = px * (1 - 0.6 * gap)[..., None]
    return img_of(px)


def fruit(img, kind, cx, cy, r, seed):
    w, h = img.size
    rng = np.random.default_rng(seed)
    pal = {"apple": ((255, 130, 120), (222, 40, 46), (120, 14, 24)),
           "orange": ((255, 214, 120), (250, 140, 24), (176, 70, 8)),
           "pear": ((236, 246, 140), (168, 208, 60), (84, 130, 24)),
           "plum": ((214, 150, 255), (128, 62, 190), (60, 20, 100))}[kind if kind != "grapes" else "plum"]
    if kind == "grapes":
        for k in range(7):
            gx = cx + r * 0.42 * math.cos(k * 0.9 + 0.3) * (0.4 + 0.6 * (k % 2))
            gy = cy + r * 0.42 * math.sin(k * 0.9 + 0.3) * (0.4 + 0.6 * (k % 2))
            img = fruit(img, "plum", gx, gy, r * 0.36, seed + k)
        return img
    light, mid, dark = pal
    sq = 1.15 if kind == "pear" else 1.0
    box = [cx - r, cy - r * sq, cx + r, cy + r * sq]
    img = lay(img, (40, 20, 10), shape((w, h), "ellipse", [box[0] + 8, box[1] + 12, box[2] + 8, box[3] + 12], blur=6), 0.4)
    body = radial(w, h, (cx - r * 0.35) / w, (cy - r * 0.4) / h, r * 1.5 / max(w, h), [(0, mix(light, WHITE, 0.3)), (0.35, light), (0.7, mid), (1, dark)])
    img = lay(img, body, shape((w, h), "ellipse", box))
    if kind == "orange":
        def pores(d):
            for _ in range(10):
                a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(0.2, 0.8) * r
                d.ellipse([cx + rr * math.cos(a) - 2.5, cy + rr * math.sin(a) - 2.5, cx + rr * math.cos(a) + 2.5, cy + rr * math.sin(a) + 2.5], fill=255)
        img = lay(img, scale(dark, 0.8), mask((w, h), pores, 0.5), 0.5)
    img = lay(img, INK, ring((w, h), "ellipse", box, 5, blur=0.5))
    img = lay(img, WHITE, shape((w, h), "ellipse", [cx - r * 0.6, cy - r * 0.62 * sq, cx - r * 0.2, cy - r * 0.32 * sq], blur=2), 0.75)
    if kind in ("apple", "pear"):
        img = lay(img, (96, 60, 30), shape((w, h), "line", [(cx, cy - r * sq * 0.75), (cx + 6, cy - r * sq * 1.15)], width=6))
        leaf = blob(cx + r * 0.32, cy - r * sq * 0.98, r * 0.26, seed, n=16, wobble=0.05, squash=0.5)
        img = lay(img, linear(w, h, [(0, (150, 220, 90)), (1, (40, 120, 40))]), shape((w, h), "polygon", leaf))
        img = lay(img, INK, ring((w, h), "polygon", leaf, 4))
    return img


def basket(wicker, cloth, fruits):
    fh = front_height(4)
    e = 54
    top = weave(W, W, wicker, 26, stake=28)
    # inside: shade, then the fruit heaped from the back to the front
    top = lay(top, linear(W, W, [(0, (70, 44, 24)), (1, (40, 24, 14))]), shape((W, W), "rectangle", [e, e, W - e, W - e]))
    top = lay(top, (0, 0, 0), ring((W, W), "rectangle", [e, e, W - e, W - e], 30, blur=14), 0.35)
    if cloth:
        cl = [(e, e), (W * 0.5, e), (e + 30, W * 0.42)]
        top = lay(top, cloth, shape((W, W), "polygon", cl))
    for n, (kind, fx, fy, fr) in enumerate(sorted(fruits, key=lambda f: f[2])):
        top = fruit(top, kind, fx * W, fy * W, fr * W, n)
    top = lay(top, scale(wicker[2], 0.5), ring((W, W), "rectangle", [e, e, W - e, W - e], 6))
    top = lay(top, WHITE, shape((W, W), "line", [(14, 12), (W - 14, 12)], width=5, blur=2), 0.35)
    front = weave(W, fh, wicker, 30, stake=36, angle=80)
    rim = 34
    front = lay(front, linear(W, fh, [(0, wicker[0]), (1, wicker[1])], 90), shape((W, fh), "rectangle", [0, 0, W, rim]))
    front = lay(front, scale(wicker[2], 0.5), shape((W, fh), "line", [(0, rim), (W, rim)], width=6))
    def braid(d):
        for xx in range(-20, W + 20, 26):
            d.line([(xx, rim - 4), (xx + 18, 6)], fill=255, width=5)
    front = lay(front, scale(wicker[2], 0.7), mask((W, fh), braid, 0.6), 0.6)
    return compose(top, front)


# ---------------------------------------------------------------- the sheet

# (lightest, middle, darkest) of each colour
STONE = ((226, 220, 206), (170, 162, 150), (100, 94, 92))
MOSS = ((184, 226, 100), (100, 172, 58), (44, 104, 40))
RED = ((255, 130, 120), (228, 56, 56), (140, 24, 30))
GREEN = ((150, 226, 140), (54, 160, 76), (20, 90, 44))
CREAM = ((255, 253, 244), (246, 238, 216), (196, 182, 156))
YELLOW = ((255, 238, 140), (246, 198, 44), (176, 122, 12))
HAY = ((255, 234, 150), (232, 188, 76), (164, 116, 34))
ROPE = ((176, 112, 62), (128, 72, 34), (72, 38, 16))
GRAIN = ((255, 232, 96), (246, 186, 26), (172, 108, 6))
WICKER = ((244, 206, 140), (206, 152, 86), (128, 84, 40))
# (fruit, x, y, radius) in the basket, as parts of the top
FRUITS = [("apple", 0.3, 0.28, 0.13), ("orange", 0.56, 0.25, 0.13), ("grapes", 0.77, 0.34, 0.15), ("pear", 0.25, 0.55, 0.12),
          ("apple", 0.5, 0.5, 0.14), ("orange", 0.76, 0.6, 0.13), ("orange", 0.32, 0.77, 0.13), ("apple", 0.6, 0.78, 0.13)]


def main() -> None:
    walls = [pillar(STONE, MOSS, 3), tent(RED, CREAM, YELLOW), tent(GREEN, CREAM, RED)]
    crates = [rice_bale(HAY, ROPE, GRAIN), basket(WICKER, None, FRUITS)]
    things = [fit(cut(ART / "meadow" / "klein-meadow.webp", n, 3, 3, 0.1), 640) for n in range(5, 9)]
    things[3] = fit(stones(GREY), 640)
    sheet = Image.new("RGBA", (3 * SIDE, 3 * SIDE))
    for n, c in enumerate(walls + crates + things):
        sheet.paste(c, (n % 3 * SIDE + (SIDE - c.width) // 2, n // 3 * SIDE + (SIDE - c.height) // 2))
    dest = ART / "meadow" / "faces-meadow.webp"
    sheet.save(dest, quality=92, method=6)
    print(f"{dest.relative_to(ART.parent)}: {sheet.width}x{sheet.height}, {dest.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
