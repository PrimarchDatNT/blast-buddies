"""What the farm (Nông Trại) and the fountain of Đồng Cỏ Nắng are put together from, drawn
from words by FLUX.2 klein 4B on the MSI laptop's ComfyUI: the buildings seen from the
front and a little above, as the board's blocks are, the animals, the crops. Each is an
original design. farm_paint.py builds the sheets from them.

    # tunnel to the laptop first: ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79
    cvpy art-direction/cutout/klein_farm.py gen [--only barn,mill] [--seeds 1,2,3]
    cvpy art-direction/cutout/klein_farm.py cut [--only barn]   # the takes in PICKS -> art-direction/farm/

Renders go to art-direction/build/klein/farm/<name>_s<seed>.png; ones already there are
skipped.
"""
import argparse
import time

from restyle_klein import ART, BUILD, klein

GEN, DEST = BUILD / "farm", ART / "farm"
MAGENTA, GREEN = "bright magenta", "bright pure green"

BUILDING = ("{what} One single game building sprite for a top-down cartoon arcade game: seen straight from the front and from above at a "
            "steep angle, so that its roof shows large and its front wall shows below it, perfectly symmetrical and upright, no side walls, not "
            "isometric, not turned. Chunky toy-like proportions, smooth gradients, soft sunlight from the upper left, rich saturated colours, a "
            "thick dark ink outline round every part. Centred, all of it in frame, on a plain flat {back} background. No ground, no grass, no "
            "shadow on the background, no people, no text, no letters, no white border.")
ANIMAL = ("{what} One single small cartoon game sprite, seen from its side and a little from above, facing right, plump and rounded, smooth "
          "gradients, soft sunlight from the upper left, bright colours, a thick dark ink outline all round it. Centred, all of it in frame, on a "
          "plain flat {back} background. No ground, no grass, no shadow, no text, no white border.")
CROP = ("{what} One single game item sprite, plump and rounded, smooth gradients, soft sunlight from the upper left, very bright saturated "
        "colours, a thick dark ink outline all round it. Centred, all of it in frame, on a plain flat {back} background. No soil, no ground, no "
        "shadow, no text, no white border.")

WHAT = {
    "mill": (BUILDING, MAGENTA, "A round windmill tower without any sails: whitewashed cream tower, wider at its foot, with bright red brick bands, a "
             "round-topped green wooden door at its foot, two small round windows with warm yellow light, a wooden balcony round its middle, and a big "
             "domed cap roof of bright red shingles with a small gold knob on top."),
    "barn": (BUILDING, MAGENTA, "A big bright red wooden farm barn with a wide light grey-blue gambrel roof, white trimmed edges, a large white-framed "
             "double door with white X braces in the middle of its front, a small round-topped hayloft window above the door with yellow hay sticking out."),
    "house": (BUILDING, MAGENTA, "A cosy white farmhouse with a big bright orange-red tiled roof, a small brick chimney, a round blue front door in the "
              "middle under a little porch roof, a sky blue window with flower boxes on each side of the door."),
    "fountain": (BUILDING, MAGENTA, "A grand round town square fountain with no water in it: a wide round basin of cream white marble with a rim of "
                 "turquoise and gold mosaic tiles, in its middle a tall ornate pillar carrying a smaller round bowl, and a still smaller bowl on top "
                 "with a golden ball finial."),
    "pond": (BUILDING, MAGENTA, "A small square duck pond, as wide as it is deep, with no animals in it: clear bright sky blue water with two round green "
             "lily pads in its back corners, a chunky rim of short round upright wooden logs all round it, a tuft of green reeds with brown cattails at "
             "each back corner."),
    "fold": (BUILDING, MAGENTA, "A small square empty sheep pen, as wide as it is deep: a low chunky brown wooden rail fence with thick posts all round a flat "
             "square of bright green grass, a closed gate in the middle of the front fence, a small wooden trough of yellow hay at the back, no animals."),
    "hedge": (BUILDING, MAGENTA, "A small square block of neatly trimmed dark green box hedge, as wide as it is deep, with a few pink and white flowers on its flat "
              "top, and a white wooden picket fence in front of it."),
    "sheep": (ANIMAL, MAGENTA, "A fluffy white woolly sheep with a dark brown face and short dark legs, standing."),
    "duck": (ANIMAL, MAGENTA, "A round yellow duckling with an orange beak, floating as if on water, no legs showing."),
    "hen": (ANIMAL, MAGENTA, "A plump white hen with a red comb, a yellow beak and short orange legs, standing."),
    "tree": (CROP, MAGENTA, "A round green apple tree seen from above at a steep angle: one big ball of leafy green foliage dotted with a few bright red "
             "apples, a short thick brown trunk under it."),
    "hay": (CROP, MAGENTA, "A big round haystack of golden yellow straw, dome shaped, tied round with one red rope, a few loose straws."),
    "carrot": (CROP, MAGENTA, "The top of a fat bright orange carrot standing upright, pulled halfway out, with a big bushy tuft of bright green leaves on "
               "top; the carrot is short and wide."),
    "cabbage": (CROP, MAGENTA, "A round fresh green cabbage seen from directly above, pale green in its middle, darker green curly outer leaves."),
    "sunflower": (CROP, MAGENTA, "One big sunflower head seen from the front, bright golden yellow petals round a dark brown centre, two green leaves below it."),
    "tulip": (CROP, GREEN, "One fat closed tulip flower seen from the front, bright pinkish red petals, a short dark green stem and two dark green leaves."),
}
# the seed kept, where not the first
PICKS: dict[str, int] = {"mill": 3, "barn": 2, "house": 3, "tree": 2, "tulip": 2, "pond": 3}


def gen(only: list[str], seeds: list[int]) -> None:
    GEN.mkdir(parents=True, exist_ok=True)
    for seed in seeds:
        for name in only:
            path = GEN / f"{name}_s{seed}.png"
            if path.exists():
                continue
            style, back, what = WHAT[name]
            t = time.time()
            klein([], style.format(what=what, back=back), path, 768, seed * 1000 + list(WHAT).index(name))
            print(f"{path.name} {time.time() - t:.0f}s", flush=True)


# those the background shows through, between rails, leaves or legs: it is taken out by its
# colour there. A tulip's leaves would go with the green.
THROUGH = ("fold", "pond", "sunflower", "carrot", "sheep", "hen", "tree")


def cut(only: list[str]) -> None:
    import numpy as np
    from gemini_atlas import key_out, lone
    from PIL import Image, ImageDraw, ImageFilter

    DEST.mkdir(exist_ok=True)
    for name in only:
        rgb = np.asarray(Image.open(GEN / f"{name}_s{PICKS.get(name, 1)}.png").convert("RGB"))
        # everything from the edge of the picture up to the ink round the thing is background:
        # klein paints beams of light and shadows on it, which keying by colour leaves
        # (beams paler than the background, shadows darker, both of its hue)
        c = (255 - rgb if WHAT[name][1] == GREEN else rgb).astype(int)
        open_ = Image.fromarray(((rgb.max(-1) > 100) & (np.minimum(c[..., 0], c[..., 2]) - c[..., 1] > 12)).astype(np.uint8) * 255).copy()
        w, h = open_.size
        for x, y in [(x, y) for x in range(0, w, 16) for y in (0, h - 1)] + [(x, y) for y in range(0, h, 16) for x in (0, w - 1)]:
            if open_.getpixel((x, y)) == 255:
                ImageDraw.floodfill(open_, (x, y), 128)
        solid = Image.fromarray((np.asarray(open_) != 128).astype(np.uint8) * 255)
        # specks of it, then a soft edge inside the ink
        solid = solid.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
        a = np.asarray(solid).astype(np.float32)
        colour = rgb
        if name in THROUGH:
            rgba = key_out(rgb)
            k, px = rgba[..., 3].astype(np.float32), rgba[..., :3].astype(np.float32)
            k[(np.minimum(px[..., 0], px[..., 2]) - px[..., 1] > 60) & (k < 250)] = 0
            a, colour = np.minimum(a, k), rgba[..., :3]
        a[a < 40] = 0
        img = lone(np.dstack([colour, a.astype(np.uint8)]))
        path = DEST / f"{name}.webp"
        img.save(path, quality=92, alpha_quality=100, method=6)
        print(f"{path.relative_to(ART.parent)}: {img.width}x{img.height}, {path.stat().st_size // 1024} KB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["gen", "cut"])
    ap.add_argument("--only", default="", help="names, e.g. barn,mill")
    ap.add_argument("--seeds", default="1")
    args = ap.parse_args()
    only = args.only.split(",") if args.only else list(WHAT)
    if args.what == "gen":
        gen(only, [int(s) for s in args.seeds.split(",")])
    else:
        cut(only)


if __name__ == "__main__":
    main()
