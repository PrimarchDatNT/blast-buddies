"""Redraws Gemini's sheets in the game's first style with FLUX.2 klein 4B on the
MSI laptop's ComfyUI: characters and bosses as the glossy 3D toys of the heroes,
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

# sheet: (picture under art-direction/, columns, rows, prompt, style picture, subject)
SHEETS = {
    "tiger": ("beasts/gemini-tiger.webp", 3, 2, TOY, None, "tiger cub in a dark vest"),
    "leopard": ("beasts/gemini-leopard.webp", 3, 2, TOY, None, "leopard cub with a red headband and a green shirt"),
    "cow": ("beasts/gemini-cow.webp", 3, 2, TOY, None, "cow with a red neckerchief and a bell"),
    "bear": ("beasts/gemini-bear.webp", 3, 2, TOY, None, "polar bear cub in an orange beanie and a blue puffer vest"),
    "mouse": ("beasts/gemini-mouse.webp", 3, 2, TOY, None, "mouse aviator with goggles and a green jacket"),
    "dragon": ("beasts/gemini-dragon.webp", 3, 2, TOY, None, "baby red dragon"),
    "walrus": ("beasts/gemini-walrus.webp", 3, 2, TOY, None, "walrus sea captain in a red coat and a white cap"),
    "duck": ("beasts/gemini-duck.webp", 3, 2, TOY, None, "mallard duck"),
    "meerkat": ("beasts/gemini-meerkat.webp", 3, 2, TOY, None, "meerkat in a cowboy hat and a poncho"),
    "boss": ("boss/gemini-boss.webp", 3, 3, TOY, None, "giant turtle boss monster"),
    "crab": ("boss/gemini-crab.webp", 3, 3, TOY, None, "giant ice crab boss monster"),
    "leopard-boss": ("boss/gemini-leopard.webp", 3, 3, TOY, None, "big leopard boss monster"),
    "bombs": ("bombs/gemini-bombs.webp", 3, 2, ICON, "items", "bomb"),
    "planes-1": ("planes/gemini-1.webp", 3, 2, ICON, "items", "toy airplane seen from directly above, nose pointing right,"),
    "planes-2": ("planes/gemini-2.webp", 3, 2, ICON, "items", "toy airplane seen from directly above, nose pointing right,"),
    "jungle": ("jungle/gemini-jungle.webp", 3, 3, FLAT, "tiles", "game tile"),
    "lake": ("lake/gemini-lake.webp", 3, 3, FLAT, "tiles", "game tile"),
    "desert": ("desert/gemini-desert.webp", 3, 3, FLAT, "tiles", "game tile"),
}
# The page behind the board (PROMPTS-BACKDROPS.md). Gemini's ones already are the
# soft 3D scenery the prompt asks for, and klein washed their colours out when
# redrawing them, so they stay; the missing ones are made from their scene with
# Gemini's desert as the style picture.
NEW_BACKDROP = ("Image 1 is the finished backdrop of another map of the same game: it is the style reference. Match its "
                "rendering, camera, softness, calm low contrast and the way details sit along the edges around an empty "
                "middle, but show a completely different place, with nothing copied from it. A wide 16:9 landscape seen from "
                "high above, about 60 degrees down, the ground filling the whole picture, no horizon, no sky. SCENE: {scene}. "
                "All details sit along the four edges and in the corners, spread evenly; the middle two thirds are empty: "
                "only {middle}, with no objects at all. Soft hazy light, gently muted colours, low contrast, no thick "
                "outlines. No people, animals, faces, bombs, coins, gems, items, board grid, frames, text or logos.")
BACKDROP_STYLE = ART / "backdrops" / "09-sa-mac-xuong-rong.webp"


def backdrop_scenes() -> dict[str, tuple[str, str]]:
    """{file stem: (scene, middle)} from PROMPTS-BACKDROPS.md."""
    import re

    text = (ART / "PROMPTS-BACKDROPS.md").read_text(encoding="utf-8")
    out = {}
    for num, body in re.findall(r"^### (\d\d) .*?\n(.*?)(?=^### |\Z)", text, re.DOTALL | re.MULTILINE):
        scene = re.search(r"CẢNH: `(.*?)`", body).group(1)
        middle = re.search(r"PHẦN GIỮA: `(.*?)`", body).group(1)
        stem = next(m.stem for m in (ART.parent / "maps").glob(f"{num}-*.txt"))
        out[stem] = (scene, middle)
    return out


def backdrops(only: list[str] | None, seed: int) -> None:
    """Makes the backdrops art-direction/backdrops/ has none of yet."""
    out = BUILD / "backdrops"
    out.mkdir(parents=True, exist_ok=True)
    style = out / "style.png"
    Image.open(BACKDROP_STYLE).convert("RGB").resize((1920, 1088), Image.Resampling.LANCZOS).save(style)
    have = {p.stem for p in (ART / "backdrops").glob("*.webp")}
    for stem, (scene, middle) in sorted(backdrop_scenes().items()):
        if stem in have or only and not any(stem.startswith(o) for o in only):
            continue
        dest = out / f"{stem}_s{seed}.png"
        if dest.exists():
            continue
        t = time.time()
        klein_wide([style], NEW_BACKDROP.format(scene=scene, middle=middle), dest, seed)
        print(f"backdrop {stem} s{seed}: {time.time() - t:.0f}s", flush=True)


def pack_backdrops() -> None:
    """The lowest seed of each into art-direction/backdrops/, under 600 KB."""
    dest = ART / "backdrops"
    for stem in sorted({p.stem.split("_s")[0] for p in (BUILD / "backdrops").glob("*_s[0-9]*.png")}):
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
    "beasts": {5: DIZZY},
    "boss": {5: DIZZY},
    "mouse": {2: " with grey fur, seen from directly behind: its back, its tail and the back of its head, no face visible,"},
}

# seeds picked by eye for cells whose first render was off: {sheet: {cell: seed}}
BEASTS = ("tiger", "leopard", "cow", "bear", "mouse", "dragon", "walrus", "duck", "meerkat")
PICKS: dict[str, dict] = {
    # dizzy: seed 8 with the spiral eyes NOTES asks for
    **{name: {5: 8} for name in BEASTS + ("boss", "crab", "leopard-boss")},
    "mouse": {2: 9, 5: 8},
    # 02 seed 8 took cacti and red rocks from the desert style picture
    "backdrops": {"02-ho-bang": 7, "03-xuong-banh-rang": 8, "04-hang-nui-lua": 7, "05-cang-bang-troi": 7, "06-rung-ram": 7},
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
        "unet": {"class_type": "UNETLoader", "inputs": {"unet_name": "flux-2-klein-4b-fp8.safetensors", "weight_dtype": "default"}},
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


def cells(sheet: str) -> tuple[Image.Image, int, int, int]:
    """The Gemini sheet, its grid, and the side its cells are redrawn at."""
    path, cols, rows, *_ = SHEETS[sheet]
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
        w, h = img.width / cols, img.height / rows
        for n in only if only is not None else range(cols * rows):
            dest = out / f"{n}_s{seed}.png"
            if dest.exists():
                continue
            x, y = n % cols, n // cols
            src = out / f"{n}_src.png"
            img.crop((round(x * w), round(y * h), round((x + 1) * w), round((y + 1) * h))).resize((side, side), Image.Resampling.LANCZOS).save(src)
            t = time.time()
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
        pack_backdrops()
    elif args.what == "render":
        render(sheets, [int(c) for c in args.cells.split(",")] if args.cells else None, args.seed)
    else:
        pack(sheets)


if __name__ == "__main__":
    main()
