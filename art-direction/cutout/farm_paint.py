"""The farm's blocks (Nông Trại) and the landmarks, put together in code from klein's
pictures (klein_farm.py, art-direction/farm/) and painted wood, soil and sails.

Blocks: three walls, a round apple tree, a trimmed hedge behind a white picket fence and
a haystack; four crates, planters of brown boards with carrots, cabbages, sunflowers or
tulips in them. Walls are green, white or hay and crates are brown boxes of soil, so the
two never pass for each other.
Landmarks: one picture for walls that fill 2 x 2 or 3 x 3 cells (`render/landmarks.rs`).
Each stands on the front edge of its cells and is a wall's height taller than they are
deep; what moves on it is a picture of its own (the sails) or drawn by the game.

    cvpy art-direction/cutout/farm_paint.py    # web/assets/farm.webp, landmarks.webp, critters.webp
"""
import math

import numpy as np
from faces import W, compose, front_height
from frost_paint import INK, WHITE, lay, linear, mix, scale, shape
from gemini_atlas import cut, fit, pack, resize
from lava_paint import ring
from meadow_paint import CREAM, RED, WOOD, YELLOW, plank
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from restyle_klein import ART

# as crates/client/src/render has them
T, WALL_H = 48, 19
SOIL = ((134, 84, 50), (102, 58, 32), (64, 34, 18))
LAWN = ((134, 212, 84), (88, 178, 60), (48, 128, 44))
BOARDS = ((222, 158, 92), (176, 108, 54), (112, 62, 28))
BRICK = ((255, 236, 204), (246, 212, 164), (206, 156, 104))
# landmarks are painted three times as big as they are packed
BIG, CELL = 1224, 408


def art(name):
    return Image.open(ART / "farm" / f"{name}.webp").convert("RGBA")


def over(img, top, x, y):
    """`top` laid over `img` with its left upper corner at (x, y)."""
    layer = Image.new("RGBA", img.size)
    layer.paste(top, (round(x), round(y)))
    return Image.alpha_composite(img, layer)


def sized(img, w, h=None):
    """`img` made `w` wide, and `h` tall if that is given."""
    return resize(img, (round(w), round(h or img.height * w / img.width)))


def shaded(img, top, cx, foot, w, h=None, dark=0.35):
    """`top` standing on (cx, foot), `w` wide, with a soft shadow at its foot."""
    top = sized(top, w, h)
    if dark:
        m = shape(img.size, "ellipse", [cx - w * 0.42, foot - w * 0.13, cx + w * 0.56, foot + w * 0.09], blur=w * 0.035)
        black = Image.new("RGBA", img.size, (30, 20, 10, 0))
        black.putalpha(ImageChops.multiply(m, img.getchannel("A")).point(lambda v: round(v * dark)))
        img = Image.alpha_composite(img, black)
    return over(img, top, cx - w / 2, foot - top.height)


# ---------------------------------------------------------------- blocks

def framed(n, paint):
    """A block in the game's whole cell: its body is the middle 3/4 of it each way, and
    `paint` may reach out of that. It gets the picture, the left and top of the body and
    the height of its front; `n` is the block's place in the sheet."""
    fh = front_height(n)
    size = (W * 4 // 3, (W + fh) * 4 // 3)
    return resize(paint(Image.new("RGBA", size), size[0] / 8, size[1] / 8, fh), (160, 160))


def planter(crops):
    """A planter of brown boards full of soil, with `crops`: (picture, x, y of its
    foot, width) as parts of the soil's square, from the back on."""
    def paint(img, x0, y0, fh):
        e = 44
        top = Image.fromarray(linear(W, W, [(0, SOIL[0]), (0.6, SOIL[1]), (1, SOIL[2])]).astype(np.uint8)).convert("RGB")
        for y in range(e + 34, W - e, 62):  # furrows
            top = lay(top, SOIL[2], shape((W, W), "line", [(e, y), (W - e, y)], width=16, blur=5), 0.7)
            top = lay(top, mix(SOIL[0], WHITE, 0.2), shape((W, W), "line", [(e, y - 17), (W - e, y - 17)], width=7, blur=3), 0.5)
        top = lay(top, (20, 8, 0), shape((W, W), "rectangle", [e, e, W - e, e + 20], blur=8), 0.6)
        for k, box in enumerate(([e - 8, 0, W - e + 8, e], [e - 8, W - e, W - e + 8, W])):
            top = plank(top, box, BOARDS, k)
        for k, box in enumerate(([0, 0, e, W], [W - e, 0, W, W])):
            top = plank(top, box, BOARDS, 5 + k, "y")
        front = Image.new("RGB", (W, fh), BOARDS[2])
        front = plank(front, [0, 0, W, fh * 0.5], BOARDS, 11)
        front = plank(front, [0, fh * 0.5, W, fh], BOARDS, 12)
        for k, x in enumerate((0, W - 54)):
            front = plank(front, [x, 0, x + 54, fh], BOARDS, 14 + k, "y")
        img = over(img, compose(top, front, 0.95), x0 - 4, y0 - 4)
        for what, x, y, w in crops:
            img = shaded(img, what, x0 + x * W, y0 + y * W, w * W, dark=0.55)
        return img
    return framed(3, paint)


def buried(img, k):
    """The top `k` of a plant, the rest of it in the soil: round at the cut."""
    w, h = img.width, round(img.height * k)
    m = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(m)
    d.rectangle([0, 0, w, h - h // 8], fill=255)
    d.ellipse([w * 0.16, h - h // 4, w * 0.84, h - 1], fill=255)
    top = img.crop((0, 0, w, h))
    top.putalpha(ImageChops.multiply(top.getchannel("A"), m))
    return top


def in_rows(img, rows, w):
    return [(img, x, y, w) for y, xs in rows for x in xs]


def tree(apples=None):
    """The apple tree, as wide as its cell; with `apples`, a hue for them."""
    img = art("tree")
    if apples is not None:
        h, s, v = (np.asarray(c).astype(int) for c in img.convert("RGB").convert("HSV").split())
        red = ((h < 12) | (h > 244)) & (s > 150) & (v > 120)
        # the trunk is dark brown, and low down
        red[int(img.height * 0.8):] = False
        hsv = [Image.fromarray(np.where(red, k, c).astype(np.uint8)) for k, c in ((apples, h), (s, s), (np.minimum(v + 30, 255), v))]
        img = Image.merge("RGBA", [*Image.merge("HSV", hsv).convert("RGB").split(), img.getchannel("A")])

    def paint(cell, x0, y0, fh):
        return over(cell, sized(img, W * 1.2, (W + fh) * 1.04), x0 - W * 0.1, y0 - (W + fh) * 0.05)
    return framed(0, paint)


def hedge():
    """A box of trimmed leaves, clumps of them lit from the top left, small flowers on
    its top; before it klein's white picket fence."""
    img = art("hedge")
    w, h = img.size
    pickets = img.crop((0, round(h * 0.79), w, h))
    # between the pickets klein drew what was behind them: only the white and its ink stay
    px = np.asarray(pickets).astype(int)
    grey = px[..., :3].max(-1) - px[..., :3].min(-1) < 46
    alpha = np.where(grey, px[..., 3], 0).astype(np.uint8)
    pickets.putalpha(Image.fromarray(alpha).filter(ImageFilter.MedianFilter(5)))

    def leaves(w, h, tones, seed):
        light, mid, dark = tones
        rng = np.random.default_rng(seed)
        face = Image.fromarray(np.broadcast_to(np.array(dark, np.uint8), (h, w, 3)).copy())
        # rows of round clumps, each over the one behind it
        for y in range(0, h + 60, 54):
            for x in range(-30, w + 60, 74):
                cx, cy, r = x + rng.uniform(-12, 12) + (y // 54 % 2) * 37, y + rng.uniform(-9, 9), rng.uniform(43, 54)
                lit = 1 - 0.28 * (cx / w + cy / h) / 2
                face = lay(face, scale(dark, 0.72), shape((w, h), "ellipse", [cx - r, cy - r + 6, cx + r, cy + r + 6]))
                face = lay(face, scale(mid, lit), shape((w, h), "ellipse", [cx - r, cy - r, cx + r, cy + r]))
                face = lay(face, scale(light, lit), shape((w, h), "ellipse", [cx - r * 0.72, cy - r * 0.78, cx + r * 0.3, cy + r * 0.1], blur=4), 0.85)
        return face

    fh = front_height(1)
    top = leaves(W, W, ((126, 214, 74), (62, 164, 54), (26, 104, 44)), 3)
    for x, y, c in ((96, 110, (255, 150, 190)), (330, 84, WHITE), (214, 226, (255, 214, 70)), (392, 262, (255, 150, 190)), (92, 340, WHITE), (292, 384, (255, 150, 190))):
        for k in range(5):
            t = k * 2 * math.pi / 5 - 0.3
            box = [x + 30 * math.cos(t) - 22, y + 30 * math.sin(t) - 22, x + 30 * math.cos(t) + 22, y + 30 * math.sin(t) + 22]
            top = lay(top, INK, shape((W, W), "ellipse", [box[0] - 6, box[1] - 6, box[2] + 6, box[3] + 6]))
        for k in range(5):
            t = k * 2 * math.pi / 5 - 0.3
            top = lay(top, c, shape((W, W), "ellipse", [x + 30 * math.cos(t) - 22, y + 30 * math.sin(t) - 22, x + 30 * math.cos(t) + 22, y + 30 * math.sin(t) + 22]))
        top = lay(top, (255, 196, 40) if c != (255, 214, 70) else (240, 120, 40), shape((W, W), "ellipse", [x - 17, y - 17, x + 17, y + 17]))
    block = compose(top, leaves(W, fh, ((70, 160, 58), (34, 112, 44), (16, 70, 34)), 5), 0.9)

    def paint(cell, x0, y0, fh):
        return over(over(cell, block, x0 - 4, y0 - 4), sized(pickets, W * 1.02, fh * 1.04), x0 - W * 0.01, y0 + W - fh * 0.03)
    return framed(1, paint)


def hay():
    def paint(cell, x0, y0, fh):
        return over(cell, sized(art("hay"), W * 1.14, (W + fh) * 0.9), x0 - W * 0.07, y0 + (W + fh) * 0.11)
    return framed(2, paint)


def farm():
    carrot, cabbage, sunflower, tulip = (art(n) for n in ("carrot", "cabbage", "sunflower", "tulip"))
    beds = [planter(in_rows(buried(carrot, 0.62), [(0.52, (0.3, 0.7)), (0.92, (0.3, 0.7))], 0.4)),
            planter(in_rows(cabbage, [(0.52, (0.28, 0.72)), (0.95, (0.28, 0.72))], 0.45)),
            planter(in_rows(buried(sunflower, 0.8), [(0.5, (0.27, 0.73)), (0.93, (0.27, 0.73))], 0.5)),
            planter(in_rows(buried(tulip, 0.78), [(0.5, (0.22, 0.5, 0.78)), (0.92, (0.22, 0.5, 0.78))], 0.34))]
    faces = ART / "meadow" / "faces-meadow.webp"
    daisies, grass, blue = (fit(cut(faces, n, 3, 3), 160) for n in (5, 6, 8))
    things = [daisies, grass, blue, grass.transpose(Image.Transpose.FLIP_LEFT_RIGHT)]
    flip = [b.transpose(Image.Transpose.FLIP_LEFT_RIGHT) for b in (hedge(), hay())]
    pack("farm", [tree(), hedge(), hay(), *beds[:2], *things, tree(24), *flip, *beds[2:], *things], None, 9)


# ---------------------------------------------------------------- landmarks

def unit(n):
    """Pixels of the big picture to one of the game's, and where the cells begin in it."""
    side = n * T + WALL_H
    return BIG / side, WALL_H / 2


def plot(n, face, front, high=7):
    """The low box a landmark stands on, all over its cells, in ink: `face` and `front`
    are the colours of its top and of its front, `high` px tall."""
    u, m = unit(n)
    img, box = Image.new("RGB", (BIG, BIG), INK), [m * u, (WALL_H - high) * u, (m + n * T) * u, BIG - 2]
    solid = shape(img.size, "rounded_rectangle", box, radius=5 * u)
    img = lay(img, linear(BIG, BIG, [(0, face[0]), (0.55, face[1]), (1, mix(face[1], face[2], 0.55))]), solid)
    edge = BIG - high * u
    img = lay(img, linear(BIG, BIG, [(0, front[1]), (1, front[2])], 90), ImageChops.multiply(shape(img.size, "rectangle", [0, edge, BIG, BIG]), solid))
    img = lay(img, INK, ImageChops.multiply(shape(img.size, "line", [(0, edge), (BIG, edge)], width=round(1.5 * u)), solid))
    for k in range(1, 2 * n):  # boards along the front
        x = (m + k * T / 2) * u
        img = lay(img, INK, shape(img.size, "line", [(x, edge), (x, BIG)], width=round(0.9 * u)), 0.7)
    img = lay(img, INK, ring(img.size, "rounded_rectangle", box, round(2.1 * u), radius=5 * u))
    img.putalpha(solid)
    return img


def stand(img, n, name, cx, foot, w, h=None, dark=0.35):
    """`shaded`, in the game's px from the picture's top left."""
    u, _ = unit(n)
    return shaded(img, art(name) if isinstance(name, str) else name, cx * u, foot * u, w * u, h and h * u, dark)


def mill():
    img = plot(3, LAWN, BOARDS)
    img = stand(img, 3, "sunflower", 24, 78, 24)
    img = stand(img, 3, "sunflower", 139, 78, 24)
    img = stand(img, 3, "mill", 81.5, 155, 88, 141, 0.45)
    img = stand(img, 3, "hay", 28, 153, 36)
    img = stand(img, 3, "cabbage", 128, 150, 17)
    return stand(img, 3, "cabbage", 142, 154, 17)


def barn():
    img = plot(2, LAWN, BOARDS)
    return stand(img, 2, "barn", 57.5, 110, 103, 109, 0.45)


def house():
    img = plot(2, LAWN, BOARDS)
    img = stand(img, 2, "house", 57.5, 108, 99, 105, 0.45)
    return img


def fold():
    """klein's pen made as deep as it is wide: only the grass and the sides are drawn out.
    Returns the pen, and its front fence alone."""
    u, _ = unit(2)
    src = sized(art("fold"), 104 * u)
    h = src.height
    a, b = round(h * 0.3), round(h * 0.6)
    tall = round(111 * u)
    img = Image.new("RGBA", (src.width, tall))
    img.paste(src.crop((0, 0, src.width, a)), (0, 0))
    img.paste(resize(src.crop((0, a, src.width, b)), (src.width, tall - a - (h - b))), (0, a))
    img.paste(src.crop((0, b, src.width, h)), (0, tall - (h - b)))
    whole = over(Image.new("RGBA", (BIG, BIG)), img, (BIG - src.width) / 2, BIG - tall)
    # the grass between the rails is let through
    px = np.asarray(whole).astype(int)
    wood = (px[..., 0] >= px[..., 1] - 6).astype(np.uint8) * 255
    front = whole.copy()
    low = Image.new("L", whole.size, 0)
    ImageDraw.Draw(low).rectangle([0, BIG - 33 * u, BIG, BIG], fill=255)
    keep = ImageChops.multiply(Image.fromarray(wood).filter(ImageFilter.MedianFilter(7)), low)
    front.putalpha(ImageChops.multiply(whole.getchannel("A"), keep))
    return whole, front


def pond():
    u, _ = unit(2)
    return over(Image.new("RGBA", (BIG, BIG)), sized(art("pond"), 108 * u, 114 * u), (57.5 - 54) * u, 1 * u)


def fountain():
    """The fountain full of water, on a low square of bricks, tulips at its corners."""
    img = plot(3, BRICK, BRICK)
    for x, y in ((20, 40), (143, 40)):
        img = stand(img, 3, "tulip", x, y, 17)
    src = art("fountain")
    # its floor, which ends at the ink round the pillar and the rim, turned into water
    rgb = src.convert("RGB")
    light = np.asarray(rgb.convert("L")) > 118
    pool = Image.fromarray(light.astype(np.uint8) * 255).copy()
    for x, y in FLOOR:
        ImageDraw.floodfill(pool, (round(src.width * x), round(src.height * y)), 128)
    m = Image.fromarray((np.asarray(pool) == 128).astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(7))
    h, w = light.shape
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    far = np.clip(np.hypot((xx / w - 0.5) / 0.42, (yy / h - 0.53) / 0.27), 0, 1)[..., None]
    water = np.array((92, 214, 255), np.float32) * (1 - far) + np.array((24, 140, 226), np.float32) * far
    tone = np.clip(np.asarray(rgb.convert("L")).astype(np.float32) / 225, 0.5, 1)[..., None]
    wet = lay(rgb, water * (0.55 + 0.45 * tone), m, 0.94)
    wet.putalpha(src.getchannel("A"))
    img = stand(img, 3, wet, 81.5, 160, 141, 155, 0.35)
    for x in (18, 145):
        img = stand(img, 3, "tulip", x, 158, 20)
    return img


# spots on the floor of the fountain's basin, as parts of its picture
FLOOR = ((0.2, 0.5), (0.8, 0.5), (0.5, 0.72), (0.72, 0.45), (0.3, 0.42))


def sails():
    """Four sails of cream cloth on a red frame, round the middle of the picture."""
    u, _ = unit(3)
    one = Image.new("RGBA", (BIG, BIG))
    c = BIG / 2

    def part(img, colour, xy, width=1.5, **kw):
        xy = [c + v * u for v in xy]
        m, line = shape(img.size, "rounded_rectangle", xy, **kw), ring(img.size, "rounded_rectangle", xy, round(width * u), **kw)
        out = lay(img.convert("RGB"), colour, m)
        out = lay(out, INK, line)
        out.putalpha(ImageChops.lighter(img.getchannel("A"), m))
        return out

    cloth = linear(BIG, BIG, [(0, WHITE), (0.5, CREAM[0]), (1, CREAM[1])])
    one = part(one, cloth, [-2, -58, 18, -14], radius=2 * u)
    for y in (-49.5, -40.5, -31.5, -22.5):  # the lattice
        one = part(one, RED[1], [-2, y - 1.1, 18, y + 1.1], 0.5)
    one = part(one, RED[1], [7, -58, 9.2, -14], 0.5)
    one = part(one, linear(BIG, BIG, [(0, WOOD[1]), (1, WOOD[2])]), [-3, -60, 2, 0], radius=u)
    img = Image.new("RGBA", (BIG, BIG))
    for k in range(4):
        img = Image.alpha_composite(img, one.rotate(90 * k, Image.Resampling.BICUBIC))
    hub = linear(BIG, BIG, [(0, YELLOW[0]), (0.5, YELLOW[1]), (1, YELLOW[2])])
    img = part(img, WOOD[2], [-8, -8, 8, 8], radius=8 * u)
    return part(img, hub, [-5, -5, 5, 5], 1.2, radius=5 * u)


def landmarks():
    """In the order of `What` in landmarks.rs, then the sails and the fold's front."""
    pen, front = fold()
    cells = [fountain(), mill(), barn(), house(), pen, pond(), sails(), front]
    pack("landmarks", [resize(c, (CELL, CELL)) for c in cells], None)


def critters():
    animals = [fit(art(n), 128, True) for n in ("sheep", "duck", "hen")]
    crops = [fit(art(n), 128) for n in ("carrot", "cabbage", "sunflower", "tulip")]
    pack("critters", animals + crops, None)


if __name__ == "__main__":
    farm()
    landmarks()
    critters()
