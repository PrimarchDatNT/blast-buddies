"""The power-ups' icons, the shark's fin over a digging hero and the jetpack on the back
of a flying one, drawn from words by
FLUX.2 klein 4B on this Mac through mflux: glossy 3D toys, each in the colour its power
always had, so that players still know it. The fin is drawn from its side and from its
front; the game draws the earth round it itself, in each map's colours. The jetpack on a
back is the icon's own, cut off above its flames, and one seen from its side; the game
draws the flames.

    ~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/klein_items.py gen [--only bomb,flask] [--seeds 1,2]
    cvpy art-direction/cutout/klein_items.py cut     # the takes in PICKS -> art-direction/items/klein/
    cvpy art-direction/cutout/klein_items.py pack    # web/assets/items.webp, fin.webp and jetpack.webp

Renders go to art-direction/build/klein/items/<name>_s<seed>.png, 20 seconds each; ones
already there are skipped. The icons get the white line and the cells of item_icons.py,
which paints the set before this one: running that one puts it back.
"""
import argparse
import time
from pathlib import Path

ART = Path(__file__).resolve().parents[1]
GEN = ART / "build" / "klein" / "items"
DEST = ART / "items" / "klein"
SIDE = 512
# the cells of fin.webp (crates/client/src/sprites.rs), and how tall the fin is in one
FIN_CELL, FIN_TALL = 160, 124
INK = (27, 20, 38)
# what is drawn for the board itself, and is no icon
VIEWS = ("packside", "side", "front")
# the jetpack's cells, and where in the height of its icon the flames begin
PACK_CELL, FLAMES = 160, 0.65
# the backgrounds, which are keyed out: green for what is pink or purple
MAGENTA, GREEN = "bright magenta", "bright pure green"

STYLE = ("{what} Premium 3D mobile game power-up icon, a chunky glossy vinyl toy: plump rounded shapes, real volume, rich saturated candy "
         "colours, smooth gradients, bright key light from the upper left, one crisp white highlight, a clean thick dark outline all "
         "round it. One single object, centred, filling most of the picture, floating on a plain flat solid {back} background. No shadow "
         "on the background, no white border, no frame, no text, no letters.")
# in the order of bb_sim::Item, then VIEWS
WHAT = {
    "bomb": (MAGENTA, "A round navy blue cartoon bomb with a short lit fuse ending in a bright golden star-shaped spark, and a big chunky bright green plus sign in front of its lower right."),
    "flask": (MAGENTA, "A round glass potion bottle with a brown cork, full of glowing orange liquid, with one big bright yellow flame burning in the middle of it."),
    "runner": (MAGENTA, "A chubby bright red running shoe seen from its side, its toe to the right, with cream laces, a cream toe cap and a thick cream rubber sole, and one big white feathered wing growing up and back from its heel on the left."),
    "needle": (MAGENTA, "One short fat shiny silver sewing needle, thick as a carrot, lying diagonally with its sharp point at the lower left and a big round eye at the upper right. A very thick bright red cord runs through the eye and hangs down beside the needle in a big S curve."),
    "burst": (GREEN, "The four-way move symbol as a toy: four thick purple arrows joined in the middle, each with a short shaft and a wide triangular arrowhead, pointing straight up, straight down, straight left and straight right, seen straight from the front. A golden star sits in the middle."),
    "boot": (MAGENTA, "A chunky bright green boot seen from its side, its toe to the right, with a cream cuff, cream laces and a thick cream sole, kicking a small round navy blue cartoon bomb with a lit fuse that floats just above its toe."),
    "shield": (MAGENTA, "A plump knight's shield, seen straight from the front, with a thick golden rim, a shiny royal blue face and a big golden star in the middle."),
    "glove": (MAGENTA, "A plump bright orange cartoon glove, an open right hand seen from the front, three fat fingers up and one thumb out to the left, with a thick rolled cream cuff."),
    "remote": (MAGENTA, "A chunky teal remote control box with one huge round red button in a cream ring on its front, and a short silver antenna with a yellow ball on its tip."),
    "blink": (GREEN, "A whirlpool like a fat round lollipop: one thick white band and one thick hot pink band wind side by side in a spiral, three turns from the rim into the middle. A small golden star sits on its upper right edge."),
    "skull": (GREEN, "A cute chubby pale lilac cartoon skull with big dark eye sockets, a small glowing red eye in each, and two crossed bones behind it."),
    "jetpack": (MAGENTA, "A futuristic jetpack seen straight from the front, a square boxy machine: one chunky white and dark blue armoured block with sharp bevelled corners, panel lines and a glowing cyan square light in its middle, two short wide angular jet wings with red tips sticking out left and right, and two square metal nozzles below, each blowing a big orange and yellow flame straight down."),
    "plane": (MAGENTA, "A chubby toy propeller plane seen from above, flying to the upper right, with wide teal wings and a teal tail, a cream body, a blue glass cockpit and a round red nose with a propeller."),
    "burrow": (MAGENTA, "A big shark's dorsal fin cutting up out of a round heap of brown earth: a broad steel blue triangle with a curved front edge, its tip swept back to the right, as wide at its foot as it is tall. The brown earth cracks open round its foot and a few round clods of earth fly off to both sides."),
    "packside": (MAGENTA, "A futuristic jetpack seen exactly from its side, a tall narrow square boxy machine: one chunky white and dark blue armoured block with sharp bevelled corners, panel lines and a glowing cyan light, one short angular jet wing with a red tip sticking out to the right, and one short square dark metal nozzle below. The engine is off: no fire, no flames, no smoke."),
    "side": (MAGENTA, "A shark's dorsal fin alone, seen exactly from its side: a broad steel blue triangle, lighter at the top and darker at the bottom, its front edge on the left a long bulging curve, its tip swept back to the right, its back edge hollow, cut off straight and flat at the bottom. Only the fin, no shark, no body."),
    "front": (MAGENTA, "A shark's dorsal fin alone, seen exactly from the front, edge on: a slim tall steel blue blade, the same on its left and right, lighter at the top and darker at the bottom, a rounded point at the top, getting wider toward the bottom, cut off straight and flat at the bottom. Only the fin, no shark, no body."),
}
# the seed kept of each. The side view came out the other way round, going right,
# which is how the game takes it
PICKS = {name: 2 for name in WHAT} | {"needle": 1, "glove": 1, "blink": 3, "skull": 1, "burrow": 103, "side": 105}


def gen(only: list[str], seeds: list[int], model_path: str) -> None:
    GEN.mkdir(parents=True, exist_ok=True)
    jobs = [(w, s) for s in seeds for w in only if not (GEN / f"{w}_s{s}.png").exists()]
    if not jobs:
        return print("every render is there already")
    import mlx.core as mx
    from mflux.models.common.config.model_config import AVAILABLE_MODELS
    from mflux.models.flux2.variants import Flux2Klein

    # 16 GB is tight for it: keep no more than 1 GB of freed buffers
    mx.set_cache_limit(1 << 30)
    model = Flux2Klein(model_config=AVAILABLE_MODELS["flux2-klein-4b"], model_path=model_path)
    for name, seed in jobs:
        t = time.time()
        back, what = WHAT[name]
        image = model.generate_image(seed=seed, prompt=STYLE.format(what=what, back=back), width=SIDE, height=SIDE, guidance=1.0,
                                     num_inference_steps=4)
        image.save(path=GEN / f"{name}_s{seed}.png")
        print(f"{name}_s{seed}.png {time.time() - t:.0f}s", flush=True)


def cut_out(path: Path, back: str):
    """The picture without its background and the shadow on it, cropped to the thing
    and the bits that fly off it."""
    import cv2
    import numpy as np
    from PIL import Image

    rgb = np.asarray(Image.open(path).convert("RGB"))
    r, g, b = (rgb[..., k].astype(np.float32) for k in range(3))
    # how much of the brightest channel is the background's colour alone: a shadow
    # on it is as pure as it is, the dark outline is not
    over = np.minimum(r, b) - g if back == MAGENTA else g - np.maximum(r, b)
    pure = over / np.maximum(rgb.max(2), 1)
    on = ((pure < 0.35) | (over < 14)).astype(np.uint8)
    count, label, stats, _ = cv2.connectedComponentsWithStats(on, connectivity=4)
    size = stats[:, cv2.CC_STAT_AREA]
    keep = [k for k in range(1, count) if size[k] > SIDE * SIDE * 0.0008]
    on = np.isin(label, keep).astype(np.uint8)
    # pinholes in the thing are glints of the background's colour, not holes in it
    count, label, stats, _ = cv2.connectedComponentsWithStats(1 - on, connectivity=4)
    on[np.isin(label, [k for k in range(1, count) if stats[k, cv2.CC_STAT_AREA] < SIDE * SIDE * 0.0008])] = 1
    alpha = cv2.GaussianBlur(cv2.erode(on, np.ones((3, 3), np.uint8)).astype(np.float32), (0, 0), 0.8)
    # what the background's light tinted along the edge takes the colour next to it
    edge = cv2.dilate(1 - cv2.erode(on, np.ones((5, 5), np.uint8)), np.ones((3, 3), np.uint8))
    clean = cv2.inpaint(rgb, edge * (cv2.dilate(on, np.ones((9, 9), np.uint8))), 3, cv2.INPAINT_TELEA)
    image = Image.fromarray(np.dstack([clean, (alpha * 255).astype(np.uint8)]))
    return image.crop(image.getchannel("A").getbbox())


def cut(only: list[str]) -> None:
    DEST.mkdir(parents=True, exist_ok=True)
    for name in only:
        image = cut_out(GEN / f"{name}_s{PICKS[name]}.png", WHAT[name][0])
        image.save(DEST / f"{name}.webp", quality=92, alpha_quality=100, method=6)
        print(name, image.size)


def inked(image, width: float):
    """An item_icons.py drawing of the picture, 640 px large, with an even dark outline
    `width` px wide: klein draws one of its own, thin and not all the way round."""
    import item_icons
    import numpy as np
    from PIL import Image, ImageChops, ImageFilter

    k = 640 / max(image.size)
    image = image.convert("RGBa").resize((round(image.width * k), round(image.height * k)), Image.Resampling.LANCZOS)
    page = Image.new("RGBa", (item_icons.S, item_icons.S))
    page.paste(image, ((item_icons.S - image.width) // 2, (item_icons.S - image.height) // 2))
    page = page.convert("RGBA")
    it, thing = item_icons.Icon(), page.getchannel("A")
    line = item_icons.fat(thing, width).filter(ImageFilter.GaussianBlur(1.2))
    it.lay(line, INK).lay(thing, np.asarray(page.convert("RGB"), np.float32))
    it.mask = ImageChops.lighter(line, thing)
    return it


def pack() -> None:
    import gemini_atlas
    import numpy as np
    from item_icons import CELL, GAP
    from PIL import Image

    pictures = {name: Image.open(DEST / f"{name}.webp").convert("RGBA") for name in WHAT}
    names = [name for name in WHAT if name not in VIEWS]
    sheet = Image.new("RGBA", (GAP + len(names) * (CELL + GAP), CELL + 2 * GAP))
    for n, name in enumerate(names):
        sheet.paste(inked(pictures[name], 15).done(), (GAP + n * (CELL + GAP), GAP))
    out = ART.parent / "web" / "assets" / "items.webp"
    sheet.save(out, quality=92, method=6)
    print(f"{out.relative_to(ART.parent)}: {sheet.width}x{sheet.height}, {out.stat().st_size // 1024} KB")

    def outlined(image, width: float):
        it = inked(image, width)
        return Image.fromarray(np.dstack([it.im.clip(0, 255).astype(np.uint8), np.asarray(it.mask)])).crop(it.mask.getbbox())

    fins = [outlined(pictures[view], 17) for view in ("side", "front")]
    gemini_atlas.pack("fin", [gemini_atlas.place(f, FIN_CELL, FIN_TALL / f.height, True) for f in fins], None)
    # wings from edge to edge of the cell, and the side as tall as that comes out
    wide = pictures["jetpack"]
    wide = outlined(wide.crop((0, 0, wide.width, round(wide.height * FLAMES))), 12)
    side = outlined(pictures["packside"], 17)
    k = (PACK_CELL - 4) / wide.width
    gemini_atlas.pack("jetpack", [gemini_atlas.place(wide, PACK_CELL, k, True), gemini_atlas.place(side, PACK_CELL, k * wide.height / side.height, True)], None)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("step", choices=["gen", "cut", "pack"])
    ap.add_argument("--only", default=",".join(WHAT))
    ap.add_argument("--seeds", default="1")
    ap.add_argument("--model-path", default=str(Path.home() / "models" / "flux2-klein-4b-q8"))
    args = ap.parse_args()
    only = args.only.split(",")
    if args.step == "gen":
        gen(only, [int(s) for s in args.seeds.split(",")], args.model_path)
    elif args.step == "cut":
        cut(only)
    else:
        pack()


if __name__ == "__main__":
    main()
