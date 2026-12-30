"""Paints the pictures of the hero cards (web/assets/cards) on this Mac with
FLUX.2 klein 4B through mflux: each an edit of the hero's own front view, so it
stays the same character, in a pose and a scene of its own. The model is the
8-bit copy in ~/models/flux2-klein-4b-q8, so nothing is downloaded.

    ~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/klein_cards.py [HERO...] [--seeds 1,2]
    cvpy art-direction/cutout/hero_cards.py klein     # the picked ones become the cards

Renders go to art-direction/build/klein/cards/<hero>_s<seed>.png, about a minute
each; ones already there are skipped. Which seed is used for which hero is PICKS
in hero_cards.py.
"""

import argparse
import time
from pathlib import Path

ART = Path(__file__).resolve().parents[1]
OUT = ART / "build" / "klein" / "cards"
SIZE = (640, 800)

# (who it is, what it does and where, the colour of its card), as in bb_sim::HEROES
# a word about tails in every prompt grew one on the robot and the bear: say it only
# where the hero has one and it comes out wrong
CARDS = [
    ("green cartoon frog in a yellow raincoat", "leaping up out of a rain puddle with a huge open-mouth laugh, both arms flung wide, water splashing round its feet",
     "a rainy garden with big lily pads and falling raindrops", "sunny yellow"),
    ("orange cartoon fox with a red knitted scarf and a big bushy tail", "running straight toward the camera with a daring grin, one knee up, the scarf streaming behind it",
     "an autumn forest with whirling orange leaves and little sparks", "warm orange"),
    ("round navy-blue cartoon penguin with big teal headphones", "dancing on one foot with one flipper up, eyes happily closed, enjoying the music",
     "an ice floe at night under a glowing teal and violet aurora", "deep indigo blue"),
    ("small cartoon robot with a dark screen face showing glowing cyan eyes, a blue body and an antenna with a green light", "jumping with both fists raised in the air, small blue electric sparks round it",
     "a workshop with big soft brass gears", "steel blue"),
    ("lavender cartoon cat in a white T-shirt with a yellow star and a star clip on one ear", "floating in the air, winking, reaching up with one paw to catch a big glowing golden star",
     "a dreamy night sky full of small stars and soft clouds", "lavender purple"),
    ("brown cartoon mole in blue denim overalls and a yellow hard hat with a headlamp", "bursting up out of a hole in the ground with both arms up and a proud smile, clods of earth flying, the headlamp shining",
     "an underground cave with glowing blue crystals", "sky blue"),
    ("white cartoon bunny in a mint-green hoodie with its long ears poking out of the hood", "hopping high in the air, hugging a round black cartoon bomb with a lit fuse in both arms, giggling",
     "soft rolling mint-green hills with little white flowers", "mint green"),
    ("calm cartoon capybara with a small orange fruit balanced on its head", "sitting in a steaming hot spring up to its belly, eyes half closed, with the calmest smile",
     "a wooden hot spring bath with oranges floating on the water and soft steam", "warm tan"),
    ("cartoon tiger cub in a dark blue vest with a gold pendant", "standing in a strong martial arts stance, one fist punching forward, a confident one-sided smile, its single striped tail curling up on the right side",
     "a swirl of orange fire behind it", "amber orange"),
    ("cartoon leopard cub with a red headband and a green T-shirt", "sprinting forward, leaning into the run with one arm forward, a fierce happy grin",
     "a sunny jungle with leaves flying past and speed lines", "golden yellow"),
    ("cartoon cow with a red neckerchief, a gold bell and a white daisy by one horn", "just after kicking a round black cartoon bomb with a lit fuse, the bomb flying through the air beside it, one leg swung up, arms out for balance, laughing",
     "a meadow of white daisies under a warm red sunset sky", "cherry red"),
    ("cartoon polar bear cub in an orange beanie with a pompom and a blue puffer vest", "winding up to throw a big snowball held high in one paw, cheeks puffed, playful",
     "snowy pine trees with falling snow", "winter blue"),
    ("cartoon grey mouse aviator with goggles on its head, a green jacket and a tool belt", "holding up a big wrench in triumph with one hand, the other hand on its hip, a clever grin",
     "a clockwork workshop with brass gears and bright sparks", "workshop green"),
    ("cartoon baby red dragon with little horns, small wings and a cream belly", "wings spread wide, one hand raised with a bright orange flame floating above its open palm, the other fist on its hip, a cheeky toothy grin",
     "a glowing volcano with drifting embers", "ember red"),
    ("cartoon walrus sea captain in a red coat and a white captain's cap", "gripping a big wooden ship's wheel with both hands, laughing heartily",
     "the deck of a ship with a big blue wave curling behind and sea foam flying", "sea blue"),
    ("cartoon mallard duck with a green head, a brown vest and a woven satchel", "taking off into the air with both wings spread wide and its beak open in joy, drops of water flying",
     "a lotus pond with pink flowers and big green leaves", "emerald green"),
    ("cartoon meerkat in a brown cowboy hat and a red poncho", "tipping its hat with one paw and swinging a rope lasso above its head with the other, winking",
     "a desert canyon of red rocks with a low golden sun", "saddle brown and gold"),
]
PROMPT = ("The same {who} from image 1, now {act}. Behind it: {place}. Collectible game card illustration, vertical "
          "portrait. Keep exactly the same character as image 1: same face, same proportions, same colours, same outfit, "
          "same glossy 3D cartoon toy render. Replace the plain grey background with the scene, softly blurred, mostly "
          "{color}, with a bright glow right behind the character so it stands out. One character only, its whole body in "
          "the picture, large and centered, looking at the camera, with a small margin on every side. Bright key light, "
          "warm rim light, very saturated candy colours. The scene fills the whole picture to the edges: no border, no "
          "frame, no text, no letters.")


def front(hero: int) -> Path:
    """The hero facing us: the first eight's are cut from their line-up
    (hero_atlas.py refs), a step towards us stands in for a missing one."""
    places = (ART / "heroes" / f"{hero}_front.webp", ART / "build" / "gen" / "src" / f"{hero}_front.png",
              ART / "heroes" / f"{hero}_walk_front_a.webp")
    return next(p for p in places if p.exists())


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("heroes", nargs="*", type=int)
    ap.add_argument("--seeds", default="1")
    ap.add_argument("--model-path", default=str(Path.home() / "models" / "flux2-klein-4b-q8"))
    args = ap.parse_args()
    jobs = [(h, int(s)) for s in args.seeds.split(",") for h in (args.heroes or range(len(CARDS)))]
    jobs = [(h, s) for h, s in jobs if not (OUT / f"{h}_s{s}.png").exists()]
    if not jobs:
        return print("every render is there already")
    import mlx.core as mx
    from mflux.models.common.config.model_config import AVAILABLE_MODELS
    from mflux.models.flux2.variants import Flux2KleinEdit

    # 16 GB is tight for it: keep no more than 1 GB of freed buffers
    mx.set_cache_limit(1 << 30)
    OUT.mkdir(parents=True, exist_ok=True)
    model = Flux2KleinEdit(model_config=AVAILABLE_MODELS["flux2-klein-4b"], model_path=args.model_path)
    for h, s in jobs:
        who, act, place, color = CARDS[h]
        t = time.time()
        image = model.generate_image(seed=s * 101 + h, prompt=PROMPT.format(who=who, act=act, place=place, color=color),
                                     width=SIZE[0], height=SIZE[1], guidance=1.0, image_paths=[front(h)],
                                     num_inference_steps=4, scheduler="flow_match_euler_discrete")
        image.save(path=OUT / f"{h}_s{s}.png")
        print(f"{h}_s{s}.png {time.time() - t:.0f}s", flush=True)


if __name__ == "__main__":
    main()
