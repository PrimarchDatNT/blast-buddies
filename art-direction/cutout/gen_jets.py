"""The air raids' planes: futuristic fighter jets, glossy like the game's other icons,
drawn from words by FLUX.2 klein 4B on this Mac (mflux), seen from above with the
nose up on magenta; `cut` takes them off the magenta and turns them nose right
(art-direction/planes/jet-NN.webp). Each is an original design: no plane of
another game. Where the game draws their flames is in gemini_atlas.py `PLANES`.

    ~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_jets.py gen [--only 0,3] [--seeds 1]
    cvpy art-direction/cutout/gen_jets.py cut          # the seeds in PICKS, else 1
    cvpy art-direction/cutout/gemini_atlas.py planes   # web/assets/planes.webp and plane_art.rs
"""
import argparse
import time
from pathlib import Path

ART = Path(__file__).resolve().parents[1]
GEN = ART / "build" / "jets"

PROMPT = ("A single futuristic jet fighter from a sci-fi arcade shooter game, seen from directly above, its nose pointing "
          "straight up to the top of the picture, centred, the whole plane in frame with a wide margin round it. {what}. "
          "Glossy 3D game icon: chunky rounded shapes, smooth glossy painted metal, panel lines, soft studio lighting from "
          "the upper left, bright saturated colours, a crisp dark outline, no white sticker border round it. Plain flat "
          "bright magenta background, no shadow, no text, no other objects.")

# (name, design), in the order of PLANES: no pink or purple on them, which the
# magenta background would take out
JETS = [
    ("Phượng Đỏ", "A red and white delta-wing interceptor with a golden yellow glass canopy and two glowing cyan engine nozzles at its tail"),
    ("Mũi Tên Xanh", "A sleek blue fighter with forward-swept wings, two small wings by its nose and one big glowing orange engine at its tail"),
    ("Ong Bắp Cày", "An angular yellow and black striped stealth fighter with sharp wings and twin glowing orange engines at its tail"),
    ("Song Thân", "A white and teal twin-fuselage fighter: two long bodies joined by one wide wing, a glowing cyan engine at the end of each body"),
    ("Pháo Đài Cam", "A heavy orange gunship with wide straight wings carrying four round engine pods and twin cannons on its nose"),
    ("Lá Thép", "A green armoured arrowhead fighter with a big blue glass canopy and three glowing yellow engines at its tail"),
    ("Cánh Dơi", "A wide dark grey flying-wing stealth bomber shaped like a boomerang, with orange glowing lights along its edges"),
    ("Bạc Sao", "A silver fighter with long swept-back wings, blue stripes, a blue canopy and one big glowing blue engine at its tail"),
    ("Kim Cương", "An angular cyan fighter made of crystal-like facets with glowing turquoise panels and a glowing white engine"),
    ("Sấm Sét", "A white fighter with yellow lightning-bolt stripes on its wings, two tail fins splayed out and twin glowing yellow engines"),
    ("Hổ Lửa", "An orange and black tiger-striped fighter with sharp swept wings and a glowing red-orange engine at its tail"),
    ("Cá Đuối", "A teal fighter shaped like a manta ray with wide rounded wings, a small round canopy and two glowing cyan engines"),
    ("Vàng Kim", "A gold and white fighter with three tail fins, golden wing tips and twin glowing white engines"),
    ("Vòng Lửa", "A red and black fighter whose tail is one big glowing orange ring-shaped engine, with short stubby wings"),
    ("Băng Giá", "A light blue and white fighter with delta wings, twin upright tail fins and two glowing icy blue engines"),
]
# the seed kept for a jet, where not the first. Jets 0, 2 and 6 were drawn before
# "no white sticker border" was in the prompt: drawn again they come out otherwise.
PICKS: dict[int, int] = {}


def gen(only: list[int], seeds: int, first: int, model_path: str) -> None:
    from mflux.models.common.config.model_config import AVAILABLE_MODELS
    from mflux.models.flux2.variants import Flux2Klein

    GEN.mkdir(parents=True, exist_ok=True)
    model = Flux2Klein(model_config=AVAILABLE_MODELS["flux2-klein-4b"], model_path=model_path)
    for n in only:
        for seed in range(first, first + seeds):
            path = GEN / f"{n:02d}_s{seed}.png"
            if path.exists():
                continue
            t = time.time()
            image = model.generate_image(seed=seed * 1000 + n, prompt=PROMPT.format(what=JETS[n][1]), width=768, height=768,
                                         guidance=1.0, num_inference_steps=4)
            image.save(path=path)
            print(f"{path.name} {time.time() - t:.0f}s", flush=True)


def cut(only: list[int]) -> None:
    import numpy as np
    from gemini_atlas import key_out, lone
    from PIL import Image

    for n in only:
        rgba = key_out(np.asarray(Image.open(GEN / f"{n:02d}_s{PICKS.get(n, 1)}.png").convert("RGB")))
        # klein's magenta is lighter in places: what is left of it is no plane
        a = rgba[..., 3].astype(np.float32)
        px = rgba[..., :3].astype(np.float32)
        a[(np.minimum(px[..., 0], px[..., 2]) - px[..., 1] > 60) & (a < 250)] = 0
        a[a < 40] = 0
        img = lone(np.dstack([rgba[..., :3], a.astype(np.uint8)])).rotate(-90, expand=True)  # nose up -> nose right
        dest = ART / "planes" / f"jet-{n:02d}.webp"
        img.save(dest, quality=92, alpha_quality=100, method=6)
        print(f"{dest.relative_to(ART.parent)}: {img.width}x{img.height}, {dest.stat().st_size // 1024} KB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["gen", "cut"])
    ap.add_argument("--only", default="", help="jet numbers, e.g. 0,3")
    ap.add_argument("--seeds", type=int, default=1)
    ap.add_argument("--first-seed", type=int, default=1)
    ap.add_argument("--model-path", default=str(Path.home() / "models" / "flux2-klein-4b-q8"))
    args = ap.parse_args()
    only = [int(n) for n in args.only.split(",")] if args.only else list(range(len(JETS)))
    if args.what == "gen":
        gen(only, args.seeds, args.first_seed, args.model_path)
    else:
        cut(only)


if __name__ == "__main__":
    main()
