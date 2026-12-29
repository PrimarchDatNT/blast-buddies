"""Paints the lightning orb, one of the players' bombs: a dark violet ball with a
bright golden rim, and the lightning that jumps about in it, each strike a picture
of its own. The game picks strikes at random, turns them and lets them flash
(crates/client/src/bombs.rs), so no two bombs look alike.

    cvpy storm_paint.py     web/assets/storm.webp

The second row is the same in red, for the last moments of the fuse.
"""

from pathlib import Path

import cv2
import numpy as np
from orb_paint import TAU, S, bell, blur, lit, points, r, soft, u, v
from PIL import Image

CELL, GAP = 192, 4
BALL = 0.80  # the radius of the ball, in half cells
SEED = 5
STRIKES = 10  # pictures of lightning, each with two small bolts

# glow, body and heart of the lightning and the rim; then the ball: its middle, its
# edge, its edge further down, and what the lightning lights up
VOLT = np.array([(1.0, 0.50, 0.02), (1.0, 0.80, 0.08), (1.0, 0.97, 0.70), (0.48, 0.13, 1.25), (0.07, 0.010, 0.31), (0.19, 0.010, 0.29), (0.85, 0.32, 2.4)], np.float32)
FLARE = np.array([(1.0, 0.20, 0.02), (1.0, 0.45, 0.05), (1.0, 0.92, 0.66), (1.10, 0.10, 0.06), (0.22, 0.005, 0.01), (0.20, 0.005, 0.04), (2.2, 0.35, 0.12)], np.float32)


def zap(img, xs, ys, thick, thin, power=1.0):
    """A jagged line onto `img`, from `thick` to `thin`."""
    p, n = points(xs, ys), len(xs)
    for k in range(n - 1):
        bit = np.zeros((S, S), np.uint8)
        cv2.line(bit, p[k], p[k + 1], 255, max(1, round(thick + (thin - thick) * k / (n - 1))), cv2.LINE_AA, 4)
        np.maximum(img, bit * (power / 255), out=img)


def jagged(rng, start, end, rough):
    """A broken line between two points: every half is broken again."""
    p = np.array([start, end], float)
    while len(p) < 17:
        step = np.diff(p, axis=0)
        mid = p[:-1] + step * rng.uniform(0.38, 0.62, (len(step), 1)) + step[:, ::-1] * [-1, 1] * rng.normal(size=(len(step), 1)) * rough
        p = np.insert(p, np.arange(1, len(p)), mid, axis=0)
    return p


def ball(pal):
    inside = soft(BALL - r, -0.005, 0.02)
    # lightest a little above the middle, nearly black at the edge
    f = soft(np.hypot(u + 0.10 * BALL, v + 0.22 * BALL) / BALL, 0, 1.05)[..., None]
    low = soft(v / BALL, -0.5, 1.0)[..., None]
    light = inside[..., None] * (pal[3] * (1 - f) + (pal[4] * (1 - low) + pal[5] * low) * f)
    rim = r - BALL
    light += lit(bell(rim, 0.012), pal[2], 1.3) + lit(bell(rim, 0.034), pal[1], 3.2) + lit(bell(rim, 0.080), pal[0], 1.5)
    return light, soft(BALL + 0.05 - r, 0, 0.12)


def strike(pal, n):
    rng, img = np.random.default_rng([SEED, n]), np.zeros((S, S), np.float32)
    side = rng.uniform(0, TAU)
    for k in range(2):
        # one on each side of the ball, thin and short, with a twig or two
        q, far = side + k * np.pi + rng.uniform(-0.7, 0.7), BALL * rng.uniform(0.15, 0.58)
        way, long = rng.uniform(0, TAU), BALL * rng.uniform(0.55, 0.95)
        middle, half = np.array([np.cos(q), np.sin(q)]) * far, np.array([np.cos(way), np.sin(way)]) * long / 2
        main = jagged(rng, middle - half, middle + half, 0.22)
        zap(img, *main.T, 4, 2)
        for at in rng.choice([4, 6, 9, 11], rng.integers(1, 3), replace=False):
            turn = way + rng.choice([-1, 1]) * rng.uniform(0.6, 1.1)
            zap(img, *jagged(rng, main[at], main[at] + np.array([np.cos(turn), np.sin(turn)]) * long * rng.uniform(0.25, 0.42), 0.18).T, 2, 1, 0.9)
    inside = soft(BALL - 0.03 - r, -0.01, 0.05)
    img *= inside
    return lit(img, pal[2], 4.0) + lit(blur(img, 2.5) * inside, pal[1], 1.8) + lit(blur(img, 7) * inside, pal[6], 2.0) + lit(blur(img, 18) * inside, pal[6], 1.6), 0


def picture(light, solid):
    """Light as a picture that is as solid as it is bright, and at least `solid`."""
    rgb = 1 - np.exp(-light * soft(1 - r, 0, 0.14)[..., None])
    alpha = np.maximum(rgb.max(-1), solid)
    out = cv2.resize(np.dstack([rgb, alpha]).astype(np.float32), (CELL, CELL), interpolation=cv2.INTER_AREA)
    out[..., :3] /= np.maximum(out[..., 3:], 1e-4)
    return (np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)


if __name__ == "__main__":
    sheet = np.zeros((GAP + 2 * (CELL + GAP), GAP + (1 + STRIKES) * (CELL + GAP), 4), np.uint8)
    for row, pal in enumerate((VOLT, FLARE)):
        for n, cell in enumerate([ball(pal), *(strike(pal, k) for k in range(STRIKES))]):
            y, x = GAP + row * (CELL + GAP), GAP + n * (CELL + GAP)
            sheet[y : y + CELL, x : x + CELL] = picture(*cell)
    out = Path(__file__).parents[2] / "web/assets/storm.webp"
    Image.fromarray(sheet).save(out, quality=88, method=6)
    print(out.name, sheet.shape[1], "x", sheet.shape[0], out.stat().st_size // 1024, "KB")
