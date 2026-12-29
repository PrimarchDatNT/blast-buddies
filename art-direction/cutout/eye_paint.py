"""Paints the red eye, one of the players' bombs: a red disc with a black border and
a black pattern, one picture for each pattern. The game turns the picture
(crates/client/src/bombs.rs), so nothing in it may be lit from one side. The last
pattern is only a pupil: the game draws the last picture, a triangle, over it three
times, each turned a little further.

    cvpy eye_paint.py     web/assets/eye.webp

The second row is the same in gold, for the last moments of the fuse.
"""

from pathlib import Path

import cv2
import numpy as np
from PIL import Image

CELL, GAP = 192, 4
S = CELL * 3  # painted at three times the size
TAU = 2 * np.pi
DISC = 0.96  # the radius of the disc in half cells; from here on it is 1
BORDER = 0.115

v, u = np.mgrid[0:S, 0:S].astype(np.float32)
u, v = (((w + 0.5) / S * 2 - 1) / DISC for w in (u, v))
r, a = np.hypot(u, v), np.arctan2(v, u)

BLACK = (20, 7, 11)
# the middle and the edge of the iris, and its threads
RED = (238, 26, 30), (168, 4, 16), (255, 84, 66)
GOLD = (255, 206, 44), (236, 124, 8), (255, 244, 170)


def edge(x):
    """1 where x, a distance, is above 0."""
    return np.clip(x * S / 2 * DISC / 2 + 0.5, 0, 1)


def disc(x, y, size):
    return edge(size - np.hypot(u - x, v - y))


def ring(far, half):
    return edge(half - np.abs(r - far))


def around(count, far, start=0.0):
    """Where `count` things stand on a circle."""
    return [(np.cos(q) * far, np.sin(q) * far) for q in start + np.arange(count) * TAU / count]


def blades(count, lead, width, tip):
    """Blades between two curves: how far the leading edge hangs back at each
    distance from the middle, and how many radians the blade is wide there."""
    out = np.zeros_like(r)
    for k in range(count):
        behind = (a - k * TAU / count + lead(r) + np.pi) % TAU - np.pi
        out = np.maximum(out, edge(-behind * r) * edge((behind + width(r)) * r) * edge(tip - r))
    return out


def most(*masks):
    return np.maximum.reduce(masks)


# ---- the patterns: 1 where it is black. They turn clockwise, so tails hang back ----


def commas():
    out = most(disc(0, 0, 0.17), ring(0.54, 0.016))
    for k in range(3):
        for f in np.linspace(0, 1, 60):
            size = 0.155 * (1 - f) ** 0.8
            q, far = k * TAU / 3 - 1.25 * f, 0.54 + (0.155 - size) * 1.15
            out = np.maximum(out, disc(np.cos(q) * far, np.sin(q) * far, size))
    return out


def scythes():
    return most(disc(0, 0, 0.22), blades(3, lambda n: 0.9 * n, lambda n: 0.30 + 1.6 * np.minimum(n, 1) ** 3, 0.80))


def petals():
    crossed = 0
    for k in range(3):
        c, s = np.cos(k * TAU / 6), np.sin(k * TAU / 6)
        crossed = crossed + edge((1 - np.hypot((u * c + v * s) / 0.82, (v * c - u * s) / 0.32)) * 0.32)
    return most((0.5 - 0.5 * np.cos(np.pi * crossed)) * edge(r - 0.22), disc(0, 0, 0.15))


def pinwheel():
    wings = blades(3, lambda n: 1.5 * n**1.3, lambda n: TAU / 3 * 0.94 * np.clip(1 - n / 0.83, 0, 1) ** 0.75, 0.83)
    return most(wings, disc(0, 0, 0.27)) * (1 - ring(0.18, 0.025))


def shuriken():
    star = blades(4, lambda n: 0.8 * n, lambda n: TAU / 4 * np.clip(1.12 - n / 0.74, 0, 1) ** 1.1, 0.83)
    return most(star, disc(0, 0, 0.30)) * (1 - disc(0, 0, 0.21)) + disc(0, 0, 0.12)


def wheel():
    spokes = blades(3, lambda n: 0.9 * n - 0.62, lambda n: 0.075 / np.maximum(n, 0.1), 0.56)
    beads = most(*(disc(x, y, 0.20) for x, y in around(3, 0.56)))
    holes = most(*(disc(x, y, 0.095) for x, y in around(3, 0.56)))
    return most(disc(0, 0, 0.17), ring(0.56, 0.045), spokes, beads) * (1 - holes)


def whirl():
    turn = 1.9
    arm = np.abs((3 * (a + turn * np.log(np.maximum(r, 0.02))) + np.pi) % TAU - np.pi) / 3 * r / np.hypot(1, turn)
    return most(edge(0.012 + 0.085 * r - arm) * edge(0.90 - r), disc(0, 0, 0.18))


def triangle():
    q = a + 0.75 * r  # bent backwards
    x, y = r * np.cos(q), r * np.sin(q)
    side = np.maximum.reduce([x * np.cos(k) + y * np.sin(k) for k in np.pi + np.arange(3) * TAU / 3])
    eyes = most(*(disc(cx, cy, 0.105) for cx, cy in around(3, 0.46, -0.36)))
    return edge(0.40 - side) * edge(0.82 - r) * (1 - eyes) * (1 - ring(0.21, 0.03))


def corner3(size, turn=0.0, bend=0.0):
    """The distance inside a triangle with a corner towards `turn`, bent backwards."""
    q = a + bend * r - turn
    return size / 2 - np.maximum.reduce([r * np.cos(q - k) for k in np.pi + np.arange(3) * TAU / 3])


def joined():
    """Three triangles that make a big one, the one between them left red."""
    return most(edge(corner3(0.86, bend=0.55)) * (1 - edge(corner3(0.47, np.pi, 0.55))), disc(0, 0, 0.125))


def pupil():
    return disc(0, 0, 0.13)


def frame():
    return edge(0.042 - np.abs(corner3(0.85) - 0.042))


PATTERNS = [commas, scythes, petals, pinwheel, shuriken, wheel, whirl, triangle, joined, pupil]


def picture(black, colours):
    middle, rim, thread = (np.array(c, np.float32) for c in colours)
    f = np.clip((r - 0.15) / 0.75, 0, 1)[..., None] ** 1.5
    iris = middle * (1 - f) + rim * f
    # fine threads from the pupil outwards, the same all round
    lines = np.clip(np.cos(a * 36 + 9 * r) * 0.6 + np.cos(a * 24 - 5 * r) * 0.4, 0, 1) * np.clip(1 - np.abs(r - 0.5) / 0.4, 0, 1)
    iris += (thread - iris) * (0.28 * lines)[..., None]
    dark = np.maximum(black, edge(r - (1 - BORDER)))[..., None]
    rgb = iris * (1 - dark) + np.array(BLACK, np.float32) * dark
    alpha = edge(1 - r)
    out = cv2.resize(np.dstack([rgb * alpha[..., None], alpha * 255]).astype(np.float32), (CELL, CELL), interpolation=cv2.INTER_AREA)
    out[..., :3] /= np.maximum(out[..., 3:] / 255, 1e-4)
    return (np.clip(out, 0, 255) + 0.5).astype(np.uint8)


def alone(black):
    """A pattern without the disc."""
    out = np.zeros((CELL, CELL, 4), np.uint8)
    out[..., :3] = BLACK
    out[..., 3] = cv2.resize(black.astype(np.float32), (CELL, CELL), interpolation=cv2.INTER_AREA) * 255 + 0.5
    return out


if __name__ == "__main__":
    sheet = np.zeros((GAP + 2 * (CELL + GAP), GAP + (len(PATTERNS) + 1) * (CELL + GAP), 4), np.uint8)
    for row, colours in enumerate((RED, GOLD)):
        for n, cell in enumerate([*(picture(pattern(), colours) for pattern in PATTERNS), alone(frame())]):
            y, x = GAP + row * (CELL + GAP), GAP + n * (CELL + GAP)
            sheet[y : y + CELL, x : x + CELL] = cell
    out = Path(__file__).parents[2] / "web/assets/eye.webp"
    Image.fromarray(sheet).save(out, quality=90, method=6)
    print(out.name, sheet.shape[1], "x", sheet.shape[0], out.stat().st_size // 1024, "KB")
