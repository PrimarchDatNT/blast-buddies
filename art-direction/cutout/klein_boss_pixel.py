"""The bosses as 2.5D pixel art with a dark outline, with FLUX.2 klein 4B on the MSI
laptop's ComfyUI (see restyle_klein.py). Their 3D sheets (klein-<name>.webp) looked
like plastic: each of their nine poses is redrawn as pixel art, then eight more
frames are drawn as edits of those: two steps each way it walks, the stomp landing
and a flinch when hit. `pack` puts the seventeen on flat magenta in a 6×3 grid,
art-direction/boss/pixel-<name>.webp, which gemini_atlas.py cuts.

    # tunnel to the laptop first: ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79
    python3 art-direction/cutout/klein_boss_pixel.py render [NAME...] [--cells 0,9] [--seed 7]
    python3 art-direction/cutout/klein_boss_pixel.py pack [NAME...]

Renders go to art-direction/build/klein/pixel/<name>/<n>_s<seed>.png; ones already
there are skipped. The poses 0-8 must be rendered (and picked) before the frames
drawn from them.
"""

import argparse
import time
from pathlib import Path

from PIL import Image
from restyle_klein import ART, BUILD, klein, on_magenta

OUT = BUILD / "pixel"
SIDE = 640
CELLS = 17
# the sheets' names, and what each is
BOSSES = {
    "boss": "volcano turtle boss",
    "crab": "ice crab boss",
    "leopard": "leopard boss",
    "mole": "giant mole boss",
    "beetle": "clockwork rhinoceros beetle boss",
    "hippo": "hippo boss",
    "scorpion": "sand scorpion boss",
}
PIXEL = ("Redraw the character of image 1 as 2.5D pixel art for a retro arcade game: a crisp 16-bit game sprite with "
         "clearly visible square pixels, a limited bright colour palette, a clean dark outline all round, simple cel "
         "shading with one light and one dark tone, seen from the same angle. Keep exactly the same character, pose, "
         "colours and proportions. Flat magenta background, no shadow, no text.")
SAME = ("Keep exactly the same character, colours and proportions and the same 2.5D pixel art style with a dark outline, "
        "at the same size in the picture. Flat magenta background, no shadow, no text, no effects.")
# cell: (the cell it is drawn from, what to draw); 0-8 are the 3D sheet's poses:
# front, side, back, roar, rear, dazed, two of its own, beaten
MOVES = {
    9: (0, ("The same pixel art {who} as image 1 facing the camera, walking toward us mid-step: its left front leg "
           "lifted and stepping forward, its body leaning a little that way. {same}")),
    10: (0, ("The same pixel art {who} as image 1 facing the camera, walking toward us mid-step: its right front leg "
            "lifted and stepping forward, its body leaning a little that way. {same}")),
    11: (1, ("The same pixel art {who} as image 1 in full side view walking to the left in a long stride: front legs "
            "reaching far forward, back legs pushing off far behind. {same}")),
    12: (1, ("The same pixel art {who} as image 1 in full side view walking to the left, the passing step: legs close "
            "together under the body, one foot lifted off the ground. {same}")),
    13: (2, ("The same pixel art {who} as image 1 seen from behind, walking away from us mid-step: its left leg lifted "
            "off the ground. {same}")),
    14: (2, ("The same pixel art {who} as image 1 seen from behind, walking away from us mid-step: its right leg lifted "
            "off the ground. {same}")),
    15: (4, ("The same pixel art {who} as image 1 facing the camera, slamming both front feet down onto the ground in "
            "a heavy stomp: body low and squashed, mouth open in a shout. {same}")),
    16: (0, ("The same pixel art {who} as image 1 facing the camera, flinching from a hit: eyes squeezed shut, body "
            "recoiling backward, a pained grimace. {same}")),
}
# seeds picked by eye: {name: {cell: seed}}
PICKS: dict[str, dict[int, int]] = {}


def pick(name: str, n: int) -> Path:
    out = OUT / name
    seed = PICKS.get(name, {}).get(n)
    if seed is not None:
        return out / f"{n}_s{seed}.png"
    found = sorted(out.glob(f"{n}_s[0-9]*.png"), key=lambda p: int(p.stem.split("_s")[1]))
    if not found:
        raise SystemExit(f"{name}: no render for cell {n}")
    return found[0]


def source(name: str, n: int) -> Path:
    """Cell n of the 3D sheet."""
    out = OUT / name
    dest = out / f"{n}_src.png"
    if not dest.exists():
        sheet = Image.open(ART / "boss" / f"klein-{name}.webp").convert("RGB")
        w = sheet.width // 3
        sheet.crop((n % 3 * w, n // 3 * w, n % 3 * w + w, n // 3 * w + w)).resize((SIDE, SIDE)).save(dest)
    return dest


def render(names: list[str], only: list[int] | None, seed: int) -> None:
    for name in names:
        out = OUT / name
        out.mkdir(parents=True, exist_ok=True)
        for n in only if only is not None else range(CELLS):
            dest = out / f"{n}_s{seed}.png"
            if dest.exists():
                continue
            t = time.time()
            if n < 9:
                klein([source(name, n)], PIXEL, dest, SIDE, seed)
            else:
                base, words = MOVES[n]
                klein([pick(name, base)], words.format(who=BOSSES[name], same=SAME), dest, SIDE, seed)
            print(f"{name} {n} s{seed}: {time.time() - t:.0f}s", flush=True)


def pack(names: list[str]) -> None:
    for name in names:
        atlas = Image.new("RGB", (6 * SIDE, 3 * SIDE), (255, 0, 255))
        for n in range(CELLS):
            atlas.paste(on_magenta(pick(name, n), SIDE), (n % 6 * SIDE, n // 6 * SIDE))
        dest = ART / "boss" / f"pixel-{name}.webp"
        atlas.save(dest, quality=92, method=6)
        print(f"{dest.relative_to(ART.parent)}: {dest.stat().st_size // 1024} KB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["render", "pack"])
    ap.add_argument("names", nargs="*")
    ap.add_argument("--cells", help="only these cells, e.g. 0,9")
    ap.add_argument("--seed", type=int, default=7)
    args = ap.parse_args()
    names = args.names or list(BOSSES)
    if args.what == "render":
        render(names, [int(c) for c in args.cells.split(",")] if args.cells else None, args.seed)
    else:
        pack(names)


if __name__ == "__main__":
    main()
