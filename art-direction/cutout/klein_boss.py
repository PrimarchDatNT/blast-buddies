"""Draws the bosses that never had a Gemini sheet, from words alone, with FLUX.2
klein 4B on the MSI laptop's ComfyUI (see restyle_klein.py): the front view
first, then the other eight poses as edits of the picked front view, so the
character stays the same. `pack` puts the nine on flat magenta in a 3×3 grid,
art-direction/boss/klein-<name>.webp, which gemini_atlas.py cuts like the others.

    # tunnel to the laptop first: ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79
    python3 art-direction/cutout/klein_boss.py render [NAME...] [--cells 0] [--seed 7]
    python3 art-direction/cutout/klein_boss.py pack [NAME...]

Cell 0 must be rendered (and picked in PICKS) before the others. Renders go to
art-direction/build/klein/out/<name>/<n>_s<seed>.png; ones already there are skipped.
"""

import argparse
import time
from pathlib import Path

from PIL import Image
from restyle_klein import ART, BUILD, klein, on_magenta

SIDE = 640
FRONT = ("A 3D cartoon render of {who}, the big boss of a cheerful bomb-dropping party game, {pose}. A chibi designer "
         "vinyl toy figure: soft rounded chunky shapes, smooth matte clay-like plastic, soft studio lighting from the upper "
         "left, gentle glossy highlights, rich saturated colours, no outlines, not a drawing. Seen from a little above, the "
         "whole body in the picture, centred, about two thirds of the picture wide, wide empty margins. Plain flat magenta "
         "background (#FF00FF), no shadow, no floor, no text, no effects.")
POSE = ("The same character as image 1: exactly the same animal, body shape, colours, markings and accessories, the same "
        "3D vinyl toy rendering, at the same size in the picture. Now {pose}. The whole body in the picture, centred, wide "
        "empty margins. Plain flat magenta background (#FF00FF), no shadow, no floor, no text, no smoke, no sparks, no "
        "motion lines.")
STAND = "standing on all fours facing the camera with a menacing grin"
SIDE_WALK = "seen fully from the side, walking to the LEFT, its head on the left, one front leg lifted"
ROARING = "roaring at the camera with its mouth wide open, head raised"
REARING = "rearing up toward the camera on its hind legs, both front legs raised high above its head, about to stomp"
DIZZY = "sitting on the ground facing the camera, dazed, with big black-and-white spiral swirl eyes and its head tilted"
BEATEN = "defeated: lying flat on its belly facing the camera, legs spread out, eyes closed as X shapes"

# name: (who, the nine poses in the cells' order: front, side, back, roar, rear,
# dazed, two of its own, beaten)
BOSSES = {
    "mole": (("a huge stocky grumpy mole: velvety dark plum-brown fur, a big pink star-shaped nose, small squinting eyes "
             "under bushy brows, two big buck teeth, enormous pink shovel-like front paws with cream claws, and a yellow "
             "miner's helmet with a round lamp on its head"),
             [STAND, SIDE_WALK, ("seen from directly behind: its round furry back, the back of the helmet and a short pink "
              "tail, no face visible"), ROARING, REARING, DIZZY,
              ("diving head first into a round mound of brown dirt: only its back half, its rump, a short tail and its hind "
              "feet stick out of the mound"),
              ("bursting up out of a round hole in a ring of brown dirt: only its head, shoulders and both big front paws "
              "are out of the ground, paws raised high"),
              BEATEN + ", its helmet fallen off beside it"]),
    "beetle": (("a huge clockwork rhinoceros beetle: a big domed shell of polished brass and copper plates with rivets, a "
               "big brass wind-up key on the top of its shell, one long curved horn tipped with a glowing blue copper "
               "coil, a dark steel-blue face with big angry yellow eyes, six stubby steel legs"),
               [STAND, SIDE_WALK, ("seen from directly behind: the back of its brass shell and the wind-up key, no face "
                "visible"), ("rearing its head back with its horn pointing up and its blue coil glowing bright, mouth open "
                "in a roar"), REARING, DIZZY,
                # its own move is the lightning, not the turtle's slide in its shell
                ("rearing back on its hind legs, its horn pointing up at the sky, the copper coil on its horn glowing "
                "bright blue, both front legs spread wide, mouth open"),
                ("slamming its horn down to the ground in front of it, leaning far forward, head low, the copper coil "
                "on its horn glowing bright blue, its back legs braced"),
                BEATEN + ", its wind-up key drooping"]),
    "hippo": (("a huge chubby grumpy hippo: smooth lavender-purple skin with a pale pink belly and muzzle, tiny round ears, "
              "big nostrils, two small square tusks, and a crown of green lily pads with one big pink water lily on top "
              "of its head"),
              [STAND, SIDE_WALK, ("seen from directly behind: its round purple back, the lily crown and a stubby tail, no "
               "face visible"), ROARING, REARING, DIZZY,
               ("facing the camera with its mouth shut tight and both cheeks puffed out hugely like two big round "
               "balloons full of water, eyes squeezed shut"),
               ("seen fully from the side facing LEFT, leaning forward with its mouth wide open toward the left, as if "
               "blasting something out of its mouth"),
               BEATEN]),
    "scorpion": (("a huge chunky cartoon scorpion: rounded sandy orange armour plates, two big round pincers, a big curled "
                 "tail ending in a shiny purple stinger, big angry green eyes and a red bandana round its neck"),
                 [STAND + ", its tail curled up over its back", SIDE_WALK + ", its tail curled up behind it",
                  "seen from directly behind: its armoured back and its tail raised high, no face visible",
                  "roaring at the camera with its mouth wide open and both pincers raised and open", REARING,
                  DIZZY + ", its big tail still curled up behind it and its two pincers resting on the ground",
                  ("crouching low facing the camera, pincers spread wide, its tail raised high above it with the stinger "
                  "glowing purple"),
                  "facing the camera, swinging its tail down in front of it, both pincers thrown open wide",
                  BEATEN + ", its tail lying limp"]),
}
# seeds picked by eye: {name: {cell: seed, or (another cell, seed) to borrow its
# render}}; cell 0 is the reference of the others. Seeds from 10 are the redraws
# with the prompts as they are now.
PICKS: dict[str, dict[int, int | tuple[int, int]]] = {
    "mole": {0: 8},
    "beetle": {0: 9, 6: 22, 7: 20},
    "hippo": {0: 9, 6: 12},
    "scorpion": {0: 9, 5: 12},
}


def render(names: list[str], only: list[int] | None, seed: int) -> None:
    for name in names:
        who, poses = BOSSES[name]
        out = BUILD / "out" / name
        out.mkdir(parents=True, exist_ok=True)
        for n in only if only is not None else range(len(poses)):
            dest = out / f"{n}_s{seed}.png"
            if dest.exists():
                continue
            t = time.time()
            if n == 0:
                klein([], FRONT.format(who=who, pose=poses[0]), dest, SIDE, seed)
            else:
                klein([pick(name, 0)], POSE.format(pose=poses[n]), dest, SIDE, seed)
            print(f"{name} {n} s{seed}: {time.time() - t:.0f}s", flush=True)


def pick(name: str, n: int) -> Path:
    out = BUILD / "out" / name
    seed = PICKS.get(name, {}).get(n)
    if isinstance(seed, tuple):
        n, seed = seed
    if seed is not None:
        return out / f"{n}_s{seed}.png"
    found = sorted(out.glob(f"{n}_s[0-9]*.png"), key=lambda p: int(p.stem.split("_s")[1]))
    if not found:
        raise SystemExit(f"{name}: no render for cell {n}")
    return found[0]


def pack(names: list[str]) -> None:
    for name in names:
        atlas = Image.new("RGB", (3 * SIDE, 3 * SIDE), (255, 0, 255))
        for n in range(9):
            atlas.paste(on_magenta(pick(name, n), SIDE), (n % 3 * SIDE, n // 3 * SIDE))
        dest = ART / "boss" / f"klein-{name}.webp"
        atlas.save(dest, quality=92, method=6)
        print(f"{dest.relative_to(ART.parent)}: {dest.stat().st_size // 1024} KB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["render", "pack"])
    ap.add_argument("names", nargs="*")
    ap.add_argument("--cells", help="only these cells, e.g. 0,3")
    ap.add_argument("--seed", type=int, default=7)
    args = ap.parse_args()
    names = args.names or list(BOSSES)
    if args.what == "render":
        render(names, [int(c) for c in args.cells.split(",")] if args.cells else None, args.seed)
    else:
        pack(names)


if __name__ == "__main__":
    main()
