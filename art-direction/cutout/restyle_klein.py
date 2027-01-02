"""Redraws Gemini's sheets in the game's first style with FLUX.2 klein 4B on the
MSI laptop's ComfyUI: bosses as the glossy 3D toys of the heroes,
bombs and planes as the 3D item icons, scenery as the flat ink-outlined vector
blocks of the first maps. Each cell is redrawn on its own from Gemini's cell
(pose, layout) and a style picture, then the cells go back into a sheet with the
same grid, so gemini_atlas.py cuts it as before.

    # tunnel to the laptop first: ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79
    python3 art-direction/cutout/restyle_klein.py render [SHEET...] [--cells 0,3] [--seed 7]
    python3 art-direction/cutout/restyle_klein.py pack [SHEET...]   # writes <dir>/klein-<file>.webp

Needs numpy and Pillow. Cells go to art-direction/build/klein/out/<sheet>/<n>_s<seed>.png;
ones already there are skipped. `pack` takes the seed in PICKS, else the
lowest seed rendered. Style pictures: art-direction/build/klein/style/.
"""

import argparse
import json
import os
import time
import urllib.parse
import urllib.request
import uuid
from pathlib import Path

from PIL import Image, ImageFilter

ART = Path(__file__).resolve().parents[1]
BUILD = ART / "build" / "klein"
URL = os.environ.get("COMFY_URL", "http://127.0.0.1:8188")

BACK = ("The background is one perfectly uniform flat magenta colour (#FF00FF) from edge to edge, like the background of "
        "image 2: no gradient, no vignette, no lighting on it, no shadow, no floor, no text.")
# Characters from words alone: a hero as a style picture leaks into them (a tiger
# walking side-on took the fox's scarf and tail). Their background comes out as a
# studio gradient, so `pack` cuts them out with macOS Vision.
TOY = ("Redraw this {subject} as a 3D cartoon character render: a cute chibi vinyl toy figure like a premium designer toy, "
       "soft rounded shapes, smooth matte clay-like plastic and soft fabric materials, soft studio lighting from the upper "
       "left, gentle glossy highlights, rich saturated colours, no outlines, not a drawing. Keep exactly the same animal, "
       "outfit, colours, pose, facing direction and expression, at the same size and position in the frame. "
       "Keep the flat magenta background.")
ICON = ("Redraw the {subject} from image 1 as a glossy 3D game icon in exactly the rendering style of image 2: chunky "
        "rounded shapes, smooth glossy plastic materials, soft studio lighting from the upper left, bright saturated "
        "colours, a crisp dark outline. Keep the same object, shape, colours and orientation as image 1, at the same size "
        "and position in the frame. Keep the flat magenta background, no shadow, no text.")
FLAT = ("Redraw the {subject} from image 1 in the flat vector cartoon style of the game blocks in image 2: solid flat "
        "colours, a very thick dark ink outline around every shape, simple bold shapes, no texture and no fine detail. "
        "Keep the same object, shape, layout and colours as image 1, only brighter and cleaner. Keep the flat magenta "
        "background.")

# The lake's raft was too busy even redrawn (nets, rope bows, frog statues, ripples):
# its cells are made from words alone, so only what is named is drawn.
TILE = ("A single game tile, centred, seen straight from the front and a little above so that its top face and its front "
        "face show, no side faces, not isometric: {subject}. Flat vector cartoon game sprite: flat solid colours, one "
        "lighter top face and one darker front face, a very thick dark ink outline, simple bold shapes, almost no detail, "
        "no texture, no ripples, no gradients. Flat magenta background.")
THING = ("A single small game sticker, centred, seen from directly above: {subject}. Flat vector cartoon: flat solid "
         "colours, a thick dark ink outline, simple bold shapes, almost no detail, no texture. Flat magenta background.")
TUB = "a square wooden tub full of flat light-blue water, {}; plain brown wooden sides"
LAKE = [
    TILE.format(subject=TUB.format("with one big green lily pad and one white water lily on the water")),
    TILE.format(subject=TUB.format("with two green lily pads on the water")),
    # not tall reeds: block() would take them for the body and squeeze the tub
    TILE.format(subject=TUB.format("with one green lily pad and one big pink water lily on the water")),
    TILE.format(subject="a square wicker hamper box with straight vertical sides, as wide at the bottom as at the top, and a "
                        "flat lid: plain tan colour with three darker horizontal woven bands"),
    TILE.format(subject="a square green wooden crate: three horizontal planks with one diagonal brace"),
    THING.format(subject="one small round green lily pad with a notch"),
    THING.format(subject="a small flat coil of brown rope"),
    THING.format(subject="a small red and white fishing float"),
    THING.format(subject="a small blue dragonfly with four plain pale wings"),
]

# The maps' bot heroes were here too, as vinyl toys; they looked like plastic next
# to the first eight heroes and are drawn by klein_heroes.py now.
# The meadow had only blocks drawn in code, flat next to the jungle's, the lake's and
# the desert's: its sheet is drawn from words, as the lake's, with more depth (shaded
# faces, a tall front) than the lake's flat colours.
TILE25 = ("A single chunky game block, centred, seen straight from the front and a little above so that its top face and "
          "its tall front face both show, no side faces, not isometric: {subject}. A cartoon game sprite with depth: bold "
          "simple shapes, a thick dark ink outline, soft cel shading with one highlight and one shadow tone on each face, "
          "the top face lighter and the front face darker, a soft shadow under the top edge. Flat magenta background.")
MEADOW = [
    TILE25.format(subject="a square block of neatly trimmed round-edged green hedge with a few small white daisies"),
    TILE25.format(subject="a square block of neatly trimmed round-edged green hedge with a few small yellow flowers"),
    TILE25.format(subject="a square block of grey stone with rounded edges and a tuft of green grass on top"),
    # seeds from 12: the first wording showed hardly any lid, flat next to the bales,
    # and "a lighter square" made it a cream tray
    TILE25.format(subject="a sturdy square wooden crate whose big flat lid of lighter orange-brown wooden planks shows "
                          "clearly on top, as deep as the front is tall: warm orange-brown planks, a darker wooden frame "
                          "round each face, a diagonal brace on the front, small metal corner brackets"),
    TILE25.format(subject="a square bale of golden straw tied with two brown ropes"),
    THING.format(subject="three small white daisies with yellow centres"),
    THING.format(subject="a small tuft of green grass"),
    THING.format(subject="a small red mushroom with white dots"),
    THING.format(subject="two small round grey pebbles"),
]

# The frost and the volcano were code-drawn blocks too, as flat. The workshop's blocks
# are put together from flat faces now (faces.py): whole blocks came out lumpy.
FROST = [
    TILE25.format(subject="a square block of clear pale-blue ice with rounded edges and a little snow on top"),
    TILE25.format(subject="a square block of packed white snow with rounded edges and a few small icicles on the front"),
    TILE25.format(subject="a square block of deep blue ice with a white crack and a cap of snow on top"),
    TILE25.format(subject="a square gift box wrapped in red paper with a wide white ribbon and a bow on top"),
    TILE25.format(subject="a sturdy square wooden crate of pale blue-grey planks with a thick layer of snow on its lid"),
    THING.format(subject="a small round pile of white snow"),
    THING.format(subject="a small light-blue snowflake"),
    THING.format(subject="a small brown pine cone"),
    THING.format(subject="a small blue-white ice crystal"),
]
LAVA = [
    TILE25.format(subject="a square block of dark basalt rock with glowing orange lava cracks running across it"),
    TILE25.format(subject="a square block of dark volcanic rock with a small glowing pool of lava on its top"),
    TILE25.format(subject="a square block of dark grey stone with a few red crystals growing on top"),
    TILE25.format(subject="a square wooden mine crate with iron corners, full to the top with glowing orange ore"),
    TILE25.format(subject="a square rusty iron crate with rivets and a yellow flame symbol on the front"),
    THING.format(subject="a small glowing orange ember stone"),
    THING.format(subject="a small pile of grey ash"),
    THING.format(subject="two small dark pebbles"),
    THING.format(subject="a small orange crystal"),
]

# sheet: (picture under art-direction/, columns, rows, prompt, style picture, subject);
# a list of prompts, one a cell, instead draws each cell from its words alone
SHEETS = {
    "boss": ("boss/gemini-boss.webp", 3, 3, TOY, None, "giant turtle boss monster"),
    "crab": ("boss/gemini-crab.webp", 3, 3, TOY, None, "giant ice crab boss monster"),
    "leopard-boss": ("boss/gemini-leopard.webp", 3, 3, TOY, None, "big leopard boss monster"),
    "bombs": ("bombs/gemini-bombs.webp", 3, 2, ICON, "items", "bomb"),
    "planes-1": ("planes/gemini-1.webp", 3, 2, ICON, "items", "toy airplane seen from directly above, nose pointing right,"),
    "planes-2": ("planes/gemini-2.webp", 3, 2, ICON, "items", "toy airplane seen from directly above, nose pointing right,"),
    "jungle": ("jungle/gemini-jungle.webp", 3, 3, FLAT, "tiles", "game tile"),
    "lake": ("lake/gemini-lake.webp", 3, 3, None, None, LAKE),
    # no Gemini picture: pack() names it klein-meadow.webp all the same
    "meadow": ("meadow/gemini-meadow.webp", 3, 3, None, None, MEADOW),
    "frost": ("frost/gemini-frost.webp", 3, 3, None, None, FROST),
    "lava": ("lava/gemini-lava.webp", 3, 3, None, None, LAVA),
    "desert": ("desert/gemini-desert.webp", 3, 3, FLAT, "tiles", "game tile"),
}
# The page behind the board, every map alike: since the game has no frame of its
# own, the board and the HUD cards stand right on it. A soft 3D cartoon diorama, like
# the heroes, a few big things along the left and right edges (the board covers the
# middle) and a calm open middle. The flat vector ones before looked plain next to the
# 3D heroes; Gemini's painted ones were too busy. Made from words alone.
BACKDROP = ("A wide 16:9 background for a cute casual 3D party game, seen from high above at about 60 degrees, the ground "
            "filling the whole picture, no horizon, no sky. A soft stylized 3D cartoon diorama render like a polished "
            "mobile game: smooth rounded chunky shapes, soft shadows and gentle ambient occlusion, warm soft sunlight from "
            "the upper left, rich but gentle colours. A few large things, mostly along the left and right edges and in the "
            "corners: {scene}. The whole middle is calm and open: only {middle} with a soft subtle texture. No people, "
            "animals, faces, bombs, coins, items, board grid, frames, text or logos.")
# The raft map's own: the middle of a lake of water lilies, no shore, painted after two
# concept pictures the user picked (an anime film background: mirror-still emerald
# water, beams of light, fireflies), described in words, not fed to klein: they are
# another artist's work.
LAGOON = ("A wide 16:9 background painting for a cute casual game, seen from high above, looking straight down at the "
          "middle of a wide lake of water lilies: no shore, no land, no trees, the water fills the whole picture edge to "
          "edge. Deep dark emerald green water as still as a mirror, clear and calm, with faint reflections; many groups "
          "of round lily pads with pink and white water lilies floating all round the edges and corners, a few lily pads "
          "further in; no beams of light, no sunlight; many tiny glowing fireflies, cyan and warm yellow, over the water. "
          "The whole middle is open, calm, mirror-like water. A lush hand-painted anime film background at dusk, rich "
          "dark emerald and deep teal colours, darker toward the corners, a soft glow only from the fireflies. No people, "
          "animals, boats, land, text, frames or logos.")
# The hippo's swamp, the same lake at night as LAGOON, a wilder corner of it.
SWAMP = ("A wide 16:9 background painting for a cute casual game, seen from high above, looking straight down at the "
         "middle of a wild swamp lake at dusk: no shore, no land, no trees, the water fills the whole picture edge to "
         "edge. Deep dark emerald green water as still as a mirror, clear and calm, with faint reflections; clumps of "
         "tall reeds and a few round mossy grey stones poking out of the water along the edges and in the corners, "
         "groups of round lily pads with pink and white water lilies among them; no beams of light, no sunlight; many "
         "tiny glowing fireflies, cyan and warm yellow, over the water. The whole middle is open, calm, mirror-like "
         "water. A lush hand-painted anime film background at dusk, rich dark emerald and deep teal colours, darker "
         "toward the corners, a soft glow only from the fireflies. No people, animals, boats, land, text, frames or "
         "logos.")
OWN_PROMPT = {"08-ho-hoa-sung": LAGOON, "12-dam-ha-ma": SWAMP}
# {map file: (what is round the edges, what fills the middle)}
SCENES = {
    "01-dong-co-nang": (("a few round green bushes and small round trees, a low wooden fence along part of the edge, "
                         "a sandy path, a few clusters of tiny flowers"), "soft green grass"),
    "02-ho-bang": ("snowy banks with a few round snow-covered fir trees and some rounded snowy rocks", "smooth pale blue ice"),
    "03-xuong-banh-rang": ("a few big flat brass gears, copper pipes running along the edges, one wooden workbench",
                           "a plain warm grey-beige floor"),
    "04-hang-nui-lua": ("big rounded dark basalt rocks along the edges, a thin glowing orange lava stream at the very edge",
                        "plain dark grey-brown stone"),
    "05-cang-bang-troi": ("a few small rounded icebergs and flat ice floes, a wooden pier on one side, one small boat",
                          "calm deep blue water"),
    "06-rung-ram": ("big simple broad jungle leaves and ferns round the edges, a few hanging vines", "soft dark green moss"),
    "07-den-rung-co": ("a few broken grey-beige stone columns and fallen stone blocks, a little moss",
                       "plain grey-beige stone paving"),
    # the raft of bamboo poles on emerald water, like the board
    "08-ho-hoa-sung": (("a few groups of round green lily pads with pink and white water lilies, two small rafts of "
                        "bamboo poles tied with rope, clumps of reeds in the corners"),
                       "calm clear bright emerald green water, a little lighter near the banks"),
    "09-sa-mac-xuong-rong": ("a few tall green cacti, rounded orange mesa rocks, a couple of white bones",
                             "pale smooth sand"),
    "10-doi-chuot-chui": (("a few low grassy hills, a few round molehills of brown earth, round bushes, small clusters "
                           "of tiny flowers, a short wooden fence"), "soft green grass"),
    "11-xuong-len-day-cot": (("a few big flat brass gears and cogs, two big wind-up keys lying on the floor, copper pipes "
                              "along the edges, one wooden crate of springs"), "a plain warm grey-beige floor"),
    "12-dam-ha-ma": (("muddy banks with clumps of reeds in the corners, a few groups of lily pads with pink water lilies, "
                      "a few rounded grey stones"), "calm muddy green water"),
    "13-thung-lung-sa-ngu": ("tall rounded orange canyon rocks along the edges, a few small cacti, small sand dunes",
                             "pale smooth sand"),
    "24-nong-trai": (("a winding brown dirt path, neat rows of green crops and golden wheat in dark soil beds, a few big round hay bales, a "
                      "low wooden rail fence along part of the edge, a few round apple trees, a corner of a red barn roof"),
                     "soft fresh green grass"),
}


def backdrops(only: list[str] | None, seed: int) -> None:
    """Draws the backdrops of the maps in SCENES (those starting with `only`)."""
    out = BUILD / "backdrops"
    out.mkdir(parents=True, exist_ok=True)
    for stem, (scene, middle) in SCENES.items():
        if only and not any(stem.startswith(o) for o in only):
            continue
        dest = out / f"{stem}_s{seed}.png"
        if dest.exists():
            continue
        t = time.time()
        klein_wide([], OWN_PROMPT.get(stem) or BACKDROP.format(scene=scene, middle=middle), dest, seed)
        print(f"backdrop {stem} s{seed}: {time.time() - t:.0f}s", flush=True)


def pack_backdrops(only: list[str] | None = None) -> None:
    """The seed in PICKS, else the lowest, of each (those starting with `only`) into
    art-direction/backdrops/, under 600 KB."""
    dest = ART / "backdrops"
    for stem in SCENES:
        if only and not any(stem.startswith(o) for o in only):
            continue
        seed = PICKS.get("backdrops", {}).get(stem)
        found = sorted((BUILD / "backdrops").glob(f"{stem}_s[0-9]*.png"), key=lambda p: int(p.stem.split("_s")[1]))
        pick = BUILD / "backdrops" / f"{stem}_s{seed}.png" if seed is not None else found[0]
        img = Image.open(pick).convert("RGB")
        img = img.crop((0, 4, 1920, 1084))
        for quality in range(90, 50, -4):
            img.save(dest / f"{stem}.webp", quality=quality, method=6)
            if (dest / f"{stem}.webp").stat().st_size <= 600_000:
                break
        print(f"art-direction/backdrops/{stem}.webp: quality {quality}, {(dest / f'{stem}.webp').stat().st_size // 1000} KB")


# What a cell's redraw lost and has to be told about: {sheet or folder: {cell: words
# after the subject}}. Redraws with a note are seed 8 in PICKS.
DIZZY = ", sitting on the floor and dizzy, with big black-and-white spiral swirl eyes,"
NOTES = {
    "boss": {5: DIZZY},
}

# seeds picked by eye for cells whose first render was off: {sheet: {cell: seed}}
PICKS: dict[str, dict] = {
    # dizzy: seed 8 with the spiral eyes NOTES asks for
    **{name: {5: 8} for name in ("boss", "crab", "leopard-boss")},
    # straight-sided tubs and crates; the lily pad and the rope of seed 7
    "lake": {0: 8, 1: 8, 2: 8, 3: 7, 4: 8, 5: 7, 6: 7, 7: 8, 8: 8},
    # the crate with its wooden lid showing
    "meadow": {3: 12},
    # dark open water at dusk, lilies down both sides, no sunlight
    "backdrops": {"08-ho-hoa-sung": 50, "12-dam-ha-ma": 60, "24-nong-trai": 9},
}


def post(path: str, data: bytes, headers: dict | None = None) -> dict:
    req = urllib.request.Request(URL + path, data=data, headers=headers or {})
    with urllib.request.urlopen(req, timeout=120) as r:
        return json.loads(r.read())


def upload(path: Path) -> str:
    """Into ComfyUI's input folder, under a name of its own."""
    name = f"bb_{uuid.uuid4().hex[:10]}_{path.name}"
    boundary = uuid.uuid4().hex
    body = (f'--{boundary}\r\nContent-Disposition: form-data; name="image"; filename="{name}"\r\n'
            f"Content-Type: image/png\r\n\r\n").encode() + path.read_bytes() + \
        f'\r\n--{boundary}\r\nContent-Disposition: form-data; name="overwrite"\r\n\r\ntrue\r\n--{boundary}--\r\n'.encode()
    return post("/upload/image", body, {"Content-Type": f"multipart/form-data; boundary={boundary}"})["name"]


def workflow(refs: list[str], prompt: str, side: int | tuple[int, int], seed: int) -> dict:
    """klein edit: the first reference at the output's size, the others at 1 MP."""
    w, h = side if isinstance(side, tuple) else (side, side)
    g = {
        "unet": {"class_type": "UNETLoader", "inputs": {"unet_name": "flux-2-klein-4b.safetensors", "weight_dtype": "fp8_e4m3fn"}},
        "clip": {"class_type": "CLIPLoader", "inputs": {"clip_name": "qwen_3_4b.safetensors", "type": "flux2", "device": "default"}},
        "vae": {"class_type": "VAELoader", "inputs": {"vae_name": "flux2-vae.safetensors"}},
        "txt": {"class_type": "CLIPTextEncode", "inputs": {"text": prompt, "clip": ["clip", 0]}},
    }
    cond = ["txt", 0]
    for i, name in enumerate(refs):
        mp = w * h / 1e6 if i == 0 else 1.0
        g[f"load{i}"] = {"class_type": "LoadImage", "inputs": {"image": name}}
        g[f"scale{i}"] = {"class_type": "ImageScaleToTotalPixels",
                          "inputs": {"image": [f"load{i}", 0], "upscale_method": "lanczos", "megapixels": round(mp, 4), "resolution_steps": 16}}
        g[f"enc{i}"] = {"class_type": "VAEEncode", "inputs": {"pixels": [f"scale{i}", 0], "vae": ["vae", 0]}}
        g[f"ref{i}"] = {"class_type": "ReferenceLatent", "inputs": {"conditioning": cond, "latent": [f"enc{i}", 0]}}
        cond = [f"ref{i}", 0]
    g.update({
        "guider": {"class_type": "BasicGuider", "inputs": {"model": ["unet", 0], "conditioning": cond}},
        "latent": {"class_type": "EmptyFlux2LatentImage", "inputs": {"width": w, "height": h, "batch_size": 1}},
        "sigmas": {"class_type": "Flux2Scheduler", "inputs": {"steps": 4, "width": w, "height": h}},
        "sampler": {"class_type": "KSamplerSelect", "inputs": {"sampler_name": "euler"}},
        "noise": {"class_type": "RandomNoise", "inputs": {"noise_seed": seed}},
        "sample": {"class_type": "SamplerCustomAdvanced", "inputs": {"noise": ["noise", 0], "guider": ["guider", 0], "sampler": ["sampler", 0],
                                                                    "sigmas": ["sigmas", 0], "latent_image": ["latent", 0]}},
        "decode": {"class_type": "VAEDecode", "inputs": {"samples": ["sample", 0], "vae": ["vae", 0]}},
        "save": {"class_type": "SaveImage", "inputs": {"images": ["decode", 0], "filename_prefix": "boom/klein"}},
    })
    return g


def klein_wide(images: list[Path], prompt: str, out: Path, seed: int) -> None:
    """A 1920x1088 picture."""
    klein(images, prompt, out, (1920, 1088), seed)


def klein(images: list[Path], prompt: str, out: Path, side: int | tuple[int, int], seed: int) -> None:
    refs = [upload(p) for p in images]
    body = json.dumps({"prompt": workflow(refs, prompt, side, seed), "client_id": "boom"}).encode()
    pid = post("/prompt", body, {"Content-Type": "application/json"})["prompt_id"]
    while True:
        with urllib.request.urlopen(f"{URL}/history/{pid}", timeout=60) as r:
            hist = json.loads(r.read())
        if pid in hist:
            status = hist[pid].get("status", {})
            if status.get("status_str") == "error":
                raise RuntimeError(json.dumps(status.get("messages", []))[:2000])
            imgs = [im for o in hist[pid]["outputs"].values() for im in o.get("images", [])]
            if imgs:
                break
        time.sleep(0.5)
    q = urllib.parse.urlencode({k: imgs[0][k] for k in ("filename", "subfolder", "type")})
    with urllib.request.urlopen(f"{URL}/view?{q}", timeout=120) as r:
        out.write_bytes(r.read())


def cells(sheet: str) -> tuple[Image.Image | None, int, int, int]:
    """The Gemini sheet, its grid, and the side its cells are redrawn at. A sheet
    drawn from words alone may have no Gemini picture."""
    path, cols, rows, *_ = SHEETS[sheet]
    if not (ART / path).exists():
        return None, cols, rows, 640
    img = Image.open(ART / path).convert("RGB")
    # the game shows them 128 to 320 px wide: 640 keeps the detail and is quicker
    side = min(round(min(img.width / cols, img.height / rows) / 16) * 16, 640)
    return img, cols, rows, side


def render(sheets: list[str], only: list[int] | None, seed: int) -> None:
    for sheet in sheets:
        img, cols, rows, side = cells(sheet)
        _, _, _, prompt, style, subject = SHEETS[sheet]
        out = BUILD / "out" / sheet
        out.mkdir(parents=True, exist_ok=True)
        for n in only if only is not None else range(cols * rows):
            dest = out / f"{n}_s{seed}.png"
            if dest.exists():
                continue
            src = out / f"{n}_src.png"
            if img is not None:
                w, h = img.width / cols, img.height / rows
                x, y = n % cols, n // cols
                box = (round(x * w), round(y * h), round((x + 1) * w), round((y + 1) * h))
                img.crop(box).resize((side, side), Image.Resampling.LANCZOS).save(src)
            t = time.time()
            if isinstance(subject, list):
                klein([], subject[n], dest, side, seed)
            else:
                refs = [src] + ([BUILD / "style" / f"{style}.png"] if style else [])
                note = NOTES.get(sheet, {}).get(n) or NOTES.get(Path(SHEETS[sheet][0]).parent.name, {}).get(n, "")
                klein(refs, prompt.format(subject=subject + note), dest, side, seed)
            print(f"{sheet} {n} s{seed}: {time.time() - t:.0f}s", flush=True)


def on_magenta(path: Path, side: int) -> Image.Image:
    """The subject cut out with macOS Vision and put on flat magenta, for
    gemini_atlas.py to key out as it does Gemini's sheets."""
    import numpy as np
    from hero_atlas import foreground_mask

    rgb = np.asarray(Image.open(path).convert("RGB"), np.float32)
    a = np.asarray(Image.fromarray(foreground_mask(path)).filter(ImageFilter.MinFilter(3)), np.float32)[..., None] / 255
    out = rgb * a + np.array([255, 0, 255], np.float32) * (1 - a)
    return Image.fromarray(out.astype(np.uint8)).resize((side, side), Image.Resampling.LANCZOS)


def pack(sheets: list[str]) -> None:
    for sheet in sheets:
        path, cols, rows, *_ = SHEETS[sheet]
        _, _, _, side = cells(sheet)
        out = BUILD / "out" / sheet
        atlas = Image.new("RGB", (cols * side, rows * side), (255, 0, 255))
        for n in range(cols * rows):
            seed = PICKS.get(sheet, {}).get(n)
            found = sorted(out.glob(f"{n}_s[0-9]*.png"), key=lambda p: int(p.stem.split("_s")[1]))
            pick = out / f"{n}_s{seed}.png" if seed is not None else (found[0] if found else None)
            if pick is None or not pick.exists():
                raise SystemExit(f"{sheet}: no render for cell {n}")
            cell = Image.open(pick).convert("RGB").resize((side, side), Image.Resampling.LANCZOS)
            if SHEETS[sheet][3] is not FLAT:
                cell = on_magenta(pick, side)
            atlas.paste(cell, (n % cols * side, n // cols * side))
        dest = ART / Path(path).parent / Path(path).name.replace("gemini-", "klein-")
        dest.parent.mkdir(exist_ok=True)
        atlas.save(dest, quality=92, method=6)
        print(f"{dest.relative_to(ART.parent)}: {atlas.width}x{atlas.height}, {dest.stat().st_size // 1024} KB")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["render", "pack", "backdrops", "pack-backdrops"])
    ap.add_argument("sheets", nargs="*")
    ap.add_argument("--cells", help="only these cells, e.g. 0,3")
    ap.add_argument("--seed", type=int, default=7)
    args = ap.parse_args()
    sheets = args.sheets or list(SHEETS)
    if args.what == "backdrops":
        backdrops(args.sheets, args.seed)
    elif args.what == "pack-backdrops":
        pack_backdrops(args.sheets)
    elif args.what == "render":
        render(sheets, [int(c) for c in args.cells.split(",")] if args.cells else None, args.seed)
    else:
        pack(sheets)


if __name__ == "__main__":
    main()
