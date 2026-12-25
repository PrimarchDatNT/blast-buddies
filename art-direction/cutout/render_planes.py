"""Renders bomber planes as glossy toys, straight from code: signed distance
shapes, ray marched from above. Needs numpy and Pillow, any OS, ~10 s a plane.

    python3 art-direction/cutout/render_planes.py [carrot ladybug ...]

Writes art-direction/planes/<name>.png (transparent, nose to the right); then run
gemini_atlas.py. x runs to the nose, y across the wings, z up to the camera.
Everything is mirrored about y = 0, so shapes are given for one side only.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

OUT = Path(__file__).resolve().parents[1] / "planes"
SIDE = 1024
SPAN = 1.12  # half the width of the picture, in model units
OUTLINE = (52, 33, 30)


def rgb(h: str) -> np.ndarray:
    return np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)], np.float32) / 255


def ell(p, c, r):
    """An ellipsoid (a bound, good enough to march)."""
    q = [(p[i] - c[i]) for i in range(3)]
    k0 = np.sqrt(sum((q[i] / r[i]) ** 2 for i in range(3)))
    k1 = np.sqrt(sum((q[i] / r[i] ** 2) ** 2 for i in range(3)))
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def cap(p, a, b, ra, rb, flat=1.0):
    """A stretch from a to b, radius ra to rb, squashed to `flat` of its height."""
    d = [b[i] - a[i] for i in range(3)]
    t = np.clip(sum((p[i] - a[i]) * d[i] for i in range(3)) / sum(x * x for x in d), 0, 1)
    q = [p[i] - a[i] - t * d[i] for i in range(3)]
    return (np.sqrt(q[0] ** 2 + q[1] ** 2 + (q[2] / flat) ** 2) - (ra + (rb - ra) * t)) * min(flat, 1.0)


def eyes(p, x, y, z, r):
    """A white eye, its pupil looking forward and a glint."""
    n = (0.35, 0.18, 0.9)
    at = lambda k, dx=0.0, dy=0.0: (x + n[0] * k + dx, y + n[1] * k + dy, z + n[2] * k)
    return [(ell(p, (x, y, z), (r, r, r)), "#fffdf8", 0.9),
            (ell(p, at(r * 0.42), (r * 0.72,) * 3), "#2a1c1a", 1.0),
            (ell(p, at(r * 0.95, -r * 0.18, -r * 0.2), (r * 0.27,) * 3), "#ffffff", 0.2)]


def carrot(p):
    x, y, _ = p
    body = cap(p, (-0.36, 0, 0), (0.70, 0, 0), 0.33, 0.15)
    rings = np.abs(((x + 0.45) / 0.235) % 1 - 0.5) > 0.44
    leaves = np.minimum.reduce([cap(p, (-0.62, 0, 0.05), (-0.98, 0, 0.12), 0.075, 0.035),
                                cap(p, (-0.62, 0.03, 0.03), (-0.93, 0.21, 0.06), 0.075, 0.035),
                                cap(p, (-0.60, 0.06, 0.0), (-0.78, 0.36, 0.0), 0.07, 0.032)])
    return [(body, np.where(rings[..., None], rgb("#d95f12"), rgb("#ff8a1f")), 1.0),
            (cap(p, (0.10, 0.1, -0.05), (-0.04, 0.84, 0.0), 0.31, 0.22, 0.26), np.where((np.abs(y - 0.70) < 0.065)[..., None], rgb("#ff8a1f"), rgb("#fff3dc")), 0.8),
            (leaves, "#4fb83a", 0.7),
            (ell(p, (0.12, 0, 0.21), (0.21, 0.165, 0.17)), "#5cc8f7", 1.6),
            *eyes(p, 0.50, 0.115, 0.15, 0.10),
            (ell(p, (0.87, 0, 0), (0.085, 0.085, 0.085)), "#4a3a34", 1.2)]


def ladybug(p):
    x, y, _ = p
    shell = ell(p, (-0.16, 0, 0), (0.60, 0.40, 0.33))
    spots = np.zeros(x.shape, bool)
    for sx, sy, r in [(-0.02, 0.2, 0.095), (-0.36, 0.17, 0.105), (0.24, 0.12, 0.06), (-0.62, 0.06, 0.05)]:
        spots |= (x - sx) ** 2 + (y - sy) ** 2 < r * r
    seam = y < 0.014
    skin = np.where((spots | seam)[..., None], rgb("#33211f"), rgb("#ee2f2a"))
    return [(shell, skin, 1.3),
            (cap(p, (0.04, 0.25, -0.08), (-0.10, 0.84, -0.02), 0.33, 0.25, 0.2), np.where((np.hypot(x + 0.09, y - 0.80) < 0.12)[..., None], rgb("#33211f"), rgb("#ffd23f")), 0.9),
            (cap(p, (-0.70, 0.02, 0.0), (-0.84, 0.30, 0.0), 0.115, 0.085, 0.4), "#ffd23f", 0.9),
            (ell(p, (0.47, 0, 0.0), (0.27, 0.285, 0.24)), "#3b2826", 1.2),
            *eyes(p, 0.55, 0.15, 0.17, 0.115),
            (cap(p, (0.60, 0.06, 0.12), (0.74, 0.26, 0.24), 0.022, 0.02), "#3b2826", 0.6),
            (ell(p, (0.75, 0.275, 0.25), (0.05, 0.05, 0.05)), "#ffd23f", 1.0),
            (ell(p, (0.76, 0, 0), (0.085, 0.085, 0.085)), "#ffd23f", 1.2)]


def watermelon(p):
    x, y, z = p
    body = ell(p, (-0.02, 0, 0), (0.72, 0.34, 0.32))
    wave = 0.030 * np.sin(x * 26)
    stripes = np.abs((np.arctan2(y + wave, z + 0.05) / 0.52 + 0.5) % 1 - 0.5) < 0.17
    # wings are slices: red flesh, a white line and a green rind along the front
    root, tip = (0.08, 0.12, -0.05), (-0.12, 0.84, 0.0)
    w = cap(p, root, tip, 0.36, 0.22, 0.22)
    t = np.clip((y - root[1]) / (tip[1] - root[1]), 0, 1)
    lead = x - (root[0] + (tip[0] - root[0]) * t) - (0.36 - 0.14 * t)
    seeds = np.zeros(x.shape, bool)
    for sx, sy in [(-0.10, 0.45), (0.05, 0.52), (-0.18, 0.62), (-0.03, 0.68), (-0.16, 0.82)]:
        seeds |= ((x - sx) / 0.042) ** 2 + ((y - sy) / 0.022) ** 2 < 1
    flesh = np.where(seeds[..., None], rgb("#33211f"), rgb("#ff4b45"))
    flesh = np.where((lead > -0.135)[..., None], rgb("#f4ffe0"), flesh)
    flesh = np.where((lead > -0.10)[..., None], rgb("#2f9e3f"), flesh)
    return [(body, np.where(stripes[..., None], rgb("#1d6e31"), rgb("#57c24a")), 1.3),
            (w, flesh, 0.9),
            (cap(p, (-0.60, 0.02, 0.0), (-0.76, 0.34, 0.0), 0.15, 0.11, 0.3), "#2f9e3f", 0.9),
            (cap(p, (-0.52, 0, 0.18), (-0.80, 0, 0.30), 0.04, 0.05), "#ff4b45", 0.9),
            (ell(p, (0.20, 0, 0.22), (0.22, 0.175, 0.16)), "#7fd8ff", 1.6),
            (ell(p, (0.69, 0, 0), (0.09, 0.12, 0.12)), "#f4ffe0", 0.9),
            (ell(p, (0.79, 0, 0), (0.07, 0.07, 0.07)), "#33211f", 1.2)]


MODELS = {"carrot": carrot, "ladybug": ladybug, "watermelon": watermelon}


def render(model) -> Image.Image:
    c = (np.arange(SIDE, dtype=np.float32) + 0.5) / SIDE * 2 * SPAN - SPAN
    x, y = np.meshgrid(c, c)
    ya = np.abs(y)

    def dist(x, ya, z):
        return np.minimum.reduce([part[0] for part in model((x, ya, z))])

    z = np.full_like(x, 0.55)
    for _ in range(70):
        z -= np.maximum(dist(x, ya, z), -0.01) * 0.85
        z = np.maximum(z, -0.6)
    hit = dist(x, ya, z) < 0.006

    e = 0.004
    grad = [dist(np.abs(x + e) * np.sign(x + e), ya, z) - dist(x - e, ya, z), dist(x, np.abs(y + e), z) - dist(x, np.abs(y - e), z), dist(x, ya, z + e) - dist(x, ya, z - e)]
    norm = np.sqrt(sum(g * g for g in grad)) + 1e-6
    nx, ny, nz = (g / norm for g in grad)

    # colour and gloss of the nearest part
    parts = model((x, ya, z))
    nearest = np.argmin(np.stack([d for d, _, _ in parts]), 0)
    colour = np.zeros((*x.shape, 3), np.float32)
    gloss = np.zeros_like(x)
    for i, (_, skin, shine) in enumerate(parts):
        on = nearest == i
        colour[on] = (rgb(skin) if isinstance(skin, str) else skin[on])
        gloss[on] = shine

    # occlusion: how much of the space straight along the normal is free
    free = sum(np.clip(dist(x + nx * s, np.abs(y + ny * s), z + nz * s) / s, 0, 1) for s in (0.05, 0.12, 0.22)) / 3
    shade = lambda l, n: np.clip(nx * l[0] + ny * l[1] + nz * l[2], 0, 1) ** n
    light = 0.42 + 0.68 * shade((-0.30, -0.42, 0.856), 1.0)
    out = colour * (light * (0.45 + 0.55 * free))[..., None]
    # a saturated glow in the turned-away parts, like soft vinyl
    out += colour ** 1.5 * (0.20 * (1 - nz.clip(0, 1)))[..., None]
    out += (gloss * (0.55 * shade((-0.26, -0.36, 0.896), 60) + 0.10 * shade((-0.2, -0.3, 0.93), 9)))[..., None]
    out = np.clip(out, 0, 1)

    # the ink outline round the whole silhouette
    mask = Image.fromarray((hit * 255).astype(np.uint8))
    grown = mask.filter(ImageFilter.GaussianBlur(7)).point(lambda v: 255 if v > 14 else 0).filter(ImageFilter.GaussianBlur(1))
    face = np.asarray(mask.filter(ImageFilter.GaussianBlur(1.2)), np.float32)[..., None] / 255
    ink = np.array(OUTLINE, np.float32)
    img = ink * (1 - face) + out * 255 * face
    return Image.fromarray(np.dstack([img, np.asarray(grown)]).astype(np.uint8))


if __name__ == "__main__":
    for name in sys.argv[1:] or MODELS:
        render(MODELS[name]).save(OUT / f"{name}.png")
        print(OUT / f"{name}.png")
