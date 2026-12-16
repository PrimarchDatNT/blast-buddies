"""Generates the missing hero states (side, back, trapped, cheer, dizzy) on this
Mac with FLUX.2 Klein 4B (Apache 2.0), editing each hero's front view. Uses the
8-bit copy saved in ~/models/flux2-klein-4b-q8 (mflux-save), so nothing is downloaded.

    ~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_states.py [--seeds 2] [--only 0,3] [--states back,side]

Reads art-direction/build/gen/src/<hero>_front.png (one hero on plain grey,
made from the lineup) and writes art-direction/build/gen/out/<hero>_<state>_s<seed>.png.
Images that already exist are skipped, so a stopped run picks up where it left off.
"""

import argparse
import time
from pathlib import Path

from mflux.models.common.config.model_config import AVAILABLE_MODELS
from mflux.models.flux2.variants import Flux2KleinEdit

GEN = Path(__file__).resolve().parents[1] / "build" / "gen"

# what each hero is, and what shows from behind
HEROES = [
    ("cartoon frog in a yellow raincoat", "the back of its green head and the back of its yellow raincoat with the hood hanging down"),
    ("cartoon fox with a red knitted scarf and a big bushy tail", "the back of its orange head and ears, the scarf knot and its bushy cream-tipped tail"),
    ("round cartoon penguin with big teal headphones", "its dark navy back and the headphone band over the back of its head"),
    ("small cartoon robot with a dark screen face showing glowing cyan eyes, a blue body and an antenna with a green light",
     "the back of its rounded pale head with no screen, its blue back and the antenna"),
    ("lavender cartoon cat in a white T-shirt with a yellow star and a star clip on one ear",
     "the back of its lavender head and ears, the back of the white T-shirt and its tail"),
    ("brown cartoon mole in blue denim overalls and a yellow hard hat with a headlamp",
     "the back of the yellow hard hat, the overall straps crossing on its brown back"),
    ("white cartoon bunny in a mint-green hoodie with its long ears poking out of the hood",
     "the back of the mint-green hood with the long white ears poking out, and a small round tail"),
    ("calm cartoon capybara with a small orange fruit balanced on its head", "its round brown back and the orange on top of its head"),
]

SAME = ("Keep exactly the same character: same proportions, same colours, same outfit, same glossy 3D cartoon render style. "
        "Plain light grey background, full body, centered, nothing else in the picture.")

STATES = {
    "side": "Full side profile view facing left: the same {desc} walking to the left, one foot stepping forward, arms swinging. {same}",
    "back": "The same {desc} seen from behind: back view, facing away from the camera, we see {back}. Standing on both feet. {same}",
    "trapped": ("The same {desc} looking scared and surprised: big wide eyes, mouth open in a small worried 'o', both hands raised "
                "up beside its head with palms out, facing the camera. {same}"),
    "cheer": ("The same {desc} celebrating a win: both arms thrown up high, eyes squeezed shut, a huge open-mouth happy grin, "
              "facing the camera. {same}"),
    "dizzy": ("The same {desc} knocked out and dizzy: sitting flat on the ground with its legs out in front, swirly spiral eyes, "
              "a wobbly open mouth, facing the camera. {same}"),
}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--seeds", type=int, default=2, help="pictures per hero and state")
    ap.add_argument("--only", default="", help="hero numbers, e.g. 0,3")
    ap.add_argument("--states", default=",".join(STATES), help="states to make")
    ap.add_argument("--model-path", default=str(Path.home() / "models" / "flux2-klein-4b-q8"))
    args = ap.parse_args()
    heroes = [int(h) for h in args.only.split(",")] if args.only else range(len(HEROES))
    states = args.states.split(",")
    out = GEN / "out"
    out.mkdir(parents=True, exist_ok=True)

    model = Flux2KleinEdit(model_config=AVAILABLE_MODELS["flux2-klein-4b"], model_path=args.model_path)
    for h in heroes:
        desc, back = HEROES[h]
        for state in states:
            prompt = STATES[state].format(desc=desc, back=back, same=SAME)
            for seed in range(1, args.seeds + 1):
                path = out / f"{h}_{state}_s{seed}.png"
                if path.exists():
                    continue
                t = time.time()
                image = model.generate_image(
                    seed=seed * 101 + h,
                    prompt=prompt,
                    width=768,
                    height=768,
                    guidance=1.0,
                    image_paths=[GEN / "src" / f"{h}_front.png"],
                    num_inference_steps=4,
                    scheduler="flow_match_euler_discrete",
                )
                image.save(path=path)
                print(f"{path.name} {time.time() - t:.0f}s", flush=True)


if __name__ == "__main__":
    main()
