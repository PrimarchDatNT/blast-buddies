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


def whirl():
    turn = 1.9
    arm = np.abs((3 * (a + turn * np.log(np.maximum(r, 0.02))) + np.pi) % TAU - np.pi) / 3 * r / np.hypot(1, turn)
    return most(edge(0.012 + 0.085 * r - arm) * edge(0.90 - r), disc(0, 0, 0.18))


def corner3(size, turn=0.0, bend=0.0):
    """The distance inside a triangle with a corner towards `turn`, bent backwards."""
    q = a + bend * r - turn
    return size / 2 - np.maximum.reduce([r * np.cos(q - k) for k in np.pi + np.arange(3) * TAU / 3])


def joined():
    """Three triangles that make a big one, the one between them left red."""
    return most(edge(corner3(0.86, bend=0.55)) * (1 - edge(corner3(0.47, np.pi, 0.55))), disc(0, 0, 0.125))


def fold(count, start=0.0, bend=0.0):
    """Along and off the nearest of `count` rays, bent backwards: the same on both sides."""
    q = np.abs((a + bend * r - start + np.pi / count) % (TAU / count) - np.pi / count)
    return r * np.cos(q), r * np.sin(q)


def star(count, tip, waist, start=0.0, bend=0.0):
    """The distance inside a star with `count` points."""
    x, y = fold(count, start, bend)
    wx, wy = waist * np.cos(np.pi / count), waist * np.sin(np.pi / count)
    return ((wx - tip) * y - wy * (x - tip)) / np.hypot(wx - tip, wy)


def petals(count, near, far, half, start=0.0, full=0.8):
    """The distance inside `count` leaves from `near` to `far`, widest past their middle."""
    x, y = fold(count, start)
    t = np.clip((x - near) / (far - near), 0, 1)
    return half * np.sin(np.pi * t**full) - y


def sheared(count, *corners):
    """A shape with straight sides, its corners (distance, angle in degrees), `count` times round."""
    out = np.zeros((S, S), np.uint8)
    for k in range(count):
        at = [((n * np.cos(q) * DISC + 1) * S / 2, (n * np.sin(q) * DISC + 1) * S / 2) for n, q in ((n, np.radians(d) + k * TAU / count) for n, d in corners)]
        cv2.fillPoly(out, [(np.array(at) * 16).astype(np.int32)], 255, cv2.LINE_AA, 4)
    return out / 255.0


def star8():
    return most(edge(star(4, 0.95, 0.20)), edge(star(4, 0.66, 0.34, np.pi / 4))) * (1 - disc(0, 0, 0.15))


def flower():
    leaves = edge(petals(6, 0.16, 0.90, 0.215)) * (1 - edge(petals(6, 0.10, 0.60, 0.095)))
    return 1 - most(leaves, disc(0, 0, 0.13))


def shuriken():
    blade = sheared(5, (0.20, 4), (0.60, -24), (0.93, -24), (0.93, 32), (0.74, 10))
    return most(blade, disc(0, 0, 0.14))


def flames():
    licks = lambda n: 0.16 * (1 - (n * 5.2) % 1) * np.clip((n - 0.25) * 4, 0, 1)
    swirl = blades(3, lambda n: 1.9 * n, lambda n: 0.45 + 0.75 * n + licks(n), 0.93)
    return most(swirl, disc(0, 0, 0.30)) * (1 - disc(0, 0, 0.14))


def star4():
    x, y = fold(4, np.pi / 4)
    moon = edge(0.060 * np.clip(1 - (np.arctan2(y, x) / 0.52) ** 2, 0, 1) - np.abs(r - 0.70)) * (np.arctan2(y, x) < 0.52)
    return 1 - most(edge(star(4, 0.90, 0.25, bend=0.0)) * (1 - disc(0, 0, 0.17)), moon)


def sparks():
    x, y = fold(6)
    rods = edge(0.030 + 0.055 * x - y) * edge(0.66 - x) * edge(x)
    balls = most(*(disc(cx, cy, 0.115) for cx, cy in around(6, 0.66)))
    return most(rods, balls, edge(petals(6, 0.14, 0.80, 0.045, np.pi / 6)), disc(0, 0, 0.24)) * (1 - disc(0, 0, 0.11))


def orbits():
    out = disc(0, 0, 0.15)
    for k in range(3):
        q = k * np.pi / 3
        x, y = (u * np.cos(q) + v * np.sin(q)) / 0.80, (v * np.cos(q) - u * np.sin(q)) / 0.30
        f = np.hypot(x, y)
        slope = np.hypot(x / 0.80, y / 0.30) / np.maximum(f, 1e-3)
        out = np.maximum(out, edge(0.048 - np.abs(f - 1) / np.maximum(slope, 1e-3)))
    return out


def moons():
    out = np.zeros_like(r)
    for way in (1, -1):
        out = np.maximum(out, disc(0.20 * way, -0.30 * way, 0.56) * (1 - disc(-0.14 * way, -0.30 * way, 0.50)) * edge(0.86 - r))
        x, y = np.abs(u + 0.34 * way), np.abs(v + 0.40 * way)
        out = np.maximum(out, edge(0.15 - (np.sqrt(x) + np.sqrt(y)) ** 2))
    return 1 - most(out, disc(0, 0, 0.14))


def pupil():
    return disc(0, 0, 0.13)


def frame():
    return edge(0.042 - np.abs(corner3(0.85) - 0.042))


PATTERNS = [whirl, joined, star8, flower, shuriken, flames, star4, sparks, orbits, moons, pupil]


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
