"""The meadow maps' blocks (Đồng Cỏ Nắng, Đồi Chuột Chũi, the ground of Tháp Bốn Tầng),
painted in code with gradients like frost_paint.py's: square boxes with an ink
outline, light from the top left. Walls: a round steel silo with a blue dome, the
rice in it behind a pane, and a tent striped red, cream, green and cream, as common,
seen from above as a square marquee roof with a pennant on its pole, and from the
front with a scalloped valance and the door's flaps tied back.
Crates: a square sheaf of ripe rice, bright gold, tied with a red ribbon, and a
slatted wooden crate heaped with fruit of every colour. No stone anywhere: on the
floor blue flowers took the place of the pebbles; the daisies, grass and mushroom are
the klein sheet's.

The game no longer shows these blocks: since 2027-01-02 the meadow's sheet is that of
klein_meadow.py. The farm still takes its flowers and grass from this one, and its
planks and colours from this file (farm_paint.py).

    cvpy art-direction/cutout/meadow_paint.py         # art-direction/meadow/faces-meadow.webp
"""
import math

import numpy as np
from faces import SIDE, W, compose, front_height
from frost_paint import (
    INK,
    WHITE,
    img_of,
    lay,
    linear,
    mask,
    mix,
    radial,
    ramp,
    scale,
    shape,
)
from gemini_atlas import cut, fit
from lava_paint import ring
from PIL import Image, ImageChops
from restyle_klein import ART


def blob(cx, cy, r, seed, n=28, wobble=0.18, squash=1.0):
    rng = np.random.default_rng(seed)
    k = rng.uniform(0, 2 * math.pi, 3)
    return [(cx + r * (1 + wobble * (math.sin(3 * t + k[0]) * 0.6 + math.sin(5 * t + k[1]) * 0.4)) * math.cos(t),
             cy + r * squash * (1 + wobble * (math.sin(3 * t + k[0]) * 0.6 + math.sin(5 * t + k[1]) * 0.4)) * math.sin(t))
            for t in np.linspace(0, 2 * math.pi, n, endpoint=False)]


# ---------------------------------------------------------------- silo

# a silo is no square box: it is painted in the game's whole cell, its body (the
# middle 3/4 each way, as gemini_atlas `block` frames the others) in true proportion
CW, CH = W * 4 // 3, (W + front_height(0)) * 4 // 3
LINE = 20  # the outline, as thick as compose's


def arc_band(size, cx, rx, ry, y0, y1):
    """The side of an upright cylinder, between its ellipses at y0 and y1."""
    xs = np.linspace(-1, 1, 60)
    low = [(cx + rx * t, y1 + ry * math.sqrt(1 - t * t)) for t in xs]
    return [(cx - rx, y0), *low, (cx + rx, y0)]


def silo(steel, roof, trim, grain_pal):
    """A round steel silo on a wooden footing: ringed corrugated sheet, a domed roof with
    ribs and a cap, the ripe rice in it behind a tall pane, some of it spilt at its foot."""
    size, cx = (CW, CH), CW / 2
    x0, x1, y0, y1 = CW / 8, CW * 7 / 8, CH / 8, CH * 7 / 8  # the block's box
    rx, ry = (x1 - x0) / 2 - 24, 84
    foot, eaves = y1 - 60 - ry, y0 + 186
    img = Image.new("RGB", size, INK)
    alpha = Image.new("L", size, 0)

    def part(colour, pts, what="polygon", **kw):
        """A part with its ink outline; what it covers becomes solid."""
        nonlocal img, alpha
        m = shape(size, what, pts, **kw)
        alpha.paste(255, mask=m)
        img = lay(img, colour, m)
        img = lay(img, INK, ring(size, what, pts, LINE // 2, **kw))

    # the footing: planks, its front in shade
    wood = ((250, 196, 120), (214, 142, 72), (140, 84, 38))
    part(linear(CW, CH, [(0, wood[0]), (1, wood[1])]), [x0, y1 - 230, x1, y1], "rounded_rectangle", radius=12)
    img = lay(img, scale(wood[2], 0.95), shape(size, "rectangle", [x0 + 9, y1 - 50, x1 - 9, y1 - 9]))
    img = lay(img, INK, shape(size, "line", [(x0, y1 - 52), (x1, y1 - 52)], width=10))
    for k in (0.25, 0.5, 0.75):
        img = lay(img, INK, shape(size, "line", [(x0 + (x1 - x0) * k, y1 - 50), (x0 + (x1 - x0) * k, y1)], width=6), 0.7)
    img = lay(img, (30, 14, 0), shape(size, "ellipse", [cx - rx + 14, foot - ry + 12, cx + rx + 20, foot + ry + 14], blur=7), 0.45)

    # the body: rolled steel, bright a third of the way round, ringed with corrugations
    yy, xx = np.mgrid[0:CH, 0:CW].astype(np.float32)
    u = np.clip((xx - cx) / rx, -1, 1)
    ring_y = yy - ry * np.sqrt(1 - u * u)
    light, mid, dark = steel
    body = ramp((u + 1) / 2, [(0, mid), (0.1, mix(mid, light, 0.5)), (0.27, WHITE), (0.42, light), (0.7, mid), (0.93, dark), (1, mix(dark, mid, 0.4))])
    body = body * (1 + 0.075 * np.cos(2 * math.pi * ring_y / 34))[..., None]
    side = arc_band(size, cx, rx, ry, eaves, foot)
    part(body, side)
    for k in (0.36, 0.7):  # hoops
        at = eaves + (foot - eaves) * k
        for dy, c, a in ((0, scale(dark, 0.62), 0.9), (-9, WHITE, 0.6)):
            hoop = [(cx + rx * t, at + dy + ry * math.sqrt(1 - t * t)) for t in np.linspace(-0.97, 0.97, 60)]
            img = lay(img, c, shape(size, "line", hoop, width=8, joint="curve", blur=0.8), a)
    # the shade of the eaves on it
    shade = [(cx + rx * t, eaves + 22 + ry * math.sqrt(1 - t * t)) for t in np.linspace(-1, 1, 60)]
    img = lay(img, scale(dark, 0.4), ImageChops.multiply(shape(size, "line", shade, width=44, joint="curve", blur=9), shape(size, "polygon", side)), 0.55)

    # the pane, the rice behind it nearly up to the top
    gl, gm, gd = grain_pal
    w0, w1, t0, t1 = cx - 88, cx + 88, eaves + ry + 50, foot + ry - 42
    pane = [w0, t0, w1, t1]
    img = lay(img, linear(CW, CH, [(0, (206, 240, 255)), (1, (120, 190, 232))], 90), shape(size, "rounded_rectangle", pane, radius=34))
    heap = [(w0, t1), (w0, t0 + 78)] + [(w0 + (w1 - w0) * t, t0 + 78 - 40 * math.sin(math.pi * t) ** 1.4) for t in np.linspace(0, 1, 24)] + [(w1, t1)]
    inside = ImageChops.multiply(shape(size, "polygon", heap), shape(size, "rounded_rectangle", pane, radius=34))
    img = lay(img, np.broadcast_to(ramp(np.clip((yy - t0) / (t1 - t0), 0, 1), [(0, gl), (0.45, gm), (1, gd)]), (CH, CW, 3)), inside)
    rng = np.random.default_rng(4)
    for tone, a in ((mix(gl, WHITE, 0.55), 0.9), (scale(gd, 0.8), 0.6)):
        def kernels(d):
            for _ in range(60):
                x, y, r = rng.uniform(w0, w1), rng.uniform(t0 + 40, t1), rng.uniform(-0.6, 0.6)
                d.line([(x, y), (x + 13 * math.cos(r), y + 13 * math.sin(r))], fill=255, width=9)
        img = lay(img, tone, ImageChops.multiply(mask(size, kernels, 0.6), inside), a)
    img = lay(img, WHITE, shape(size, "polygon", [(w0 + 30, t0 + 14), (w0 + 62, t0 + 14), (w0 + 40, t1 - 16), (w0 + 8, t1 - 16)], blur=2.5), 0.38)
    img = lay(img, linear(CW, CH, [(0, trim[0]), (1, trim[2])]), ring(size, "rounded_rectangle", [w0 - 14, t0 - 14, w1 + 14, t1 + 14], 18, radius=44))
    img = lay(img, INK, ring(size, "rounded_rectangle", [w0 - 20, t0 - 20, w1 + 20, t1 + 20], 7, radius=48))
    img = lay(img, INK, ring(size, "rounded_rectangle", [w0, t0, w1, t1], 7, radius=34))

    # the dome, lit from the top left, its ribs running up to the cap
    rl, rm, rd = roof
    top, rr = y0 + 30, rx + 14
    dome = [(cx + rr * math.cos(t), eaves - (eaves - top) * math.sin(t)) for t in np.linspace(math.pi, 0, 60)]
    dome += [(cx + rr * math.cos(t), eaves + (ry + 4) * math.sin(t)) for t in np.linspace(0, math.pi, 60)]
    part(radial(CW, CH, (cx - rr * 0.42) / CW, (top + 74) / CH, 0.5, [(0, mix(rl, WHITE, 0.65)), (0.28, rl), (0.62, rm), (1, rd)]), dome)
    inner = shape(size, "polygon", dome)
    for a in (-0.92, -0.6, -0.2, 0.2, 0.6, 0.92):
        rib = [(cx + rr * a * math.sin(t), (eaves + (ry + 4) * math.sqrt(max(1 - a * a, 0))) * (1 - math.cos(t)) + top * math.cos(t)) for t in np.linspace(0, math.pi / 2, 30)]
        img = lay(img, scale(rd, 0.62), ImageChops.multiply(shape(size, "line", rib, width=8, joint="curve", blur=0.8), inner), 0.8)
        img = lay(img, WHITE, ImageChops.multiply(shape(size, "line", [(x - 8, y + 2) for x, y in rib], width=5, joint="curve", blur=1.2), inner), 0.35)
    rim = [(cx + rr * math.cos(t), eaves + (ry + 4) * math.sin(t) - 12) for t in np.linspace(0.06, math.pi - 0.06, 60)]
    img = lay(img, mix(rl, WHITE, 0.4), shape(size, "line", rim, width=7, joint="curve", blur=1), 0.7)
    img = lay(img, INK, ring(size, "polygon", dome, LINE // 2))
    img = lay(img, WHITE, shape(size, "ellipse", [cx - rr * 0.62, top + 46, cx - rr * 0.2, top + 104], blur=12), 0.75)
    # the cap
    part(linear(CW, CH, [(0.3, trim[0]), (0.55, trim[2])], 0), [cx - 50, top - 20, cx + 50, top + 34], "rounded_rectangle", radius=20)
    img = lay(img, WHITE, shape(size, "line", [(cx - 28, top - 4), (cx + 4, top - 4)], width=8, blur=1.5), 0.8)

    # rice spilt at its foot
    hx, hy = cx + rx * 0.66, y1 - 44
    pile = [(hx - 104, hy), (hx - 62, hy - 42), (hx - 16, hy - 72), (hx + 16, hy - 70), (hx + 52, hy - 36), (hx + 82, hy)]
    part(linear(CW, CH, [(0.62, gl), (0.8, gm), (0.95, gd)]), pile)
    for k, (dx, dy) in enumerate(((-52, -18), (-20, -44), (6, -22), (34, -30), (50, -12), (-78, -8))):
        img = grain(img, hx + dx, hy + dy, 0.5 * (k % 3 - 1), 15, 9, grain_pal)
    img.putalpha(alpha)
    return img.resize((SIDE, SIDE), Image.Resampling.LANCZOS)


# ---------------------------------------------------------------- tent

def tent_top(cloth, flag):
    """A square marquee roof seen from above: four sloping facets meeting at the
    pole, striped from the pole to the eaves; the top and left facets in the light."""
    y, x = np.mgrid[0:W, 0:W].astype(np.float32)
    dx, dy = x - W / 2, y - W / 2
    theta = np.arctan2(dy, dx)
    stripe = np.floor((theta + math.pi) / (2 * math.pi) * 16).astype(int) % len(cloth)
    reach = np.maximum(np.abs(dx), np.abs(dy)) / (W / 2)  # 0 at the pole, 1 at the eaves
    col = np.array([c[1] for c in cloth], np.float32)[stripe]
    top, left = (np.abs(dy) >= np.abs(dx)) & (dy < 0), (np.abs(dx) > np.abs(dy)) & (dx < 0)
    right, bottom = (np.abs(dx) > np.abs(dy)) & (dx >= 0), (np.abs(dy) >= np.abs(dx)) & (dy >= 0)
    light = np.select([top, left, right, bottom], [1.12, 1.0, 0.8, 0.68], 1.0)
    # each facet a little lighter up by the pole, and its cloth sagging between the stripes
    sag = 1 - 0.08 * np.abs(np.sin((theta + math.pi) / (2 * math.pi) * 16 * math.pi))
    px = col * (light * (1.08 - 0.16 * reach) * sag)[..., None]
    img = img_of(px)
    for cx, cy in ((0, 0), (W, 0), (0, W), (W, W)):
        img = lay(img, INK, shape((W, W), "line", [(W / 2, W / 2), (cx, cy)], width=7, blur=0.8), 0.85)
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


def tent_front(cloth, fh):
    """The tent's wall: upright stripes, a scalloped valance along the top, and the
    door in the middle with its flaps tied back."""
    y, x = np.mgrid[0:fh, 0:W].astype(np.float32)
    n = 8
    k = (x / (W / n)).astype(int) % len(cloth)
    across = (x % (W / n)) / (W / n)
    col = np.array([c[1] for c in cloth], np.float32)[k]
    px = col * ((1.08 - 0.16 * across) * (1.02 - 0.22 * y / fh))[..., None]
    img = img_of(px)
    # the door: dark inside, the flaps tied back either side
    dw, top = 92, fh * 0.3
    door = [(W / 2, top), (W / 2 + dw, fh + 4), (W / 2 - dw, fh + 4)]
    img = lay(img, linear(W, fh, [(0, (70, 46, 40)), (1, (30, 20, 20))], 90), shape((W, fh), "polygon", door))
    for s in (-1, 1):
        flap = [(W / 2, top), (W / 2 + s * dw * 0.55, fh * 0.62), (W / 2 + s * dw * 1.1, fh + 4), (W / 2 + s * dw * 0.4, fh + 4)]
        img = lay(img, linear(W, fh, [(0, CREAM[0]), (1, CREAM[2])], 90), shape((W, fh), "polygon", flap))
        img = lay(img, INK, ring((W, fh), "polygon", flap, 5))
        img = lay(img, linear(W, fh, [(0, (210, 170, 110)), (1, (150, 100, 50))], 90),
                  shape((W, fh), "ellipse", [W / 2 + s * dw * 0.55 - 10, fh * 0.62 - 8, W / 2 + s * dw * 0.55 + 10, fh * 0.62 + 8]))
    # the valance: scallops in turn of all its colours
    vh = fh * 0.3
    sc = W / 8
    for i in range(8):
        c = cloth[i % len(cloth)]
        box = [i * sc, -vh, (i + 1) * sc, vh]
        img = lay(img, (0, 0, 0), shape((W, fh), "chord", [box[0] + 4, box[1] + 10, box[2] + 4, box[3] + 10], 0, 180, blur=4), 0.3)
        img = lay(img, linear(W, fh, [(0, c[0]), (1, c[1])], 90), shape((W, fh), "chord", box, 0, 180))
        img = lay(img, INK, shape((W, fh), "arc", box, 0, 180, width=5))
    img = lay(img, linear(W, fh, [(0, cloth[0][0]), (1, cloth[0][1])], 90), shape((W, fh), "rectangle", [0, 0, W, 16]))
    return img


def tent(cloth, flag):
    return compose(tent_top(cloth, flag), tent_front(cloth, front_height(1)))


# ---------------------------------------------------------------- rice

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


def grain(img, cx, cy, ang, a, b, pal):
    """One rice grain: a small oval along its stem, lit from the top left. Its line is
    brown, not ink: so many black lines made the gold dull."""
    light, mid, _ = pal
    pts = [(cx + a * math.cos(t) * math.cos(ang) - b * math.sin(t) * math.sin(ang),
            cy + a * math.cos(t) * math.sin(ang) + b * math.sin(t) * math.cos(ang)) for t in np.linspace(0, 2 * math.pi, 18, endpoint=False)]
    w, h = img.size
    body = radial(w, h, (cx - a * 0.4) / w, (cy - b * 0.6) / h, a * 1.4 / max(w, h), [(0, mix(light, WHITE, 0.4)), (0.4, light), (1, mid)])
    img = lay(img, body, shape(img.size, "polygon", pts))
    return lay(img, HUSK, ring(img.size, "polygon", pts, 4, blur=0.4))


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
    img = lay(img, (150, 70, 0), shape(img.size, "line", [(px + 9, py + 12) for px, py in pts], width=int(34 * size), joint="curve", blur=7), 0.5)
    img = lay(img, HUSK, shape(img.size, "line", pts, width=int(13 * size), joint="curve"))
    img = lay(img, linear(*img.size, [(0, (255, 232, 110)), (1, (226, 160, 20))]), shape(img.size, "line", pts, width=int(7 * size), joint="curve"))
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


def stalks(w, h, pal, seed, n):
    """Upright stalks side by side, each round: lit on its left, dark on its right."""
    light, mid, dark = pal
    rng = np.random.default_rng(seed)
    img = img_of(np.broadcast_to(np.array(dark, np.float32), (h, w, 3)))
    sw = w / n
    for k in range(n):
        x, t, lean = k * sw, rng.uniform(0.94, 1.06), rng.uniform(-5, 5)
        pts = [(x + 1, 0), (x + sw - 1, 0), (x + sw - 1 + lean, h), (x + 1 + lean, h)]
        across = ramp(np.clip((np.arange(w) - x) / sw, 0, 1), [(0, scale(mid, t)), (0.3, scale(light, t)), (0.65, scale(mid, t)), (1, scale(dark, t))])
        img = lay(img, np.broadcast_to(across, (h, w, 3)), shape((w, h), "polygon", pts, blur=0.6))
    return img


def rice_block(gold, grain_pal, ribbon):
    """A square sheaf of ripe rice: a fan of heavy ears over its top, its stalks
    upright down the front, tied round with a ribbon, a few ears bowing over the edge."""
    fh = front_height(3)
    light, mid, dark = gold
    top = img_of(linear(W, W, [(0, mix(light, mid, 0.7)), (0.5, mix(mid, dark, 0.3)), (1, dark)]))
    top = straw(top, (light, mix(mid, dark, 0.6), dark), 1, along="y", count=260)
    top = lay(top, WHITE, shape((W, W), "ellipse", [W * 0.04, W * 0.02, W * 0.5, W * 0.3], blur=40), 0.3)
    # the outer ears first, the middle one over them
    for dx, ang, curl in ((-0.3, -2.3, -0.5), (0.3, -0.84, 0.5), (-0.15, -1.92, -0.3), (0.15, -1.22, 0.3), (0, -1.57, 0.06)):
        long = 400 if dx == 0 else 420 if abs(dx) < 0.2 else 360
        top = ear(top, (W * (0.5 + dx * 0.5), W * 1.02), ang, long, curl, grain_pal, grains=12, size=2.0)
    front = stalks(W, fh, gold, 2, 15)
    front = lay(front, scale(dark, 0.6), shape((W, fh), "rectangle", [0, fh - 26, W, fh], blur=12), 0.5)
    # the ribbon round it
    y0, y1 = fh * 0.5, fh * 0.76
    front = lay(front, (120, 50, 0), shape((W, fh), "rectangle", [0, y1, W, y1 + 12], blur=4), 0.5)
    front = lay(front, np.broadcast_to(ramp(np.clip((np.arange(fh) - y0) / (y1 - y0), 0, 1), [(0, ribbon[0]), (0.45, ribbon[1]), (1, ribbon[2])])[:, None], (fh, W, 3)),
                shape((W, fh), "rectangle", [0, y0, W, y1]))
    for y in (y0, y1):
        front = lay(front, INK, shape((W, fh), "line", [(0, y), (W, y)], width=7))
    for x, ang, ln in ((W * 0.15, 1.9, 96), (W * 0.39, 1.7, 104), (W * 0.63, 1.44, 104), (W * 0.87, 1.24, 96)):
        front = ear(front, (x, -26), ang, ln, 0.0, grain_pal, grains=7, size=1.5)
    return compose(top, front, 0.95)


# ---------------------------------------------------------------- fruit crate

FRUIT = {"apple": ((255, 120, 104), (238, 26, 38), (136, 6, 22)),
         "orange": ((255, 216, 96), (255, 140, 0), (196, 74, 0)),
         "lemon": ((255, 255, 150), (255, 226, 20), (214, 150, 0)),
         "pear": ((226, 255, 120), (132, 214, 30), (50, 134, 16)),
         "peach": ((255, 214, 200), (255, 116, 150), (196, 30, 92)),
         "plum": ((226, 150, 255), (150, 52, 224), (74, 14, 130))}


def fruit(img, kind, cx, cy, r, seed):
    """One fruit, lit from the top left, with its stalk and leaf; grapes are a bunch."""
    size = w, h = img.size
    if kind == "grapes":
        for dx, dy in ((-0.52, -0.42), (0.02, -0.5), (0.54, -0.4), (-0.28, 0.04), (0.3, 0.06), (0, 0.5)):
            img = fruit(img, "plum", cx + dx * r, cy + dy * r, r * 0.42, seed)
        return img
    light, mid, dark = FRUIT[kind]
    # a lemon lies on its side, a pear stands
    a, b = {"lemon": (1.16, 0.9), "pear": (0.94, 1.12)}.get(kind, (1, 1))
    box = [cx - r * a, cy - r * b, cx + r * a, cy + r * b]
    img = lay(img, (40, 16, 0), shape(size, "ellipse", [box[0] + 8, box[1] + 12, box[2] + 8, box[3] + 12], blur=6), 0.45)
    body = radial(w, h, (cx - r * 0.35) / w, (cy - r * 0.4) / h, r * 1.6 / max(w, h), [(0, mix(light, WHITE, 0.35)), (0.3, light), (0.66, mid), (1, dark)])
    if kind == "lemon":
        for s in (-1, 1):
            tip = [cx + s * r * 1.14 - r * 0.24, cy - r * 0.24, cx + s * r * 1.14 + r * 0.24, cy + r * 0.24]
            img = lay(img, mid, shape(size, "ellipse", tip))
            img = lay(img, INK, ring(size, "ellipse", tip, 6, blur=0.5))
    img = lay(img, body, shape(size, "ellipse", box))
    img = lay(img, INK, ring(size, "ellipse", box, 6, blur=0.5))
    img = lay(img, WHITE, shape(size, "ellipse", [cx - r * 0.62 * a, cy - r * 0.64 * b, cx - r * 0.14 * a, cy - r * 0.28 * b], blur=2), 0.85)
    if kind in ("apple", "pear", "peach", "orange"):
        img = lay(img, (96, 52, 20), shape(size, "line", [(cx, cy - r * b * 0.8), (cx + 7, cy - r * b * 1.14)], width=9))
        leaf = blob(cx + r * 0.4, cy - r * b * 0.94, r * 0.34, seed, n=16, wobble=0.05, squash=0.52)
        img = lay(img, linear(w, h, [(0, (150, 240, 70)), (1, (30, 150, 40))]), shape(size, "polygon", leaf))
        img = lay(img, INK, ring(size, "polygon", leaf, 5))
    return img


def plank(img, box, wood, seed, along="x"):
    """A board: lit along its top, a few lines of grain, inked round."""
    light, mid, dark = wood
    w, h = img.size
    x0, y0, x1, y1 = box
    rng = np.random.default_rng(seed)
    m = shape((w, h), "rounded_rectangle", box, radius=8)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    t = (yy - y0) / (y1 - y0) if along == "x" else (xx - x0) / (x1 - x0)
    img = lay(img, ramp(np.clip(t, 0, 1), [(0, mix(light, WHITE, 0.35)), (0.22, light), (0.7, mid), (1, dark)]), m)

    def lines(d):
        for k in (0.36, 0.68):
            if along == "x":
                a, b = sorted(rng.uniform(x0, x1, 2))
                d.line([(a, y0 + (y1 - y0) * k), (max(b, a + 70), y0 + (y1 - y0) * k + rng.uniform(-3, 3))], fill=255, width=5)
            else:
                a, b = sorted(rng.uniform(y0, y1, 2))
                d.line([(x0 + (x1 - x0) * k, a), (x0 + (x1 - x0) * k + rng.uniform(-3, 3), max(b, a + 70))], fill=255, width=5)
    img = lay(img, dark, ImageChops.multiply(mask((w, h), lines, 0.8), m), 0.6)
    return lay(img, INK, ring((w, h), "rounded_rectangle", box, 8, radius=8))


def fruit_crate(wood, fruits):
    """A slatted wooden crate heaped with fruit of every colour, the fruit at the bottom
    of it showing between the slats in front."""
    fh, e = front_height(4), 46
    top = img_of(linear(W, W, [(0, (96, 52, 22)), (1, (56, 28, 12))]))
    for n, box in enumerate(([e - 8, 0, W - e + 8, e], [e - 8, W - e, W - e + 8, W])):
        top = plank(top, box, wood, n)
    for n, box in enumerate(([0, 0, e, W], [W - e, 0, W, W])):
        top = plank(top, box, wood, 5 + n, "y")
    for n, (kind, fx, fy, fr) in enumerate(sorted(fruits, key=lambda f: f[2])):
        top = fruit(top, kind, fx * W, fy * W, fr * W, n)
    front = img_of(linear(W, fh, [(0, (80, 42, 18)), (1, (46, 22, 10))], 90))
    for n, kind in enumerate(("orange", "pear", "apple", "lemon", "peach", "plum")):
        front = fruit(front, kind, W * (0.1 + 0.16 * n), fh * 0.5, 42, n)
    front = plank(front, [0, 4, W, fh * 0.4], wood, 11)
    front = plank(front, [0, fh * 0.62, W, fh], wood, 12)
    for n, x in enumerate((0, W - 54)):
        front = plank(front, [x, 0, x + 54, fh], wood, 14 + n, "y")
        for y in (fh * 0.2, fh * 0.8):
            front = lay(front, INK, shape((W, fh), "ellipse", [x + 18, y - 9, x + 36, y + 9]))
            front = lay(front, (255, 236, 190), shape((W, fh), "ellipse", [x + 21, y - 7, x + 28, y], blur=0.6), 0.8)
    return compose(top, front, 0.95)


# ---------------------------------------------------------------- cornflowers

def flowers(petal, heart, leaf):
    """Three small flowers and two leaves, with the white rim round them that the klein
    sheet's floor things have."""
    n = 640
    size = (n, n)
    blooms = [(190, 250, 112, 0.2), (410, 190, 122, 0.7), (340, 440, 132, 0.0)]
    leaves = []
    for x, y, a, long in ((260, 430, 2.75, 200), (430, 370, 0.45, 165)):
        edge = [(t, side * 0.27 * math.sin(math.pi * t ** 0.8)) for side, ts in ((1, np.linspace(0, 1, 16)), (-1, np.linspace(1, 0, 16))) for t in ts]
        leaves.append([(x + long * (t * math.cos(a) - q * math.sin(a)), y + long * (t * math.sin(a) + q * math.cos(a))) for t, q in edge])

    def petals(cx, cy, r, turn):
        for k in range(5):
            a = turn + k * 2 * math.pi / 5
            px, py = cx + math.cos(a) * r * 0.56, cy + math.sin(a) * r * 0.56
            yield [px - r * 0.45, py - r * 0.45, px + r * 0.45, py + r * 0.45]

    def solid(grow):
        def draw(d):
            for b in blooms:
                for box in petals(*b):
                    d.ellipse([box[0] - grow, box[1] - grow, box[2] + grow, box[3] + grow], fill=255)
            for pts in leaves:
                d.polygon(pts, fill=255)
                d.line([*pts, pts[0]], fill=255, width=2 * grow + 1, joint="curve")
        return mask(size, draw)

    img = lay(Image.new("RGB", size, WHITE), INK, solid(12))
    for pts in leaves:
        img = lay(img, linear(n, n, [(0, leaf[0]), (1, leaf[2])]), shape(size, "polygon", pts))
    for cx, cy, r, turn in blooms:
        for box in petals(cx, cy, r, turn):
            img = lay(img, INK, shape(size, "ellipse", [box[0] - 12, box[1] - 12, box[2] + 12, box[3] + 12]))
        for box in petals(cx, cy, r, turn):
            img = lay(img, radial(n, n, cx / n, cy / n, r * 1.05 / n, [(0, petal[2]), (0.45, petal[1]), (1, petal[0])]), shape(size, "ellipse", box))
        c = [cx - r * 0.3, cy - r * 0.3, cx + r * 0.3, cy + r * 0.3]
        img = lay(img, INK, shape(size, "ellipse", [c[0] - 9, c[1] - 9, c[2] + 9, c[3] + 9]))
        img = lay(img, radial(n, n, (cx - 10) / n, (cy - 10) / n, r * 0.45 / n, [(0, heart[0]), (1, heart[1])]), shape(size, "ellipse", c))
    img.putalpha(solid(26))
    return img


# ---------------------------------------------------------------- the sheet

# (lightest, middle, darkest) of each colour
RED = ((255, 130, 120), (228, 56, 56), (140, 24, 30))
GREEN = ((150, 226, 140), (54, 160, 76), (20, 90, 44))
CREAM = ((255, 253, 244), (246, 238, 216), (196, 182, 156))
YELLOW = ((255, 238, 140), (246, 198, 44), (176, 122, 12))
STEEL = ((232, 242, 250), (168, 190, 212), (92, 116, 148))
SKY = ((120, 206, 255), (30, 136, 236), (10, 66, 160))
GOLD = ((255, 246, 120), (255, 210, 0), (248, 168, 0))
GRAIN = ((255, 255, 160), (255, 234, 40), (240, 150, 0))
HUSK = (140, 66, 0)
WOOD = ((255, 204, 118), (236, 156, 66), (168, 92, 28))
BLUE = ((150, 200, 255), (72, 120, 240), (40, 60, 180))
# (fruit, x, y, radius) in the crate, as parts of the top
FRUITS = [("lemon", 0.27, 0.24, 0.135), ("apple", 0.54, 0.24, 0.15), ("pear", 0.79, 0.27, 0.14), ("grapes", 0.24, 0.53, 0.185),
          ("orange", 0.52, 0.52, 0.16), ("peach", 0.8, 0.56, 0.145), ("apple", 0.27, 0.8, 0.145), ("pear", 0.54, 0.8, 0.135), ("lemon", 0.79, 0.82, 0.12)]


def main() -> None:
    # one tent, red and green: it has the cells of both the tents there were
    marquee = tent((RED, CREAM, GREEN, CREAM), YELLOW)
    blocks = [silo(STEEL, SKY, YELLOW, GRAIN), marquee, marquee,
              rice_block(GOLD, GRAIN, RED), fruit_crate(WOOD, FRUITS)]
    things = [fit(cut(ART / "meadow" / "klein-meadow.webp", n, 3, 3, 0.1), 640) for n in range(5, 8)]
    things.append(flowers(BLUE, YELLOW, GREEN))
    sheet = Image.new("RGBA", (3 * SIDE, 3 * SIDE))
    for n, c in enumerate(blocks + things):
        sheet.paste(c, (n % 3 * SIDE + (SIDE - c.width) // 2, n // 3 * SIDE + (SIDE - c.height) // 2))
    dest = ART / "meadow" / "faces-meadow.webp"
    sheet.save(dest, quality=92, method=6)
    print(f"{dest.relative_to(ART.parent)}: {sheet.width}x{sheet.height}, {dest.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
