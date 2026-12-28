"""The page round the board of the Christmas map, painted by code in the style of its
tiles (arcane_paint.py): a clearing in the snow at night, firs hung with lights and
snowed-in cottages round it. The other maps' backdrops are drawn by FLUX.2 klein on the
MSI laptop (PROMPTS-BACKDROPS.md); this one needs only numpy and Pillow.

    python3 art-direction/cutout/christmas_backdrop.py      # art-direction/backdrops/14-dem-giang-sinh.webp
    python3 art-direction/cutout/gemini_atlas.py backdrops  # web/assets/bg/

The board covers the middle, so everything stands along the edges, and the middle is
bare snow. The ground is laid with a broad brush, what stands on it with a finer one, then
what must stay sharp: bulbs, windows and their light. No flakes in the air: the game lets
snow fall over the board (ambient.rs), and still ones beside it would look frozen.
"""
import math

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from arcane_paint import BULBS, INKC, OUT, PINE, SN, SN_D, SN_L, Face, H, mix, star5

BW, BH = 1920, 1080
DEST = OUT.parent / "backdrops" / "14-dem-giang-sinh.webp"
NIGHT = H("#1c1a4a")


def ground():
    """Moonlit snow: palest in the middle, sinking to night at the corners, in drifts."""
    f = Face(BW, BH, NIGHT, 1401)
    y, x = np.mgrid[0:BH, 0:BW].astype(np.float32)
    d = np.hypot((x - BW * .5) / (BW * .62), (y - BH * .47) / (BH * .72))
    k = np.clip(d, 0, 1)[..., None] ** 1.5
    f.put(np.array(H("#7f86c4"), np.float32) * (1 - k) + np.array(H("#33316e"), np.float32) * k)
    for _ in range(46):
        a, r = f.rng.uniform(0, 6.283), f.rng.uniform(.62, 1.1)
        cx, cy = BW * (.5 + .5 * r * math.cos(a)), BH * (.5 + .5 * r * math.sin(a))
        w, h = f.rng.uniform(90, 210), f.rng.uniform(22, 44)
        c = f.im.getpixel((int(np.clip(cx, 0, BW - 1)), int(np.clip(cy, 0, BH - 1))))
        f.disc(cx + 14, cy + 16, w, mix(c, NIGHT, .16), 5, h).disc(cx, cy, w, mix(c, SN, .1), 5, h).disc(cx - w * .16, cy - h * .3, w * .7, mix(c, SN, .22), 4, h * .5)
    return f.brush((90, 44, 20), .05, 5, 34, -.25)


def fir(f, sharp, cx, base, s, lit, k0):
    """A fir `s` tall on (cx, base), four skirts of branches, each with snow on it."""
    f.disc(cx + s * .16, base + s * .02, s * .42, mix(f.im.getpixel((int(np.clip(cx, 0, BW - 1)), int(np.clip(base, 0, BH - 1)))), NIGHT, .55), 5, s * .12)
    f.rect(cx - s * .05, base - s * .14, cx + s * .05, base, INKC, 3)
    for n in range(4):
        y1 = base - s * (.09 + .205 * n)
        y0, w = y1 - s * (.36 - .03 * n), s * (.37 - .075 * n)
        hem = []
        for j in range(9):
            u = j / 8 * 2 - 1
            hem.append((cx + u * w, y1 - abs(u) * s * .035 + (s * .045 if j % 2 else -s * .01)))
        skirt = [(cx, y0)] + hem[::-1]
        f.d.line(skirt + skirt[:2], fill=H("#0a1c2c"), width=max(8, int(s * .035)), joint="curve")
        f.poly(skirt, PINE[1], 2)
        f.poly([(cx, y0), (cx + w * .1, y1 - s * .05), hem[3], hem[2], hem[1], hem[0]], PINE[2], 2)
        f.poly([(cx - w * .06, y0 + s * .07), (cx - w * .25, y1 - s * .07), hem[1], hem[0]], PINE[3], 2)
        f.poly([(cx + w * .5, y1 - s * .12), hem[8], hem[7], hem[6]], PINE[0], 2)
        for u, q in ((-.55, .2), (.12, .17), (.62, .13)):
            x, y = cx + u * w, y1 - s * .055 - (1 - abs(u)) * s * .015
            f.disc(x + 3, y + s * .014, w * q + 4, mix(SN_D, NIGHT, .4), 2, s * .024).disc(x, y, w * q + 3, SN_L if u < .1 else mix(SN, SN_D, .3), 2, s * .02)
        if lit:
            for j in range(5):
                u = j / 4 * 1.6 - .8
                sharp.append((cx + u * w, y1 - s * .1 + s * .035 * (1 - u * u), s * .02, k0 + j + n))
    top = base - s * 1.005
    if lit:
        sharp.append((cx, top + s * .02, s * .075, "star"))
    else:
        f.poly([(cx - s * .07, top + s * .16), (cx, top + s * .01), (cx + s * .07, top + s * .15), (cx, top + s * .12)], SN_L, 2)


def cottage(f, sharp, x, y, w, stone):
    """A cottage from the front and above: a heavy roof of snow, warm windows."""
    h, r = w * .4, w * .52
    wall, dark = (H("#6c6f96"), H("#33305e")) if stone else (H("#8a4a3a"), H("#4a2240"))
    f.disc(x + w * .58, y + h * 1.02, w * .66, mix(NIGHT, H("#33316e"), .3), 6, h * .22)
    f.poly([(x - 9, y - 9), (x + w + 9, y - 9), (x + w + 9, y + h + 9), (x - 9, y + h + 9)], INKC, 3)
    f.rect(x, y, x + w, y + h, wall, 3).poly([(x + w * .62, y), (x + w, y), (x + w, y + h), (x + w * .7, y + h)], dark, 3)
    f.rect(x, y, x + w, y + h * .2, dark, 3)
    # chimney, then the roof over its foot
    f.rect(x + w * .68 - 8, y - r * 1.12 - 8, x + w * .86 + 8, y - r * .3, INKC, 3).rect(x + w * .68, y - r * 1.12, x + w * .86, y - r * .3, mix(wall, dark, .35), 3)
    f.disc(x + w * .77, y - r * 1.12, w * .13, INKC, 3, w * .05).disc(x + w * .77, y - r * 1.15, w * .12, SN_L, 3, w * .045)
    e = w * .13
    roof = [(x - e, y + h * .1), (x + w * .1, y - r * .86), (x + w * .5, y - r * .95), (x + w * .9, y - r * .86), (x + w + e, y + h * .1), (x + w * .8, y + h * .17), (x + w * .5, y + h * .1), (x + w * .2, y + h * .18)]
    f.d.line(roof + roof[:2], fill=INKC, width=20, joint="curve")
    f.poly(roof, SN, 5)
    f.poly([roof[0], roof[1], roof[2], (x + w * .42, y - r * .5), (x + w * .3, y - r * .1), (x + w * .14, y + h * .06)], SN_L, 6)
    f.poly([roof[4], roof[3], (x + w * .74, y - r * .5), (x + w * .72, y), (x + w * .8, y + h * .14)], mix(SN, SN_D, .7), 6)
    f.poly([(x + w * .4, y - r * .2), (x + w * .66, y - r * .3), (x + w * .6, y - r * .1)], mix(SN, SN_D, .4), 5)
    d = x + w * .42
    f.rect(d - 8, y + h * .34, d + w * .17 + 8, y + h, INKC, 2).rect(d, y + h * .4, d + w * .17, y + h, H("#5e2638") if stone else H("#2f7d45"), 2)
    for wx in (x + w * .11, x + w * .7):
        sharp.append((wx, y + h * .36, w * .19, "window"))
    sharp.append((d + w * .085, y + h * .56, w * .042, "wreath"))


def box(f, x, y, s, c, l, d, rib):
    f.disc(x + s * .6, y + s * .86, s * .62, NIGHT, 3, s * .18)
    f.rect(x - 6, y - 6, x + s + 6, y + s * .92 + 6, INKC, 2)
    f.rect(x, y, x + s, y + s * .5, c, 2).poly([(x, y), (x + s * .7, y), (x + s * .3, y + s * .3), (x, y + s * .46)], l, 2)
    f.rect(x, y + s * .5, x + s, y + s * .92, d, 2)
    f.rect(x + s * .4, y, x + s * .6, y + s * .92, rib, 2).rect(x, y + s * .18, x + s, y + s * .32, rib, 2)
    for sg in (-1, 1):
        f.disc(x + s * (.5 + sg * .17), y - s * .02, s * .17, INKC, 2, s * .13).disc(x + s * (.5 + sg * .17), y - s * .03, s * .12, rib, 2, s * .085)


def finish(f, sharp):
    """The lights, last: their glow in one screen layer, then the things themselves."""
    glow = Image.new("RGB", (BW, BH))
    g = ImageDraw.Draw(glow)
    wide = Image.new("RGB", (BW, BH))
    gw = ImageDraw.Draw(wide)
    for x, y, r, k in sharp:
        if k == "window":
            g.rectangle([x - 6, y - 6, x + r + 6, y + r * 1.1 + 6], fill=H("#ff9a3c"))
            gw.ellipse([x - r * .6, y + r * .4, x + r * 1.6, y + r * 3.4], fill=H("#a85a20"))
        elif k == "star":
            g.ellipse([x - r * 1.5, y - r * 1.5, x + r * 1.5, y + r * 1.5], fill=H("#ffb43c"))
        elif k != "wreath":
            g.ellipse([x - r * 1.9, y - r * 1.9, x + r * 1.9, y + r * 1.9], fill=BULBS[k % 4][0])
    px = np.asarray(f.im, np.float32)
    for im, blur, a in ((glow, 11, .8), (wide, 40, .85)):
        px = 255 - (255 - px) * (1 - np.asarray(im.filter(ImageFilter.GaussianBlur(blur)), np.float32) / 255 * a)
    f.put(px)
    for x, y, r, k in sharp:
        if k == "window":
            f.rect(x - 7, y - 7, x + r + 7, y + r * 1.1 + 7, INKC, 1).rect(x, y, x + r, y + r * 1.1, H("#ffb04a"), 1)
            f.poly([(x, y), (x + r * .8, y), (x + r * .2, y + r * .8), (x, y + r)], H("#ffe9a0"), 1)
            f.d.line([(x + r / 2, y), (x + r / 2, y + r * 1.1)], fill=INKC, width=6)
            f.d.line([(x, y + r * .55), (x + r, y + r * .55)], fill=INKC, width=6)
            f.disc(x + r / 2, y + r * 1.16, r * .66, SN_L, 2, r * .11)
        elif k == "wreath":
            f.disc(x, y, r * 1.35, INKC, 1).disc(x, y, r * 1.1, PINE[3], 2).disc(x, y, r * .5, INKC, 1).disc(x, y + r, r * .36, H("#e23c3c"), 1)
        elif k == "star":
            f.d.line(star5(x, y, r) + star5(x, y, r)[:2], fill=INKC, width=max(6, int(r * .3)), joint="curve")
            f.d.polygon(star5(x, y, r), fill=H("#ffd65c"))
            p = star5(x, y, r)
            f.d.polygon([(x, y), p[0], p[9]], fill=H("#fff8d0")); f.d.polygon([(x, y), p[8], p[7]], fill=H("#fff0a8")); f.d.polygon([(x, y), p[4], p[3]], fill=H("#e8962c"))
        else:
            c, l = BULBS[k % 4]
            f.disc(x, y, r + 2.5, PINE[0], .4).disc(x, y, r, c, .4).disc(x - r * .25, y - r * .3, r * .5, l, .3)


def main():
    f, sharp = ground(), []
    # back to front, so that what is lower on the page stands before what is above it
    scene = [(y, "fir", (x, y, s, lit, k)) for x, y, s, lit, k in (
        (470, 92, 190, False, 0), (640, 60, 160, True, 1), (1290, 66, 170, True, 2), (1460, 96, 200, False, 0), (960, 40, 130, False, 0),
        (60, 420, 330, False, 0), (1880, 400, 320, True, 3), (1730, 150, 240, False, 0),
        (118, 640, 330, True, 0), (1800, 640, 300, False, 0), (30, 860, 300, False, 0), (1890, 860, 330, False, 0),
        (430, 1100, 250, False, 0), (1500, 1110, 270, True, 1), (690, 1150, 200, True, 2), (1230, 1150, 190, False, 0))]
    scene += [(250, "cottage", (110, 150, 250, False)), (1010, "cottage", (1590, 900, 270, True)), (1000, "cottage", (70, 905, 250, True)), (200, "cottage", (1530, 40, 0, True))]
    R, G, B = ((H("#c8323c"), H("#ff8a6a"), H("#661a48"), H("#ffc648")), (H("#2f8f5c"), H("#a8e08a"), H("#164a50"), H("#e23c3c")), (H("#4a78d0"), H("#b4d4ff"), H("#2a2478"), H("#fff4e4")))
    scene += [(y + s, "box", (x, y, s) + c) for x, y, s, c in ((226, 640, 62, R), (196, 694, 50, G), (1690, 660, 58, B), (1640, 700, 46, R), (1350, 1020, 52, G), (560, 1024, 52, R), (860, 1034, 40, B))]
    for _, kind, a in sorted(scene, key=lambda s: s[0]):
        if kind == "fir":
            fir(f, sharp, *a)
        elif kind == "box":
            box(f, *a)
        elif a[2]:
            cottage(f, sharp, *a)
    f.brush((26, 13, 7, 4), .06, 5, 26, -.25)
    finish(f, sharp)
    f.im.save(DEST, quality=90, method=6)
    print(f"{DEST.relative_to(OUT.parents[1])}: {BW}x{BH}, {DEST.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
