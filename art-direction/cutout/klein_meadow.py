"""The meadow maps' blocks (Đồng Cỏ Nắng, Đồi Chuột Chũi, the ground of Tháp Bốn Tầng),
drawn whole from words by FLUX.2 klein 4B on the MSI laptop's ComfyUI, in the farm's
manner: smooth bright colours and a thick ink outline. The user picked them out of four
styles on 2027-01-02, over the boxes of meadow_paint.py, whose colours looked dull.

Walls: a white rice silo with a blue dome, or a red one in the sheet's second row, and
a tent striped red, white and green. Crates: a golden block of ripe rice tied with a red
ribbon, and a wooden crate of mixed fruit, or of strawberries and bananas in the second
row. On the floor daisies, grass, a mushroom and blue flowers. No stone anywhere.

    # tunnel to the laptop first: ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79
    cvpy art-direction/cutout/klein_meadow.py gen [--only silo,tent]
    cvpy art-direction/cutout/klein_meadow.py cut [--only silo]   # -> art-direction/meadow/ink/ (macOS: mask.swift)
    cvpy art-direction/cutout/klein_meadow.py pack                # -> web/assets/meadow.webp

Renders go to art-direction/build/klein/meadow-ink/<name>.png; ones already there are
skipped.
"""
import argparse
import time

import cv2
import numpy as np
from faces import W
from farm_paint import framed, over, sized
from frost_paint import linear
from gemini_atlas import fit, lone, pack
from hero_atlas import foreground_mask
from PIL import Image, ImageDraw, ImageFilter
from restyle_klein import ART, BUILD, klein

GEN, DEST = BUILD / "meadow-ink", ART / "meadow" / "ink"

BLOCK = ("One single game sprite for a top-down cartoon arcade game: seen straight from the front and from above at a steep angle, so that its "
         "top shows large and its front shows below it, perfectly symmetrical and upright, no side walls, not isometric, not turned. Chunky "
         "toy-like proportions. ")
THING = "One single small game sprite, seen from the front and a little from above, chunky and rounded. "
STYLE = ("Smooth gradients, soft {light} from the upper left, very bright rich saturated colours, a thick dark ink outline round every part, no "
         "texture, no fine lines. Centred, all of it in frame, on a plain flat bright magenta background. No ground, no shadow on the background, "
         "no people, no text, no letters, no white border.")
# name: (view, the light's word, seed, what)
WHAT = {
    "silo": (BLOCK, "sunlight", 1004, "A short round farm grain silo: a glossy white round tower with a big bright sky blue domed roof and a gold knob on "
             "top, and a large round-topped glass window in the middle of its front with a golden frame, full of bright golden yellow rice grains."),
    "tent": (BLOCK, "sunlight", 1003, "A small square fairground tent, as wide as it is deep: a pointed canvas roof with broad stripes of bright red, pure "
             "white and bright emerald green, a scalloped edge, the front open like two curtains with warm yellow light inside, a small yellow flag "
             "on top."),
    "rice": (BLOCK, "sunlight", 1001, "A square block of ripe rice, as wide as it is deep, like a fat golden cushion: nine big plump rice ears side by side "
             "on its top, each a neat braid of large smooth grains, dazzling pure lemon yellow and gold, smooth yellow stalks down its front, one "
             "plain bright red ribbon round its middle."),
    "fruit": (BLOCK, "sunlight", 1001, "A square low crate of light honey-coloured wood, as wide as it is deep, heaped full of big round shiny fruit: red "
              "apples, oranges, yellow lemons, purple grapes, green pears and a pink peach, with a plain front of two wooden boards."),
    "berry": (BLOCK, "sunlight", 1005, "A square low crate of light honey-coloured wood, as wide as it is deep, heaped full of big shiny red strawberries, "
              "oranges and bright yellow bananas, with a plain front of two wooden boards."),
    "daisy": (THING, "sunlight", 1009, "A little clump of three white daisies with yellow hearts and a few green leaves."),
    "grass": (THING, "sunlight", 1011, "A little tuft of bright green grass, five short rounded blades."),
    "mushroom": (THING, "sunlight", 1012, "One small mushroom with a bright red cap with white dots and a short white stem."),
    # "hearts" of blue flowers came out as hearts
    "blue": (THING, "light", 2204, "A little low bush of three open bright blue flowers, each with five round blue petals round a plain round yellow "
             "button, and a few green leaves. A plant only: no animal, no face, no heart."),
}


def gen(only: list[str]) -> None:
    GEN.mkdir(parents=True, exist_ok=True)
    for name in only:
        path = GEN / f"{name}.png"
        if path.exists():
            continue
        view, light, seed, what = WHAT[name]
        t = time.time()
        klein([], f"{what} {view}{STYLE.format(light=light)}", path, 768, seed)
        print(f"{path.name} {time.time() - t:.0f}s", flush=True)


def cut(only: list[str]) -> None:
    """Each thing alone: Apple's mask of it, and the magenta taken out of its edge."""
    DEST.mkdir(parents=True, exist_ok=True)
    for name in only:
        src = GEN / f"{name}.png"
        rgb = np.asarray(Image.open(src).convert("RGB")).astype(np.float32)
        a = np.clip((foreground_mask(src).astype(np.float32) / 255 - 0.35) / 0.5, 0, 1)
        key = np.median(np.concatenate([rgb[:6].reshape(-1, 3), rgb[-6:].reshape(-1, 3)]), 0)
        # near the edge of the mask, whatever has the background's hue is background
        edge = cv2.erode((a > 0.5).astype(np.uint8), np.ones((3, 3)), iterations=7) == 0
        share = np.minimum(rgb[..., 0], rgb[..., 2]) - rgb[..., 1]
        k = (np.clip(share / max(min(key[0], key[2]) - key[1], 1), 0, 1) * edge)[..., None]
        a = cv2.erode(a * (1 - np.clip((k[..., 0] - 0.12) / 0.45, 0, 1)), np.ones((3, 3)))
        rgb = np.where(k > 0.02, np.clip((rgb - k * key) / np.maximum(1 - k, 0.25), 0, 255), rgb)
        img = lone(np.dstack([rgb, cv2.GaussianBlur(a, (0, 0), 0.7) * 255]).astype(np.uint8))
        path = DEST / f"{name}.webp"
        img.save(path, quality=95, alpha_quality=100, method=6)
        print(f"{path.relative_to(ART.parent)}: {img.width}x{img.height}, {path.stat().st_size // 1024} KB")


# ---------------------------------------------------------------- the sheet

def art(name):
    return Image.open(DEST / f"{name}.webp").convert("RGBA")


def grade(img, sat=1.0, val=1.0, hues=None, to=(0, 0), low=0):
    """Saturation and value scaled; with `hues`, in degrees, only of those hues where the
    saturation is over `low`, each drawn to the hue to[0] by to[1]."""
    px = np.asarray(img).astype(np.float32)
    h, s, v = cv2.split(cv2.cvtColor(px[..., :3] / 255, cv2.COLOR_RGB2HSV))
    on = np.ones_like(h)
    if hues:
        on = cv2.GaussianBlur(((h >= hues[0]) & (h <= hues[1]) & (s * 255 >= low)).astype(np.float32), (0, 0), 1)
        h = h * (1 - on * to[1]) + to[0] * on * to[1]
    s, v = np.clip(s * (1 + (sat - 1) * on), 0, 1), np.clip(v * (1 + (val - 1) * on), 0, 1)
    rgb = cv2.cvtColor(np.dstack([h, s, v]), cv2.COLOR_HSV2RGB) * 255
    return Image.fromarray(np.dstack([rgb, px[..., 3]]).clip(0, 255).astype(np.uint8))


def crate(name):
    """A crate with its pale wood made honey, in its lower half: not the fruit."""
    img = art(name)
    px = np.asarray(img.convert("RGB").convert("HSV")).astype(int)
    pale = (px[..., 1] < 120) & (px[..., 0] < 40)
    warm = grade(img, 1.5, 1.04, (12, 44), (36, 0.6), 10)
    return Image.composite(warm, img, Image.fromarray(pale.astype(np.uint8) * 255).filter(ImageFilter.GaussianBlur(1)))


def tent():
    """The tent with warm light in its doorway, which the mask left open."""
    img = grade(art("tent"), 1.12, 1.04)
    px = np.asarray(img).astype(np.float32)
    pink = np.clip((np.minimum(px[..., 0], px[..., 2]) - px[..., 1] - 30) / 60, 0, 1)[..., None]
    px[..., :3] = px[..., :3] * (1 - pink) + np.array((255, 176, 40)) * pink
    w, h = img.size
    light = Image.fromarray(linear(w, h, [(0, (255, 244, 130)), (1, (255, 168, 30))], 90).astype(np.uint8)).convert("RGBA")
    door = Image.new("L", img.size, 0)
    ImageDraw.Draw(door).rectangle([w * 0.1, h * 0.6, w * 0.9, h * 0.985], fill=255)
    whole = Image.new("RGBA", img.size)
    whole.paste(light, (0, 0), door)
    return Image.alpha_composite(whole, Image.fromarray(px.astype(np.uint8)))


def stand(n, img, w, tall):
    """`img` on the front edge of the block `n`, `w` of its width and `tall` of its height."""
    def paint(cell, x0, y0, fh):
        wide, high = W * w, (W + fh) * tall
        return over(cell, sized(img, wide, high), x0 - (wide - W) / 2, y0 + W + fh - high)
    return framed(n, paint)


def rimmed(name):
    """A thing on the floor, with a white rim so that it is not lost in the grass."""
    big = Image.new("RGBA", (640, 640))
    big.alpha_composite(fit(art(name), 560), (40, 40))
    rim = Image.new("RGBA", big.size, (255, 255, 255, 0))
    rim.putalpha(big.getchannel("A").filter(ImageFilter.MaxFilter(27)).filter(ImageFilter.GaussianBlur(2)))
    return fit(Image.alpha_composite(rim, big), 160)


def sheet() -> None:
    blue = grade(art("silo"), 1.1, 1.05)
    red = grade(blue, 0.98, 1.0, (185, 235), (356, 1.0), 60)
    rice = stand(3, grade(art("rice"), 1.25, 1.1, (20, 66), (50, 0.75), 60), 1.1, 0.95)
    marquee = stand(1, tent(), 1.14, 1.12)
    things = [rimmed(n) for n in ("daisy", "grass", "mushroom", "blue")]
    cells = []
    for silo, fruit in ((blue, "fruit"), (red, "berry")):
        cells += [stand(0, silo, 1.02, 1.04), marquee, marquee, rice, stand(4, crate(fruit), 1.16, 0.98), *things]
    pack("meadow", cells, None, 9)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["gen", "cut", "pack"])
    ap.add_argument("--only", default="", help="names, e.g. silo,tent")
    args = ap.parse_args()
    only = args.only.split(",") if args.only else list(WHAT)
    if args.what == "gen":
        gen(only)
    elif args.what == "cut":
        cut(only)
    else:
        sheet()


if __name__ == "__main__":
    main()
