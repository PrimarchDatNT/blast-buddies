"""The gift plane and the parachute of its gifts, drawn by code in the manner of the
power-ups (item_icons.py).

    python3 art-direction/cutout/airdrop_art.py

Writes web/assets/airdrop.webp: the plane from above with its nose to the right, the
canopy from the front, and below each its silhouette in ink for the shadow. Needs numpy
and Pillow. The propellers turn, so planes.rs draws them, at GIFT_PROPS: move those too
if the engines here move.
"""
import numpy as np
from PIL import Image

from item_icons import CREAM, GREEN, RED, ROOT, S, YELLOW, H, Icon, curve, ring, turn

CELL = 256
GAP = 4
INK = (42, 37, 33)
SKY = (H("#36b8f0"), H("#b4f1ff"), H("#1a7fd0"), H("#12407a"))


def both(pts):
    """The outline and its mirror image on the other side of the plane."""
    return pts, [(x, 640 - y, *r) for x, y, *r in pts]


def plane():
    i = Icon()
    # tail, wings, engines, body, then the present on its back
    for p in both([(66, 320, 1), (64, 218), (92, 190), (132, 200), (176, 320, 1)]):
        i.part(curve(p), YELLOW, 0, edge=16)
    for p in both([(262, 320, 1), (250, 60), (290, 14), (362, 20), (402, 80), (424, 320, 1)]):
        up = p[1][1] < 320
        band = [(200, y if up else 640 - y) for y in (74, 118)]
        i.part(curve(p), YELLOW, 0, edge=16, round_=.14,
               inside=[([band[0], (460, band[0][1]), (460, band[1][1]), band[1]], H("#ffffff"))])
    for y in (166, 474):
        i.part(curve([(270, y - 34), (400, y - 40), (452, y), (400, y + 40), (270, y + 34), (250, y)]), RED, 0, edge=15, glints=[(350, y - 20, 34, 8, 0)])
    i.part(curve([(52, 320), (110, 282), (260, 244), (430, 236), (556, 262), (606, 320), (556, 378), (430, 404), (260, 396), (110, 358)]), SKY, 0, edge=17, round_=.3,
           inside=[(curve([(40, 344), (330, 372), (620, 340), (560, 440), (300, 460), (40, 420)]), H("#e9fbff"))],
           glints=[(424, 262, 52, 10, 3)])
    i.part(curve([(478, 268), (540, 280), (566, 320), (540, 360), (478, 372), (456, 320)]), (H("#2b5fa8"), H("#c9f3ff"), H("#173a78"), H("#102a5c")), 0, edge=12,
           glints=[(500, 296, 18, 8, 10)])
    box = [(226, 246), (386, 246), (386, 394), (226, 394)]
    i.part(box, GREEN, 18, edge=15, round_=.16)
    for p in ([(290, 236), (322, 236), (322, 404), (290, 404)], [(216, 304), (396, 304), (396, 336), (216, 336)]):
        i.part(p, CREAM, 6, edge=0)
    for a in (-38, 38):
        c = (306 + (-34 if a < 0 else 34), 292)
        i.part(turn(ring(*c, 40, 25), a * -1, c), RED, 0, edge=12)
    i.part(ring(306, 318, 20), RED, 0, edge=11)
    return i


def canopy():
    i = Icon()
    x0, x1, y = 40, 600, 392
    n = 5
    rim = []
    for k in range(n):
        a, b = x0 + (x1 - x0) * k / n, x0 + (x1 - x0) * (k + 1) / n
        rim += [(a, y, 1), ((a + b) / 2, y - 46)]
    rim.append((x1, y, 1))
    dome = [(588, 262), (500, 126), (320, 66), (140, 126), (52, 262)]
    out = curve(rim + dome)
    # gores that narrow toward the top
    gores = []
    for k in range(1, n, 2):
        a, b = x0 + (x1 - x0) * k / n, x0 + (x1 - x0) * (k + 1) / n
        lean = lambda x, t: 320 + (x - 320) * t
        side = lambda x: [(lean(x, t), 60 + (y + 20 - 60) * u) for t, u in ((.12, 0), (.5, .16), (.8, .42), (.95, .7), (1, 1))]
        gores.append((side(a) + side(b)[::-1], H("#fff6e4")))
    i.part(out, RED, 0, edge=17, round_=.12, inside=gores, glints=[(168, 176, 20, 52, 48)])
    i.part(ring(320, 62, 26), YELLOW, 0, edge=13)
    return i


def cell(icon):
    """The square the icon was laid out in, its picture and its silhouette."""
    a = np.asarray(icon.mask, np.float32)
    px = Image.fromarray(np.clip(icon.im, 0, 255).astype(np.uint8)).convert("RGBA")
    px.putalpha(icon.mask)
    ink = Image.new("RGBA", (S, S), INK + (0,))
    ink.putalpha(Image.fromarray(a.astype(np.uint8)))
    return [p.convert("RGBa").resize((CELL, CELL), Image.Resampling.LANCZOS).convert("RGBA") for p in (px, ink)]


def main() -> None:
    icons = (plane(), canopy())
    sheet = Image.new("RGBA", (GAP + len(icons) * (CELL + GAP), GAP + 2 * (CELL + GAP)))
    for n, icon in enumerate(icons):
        for row, p in enumerate(cell(icon)):
            sheet.paste(p, (GAP + n * (CELL + GAP), GAP + row * (CELL + GAP)))
    out = ROOT / "web" / "assets" / "airdrop.webp"
    sheet.save(out, quality=92, method=6)
    print(f"{out.relative_to(ROOT)}: {sheet.width}x{sheet.height}, {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
