"""Paints the orbs of light among the players' bombs, each as a loop of frames.
Everything is light added up in floating point, then exposed like a photo, so that
the brightest parts burn white and the edges keep their colour.

    cvpy orb_paint.py [LOOK...]     web/assets/LOOK.webp, all looks unless named

A sheet is ACROSS cells wide: FRAMES frames, then the same frames in red for the
last moments of the fuse. The dark haze behind an orb is part of the picture:
without it the light is lost on a pale floor.
"""

import sys
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

FRAMES, ACROSS, CELL, GAP = 48, 16, 128, 4
S = CELL * 3  # painted at three times the size
TAU = 2 * np.pi

v, u = np.mgrid[0:S, 0:S].astype(np.float32)
u, v = (u + 0.5) / S * 2 - 1, (v + 0.5) / S * 2 - 1
r, a = np.hypot(u, v), np.arctan2(v, u)

# the energy orb's glow, body and heart of each light; the violet one also has the pink between them
SKY = np.array([(0.02, 0.25, 1.0), (0.06, 0.62, 1.0), (0.78, 0.97, 1.0)], np.float32)
VIOLET = np.array([(0.30, 0.05, 1.0), (0.55, 0.16, 1.0), (0.96, 0.84, 1.0), (1.0, 0.30, 0.85)], np.float32)
AMBER = np.array([(1.0, 0.20, 0.02), (1.0, 0.46, 0.05), (1.0, 0.92, 0.70)], np.float32)
RED = np.array([(1.0, 0.02, 0.05), (1.0, 0.07, 0.08), (1.0, 0.80, 0.70), (1.0, 0.25, 0.10)], np.float32)
# the emerald orb's smoke, its bright threads, its rim, and the two other colours of the cloud round it
EMERALD = np.array([(0.01, 0.62, 0.30), (0.10, 1.0, 0.52), (0.70, 1.0, 0.88), (0.42, 0.85, 0.04), (0.01, 0.50, 0.50)], np.float32)
EMBER = np.array([(0.85, 0.05, 0.03), (1.0, 0.24, 0.10), (1.0, 0.86, 0.72), (1.0, 0.50, 0.04), (0.80, 0.02, 0.20)], np.float32)


def soft(x, lo, hi):
    x = np.clip((x - lo) / (hi - lo), 0, 1)
    return x * x * (3 - 2 * x)


def bell(x, width):
    return np.exp(-((x / width) ** 2))


def blur(img, px):
    return cv2.GaussianBlur(img, (0, 0), px * S / 384)


def points(xs, ys):
    """Positions in -1..1 as cv2 wants them, with 4 bits below the pixel."""
    return np.round(np.stack([(xs + 1) / 2 * S - 0.5, (ys + 1) / 2 * S - 0.5], -1) * 16).astype(np.int32)


def line(xs, ys, width=1, closed=False):
    img = np.zeros((S, S), np.uint8)
    cv2.polylines(img, [points(xs, ys)], closed, 255, width, cv2.LINE_AA, 4)
    return img.astype(np.float32) / 255


def trail(xs, ys, power, wide):
    """A comet's tail: brighter and thicker towards the last point."""
    img, p, n = np.zeros((S, S), np.float32), points(xs, ys), len(xs)
    for k in range(n - 1):
        f = (k + 1) / n
        bit = np.zeros((S, S), np.uint8)
        cv2.line(bit, p[k], p[k + 1], 255, max(1, round(wide * f)), cv2.LINE_AA, 4)
        img = np.maximum(img, bit * (f**power / 255))
    return img


def dot(x, y, size):
    return bell(np.hypot(u - x, v - y), size)


def twinkle(x, y, size):
    """A star with four thin rays."""
    dx, dy = np.abs(u - x), np.abs(v - y)
    return bell(dx, size * 0.07) * np.exp(-dy / size * 3) + bell(dy, size * 0.07) * np.exp(-dx / size * 3) + dot(x, y, size * 0.16)


def noise(rng, size, rough):
    """Cloud that repeats at its edges, spread evenly over 0..1."""
    f = np.hypot(np.fft.fftfreq(size)[:, None], np.fft.fftfreq(size)[None]) * size
    f[0, 0] = 1
    img = np.real(np.fft.ifft2(np.fft.fft2(rng.standard_normal((size, size))) * f**-rough * (f > 1.5)))
    return (np.argsort(np.argsort(img.ravel())) / img.size).reshape(size, size).astype(np.float32)


def sample(tex, x, y):
    """`tex` at (x, y), in turns of its side."""
    n = tex.shape[0]
    return cv2.remap(tex, (x % 1 * n).astype(np.float32), (y % 1 * n).astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_WRAP)


def lit(img, colour, power=1.0):
    return img[..., None] * colour * power


def orbit(tilt, turn, size, q):
    """A circle in space seen from the front: x, y and depth at the angles `q`."""
    x, y, z = np.cos(q) * size, np.sin(q) * size * np.cos(tilt), np.sin(q) * np.sin(tilt)
    return x * np.cos(turn) - y * np.sin(turn), x * np.sin(turn) + y * np.cos(turn), z


# ---- the looks: light at the moment t (0..1 around the loop) ----


def nebula(t, sky, violet, ball, rng):
    """Clouds of two colours drifting through each other, dust lanes and stars:
    the light, and how much of the second colour is where."""
    clouds, dust = noise(rng, 256, 2.7), noise(rng, 256, 2.3)
    # everything moves on small circles, so that the loop closes without a jump
    x, y = 0.09 * np.cos(TAU * t), 0.09 * np.sin(TAU * t)
    # bent like the inside of a ball
    deep = 0.30 / np.sqrt(np.clip(1.25 - (r / ball) ** 2, 0.2, None))
    bend = sample(dust, u * deep + y, v * deep + x) - 0.5
    n1 = sample(clouds, u * deep + x + bend * 0.45, v * deep + y - bend * 0.45)
    n2 = sample(clouds, u * deep * 1.5 - y + 0.4, v * deep * 1.5 + x + 0.7 - bend * 0.3)
    lanes = 1 - 0.80 * soft(sample(dust, u * deep * 1.3 - x + 0.2, v * deep * 1.3 + y + bend * 0.5), 0.45, 1)
    turn = 0.9 + 0.5 * np.sin(TAU * t)
    mix = soft(0.44 + 0.55 * (u * np.cos(turn) + v * np.sin(turn)) / ball + 0.55 * (n1 - 0.5), 0.05, 0.95)
    colour = lambda k: sky[k] * (1 - mix[..., None]) + violet[k] * mix[..., None]
    e = (0.34 + 1.7 * n1**1.8)[..., None] * colour(1) + (1.9 * soft(n2, 0.5, 1) ** 2)[..., None] * colour(2) * colour(1)
    e = e * lanes[..., None]
    # where the two meet it glows pink
    e += lit(bell(mix - 0.55, 0.20) * (0.20 + n2**1.5) * lanes, violet[3], 1.0)
    for k in range(26):
        q, far, size = rng.uniform(0, TAU), ball * rng.uniform(0.1, 0.95) ** 0.5, rng.choice([0.010, 0.014, 0.020], p=[0.5, 0.35, 0.15])
        e += lit(dot(np.cos(q) * far, np.sin(q) * far, size), violet[2] if k % 3 else sky[2], 2.2 * (0.6 + 0.4 * np.sin(TAU * t + k)))
    return e, mix


def energy(t, pal, ball, rng):
    """A clear ball with a nebula and a small sun inside, comets looping round it."""
    sky, violet = pal
    cloud, mix = nebula(t, sky, violet, ball, rng)
    rim = lambda k: sky[k] * (1 - mix[..., None]) + violet[k] * mix[..., None]
    inside = soft(ball - r, -0.005, 0.02)
    e = cloud * (inside * (0.75 + 0.45 * (np.minimum(r, ball) / ball) ** 4))[..., None]
    e += (bell(r - ball, 0.024) * 1.5)[..., None] * rim(2) + (bell(r - ball, 0.075) * 1.2)[..., None] * rim(1)
    e += lit(inside * bell(np.hypot(u + 0.26, (v + 0.40) * 1.7), 0.17), sky[2], 0.35)
    beat = 1 + 0.06 * np.sin(TAU * t * 2)
    e += lit(bell(r, 0.11 * beat), sky[2], 3.4) + lit(bell(r, 0.21 * beat), sky[1], 0.9) + lit(bell(r, 0.36), violet[1], 0.35)
    e += lit(bell(r - 0.225 * beat, 0.016), sky[2], 1.1)
    for k in range(6):
        one = (sky, violet)[k % 2]
        tilt, turn, far = rng.uniform(0.7, 1.4), k * np.pi / 6 + rng.uniform(-0.2, 0.2), rng.uniform(0.50, 0.84)
        way = rng.choice([-1, 1])
        head = rng.uniform(0, TAU) + way * TAU * t
        x, y, _ = orbit(tilt, turn, far, head - way * np.linspace(2.3, 0, 34))
        tail = trail(x, y, 1.3, 6)
        e += lit(tail + blur(tail, 4), one[1], 1.5) + lit(tail, one[2], 0.7) + lit(dot(x[-1], y[-1], 0.044), one[2], 3.6)
    for k in range(3):
        q, far, glint = rng.uniform(0, TAU), rng.uniform(0.35, 0.8), np.sin(np.pi * ((t + k / 3) % 1)) ** 3
        e += lit(twinkle(np.cos(q) * far, np.sin(q) * far, 0.22), one[2], 2.2 * glint)
    return e


def emerald(t, pal, ball, rng):
    """A glass ball full of rolling smoke, a cloud of three colours round it, dust adrift."""
    smoke, warp, tone = noise(rng, 256, 2.5), noise(rng, 256, 2.7), noise(rng, 256, 3.0)
    x, y = 0.08 * np.cos(TAU * t), 0.08 * np.sin(TAU * t)
    # the smoke lies on the inside of the ball
    deep = 0.30 / np.sqrt(np.clip(1.2 - (r / ball) ** 2, 0.16, None))
    bend = sample(warp, u * deep + y, v * deep + x) - 0.5
    n1 = sample(smoke, u * deep + x + bend * 0.45, v * deep + y - bend * 0.45)
    n2 = sample(smoke, u * deep * 1.5 - y + 0.4 - bend * 0.5, v * deep * 1.5 + x + 0.7 + bend * 0.4)
    holes = 0.22 + 0.78 * soft(sample(warp, u * deep * 1.4 - x + 0.6, v * deep * 1.4 - y + 0.1), 0.12, 0.60)
    threads = bell(n1 - 0.5, 0.045) + 0.8 * bell(n2 - 0.55, 0.05) + 0.6 * bell(n1 - 0.78, 0.04)
    near = np.minimum(r, ball) / ball
    inside = soft(ball - r, -0.005, 0.02)
    e = lit(inside * holes * (0.30 + 0.75 * n1 + 0.45 * n2**2), pal[0], 0.95) + lit(inside * holes * blur(threads, 1.5), pal[1], 0.42)
    e += lit(inside * holes * bell(r, 0.34) * (0.4 + n2), pal[1], 0.42) + lit(inside * soft(n2, 0.72, 1) * holes, pal[2], 0.30)
    # the light gathers at the rim, most of it towards the top left
    side = 0.72 + 0.28 * np.cos(a + 2.2)
    e += lit(inside * near**7 * side * (0.6 + 0.6 * n1), pal[2], 0.62) + lit(bell(r - ball, 0.016) * side, pal[2], 2.4) + lit(bell(r - ball, 0.05), pal[1], 0.5)
    # the cloud outside, thinning out to nothing
    far = np.maximum(r - ball, 0)
    puff = sample(smoke, u * 0.40 - x * 0.7 + bend * 0.15, v * 0.40 + y * 0.7) * 0.65 + sample(warp, u * 0.8 + y, v * 0.8 - x) * 0.35
    cloud = soft(r - ball, -0.02, 0.03) * np.exp(-far / 0.17) * soft(puff, 0.12, 0.95)
    hue = sample(tone, u * 0.35 + y * 0.6, v * 0.35 + x * 0.6)
    e += lit(cloud, pal[0], 1.5) + lit(cloud * soft(hue, 0.5, 0.95), pal[3], 1.5) + lit(cloud * soft(0.45 - hue, 0, 0.4), pal[4], 1.3)
    e += lit(np.exp(-far / 0.07) * soft(r - ball, -0.02, 0.02), pal[0], 0.9)
    for k in range(16):
        f = (t + k / 16) % 1
        q, out, size = rng.uniform(0, TAU) + 0.5 * f, rng.uniform(0.15, 1.25) * ball + 0.22 * f, rng.choice([0.014, 0.022, 0.034], p=[0.45, 0.35, 0.2])
        e += lit(dot(np.cos(q) * out, np.sin(q) * out, size), pal[2] if k % 4 else pal[1], 3.0 * np.sin(np.pi * f) ** 0.7)
    return e


# the painter, its colours, those near the end of the fuse, the ball's radius in half
# cells, the seed, and the colour of the haze, then as well
LOOKS = {
    "energy": (energy, (SKY, VIOLET), (AMBER, RED), 0.66, 11, (0.05, 0.02, 0.16), (0.10, 0.01, 0.02)),
    "emerald": (emerald, EMERALD, EMBER, 0.60, 3, (0.0, 0.09, 0.07), (0.10, 0.01, 0.02)),
}


def frame(look, t, hot):
    paint, cool, warm, ball, seed, dark, dark_hot = LOOKS[look]
    light = paint(t, warm if hot else cool, ball, np.random.default_rng(seed))
    # nothing may be cut off at the cell's edge
    light = 1 - np.exp(-light * soft(1 - r, 0, 0.14)[..., None])
    solid = light.max(-1)
    haze = 0.94 * soft(ball + 0.05 - r, 0, 0.12)
    shade = np.array(dark_hot if hot else dark, np.float32)
    alpha = solid + haze * (1 - solid)
    rgb = light + shade * (haze * (1 - solid))[..., None]
    out = cv2.resize(np.dstack([rgb, alpha]).astype(np.float32), (CELL, CELL), interpolation=cv2.INTER_AREA)
    out[..., :3] /= np.maximum(out[..., 3:], 1e-4)
    return (np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)


if __name__ == "__main__":
    for look in sys.argv[1:] or LOOKS:
        img = np.zeros((GAP + 2 * FRAMES // ACROSS * (CELL + GAP), GAP + ACROSS * (CELL + GAP), 4), np.uint8)
        for n in range(2 * FRAMES):
            y, x = (GAP + k * (CELL + GAP) for k in divmod(n, ACROSS))
            img[y : y + CELL, x : x + CELL] = frame(look, n % FRAMES / FRAMES, n >= FRAMES)
        out = Path(__file__).parents[2] / f"web/assets/{look}.webp"
        Image.fromarray(img).save(out, quality=84, alpha_quality=60, method=6)
        print(out.name, img.shape[1], "x", img.shape[0], out.stat().st_size // 1024, "KB")
