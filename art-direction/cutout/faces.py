"""Scenery blocks put together in code from flat faces, so that they come out square
and in the board's own proportions: the top seen straight from above, as deep as it
is wide, and the front seen straight on, 19 px tall under a 46 px wall top and 15 px
under a 38 px crate top, as crates/client/src/render.rs (`art_block`) draws them.
Whole blocks drawn by klein have their own perspective, a small top and a tall front,
and stretched into that box they looked lumpy. A face is drawn by klein from words,
or painted here: hazard stripes, which klein draws crooked.

    # tunnel to the laptop's ComfyUI first (see restyle_klein.py), then
    python3 art-direction/cutout/faces.py render workshop [--seed 7]
    python3 art-direction/cutout/faces.py pack workshop     # art-direction/workshop/faces-workshop.webp
    python3 art-direction/cutout/gemini_atlas.py workshop    # web/assets/workshop.webp

Faces and floor things go to art-direction/build/klein/faces/<theme>/<name>_s<seed>.png;
ones already there are skipped. `pack` takes the seed in PICKS, else 7. The sheet is
the usual 3 x 3 (three walls, two crates, four floor things), on transparency.
"""

import argparse
import time
from pathlib import Path

import numpy as np
from gemini_atlas import cut, fit, key_out
from PIL import Image, ImageDraw, ImageEnhance
from restyle_klein import ART, BUILD, THING, klein, on_magenta

TEX = ("A flat square game texture: {what}, seen perfectly straight on with no perspective, filling the whole picture edge "
       "to edge, no background, no frame round it. Cartoon game art: bold simple shapes, thick dark ink lines on the "
       "details, soft cel shading, bright clean colours, almost no fine detail.")
FRONT = ("A flat wide game texture: {what}, seen perfectly straight on with no perspective, filling the whole picture "
         "edge to edge, no background, no frame round it. Cartoon game art: bold simple shapes, thick dark ink lines on "
         "the details, soft cel shading, bright clean colours, almost no fine detail.")
HAZARD = "hazard"  # a front painted here: yellow and black stripes

# theme: five (top, front) blocks, three walls then two crates, and four floor things,
# or None to keep those of the theme's klein sheet.
# The workshop's floor is grey concrete: its walls are black iron pillars striped
# yellow and black and, a third of them, grey electric cabinets, which nothing breaks,
# and its crates are dark yellow wooden crates and orange boxes, so the two never pass
# for each other.
FACES = {
    "workshop": (
        [("a plain black iron plate with four round bolts near its corners", HAZARD),
         ("a plain grey steel plate with a small vent grille near its back edge",
          ("grey painted sheet steel with a yellow triangle warning sign with a black lightning bolt in its middle and a "
          "small black keyhole on its right")),
         ("a plain black iron plate with one big hexagonal bolt head in its middle", HAZARD),
         ("a crate lid of rich dark yellow golden-ochre wood planks stamped with a black gear symbol in its middle",
          ("rich dark yellow golden-ochre wood planks inside a darker brown wooden frame, stamped with a small black gear "
           "symbol in its middle")),
         ("the lid of a bright orange plastic crate with two small hand-hole slots",
          "the side of a bright orange plastic crate with raised ribs and a hand-hole slot")],
        ["a small square steel floor drain grate",
         "a single steel hex nut",
         "a short thin dark crack in the floor",
         # not an oil stain: a dark disc passes for a hole or a bomb
         "a single small steel screw lying on its side"],
    ),
    # a bamboo raft (painted by render.rs) with ponds of lotus and water lilies in
    # stone rims that nothing crosses, reed bundles and bamboo baskets to break
    "lake": (
        [(("light blue pond water inside a thick grey stone rim round all four edges, with one big round green lotus leaf "
          "and one pink lotus flower on the water"),
          "grey stone blocks with a thin strip of green moss along the top edge"),
         (("light blue pond water inside a thick grey stone rim round all four edges, with two round green water lily pads "
          "with a notch and one white water lily on the water"),
          "grey stone blocks with a thin strip of green moss along the top edge"),
         (("light blue pond water inside a thick grey stone rim round all four edges, with one big round green lotus leaf "
          "and one green lotus seed pod on the water"),
          "grey stone blocks with a thin strip of green moss along the top edge"),
         (("dry golden-brown reed stems packed tightly side by side with no gaps between them, tied with two brown rope "
          "bands across them"),
          "the cut ends of dry golden-brown reed stems packed tight, rows of small circles, with a brown rope band"),
         ("a flat lid of woven warm tan bamboo in a simple basket weave of six wide flat strips each way",
          ("woven warm tan bamboo in a simple basket weave of wide flat strips, with a darker bamboo band along the top "
          "edge"))],
        None,
    ),
    # the same things as its klein sheet, in the workshop's way
    "desert": (
        [("golden sandstone with a few wavy horizontal layer lines", "golden sandstone with a few wavy horizontal layer lines"),
         ("golden sand with one round green barrel cactus with a yellow flower on top in its middle",
          "golden sandstone with a few wavy horizontal layer lines"),
         ("golden sandstone with a carved sun symbol in its middle",
          "golden sandstone with a few wavy horizontal layer lines and a carved zigzag band"),
         ("pale wooden planks with a grey iron X brace", "pale wooden planks with grey iron corner plates"),
         ("a woven blanket with three wide plain stripes of blue, orange and brown",
          "a woven blanket with three wide plain stripes of blue, orange and brown")],
        None,
    ),
}
PICKS: dict[str, dict[str, int]] = {}
# klein's yellows run from lemon to ochre: these blocks' yellow is brought to this one
GOLD: dict[str, dict[int, tuple[int, int, int]]] = {"workshop": {3: (214, 158, 34)}}
# tops that klein draws in a rim with white left round it (the lake's ponds): cut to the rim
TRIM = {"lake": {0, 1, 2}}
INK = (42, 37, 33, 255)
W = 480  # a top face's side when put together
SIDE = 720  # a cell of the sheet
WALLS = 3


def front_height(n: int) -> int:
    """The front under a top W wide: WALL_H and CRATE_H of render.rs, over the
    width of a wall (0.96 of a cell) and of a crate (0.8)."""
    return round(W * (19 / 46.08 if n < WALLS else 15 / 38.4))


def faces(theme: str) -> list[tuple[str, str, int | tuple[int, int]]]:
    """Every picture klein draws for a theme: name, prompt, size."""
    blocks, things = FACES[theme]
    out = []
    for n, (top, front) in enumerate(blocks):
        out.append((f"{n}_top", TEX.format(what=top), 640))
        if front != HAZARD:
            out.append((f"{n}_front", FRONT.format(what=front), (1024, 416)))
    out += [(f"{WALLS + 2 + n}_thing", THING.format(subject=t), 640) for n, t in enumerate(things or [])]
    return out


def render(theme: str, seed: int) -> None:
    out = BUILD / "faces" / theme
    out.mkdir(parents=True, exist_ok=True)
    for name, prompt, size in faces(theme):
        dest = out / f"{name}_s{seed}.png"
        if not dest.exists():
            t = time.time()
            klein([], prompt, dest, size, seed)
            print(f"{theme} {name} s{seed}: {time.time() - t:.0f}s", flush=True)


def picked(theme: str, name: str) -> Path:
    path = BUILD / "faces" / theme / f"{name}_s{PICKS.get(theme, {}).get(name, 7)}.png"
    if not path.exists():
        raise SystemExit(f"{theme}: no {path.name}, render it first")
    return path


def hazard(w: int, h: int) -> Image.Image:
    """Yellow and black stripes at 45 degrees, lighter at the top of the face."""
    yellow, black = np.array([250, 196, 30]), np.array([40, 38, 40])
    y, x = np.mgrid[0:h, 0:w]
    period = 112
    stripe = ((x + y) % period) < period / 2
    px = np.where(stripe[..., None], black, yellow).astype(np.float32)
    px *= (1.06 - 0.16 * y / h)[..., None]  # the sun on the top edge
    return Image.fromarray(np.clip(px, 0, 255).astype(np.uint8))


TONE = {"workshop": 0.88}  # klein's orange crates glare next to the grey


def build_block(theme: str, n: int) -> Image.Image:
    fh = front_height(n)
    top = Image.open(picked(theme, f"{n}_top")).convert("RGB")
    if n in TRIM.get(theme, ()):
        top = trim(top)
    top = top.resize((W, W), Image.Resampling.LANCZOS)
    if FACES[theme][0][n][1] == HAZARD:
        # klein's black iron is all but flat black: lifted, its bolts show
        top = ImageEnhance.Brightness(top).enhance(1.7)
        front = hazard(W, fh)
    else:
        front = Image.open(picked(theme, f"{n}_front")).convert("RGB").resize((W, fh), Image.Resampling.LANCZOS)
        if n >= WALLS and (tone := TONE.get(theme)):
            top, front = (ImageEnhance.Color(f).enhance(tone) for f in (top, front))
        if gold := GOLD.get(theme, {}).get(n):
            top, front = to_gold(top, front, gold)
    return compose(top, front)


def trim(img: Image.Image) -> Image.Image:
    """Cropped to what is not white."""
    px = np.asarray(img, np.int16)
    ys, xs = np.nonzero((px.min(2) < 225) | (px.max(2) - px.min(2) > 25))
    return img.crop((int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1))


def to_gold(top: Image.Image, front: Image.Image, gold: tuple[int, int, int]) -> tuple[Image.Image, Image.Image]:
    """Both faces scaled, channel by channel, so that the top's yellow comes out `gold`."""
    px = np.asarray(top, np.float32)
    yellow = (px[..., 0] > 140) & (px[..., 0] - px[..., 2] > 80) & (px[..., 1] > 90)
    gain = np.clip(np.array(gold) / px[yellow].mean(0), 0.6, 1.3)
    return tuple(Image.fromarray(np.clip(np.asarray(f, np.float32) * gain, 0, 255).astype(np.uint8)) for f in (top, front))


def compose(top: Image.Image, front: Image.Image) -> Image.Image:
    """The top (W x W) over the front (W wide), cut to one rounded box with a thick
    ink outline."""
    fh = front.height
    front = ImageEnhance.Brightness(front).enhance(0.82)  # the front is in shade
    pad = 4
    img = Image.new("RGBA", (W + 2 * pad, W + fh + 2 * pad), (0, 0, 0, 0))
    mask = Image.new("L", img.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle([pad, pad, pad + W - 1, pad + W + fh - 1], radius=12, fill=255)
    body = Image.new("RGBA", img.size, (0, 0, 0, 0))
    body.paste(top, (pad, pad))
    body.paste(front, (pad, pad + W))
    img.paste(body, (0, 0), mask)
    d = ImageDraw.Draw(img)
    # a light rim along the top's front edge, the edge between the faces, the outline
    d.line([(pad + 14, pad + W - 10), (pad + W - 14, pad + W - 10)], fill=(255, 255, 255, 90), width=6)
    d.line([(pad, pad + W), (pad + W, pad + W)], fill=INK, width=14)
    d.rounded_rectangle([pad, pad, pad + W - 1, pad + W + fh - 1], radius=12, outline=INK, width=22)
    return img


def pack(theme: str) -> None:
    cells = [build_block(theme, n) for n in range(5)]
    if FACES[theme][1] is None:
        old = ART / theme / f"klein-{theme}.webp"
        cells += [fit(cut(old, n, 3, 3, 0.1), 640) for n in range(5, 9)]
    else:
        cells += [Image.fromarray(key_out(np.asarray(on_magenta(picked(theme, f"{n}_thing"), 640)))) for n in range(5, 9)]
    sheet = Image.new("RGBA", (3 * SIDE, 3 * SIDE))
    for n, c in enumerate(cells):
        sheet.paste(c, (n % 3 * SIDE + (SIDE - c.width) // 2, n // 3 * SIDE + (SIDE - c.height) // 2))
    dest = ART / theme / f"faces-{theme}.webp"
    sheet.save(dest, quality=92, method=6)
    print(f"{dest.relative_to(ART.parent)}: {sheet.width}x{sheet.height}, {dest.stat().st_size // 1024} KB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["render", "pack"])
    ap.add_argument("themes", nargs="*")
    ap.add_argument("--seed", type=int, default=7)
    args = ap.parse_args()
    for theme in args.themes or list(FACES):
        render(theme, args.seed) if args.what == "render" else pack(theme)


if __name__ == "__main__":
    main()
