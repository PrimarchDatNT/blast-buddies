"""Hero pictures with FLUX.2 klein 4B on the MSI laptop's ComfyUI (see
restyle_klein.py), each an edit of one of the hero's own pictures so it stays the
same character:

- `fronts`: the maps' bot heroes (HEROES[8] on) in the 3D style of the first eight,
  from Gemini's front view of them; their first redraw (a matte vinyl toy) looked
  like plastic next to the others.
- `states`: the other pictures. The bots get the six poses the first eight have
  (gen_states.py made theirs); every hero gets the frames of its moves: two steps
  each way it walks, crouching to set a bomb down, a blink, a kick, a throw,
  shivering in the ice and hanging its head after a lost round.

    # tunnel to the laptop first: ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79
    python3 art-direction/cutout/klein_heroes.py fronts [HERO...] [--seed 7]
    python3 art-direction/cutout/klein_heroes.py states [HERO...] [--states walk_side_a,place] [--seed 7]
    python3 art-direction/cutout/klein_heroes.py sheet STATE [--seed 7]   # every hero's renders of a state, to pick from
    python3 art-direction/cutout/klein_heroes.py touchup                  # TOUCHUPS on the picked renders
    python3 art-direction/cutout/klein_heroes.py pick                     # PICKS into art-direction/heroes/

Renders go to art-direction/build/klein/heroes/<hero>_<state>_s<seed>.png; ones already
there are skipped. A touched-up render is saved beside it as <hero>_<state>_s<seed>_fix.png
and picked instead of it. `pick` saves the chosen ones as art-direction/heroes/<hero>_<state>.webp
(a WebP is a tenth of the PNG), where hero_atlas.py builds the sheet from. A state is drawn from the picked picture
of the state in REF, so pick fronts before the rest, and sides and backs before their
steps.
"""

import argparse
import time
from pathlib import Path

import numpy as np
from gemini_atlas import key_out, lone
from PIL import Image
from restyle_klein import ART, BUILD, klein

OUT = BUILD / "heroes"
PICKED = ART / "heroes"
# the first eight's front views, alone on grey, 560 px tall (hero_atlas.py refs)
REFS = ART / "build" / "gen" / "src"
SIDE = 768
FIRST = 8

# (what it is, what shows from behind); the first eight as in gen_states.py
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
    ("cartoon tiger cub in a dark blue vest with a gold pendant", "the back of its striped orange head and ears, the back of its vest and its striped tail"),
    ("cartoon leopard cub with a red headband and a green T-shirt",
     "the back of its spotted head with the red headband knot, the green T-shirt and its spotted tail"),
    ("cartoon cow with a red neckerchief, a gold bell and a white daisy by one horn",
     "the back of its black-and-white head and horns, the neckerchief knot and its tail"),
    ("cartoon polar bear cub in an orange beanie with a pompom and a blue puffer vest",
     "the back of the orange beanie, its white ears and the back of the blue puffer vest"),
    ("cartoon grey mouse aviator with goggles on its head, a green jacket and a tool belt",
     "its big round ears, the goggle strap, the back of the green jacket and its long pink tail"),
    ("cartoon baby red dragon with little horns, small wings and a cream belly", "its red back with a row of spikes, its small wings and its tail"),
    ("cartoon walrus sea captain in a red coat and a white captain's cap", "the back of the white cap and the red coat"),
    ("cartoon mallard duck with a green head, a brown vest and a woven satchel",
     "the back of its green head, its brown vest, the satchel strap and its tail feathers"),
    ("cartoon meerkat in a brown cowboy hat and a red poncho", "the back of the cowboy hat, the red poncho and its thin tail"),
]
# the bots' sheets under art-direction/beasts/, in HEROES order from FIRST
BEASTS = ("tiger", "leopard", "cow", "bear", "mouse", "dragon", "walrus", "duck", "meerkat")
# which of the first eight shows the bots the rendering; one with little to leak
# (a scarf, long ears, headphones turn up on the bot when they do)
# (the cat turned the mouse lavender)
STYLE = {"tiger": 1, "leopard": 1, "cow": 6, "bear": 6, "mouse": 7, "dragon": 1, "walrus": 2, "duck": 2, "meerkat": 1}

FRONT = ("Redraw the character of image 1 as a smooth glossy 3D cartoon render in exactly the rendering style of image 2: no "
         "outlines, soft rounded 3D shapes, smooth soft-touch surfaces, big glossy eyes with white highlights, rosy cheeks, "
         "bright saturated colours, soft studio lighting with a gentle rim light. Keep image 1's animal, face, outfit, "
         "colours, proportions and pose exactly. Do not copy anything from image 2 but its rendering. Full body, centered, "
         "plain light grey background, nothing else.")
SAME = ("Keep exactly the same character: same proportions, same colours, same outfit, same glossy 3D cartoon render "
        "style, same size in the picture. Plain light grey background, full body, centered, nothing else in the picture.")
# state: (the picture it is drawn from, what to draw)
STATES = {
    "side": ("front", ("Full side profile view facing left: the same {desc} walking to the left, one foot stepping forward, "
                      "arms swinging. {same}")),
    "back": ("front", ("The same {desc} seen from behind: back view, facing away from the camera, we see {back}. Standing on "
                      "both feet. {same}")),
    "trapped": ("front", ("The same {desc} looking scared and surprised: big wide eyes, mouth open in a small worried 'o', "
                         "both hands raised up beside its head with palms out, facing the camera. {same}")),
    "cheer": ("front", ("The same {desc} celebrating a win: both arms thrown up high, eyes squeezed shut, a huge open-mouth "
                       "happy grin, facing the camera. {same}")),
    "dizzy": ("front", ("The same {desc} knocked out and dizzy: sitting flat on the ground with its legs out in front, swirly "
                       "spiral eyes, a wobbly open mouth, facing the camera. {same}")),
    # the frames of its moves
    "walk_front_a": ("front", ("The same {desc} walking toward the camera, mid-step: its left foot lifted off the ground and "
                              "stepping forward, its right arm swinging forward and its left arm back, facing the camera. "
                              "{same}")),
    "walk_front_b": ("front", ("The same {desc} walking toward the camera, mid-step: its right foot lifted off the ground and "
                              "stepping forward, its left arm swinging forward and its right arm back, facing the camera. "
                              "{same}")),
    "walk_side_a": ("side", ("The same {desc} in full side profile facing left, walking to the left in a long stride: the "
                            "leg nearest to us reaching far forward, the other leg pushing off far behind, arms swinging "
                            "wide. {same}")),
    "walk_side_b": ("side", ("The same {desc} in full side profile facing left, walking to the left, the passing step: both "
                            "legs close together under the body, the far foot lifted off the ground, arms close to the "
                            "body. {same}")),
    # side on with its feet together: how a hero stands side on, and the picture
    # whose legs swing when it walks side on (hero_atlas.py); walk_side_a and _b
    # came out in the side view's mid-stride and are no longer used
    "side_stand": ("side", ("The same {desc} in full side profile facing left, standing still and upright: both legs "
                           "straight and close together, both feet flat on the ground side by side under its body, arms "
                           "resting at its sides. {same}")),
    "walk_back_a": ("back", ("The same {desc} seen from behind, walking away from the camera, mid-step: its left foot lifted "
                            "off the ground, its right arm swinging forward and its left arm back; we see {back}. {same}")),
    "walk_back_b": ("back", ("The same {desc} seen from behind, walking away from the camera, mid-step: its right foot "
                            "lifted off the ground, its left arm swinging forward and its right arm back; we see {back}. "
                            "{same}")),
    "place": ("front", ("The same {desc} crouching down facing the camera, knees bent, leaning forward, both hands reaching "
                       "down to the ground in front of its feet as if gently setting something down, looking down at "
                       "its hands. {same}")),
    "blink": ("front", ("The same {desc} in exactly the same standing pose and the same place in the picture, with both "
                       "eyes gently closed in a blink and a calm small smile. {same}")),
    # seeds from 8: the first wording let some just walk or point
    "kick_side": ("side", ("The same {desc} in full side profile facing left, doing a big kick: balanced on one leg, the "
                           "other leg swung high forward to the left with the foot raised to the height of its belly, "
                           "arms out for balance, a determined face. {same}")),
    "throw": ("front", ("The same {desc} facing the camera, just after throwing something forward with both hands: both "
                        "arms stretched forward and up above its head, leaning forward, an excited open-mouth face, "
                        "nothing in its hands. {same}")),
    # seeds from 8: "teeth chattering" drew fangs and icicles on some
    "frozen": ("front", ("The same {desc} freezing cold, facing the camera: hugging itself tightly with both arms, "
                         "shoulders hunched up, eyes squeezed shut, mouth closed, shivering, a little frost on its "
                         "head. {same}")),
    "sad": ("front", ("The same {desc} sad after losing, facing the camera: head hanging down, shoulders drooping, arms "
                      "hanging limp, a teary frown. {same}")),
}
# the six the first eight already have from gen_states.py
POSES = ("side", "back", "trapped", "cheer", "dizzy")
MOVES = tuple(s for s in STATES if s not in POSES)

# seeds picked by eye: {hero: {state: seed}}; a picked state without an entry takes seed 7
PICKS: dict[int, dict[str, int]] = {
    # fronts: without the scarf, long ears or sleeves of the style picture;
    # kicks and shivers: redrawn with the second wording of their prompt;
    # standing side on: the cow's first two still stepped
    5: {"frozen": 8},
    7: {"frozen": 8},
    8: {"kick_side": 8},
    9: {"front": 8},
    10: {"kick_side": 9, "side_stand": 9},
    11: {"front": 8, "kick_side": 8},
    12: {"front": 10},
    14: {"front": 7, "kick_side": 8},
    15: {"front": 8},
}

# small changes to a picked render, drawn as an edit of it: {hero: {state: words}}
NO_DAISY = ("Exactly the same picture of the same cartoon cow in the same pose, with the small white daisy flower by "
            "its horn removed: no flower on its head at all. Keep everything else exactly the same: same pose, same "
            "colours, same size, same place in the picture, plain light grey background.")
TOUCHUPS: dict[int, dict[str, str]] = {
    # its other side views have the daisy by the far horn, out of sight
    10: {"side_stand": NO_DAISY},
}


def gemini_front(hero: int) -> Path:
    """Gemini's front view of a bot alone on the heroes' grey, 560 px tall like the references."""
    name = BEASTS[hero - FIRST]
    dest = OUT / f"{hero}_gemini.png"
    if not dest.exists():
        img = Image.open(ART / "beasts" / f"gemini-{name}.webp").convert("RGB")
        w, h = img.width / 3, img.height / 2
        fig = lone(key_out(np.asarray(img.crop((0, 0, round(w), round(h))))))
        k = 560 / fig.height
        fig = fig.resize((round(fig.width * k), 560), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (SIDE, SIDE), (230, 230, 230, 255))
        canvas.alpha_composite(fig, ((SIDE - fig.width) // 2, SIDE - 64 - 560))
        canvas.convert("RGB").save(dest)
    return dest


def picked(hero: int, state: str) -> Path | None:
    """A picked picture: the WebP pick() saves, or a PNG from gen_states.py."""
    return next((p for p in (PICKED / f"{hero}_{state}.webp", PICKED / f"{hero}_{state}.png") if p.exists()), None)


def base(hero: int, state: str) -> Path:
    """The picked picture a state is drawn from."""
    if state == "front" and hero < FIRST:
        return REFS / f"{hero}_front.png"
    path = picked(hero, state)
    if path is None:
        raise SystemExit(f"hero {hero}: pick its {state} first")
    return path


def fronts(heroes: list[int], seed: int) -> None:
    for hero in heroes:
        dest = OUT / f"{hero}_front_s{seed}.png"
        if hero < FIRST or dest.exists():
            continue
        t = time.time()
        klein([gemini_front(hero), REFS / f"{STYLE[BEASTS[hero - FIRST]]}_front.png"], FRONT, dest, SIDE, seed)
        print(f"{dest.name}: {time.time() - t:.0f}s", flush=True)


def states(heroes: list[int], which: list[str], seed: int) -> None:
    for hero in heroes:
        desc, back = HEROES[hero]
        for state in which:
            if hero < FIRST and state in POSES:
                continue
            dest = OUT / f"{hero}_{state}_s{seed}.png"
            if dest.exists():
                continue
            src, words = STATES[state]
            t = time.time()
            klein([base(hero, src)], words.format(desc=desc, back=back, same=SAME), dest, SIDE, seed)
            print(f"{dest.name}: {time.time() - t:.0f}s", flush=True)


def sheet(state: str, seed: int | None) -> None:
    """A contact sheet of a state: a row per hero, every seed rendered, the picture it came from first."""
    cell = 180
    rows = []
    for hero in range(len(HEROES)):
        found = sorted(OUT.glob(f"{hero}_{state}_s[0-9]*.png"), key=lambda p: int(p.stem.split("_s")[-1]))
        if seed is not None:
            found = [p for p in found if p.stem.endswith(f"_s{seed}")]
        if found:
            src = STATES.get(state, ("front", ""))[0]
            first = gemini_front(hero) if state == "front" else base(hero, src)
            rows.append((hero, [first, *found]))
    if not rows:
        raise SystemExit(f"no renders of {state}")
    across = max(len(r) for _, r in rows)
    out = Image.new("RGB", (across * cell, len(rows) * cell), "white")
    for y, (hero, paths) in enumerate(rows):
        for x, p in enumerate(paths):
            out.paste(Image.open(p).convert("RGB").resize((cell, cell)), (x * cell, y * cell))
    dest = OUT / f"sheet_{state}.jpg"
    out.save(dest, quality=85)
    print(dest)


def touchup() -> None:
    for hero, fixes in TOUCHUPS.items():
        for state, words in fixes.items():
            src = OUT / f"{hero}_{state}_s{PICKS.get(hero, {}).get(state, 7)}.png"
            dest = src.with_name(f"{src.stem}_fix.png")
            if dest.exists():
                continue
            t = time.time()
            klein([src], words, dest, SIDE, 7)
            print(f"{dest.name}: {time.time() - t:.0f}s", flush=True)


def pick() -> None:
    PICKED.mkdir(exist_ok=True)
    for path in sorted(OUT.glob("*_s7.png")):
        hero, state = int(path.name.split("_")[0]), path.stem.split("_", 1)[1].rsplit("_s", 1)[0]
        seed = PICKS.get(hero, {}).get(state, 7)
        src = OUT / f"{hero}_{state}_s{seed}.png"
        src = next((p for p in (src.with_name(f"{src.stem}_fix.png"), src) if p.exists()), src)
        if src.exists():
            Image.open(src).convert("RGB").save(PICKED / f"{hero}_{state}.webp", quality=92, method=6)
            # an earlier pick saved PNGs
            (PICKED / f"{hero}_{state}.png").unlink(missing_ok=True)
    print(f"picked into {PICKED.relative_to(ART.parent)}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["fronts", "states", "sheet", "touchup", "pick"])
    ap.add_argument("args", nargs="*")
    ap.add_argument("--states", default=",".join(STATES))
    ap.add_argument("--seed", type=int, help="7 when drawing; every seed in a sheet")
    a = ap.parse_args()
    seed = 7 if a.seed is None else a.seed
    OUT.mkdir(parents=True, exist_ok=True)
    heroes = [int(h) for h in a.args] if a.what in ("fronts", "states") and a.args else list(range(len(HEROES)))
    if a.what == "fronts":
        fronts(heroes, seed)
    elif a.what == "states":
        states(heroes, a.states.split(","), seed)
    elif a.what == "sheet":
        sheet(a.args[0], a.seed)
    elif a.what == "touchup":
        touchup()
    else:
        pick()


if __name__ == "__main__":
    main()
