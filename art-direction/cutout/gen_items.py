"""Generates the power-up icons on this Mac with FLUX.2 Klein 4B (text to image),
in the heroes' glossy 3D cartoon style.

    ~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_items.py [--seeds 3] [--only bomb,needle]

Writes art-direction/build/gen/items/<item>_s<seed>.png; existing images are
skipped. Copy the ones to keep to art-direction/items/<item>.png, then run
`cvpy art-direction/cutout/item_atlas.py`.
"""

import argparse
import time
from pathlib import Path

from mflux.models.common.config.model_config import AVAILABLE_MODELS
from mflux.models.flux2.variants import Flux2Klein

OUT = Path(__file__).resolve().parents[1] / "build" / "gen" / "items"

STYLE = ("Glossy 3D cartoon power-up icon for a cheerful party game, in the look of a premium casual mobile game: "
         "soft rounded vinyl-toy shapes, smooth clay-like materials, a bright key light from the upper left, small glossy "
         "highlights, deep rich saturated colours, a crisp dark outline. One single object, centered, filling most of the "
         "frame, plain light grey background, no text, no letters, no numbers, no cast shadow.")

# in the order of bb_sim::Item
ITEMS = {
    "bomb": "A round glossy black cartoon bomb with a short lit fuse and a bright orange spark, a chunky bright green plus sign "
            "floating beside it.",
    "range": "A chunky glossy rainbow arch with bold red, orange, yellow, green, blue and purple bands, its two feet resting on "
             "two fluffy white clouds.",
    "speed": "A chunky glossy golden-yellow lightning bolt with a deep orange rim, tilted, full of energy.",
    "needle": "A shiny silver sewing needle lying diagonally, with a loop of bright red thread through its eye.",
    "max": "A chunky glossy rainbow arch with bold red, orange, yellow, green, blue and purple bands on two fluffy white "
           "clouds, with a big shining golden star sitting on top of the arch.",
    "kick": "A chunky glossy bright red cartoon sneaker with a thick white rubber sole, white laces and a white toe cap, "
            "seen from the side, kicking forward, with three short white motion lines behind its heel.",
    "shield": "A chunky glossy cartoon round shield made of a shimmering soap bubble, sky blue with a rainbow sheen, a thick "
              "bright cyan rim and a big white highlight, with a small golden star in its centre.",
    "glove": "A chunky glossy cartoon white glove with an orange cuff, its open palm tossing a small round black bomb into the "
             "air, three short motion lines.",
    "remote": "A chunky glossy cartoon remote detonator: a small rounded red box with a big round yellow push button on top and "
              "a short antenna with a glowing red ball on its tip.",
}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--seeds", type=int, default=3)
    ap.add_argument("--only", default="", help="items, e.g. bomb,needle")
    ap.add_argument("--model-path", default=str(Path.home() / "models" / "flux2-klein-4b-q8"))
    args = ap.parse_args()
    names = args.only.split(",") if args.only else list(ITEMS)
    OUT.mkdir(parents=True, exist_ok=True)
    model = Flux2Klein(model_config=AVAILABLE_MODELS["flux2-klein-4b"], model_path=args.model_path)
    for name in names:
        for seed in range(1, args.seeds + 1):
            path = OUT / f"{name}_s{seed}.png"
            if path.exists():
                continue
            t = time.time()
            image = model.generate_image(seed=seed * 17, prompt=f"{ITEMS[name]} {STYLE}", width=512, height=512,
                                         guidance=1.0, num_inference_steps=4)
            image.save(path=path)
            print(f"{path.name} {time.time() - t:.0f}s", flush=True)


if __name__ == "__main__":
    main()
