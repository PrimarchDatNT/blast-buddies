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
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter
from restyle_klein import ART, BUILD, THING, klein, on_magenta

TEX = ("A flat square game texture: {what}, seen perfectly straight on with no perspective, filling the whole picture edge "
       "to edge, no background, no frame round it. Cartoon game art: bold simple shapes, thick dark ink lines on the "
       "details, soft cel shading, bright clean colours, almost no fine detail.")
FRONT = ("A flat wide game texture: {what}, seen perfectly straight on with no perspective, filling the whole picture "
         "edge to edge, no background, no frame round it. Cartoon game art: bold simple shapes, thick dark ink lines on "
         "the details, soft cel shading, bright clean colours, almost no fine detail.")
HAZARD = "hazard"  # a front painted here: yellow and black stripes
# what floats in the lake's holes, drawn on its own: no white sticker rim, no water. On
# navy, not magenta: pink petals went with the magenta, and klein let it show through
# the leaves. One piece, as gemini_atlas keeps only the middle one.
LILY = ("Seen from directly above, centred: {subject}, all in one piece, floating flat. Flat vector cartoon: flat solid "
        "colours, a thick dark ink outline, simple bold shapes, almost no detail, no texture, no white border round it, "
        "no water drawn. Plain flat dark navy blue background.")

# theme: five (top, front) blocks, three walls then two crates, and four floor things,
# or None to keep those of the theme's klein sheet. A wall given as words alone is no
# block but a picture on its own (LILY): the game paints the wall round it.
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
    # a bamboo raft (painted by render.rs) with holes in it that nothing crosses: under
    # them emerald water, painted too, with these water lilies on it; paper lanterns
    # to break
    "lake": (
        ["two overlapping round green water lily pads with a notch, and one pink water lily flower sitting on them",
         "one big round green water lily pad with a notch and one white water lily flower",
         ("three overlapping small round green water lily pads with a notch in a little cluster, and one small closed "
         "pink bud"),
         # white paper lanterns, lit at dusk: render.rs pours a warm glow round them
         (("white rice paper stretched in a dark brown wooden frame with thin dark wooden cross bars dividing it into "
           "four squares, glowing softly warm from a light inside"),
          ("three warm glowing white rice paper panels side by side, each in a dark brown wooden frame with thin dark "
           "bars, lit from inside")),
         (("white rice paper in a dark brown wooden frame with a small pink lotus flower painted in its middle, glowing "
           "softly warm from a light inside"),
          ("three warm glowing white rice paper panels side by side in a dark brown wooden frame, the middle one with a "
           "small painted pink lotus, lit from inside"))],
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
# tops that klein draws in a rim with white left round it: cut to the rim
TRIM: dict[str, set[int]] = {}
# blocks lit from inside (the lake's paper lanterns): their front is not in shade
LIT = {"lake": {3, 4}}
# a third crate, in a floor thing's cell that the theme never strews (render.rs
# `floor_things`): the lake's mossy wooden crates, among its two paper lanterns
EXTRA: dict[str, dict[int, tuple[str, str]]] = {
    "lake": {7: ("weathered grey-brown wooden planks with soft green moss patches on them",
                 "weathered grey-brown wooden planks with a little green moss along the bottom edge")},
}


def spec(theme: str, n: int) -> str | tuple[str, str]:
    """What cell `n` of a theme's sheet is: words for a picture on its own, or (top, front)."""
    return EXTRA.get(theme, {}).get(n) or FACES[theme][0][n]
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
    for n, block in [*enumerate(blocks), *EXTRA.get(theme, {}).items()]:
        if isinstance(block, str):
            out.append((f"{n}_lone", LILY.format(subject=block), 640))
            continue
        top, front = block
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
    if isinstance(spec(theme, n), str):
        return lone_picture(picked(theme, f"{n}_lone"))
    fh = front_height(n)
    top = Image.open(picked(theme, f"{n}_top")).convert("RGB")
    if n in TRIM.get(theme, ()):
        top = trim(top)
    top = top.resize((W, W), Image.Resampling.LANCZOS)
    if spec(theme, n)[1] == HAZARD:
        # klein's black iron is all but flat black: lifted, its bolts show
        top = ImageEnhance.Brightness(top).enhance(1.7)
        front = hazard(W, fh)
    else:
        front = Image.open(picked(theme, f"{n}_front")).convert("RGB").resize((W, fh), Image.Resampling.LANCZOS)
        if n >= WALLS and (tone := TONE.get(theme)):
            top, front = (ImageEnhance.Color(f).enhance(tone) for f in (top, front))
        if gold := GOLD.get(theme, {}).get(n):
            top, front = to_gold(top, front, gold)
    return compose(top, front, 1.0 if n in LIT.get(theme, ()) else 0.82)


def lone_picture(path: Path) -> Image.Image:
    """Cut out by macOS Vision's mask, not keyed."""
    from hero_atlas import foreground_mask

    rgb = np.asarray(Image.open(path).convert("RGB"))
    alpha = np.asarray(Image.fromarray(foreground_mask(path)).filter(ImageFilter.MinFilter(3)))
    return Image.fromarray(np.dstack([rgb, alpha])).resize((640, 640), Image.Resampling.LANCZOS)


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


def compose(top: Image.Image, front: Image.Image, shade: float = 0.82) -> Image.Image:
    """The top (W x W) over the front (W wide), cut to one rounded box with a thick
    ink outline. The front is in shade: `shade` of its brightness."""
    fh = front.height
    front = ImageEnhance.Brightness(front).enhance(shade)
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
    for n in range(5, 9):
        if n in EXTRA.get(theme, {}):
            cells.append(build_block(theme, n))
        elif FACES[theme][1] is None:
            cells.append(fit(cut(ART / theme / f"klein-{theme}.webp", n, 3, 3, 0.1), 640))
        else:
            cells.append(Image.fromarray(key_out(np.asarray(on_magenta(picked(theme, f"{n}_thing"), 640)))))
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
