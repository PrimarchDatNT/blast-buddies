"""Sa Ngư Ngoại Tinh, the boss of the desert, as a solid model.

  /Applications/Blender.app/Contents/MacOS/Blender -b -P art-direction/blender/sandfin.py -- [--step 0.012] [--blend FILE]

writes web/assets/bosses/sandfin.mesh, what the game draws it from. The bones are those of
crates/client/src/bosses/sandfin/bones.rs, and it is modelled as it stands: the numbers
below that say so are the same there.
"""

import math
import os
import sys
import time

import bpy
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import (F, Field, Part, apply, askew, bake_ao, ball, hull, loft, mix, ramp, rgb, rod, rods, smax, smin, smooth,  # noqa: E402
                 spline, spread, thing, unit, write)

T0 = time.time()
args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
opt = lambda name, other: args[args.index(name) + 1] if name in args else other
STEP = float(opt('--step', 0.012))
OUT = opt('--out', os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../web/assets/bosses/sandfin.mesh'))
say = lambda *a: print(f'[{time.time() - T0:5.1f}s]', *a, flush=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
V = lambda *a: np.array(a, float)

# ---------------------------------------------------------------- its bones, as it stands

TRUNK, TAIL, HEAD, JAW, CHEEK, FIN, SHARD, ARM, STERN, CHIPS = 0, 4, 12, 13, 14, 16, 19, 20, 30, 31
TRUNK_AT = [-0.55, -0.15, 0.20, 0.55]
TAIL_AT = [-0.74 - i * 1.18 / 7 for i in range(8)]
TAIL_Z = 0.27
NECK = V(0.62, 0, 0.72)
SHOULDER, WRIST, TIP = V(0.26, 0.56, 0.78), V(0.76, 1.20, 0.78), V(1.02, 1.04, 0.0)
CROOK = V(-0.20, 0.78, 0.59)
CLAW = 0.50
_d = unit(WRIST - SHOULDER)
ELBOW = (SHOULDER + WRIST) / 2 + askew(CROOK, _d) * math.sqrt(0.58**2 - (np.linalg.norm(WRIST - SHOULDER) / 2) ** 2)
ALONG = unit(TIP - WRIST)
PALM = TIP - ALONG * CLAW
UPPER, FORE = unit(ELBOW - SHOULDER), unit(WRIST - ELBOW)
SQUARE = unit(np.cross(UPPER, FORE))
SQUARE = SQUARE if SQUARE[2] > 0 else -SQUARE

# ---------------------------------------------------------------- flesh

BODY = [  # forward, up, half width, half height
    (-2.00, 0.27, 0.010, 0.010), (-1.92, 0.27, 0.040, 0.050), (-1.75, 0.27, 0.066, 0.084), (-1.58, 0.27, 0.086, 0.108), (-1.41, 0.27, 0.106, 0.130),
    (-1.24, 0.27, 0.128, 0.152), (-1.07, 0.27, 0.152, 0.174), (-0.90, 0.275, 0.178, 0.194), (-0.74, 0.295, 0.205, 0.214), (-0.56, 0.36, 0.240, 0.244),
    (-0.36, 0.46, 0.308, 0.306), (-0.12, 0.585, 0.424, 0.405), (0.14, 0.675, 0.520, 0.480), (0.36, 0.70, 0.500, 0.455), (0.54, 0.69, 0.400, 0.370), (0.70, 0.70, 0.290, 0.280), (0.86, 0.74, 0.20, 0.20)]


def flesh(p):
    d = hull(p, BODY, 1.72, 2.3)
    # the back rises to a keel the fin stands on, and goes on along the tail
    d = smin(d, rods(p, [(0.50, 0, 0.98), (0.10, 0, 1.06), (-0.30, 0, 0.80), (-0.74, 0, 0.50), (-1.30, 0, 0.415), (-1.85, 0, 0.32)], [0.07, 0.10, 0.07, 0.05, 0.035, 0.012], 0.05), 0.10)
    # shoulders like a gorilla's, and what moves them
    d = smin(d, ball(p, SHOULDER + [-0.02, 0.04, 0.05], (0.285, 0.265, 0.265)), 0.13)
    d = smin(d, rods(p, [(0.60, 0.10, 0.90), (0.38, 0.28, 1.00), (0.20, 0.50, 0.96)], [0.11, 0.13, 0.15], 0.1), 0.10)
    d = smin(d, rods(p, [(0.10, 0.50, 0.62), (-0.22, 0.34, 0.50), (-0.52, 0.20, 0.38)], [0.17, 0.12, 0.05], 0.1), 0.09)
    d = smin(d, ball(p, (0.50, 0.24, 0.50), (0.19, 0.22, 0.17)), 0.10)
    # the arm
    a = rod(p, SHOULDER, ELBOW, 0.215, 0.140)
    out = askew(CROOK, UPPER)
    a = smin(a, ball(p, mix(SHOULDER, ELBOW, 0.48) + out * 0.075, (0.235, 0.125, 0.115), [UPPER, out, np.cross(UPPER, out)]), 0.07)
    a = smin(a, ball(p, mix(SHOULDER, ELBOW, 0.52) - out * 0.070, (0.205, 0.115, 0.105), [UPPER, out, np.cross(UPPER, out)]), 0.06)
    a = smin(a, rod(p, ELBOW - askew(CROOK, unit(WRIST - SHOULDER)) * 0.02, ELBOW + unit(unit(CROOK * [1, 1, 1]) - 0.35 * FORE) * 0.27, 0.120, 0.010), 0.07)
    f = rod(p, ELBOW, WRIST, 0.135, 0.100)
    fo = askew(CROOK, FORE)
    f = smin(f, ball(p, mix(ELBOW, WRIST, 0.36) + fo * 0.045, (0.25, 0.150, 0.150), [FORE, fo, np.cross(FORE, fo)]), 0.06)
    f = smin(f, ball(p, mix(ELBOW, WRIST, 0.42) - fo * 0.040, (0.22, 0.110, 0.120), [FORE, fo, np.cross(FORE, fo)]), 0.05)
    a = smin(a, f, 0.05)
    # the hand
    h = rod(p, WRIST, PALM, 0.098, 0.120)
    back, flank = hand()
    h = smin(h, ball(p, PALM - ALONG * 0.01 + back * 0.02, (0.135, 0.155, 0.185), [ALONG, back, flank]), 0.06)
    for way in ways():
        h = smin(h, ball(p, PALM + way * 0.105 + ALONG * 0.015, 0.082), 0.035)
    a = smin(a, h, 0.05)
    return smin(d, a, 0.11)


def hand():
    back = askew(V(0.78, 0.50, 0.45), ALONG)
    return back, np.cross(ALONG, back)


def ways():
    back, flank = hand()
    return [back * math.cos(a) + flank * math.sin(a) for a in (-1.20, -0.40, 0.40, 1.20)]


say('flesh')
body = Field((-2.06, 0, -0.10), (1.34, 1.56, 1.50), STEP)
body.set(flesh(body.p))

# the three veins of a side: from the hand over the elbow and the shoulder down to the tail
ON_TAIL = [(-1.80, 0.060), (-1.52, 0.135), (-1.66, 0.215)]
ON_BACK = [(-0.06, 0.085), (-0.18, 0.150), (-0.30, 0.225)]
ROUND_ARM = [61, 7, -38]
LONG = 66  # points to a vein


def vein(n):
    st = np.array(BODY)
    f = np.linspace(ON_TAIL[n][0], ON_BACK[n][0], 60)
    a = 2 * np.pi * np.interp(f, [ON_TAIL[n][0], -0.9, ON_BACK[n][0]], [ON_TAIL[n][1], ON_BACK[n][1], ON_BACK[n][1]])
    z, w, h = (spline(f, st[:, 0], st[:, k]) for k in (1, 2, 3))
    trunk = np.stack([f, w * np.sin(a) * 1.05, z + h * np.cos(a) * 1.05], -1)
    phi = math.radians(ROUND_ARM[n])
    way, thick = [SHOULDER, ELBOW, WRIST, PALM], [0.23, 0.16, 0.12, 0.14]
    arm = []
    for s, lo, hi, m in ((0, 0.42, 0.80, 14), (1, 0.16, 0.86, 22), (2, 0.20, 0.62, 8)):
        d = unit(way[s + 1] - way[s])
        o = askew(CROOK, d) if s < 2 else hand()[0]
        side = askew(SQUARE, d)
        side = askew(side, o)
        for t in np.linspace(lo, hi, m):
            arm.append(mix(way[s], way[s + 1], t) + (o * math.cos(phi) + side * math.sin(phi)) * mix(thick[s], thick[s + 1], t))
    arm = np.array(arm)
    # over the shoulder in one bow, leaving the one and reaching the other the way they go
    a0, a1, b0, b1 = trunk[-4], trunk[-1], arm[0], arm[3]
    far = np.linalg.norm(b0 - a1) * 0.42
    c0, c1 = a1 + unit(a1 - a0) * far, b0 - unit(b1 - b0) * far
    t = np.linspace(0, 1, 26)[1:-1, None]
    bow = (1 - t) ** 3 * a1 + 3 * (1 - t) ** 2 * t * c0 + 3 * (1 - t) * t * t * c1 + t**3 * b0
    line = np.concatenate([trunk, bow, arm])[::-1]
    for _ in range(4):
        line = body.onto(line, 5)
        line[1:-1] = (line[:-2] + 2 * line[1:-1] + line[2:]) / 4
    line = body.onto(line, 8)
    # the same number of points all along
    far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    at = np.linspace(0, far[-1], LONG)
    line = body.onto(np.stack([np.interp(at, far, line[:, k]) for k in range(3)], -1), 4)
    return line


VEINS = [vein(n) for n in range(3)]
# where on the way from hand (0) over the shoulder (0.5) to the end of the tail (1) each point is
RUN = []
for line in VEINS:
    far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    mid = far[np.argmin(np.linalg.norm(line - (SHOULDER + [0, 0, 0.25]), axis=1))]
    RUN.append(np.interp(far, [0, mid, far[-1]], [0, 0.5, 1]))
# it is thin at both ends
TAPER = smooth(np.minimum(np.arange(LONG) / 6.5, (LONG - 1 - np.arange(LONG)) / 19))


def to_veins(p):
    """How far each point is from the next vein, where on it, and how thick that is there."""
    line, run = np.concatenate(VEINS).astype(F), np.concatenate(RUN)
    taper = np.tile(TAPER, 3)
    far, at = np.empty(len(p), F), np.empty(len(p), int)
    for i in range(0, len(p), 20000):
        q = p[i:i + 20000].astype(F)
        d = ((q * q).sum(1)[:, None] - 2 * q @ line.T + (line * line).sum(1)[None])
        at[i:i + 20000] = d.argmin(1)
        far[i:i + 20000] = np.sqrt(np.maximum(d.min(1), 0))
    return far, run[at], taper[at]


say('veins and plates')
near = body.near(0.10)
dv, _, tp = to_veins(body.p[near])
# between the veins the skin swells into long plates, each vein in the channel they leave
swell = 0.050 * (1 - np.exp(-((dv / 0.058) ** 2))) * np.exp(-((dv / 0.19) ** 4)) - 0.026 * np.exp(-((dv / 0.032) ** 2))
d = body.d.copy()
# less of it where the tail is thin
swell *= mix(0.35, 1.0, smooth((body.p[near][:, 0] + 1.5) / 1.0))
d[near] -= (swell * tp).astype(F)
body.set(d)

say('mesh')
pts, quads = body.mesh()
ob = thing('flesh', pts, quads)
WANT = int(opt('--flesh', 8000))
apply(ob, 'DECIMATE', ratio=min(1.0, WANT / len(pts)), use_symmetry=True, symmetry_axis='Y')
say('flesh', len(pts), '->', len(ob.data.vertices))
skin = Part(ob)
half = skin.p * [1, 0, 1] + np.abs(skin.p) * [0, 1, 0]
side = np.where(skin.p[:, 1] < 0, -1.0, 1.0)
skin.normals = body.slope(half) * np.stack([np.ones_like(side), side, np.ones_like(side)], -1)


def trunk_weights(q):
    """Of the trunk, the tail and the head, by how far along it is."""
    at = np.r_[TAIL_AT[::-1], TRUNK_AT, NECK[0] + 0.22]
    bones = [TAIL + 7 - i for i in range(8)] + [TRUNK + i for i in range(4)] + [HEAD]
    w = np.zeros((len(q), 40))
    f = np.clip(q[:, 0], at[0], at[-1])
    i = np.clip(np.searchsorted(at, f) - 1, 0, len(at) - 2)
    t = (f - at[i]) / (at[i + 1] - at[i])
    b = np.array(bones)
    w[np.arange(len(q)), b[i]] += 1 - t
    w[np.arange(len(q)), b[i + 1]] += t
    return w


def arm_weights(q, first):
    """Of the five bones of an arm, for points on the side it is modelled on."""
    w = np.zeros((len(q), 40))
    up = np.clip(((q - SHOULDER) @ UPPER) / 0.58 / 0.75, 0, 1)
    low = np.clip(((q - ELBOW) @ FORE) / 0.58, 0, 1)
    over = smooth(((q - ELBOW) @ unit(UPPER + FORE) + 0.13) / 0.26)
    at_hand = smooth(((q - WRIST) @ unit(FORE + ALONG) + 0.07) / 0.14)
    w[:, first] = (1 - up) * (1 - over)
    w[:, first + 1] = up * (1 - over)
    w[:, first + 2] = (1 - low) * over * (1 - at_hand)
    w[:, first + 3] = low * over * (1 - at_hand)
    w[:, first + 4] = at_hand * over
    return w


def is_arm(q):
    """How much (0..1) of an arm, not of the trunk, a point is."""
    return smooth(((q - SHOULDER) @ UPPER + 0.04) / 0.30) * smooth((q[:, 1] - 0.34) / 0.20)


def flesh_weights(q, side):
    a = is_arm(q)[:, None]
    arm = np.where(side[:, None] < 0, arm_weights(q, ARM), arm_weights(q, ARM + 5))
    return trunk_weights(q) * (1 - a) + arm * a


w = spread(ob, flesh_weights(half, side), 5)
skin.held(range(40), w)
dv, run, tp = to_veins(half)
bend = np.clip(body.at(body.bend(), half) / 34, -1, 1)
top = smooth(skin.normals[:, 2] * 0.5 + 0.55)
skin.color = ramp(top, [(0, 0x220b38), (0.45, 0x110d2e), (1, 0x171440)])
plate = (1 - np.exp(-((dv / 0.055) ** 2))) * np.exp(-((dv / 0.17) ** 4)) * tp
skin.color = mix(skin.color, rgb(0x2a2180), (0.50 * plate * top)[:, None])
# edges catch the light, folds are dark
skin.color = mix(skin.color, rgb(0x6a5ae0), (np.clip(bend, 0, 1) ** 1.3 * 0.42)[:, None])
# but not along the veins, where there is light
by_vein = np.exp(-((dv / 0.060) ** 2)) * tp
skin.color = mix(skin.color, rgb(0x0a0818), (np.clip(-bend, 0, 1) * 0.75 * (1 - by_vein))[:, None])
# the joints of the arms, and the hands, darker
dark = np.maximum(np.exp(-((np.linalg.norm(half - ELBOW, axis=1) / 0.17) ** 2)) * 0.45, smooth(((half - WRIST) @ unit(FORE + ALONG) + 0.12) / 0.2) * (half[:, 1] > 0.8) * 0.75)
skin.color = mix(skin.color, rgb(0x0f0c22), dark[:, None])
skin.mat[:, 0] = mix(0.35, 0.72, plate)
skin.mat[:, 2] = np.exp(-((dv / 0.078) ** 2)) * tp * 0.9
skin.run, skin.rage, skin.kind = run, np.ones(len(half)), 1

# ---------------------------------------------------------------- the light in its veins

ribs = []
for sd in (1, -1):
    for line, rn in zip(VEINS, RUN):
        on = body.onto(line, 6)
        n = body.slope(on)
        along = unit(np.gradient(on, axis=0))
        b = np.cross(along, n)
        wide = (0.006 + 0.026 * TAPER)[:, None]
        sect = [(-1, 0.007), (-0.55, 0.019), (0, 0.025), (0.55, 0.019), (1, 0.007)]
        pts = np.stack([on + b * wide * u + n * (h * (0.3 + 0.7 * TAPER))[:, None] for u, h in sect], 1)
        k, m = pts.shape[:2]
        faces = [(i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j) for i in range(k - 1) for j in range(m - 1)]
        q = pts.reshape(-1, 3)
        o = bpy.data.objects.new('vein', bpy.data.meshes.new('vein'))
        flipped = q * [1, sd, 1]
        o.data.from_pydata([tuple(v) for v in flipped * [1, -1, 1]], [], faces if sd < 0 else [f[::-1] for f in faces])
        bpy.context.collection.objects.link(o)
        v = Part(o, normals=np.repeat(n, m, 0) * [1, sd, 1])
        base = np.repeat(on, m, 0)
        v.held(range(40), flesh_weights(base, np.full(len(base), float(sd))))
        v.color[:] = 1
        v.mat[:] = [0.2, 0, 1, 0]
        v.run, v.rage, v.kind = np.repeat(rn, m), np.ones(len(q)), 1
        # the edges of it less bright than its middle
        v.mat[:, 2] = np.tile([0.55, 0.9, 1, 0.9, 0.55], k)
        ribs.append(v)

# ---------------------------------------------------------------- the mask

say('mask')
EYE, EYE_B = V(0.400, 0.305, 0.190), V(0.075, 0.345, 0.285)
EYE_WAY = unit(V(-0.40, 0.17, 0.155))
EYE_OUT = askew(V(0.34, 0.66, 0.67), EYE_WAY)
EYE_UP = np.cross(EYE_WAY, EYE_OUT)
EYE_AXES = [EYE_WAY, EYE_UP, EYE_OUT]


def mask(p):
    d = hull(p, [(-0.30, 0.13, 0.20, 0.16), (-0.12, 0.11, 0.36, 0.26), (0.12, 0.09, 0.430, 0.30), (0.38, 0.05, 0.375, 0.26), (0.62, -0.01, 0.262, 0.19), (0.84, -0.06, 0.150, 0.118), (1.00, -0.105, 0.066, 0.066), (1.08, -0.15, 0.020, 0.028)], 1.45, 2.2)
    d = smin(d, rods(p, [(0.84, 0, 0.055), (0.48, 0, 0.245), (0.12, 0, 0.395), (-0.16, 0, 0.430)], [0.016, 0.032, 0.040, 0.014], 0.03), 0.05)
    d = smin(d, rods(p, [(0.80, 0.060, 0.030), (0.58, 0.145, 0.195), (0.34, 0.215, 0.330), (0.04, 0.275, 0.430), (-0.30, 0.350, 0.580)], [0.020, 0.042, 0.055, 0.052, 0.008], 0.04), 0.045)
    d = smin(d, rods(p, [(0.70, 0.175, -0.050), (0.36, 0.370, -0.010), (0.04, 0.450, 0.050), (-0.20, 0.520, 0.160)], [0.028, 0.052, 0.056, 0.008], 0.05), 0.05)
    # cut off level under the cheeks, the beak hooked over the jaw
    low = spline(np.clip(p[..., 0], -0.4, 1.1), [-0.4, 0.0, 0.35, 0.72, 0.90, 1.1], [0.02, -0.10, -0.085, -0.105, -0.155, -0.24]).astype(F)
    d = smax(d, low - p[..., 2], 0.030)
    # the roof of the mouth
    d = smax(d, -ball(p, (0.36, 0, -0.13), (0.50, 0.24, 0.13)), 0.03)
    for at, r in ((EYE, (0.215, 0.100, 0.105)), (EYE_B, (0.075, 0.050, 0.055))):
        d = smax(d, -ball(p, at + EYE_OUT * 0.045, r, EYE_AXES), 0.022)
    d = smax(d, -ball(p, (0.90, 0.062, 0.005), (0.055, 0.020, 0.022)), 0.014)
    return d


def jaw(p):
    st = [(-0.02, -0.13, 0.25, 0.075), (0.18, -0.145, 0.315, 0.105), (0.42, -0.135, 0.270, 0.095), (0.66, -0.110, 0.170, 0.075), (0.84, -0.090, 0.075, 0.050), (0.94, -0.075, 0.018, 0.018)]
    d = hull(p, st, 3.0, 1.7)
    d = smin(d, rods(p, [(0.94, 0, -0.085), (0.66, 0, -0.170), (0.25, 0, -0.245)], [0.012, 0.030, 0.030], 0.03), 0.04)
    d = smin(d, rods(p, [(0.80, 0.085, -0.085), (0.42, 0.260, -0.110), (0.02, 0.290, -0.120)], [0.016, 0.030, 0.035], 0.03), 0.03)
    return smax(d, -ball(p, (0.38, 0, -0.045), (0.46, 0.215, 0.115)), 0.022)


def bone(name, field, want, bones, mouth):
    pts, quads = field.mesh()
    ob = thing(name, pts + NECK, quads)
    apply(ob, 'DECIMATE', ratio=min(1.0, want / len(pts)), use_symmetry=True, symmetry_axis='Y')
    part = Part(ob)
    q = part.p - NECK
    half = q * [1, 0, 1] + np.abs(q) * [0, 1, 0]
    sd = np.where(q[:, 1] < 0, -1.0, 1.0)
    part.normals = field.slope(half) * np.stack([np.ones_like(sd), sd, np.ones_like(sd)], -1)
    bend = np.clip(field.at(field.bend(), half) / 60, -1, 1)
    # of the same dark as its body, its ridges a little lighter so that the face still reads
    part.color = ramp(smooth(part.normals[:, 2] * 0.5 + 0.55), [(0, 0x260d40), (0.45, 0x171240), (1, 0x211d58)])
    part.color = mix(part.color, rgb(0x7a68f0), (np.clip(bend, 0, 1) ** 1.2 * 0.62)[:, None])
    part.color = mix(part.color, rgb(0x0a0818), (np.clip(-bend, 0, 1) ** 0.8 * 0.80)[:, None])
    for at, r in ((EYE, (0.235, 0.120, 0.115)), (EYE_B, (0.090, 0.065, 0.065))):
        k = np.clip(-ball(half, at, r, EYE_AXES) / 0.028 + 0.6, 0, 1)
        part.color = mix(part.color, rgb(0x1a1238), (k * 0.92 * (name == 'mask'))[:, None])
    inside = mouth(half, part.normals)
    part.color = mix(part.color, ramp(half[:, 0], [(0.05, 0xff3fb4), (0.45, 0x9a1f78), (0.85, 0x511247)]), inside[:, None])
    part.mat[:, 0] = mix(0.55, 0.8, inside)
    part.mat[:, 2] = inside * smooth(0.9 - half[:, 0] * 1.5) * 0.9
    part.mat[:, 3] = 0.25
    say(name, len(pts), '->', len(ob.data.vertices))
    return part.by(bones)


HS = STEP * 0.72
head = Field((-0.48, 0, -0.34), (1.14, 0.60, 0.62), HS)
head.set(mask(head.p))
MASK = bone('mask', head, int(opt('--mask', 2700)), HEAD, lambda q, n: smooth((-ball(q, (0.36, 0, -0.13), (0.50, 0.24, 0.13)) + 0.012) / 0.012))
chin = Field((-0.12, 0, -0.34), (1.02, 0.42, 0.06), HS)
chin.set(jaw(chin.p))
CHIN = bone('jaw', chin, int(opt('--jaw', 1000)), JAW, lambda q, n: smooth((-ball(q, (0.38, 0, -0.045), (0.46, 0.215, 0.115)) + 0.012) / 0.012))


def eye(at, r, sd):
    """A lens of light in its socket; `run` is how high on it a point is, for the lid."""
    rows, n = 9, 20
    rings = []
    for i in range(rows):
        a = math.pi * (i + 0.5) / rows
        x = -math.cos(a)
        # an almond: it runs out to a point at both ends
        wide = math.sin(a) ** 1.25
        ring = [at + EYE_WAY * r[0] * x + (EYE_UP * r[1] * math.cos(b) + EYE_OUT * r[2] * math.sin(b)) * wide for b in np.linspace(0, 2 * math.pi, n, endpoint=False)]
        rings.append(ring)
    pts, faces = loft(rings)
    high = ((pts - at) @ EYE_UP) / r[1]
    o = thing('eye', (pts + NECK) * [1, sd, 1], faces)
    e = Part(o).by(HEAD)
    e.color = ramp(np.abs(((pts - at) @ EYE_WAY) / r[0] - 0.12), [(0, 0xffd6ff), (0.22, 0xe06bff), (0.6, 0xa32bff), (1, 0x6a12d8)])
    e.mat[:] = [1, 0, 1, 0]
    e.run, e.rage, e.kind = high * 0.5 + 0.5, np.full(len(pts), 0.6), 2
    return e


EYES = [eye(at, r, sd) for sd in (1, -1) for at, r in ((EYE - EYE_OUT * 0.014, (0.200, 0.086, 0.062)), (EYE_B - EYE_OUT * 0.010, (0.062, 0.038, 0.036)))]

# ---------------------------------------------------------------- the tusks

say('tusks')
WAY = np.array([[-0.32, 0.56, 0.30], [0.02, 0.92, -0.42], [0.88, 0.88, -0.56], [1.38, 0.26, -0.34]])
# along it, how wide it is
BLADE = [(0.0, 0.006), (0.06, 0.066), (0.14, 0.126), (0.26, 0.176), (0.335, 0.200), (0.350, 0.160), (0.55, 0.168), (0.72, 0.150), (0.86, 0.100), (1.0, 0.004)]
# a bar with its edges planed off and a groove along its broad sides
CUT = [(1, 0.50), (0.66, 1), (0.24, 1), (0, 0.66), (-0.24, 1), (-0.66, 1), (-1, 0.50), (-1, -0.50), (-0.66, -1), (-0.24, -1), (0, -0.66), (0.24, -1), (0.66, -1), (1, -0.50)]
HELD, BREAK = 0.27, 0.525
JAG = [0.030, -0.012, 0.022, -0.028, 0.012, -0.020, 0.034, -0.008, 0.026, -0.030, 0.014, -0.022, 0.018, -0.016]


def on_way(t):
    u = 1 - t
    return u**3 * WAY[0] + 3 * u * u * t * WAY[1] + 3 * u * t * t * WAY[2] + t**3 * WAY[3]


def tusk_ring(t, sd, jag=None):
    """The points of its section at t; with `jag` each as far along as that says."""
    out = []
    for j, (u, v) in enumerate(CUT):
        s = t + (jag[j] if jag else 0)
        d = unit(on_way(min(s + 0.02, 1)) - on_way(max(s - 0.02, 0)))
        across = unit(np.cross(d, [0, 0, 1]))
        up = np.cross(across, d)
        w = np.interp(s, *zip(*BLADE)) if s < 0.36 else spline(np.array([s]), *map(list, zip(*BLADE)))[0]
        groove = smooth((s - 0.37) / 0.05) * smooth((0.93 - s) / 0.12)
        if abs(u) < 0.01:
            v = mix(1.0, v, groove)
        out.append(on_way(s) + across * u * w + up * v * w * 0.62)
    return (np.array(out) + NECK) * [1, sd, 1]


def steel(name, ts, sd, group, bone, cut=0):
    """The tusk over `ts`; broken at its end (cut 1) or at its beginning (-1)."""
    rings = [tusk_ring(t, sd) for t in ts]
    jag = tusk_ring(BREAK, sd, JAG)
    rings = rings + [jag] if cut > 0 else [jag] + rings if cut < 0 else rings
    pts, faces = loft(rings)
    o = thing(name, pts, faces)
    p = Part(o, crease=math.radians(24)).by(bone)
    t = np.r_[np.repeat([*ts, BREAK] if cut > 0 else [BREAK, *ts] if cut < 0 else ts, len(CUT)), ts[0] if cut >= 0 else BREAK, BREAK if cut > 0 else ts[-1]]
    p.color = ramp(t, [(0.0, 0x4a22c4), (0.34, 0x7a4cff), (0.36, 0x5b6cf2), (0.62, 0x23bfe6), (1.0, 0xa6fbff)])
    if cut:
        k = np.exp(-((t - BREAK) / 0.012) ** 2)
        p.color = mix(p.color, rgb(0xf4fdff), k[:, None])
        p.mat[:, 2] = k * 0.35
    p.mat[:, 0], p.mat[:, 1] = 0.9, 1
    p.kind, p.group = 3, group
    return p


TS = [0, 0.03, 0.06, 0.10, 0.15, 0.21, 0.27, 0.315, 0.335, 0.350, 0.37, 0.40, 0.44, 0.48, 0.525, 0.57, 0.62, 0.67, 0.72, 0.77, 0.82, 0.87, 0.915, 0.955, 0.985, 1.0]
TUSKS = [steel('tusk', TS, -1, 'body', HEAD), steel('tusk', TS, 1, 'whole', HEAD),
         steel('stump', [t for t in TS if t < 0.49], 1, 'broken', HEAD, 1), steel('tip', [t for t in TS if t > 0.565], 1, 'shard', SHARD, -1)]


def tube(name, way, radii, n=14):
    rings = []
    a = None
    for i, (c, r) in enumerate(zip(way, radii)):
        d = unit(way[min(i + 1, len(way) - 1)] - way[max(i - 1, 0)])
        a = askew(a if a is not None else V(0, 0, 1), d)
        b = np.cross(d, a)
        rings.append([c + (a * math.cos(t) + b * math.sin(t)) * r for t in np.linspace(0, 2 * math.pi, n, endpoint=False)])
    return loft(rings)


HOLDS = []
for sd in (1, -1):
    root, held = V(0.06, 0.30, 0.00), on_way(HELD)
    pts, faces = tube('hold', [mix(root, held, t) for t in np.linspace(0, 0.97, 9)], [0.19, 0.175, 0.155, 0.138, 0.126, 0.118, 0.112, 0.104, 0.08])
    h = Part(thing('hold', (pts + NECK) * [1, sd, 1], faces)).by(HEAD)
    h.color[:] = rgb(0x1a1538)
    h.mat[:, 0] = 0.5
    HOLDS.append(h)

# ---------------------------------------------------------------- fins and claws

say('fins')
GREEN = [(0, 0x0b5f3c), (0.25, 0x159a50), (0.55, 0x3ccf55), (0.8, 0x9df24e), (1, 0xeaff9a)]


def sheet(name, rows, n=22):
    """A fin: rows of (front edge, back edge, half thick, flank), root to tip, with rays on it
    that run from the front of its root to its back edge."""
    rings, tone = [], []
    m = len(rows)
    for i, (front, back, thick, flank) in enumerate(rows):
        t = i / (m - 1)
        us = (1 - np.cos(np.linspace(0, np.pi, n // 2 + 1))) / 2
        def at(u, s):
            ray = sum(np.exp(-(((u - c) / 0.050) ** 2)) for c in rays(t))
            th = thick * (np.sin(np.pi * u**0.62) ** 0.9 * 0.85 + 0.15 * (0 < u < 1) + 0.32 * ray * math.sin(math.pi * u) ** 0.5)
            return front + (back - front) * u + flank * s * th, ray
        pairs = [at(u, 1) for u in us] + [at(u, -1) for u in us[-2:0:-1]]
        rings.append([p for p, _ in pairs])
        tone += [(t, min(r, 1)) for _, r in pairs]
    pts, faces = loft(rings)
    tone = np.array(tone + [(0, 0), (1, 0)])
    p = Part(thing(name, pts, faces))
    p.color = mix(ramp(tone[:, 0], GREEN), ramp(tone[:, 0], [(0, 0x0a4a34), (0.6, 0x12803f), (1, 0x8de84c)]), (tone[:, 1] * 0.55)[:, None])
    p.mat[:, 0], p.mat[:, 3] = 0.65, 0.9
    p.mat[:, 2] = 0.10 + 0.45 * smooth(tone[:, 0] * 1.1 - 0.15)
    return p, tone[:, 0]


def rays(t):
    return [0.30 + 0.16 * t, 0.56 + 0.12 * t, 0.80 + 0.06 * t]


def notch(t, n):
    """A back edge torn between its rays."""
    k = (t * n) % 1
    return (k**1.6) * (1 - t) ** 0.3


rows = []
for t in np.linspace(0, 1, 30):
    mid, z = 0.04 - 0.58 * t**1.5, 0.94 + 1.26 * t
    long = 0.50 * (1 - t) ** 0.80 + 0.012
    rows.append((V(mid + long, 0, z), V(mid - long + 0.11 * notch(t, 4.0) * (t < 0.99), 0, z - 0.34 * (1 - t) ** 2.2), 0.115 * (1 - t) ** 0.85 + 0.010, V(0, 1, 0)))
FINNED, t = sheet('fin', rows)
w = np.zeros((len(t), 3))
w[:, 0], w[:, 1], w[:, 2] = np.clip(1 - 2 * t, 0, 1), 1 - np.abs(2 * t - 1), np.clip(2 * t - 1, 0, 1)
FINNED.held([FIN, FIN + 1, FIN + 2], w)
FINS = [FINNED]

# small ones after it, down to the tail
for f, high, bone in ((-0.72, 0.25, TAIL), (-1.02, 0.21, TAIL + 2), (-1.30, 0.17, TAIL + 3), (-1.55, 0.13, TAIL + 5)):
    st = np.array(BODY)
    foot = float(spline(np.array([f]), st[:, 0], st[:, 1])[0] + spline(np.array([f]), st[:, 0], st[:, 3])[0]) - 0.02
    rows = []
    for t in np.linspace(0, 1, 9):
        mid, long = f - high * 0.95 * t**1.3, high * 0.52 * (1 - t) ** 0.85 + 0.008
        rows.append((V(mid + long, 0, foot + high * t), V(mid - long, 0, foot + high * t - 0.05 * (1 - t) ** 2), 0.045 * (1 - t) ** 0.8 + 0.007, V(0, 1, 0)))
    c, _ = sheet('finlet', rows, 12)
    FINS.append(c.by(bone))

# two pairs behind, on its flanks: spread up and out, swept back towards the tail; steeper
# than the camera looks down, or the near ones are only an edge from the side
for f, high, bone in ((-0.66, 0.60, TAIL), (-1.16, 0.45, TAIL + 3)):
    st = np.array(BODY)
    z, wide, tall = (float(spline(np.array([f]), st[:, 0], st[:, k])[0]) for k in (1, 2, 3))
    for sd in (1, -1):
        out = unit(V(-0.55, 0.56, 0.84))
        root = V(f, wide * 0.66, z + tall * 0.52)
        flank = unit(np.cross(out, V(1, 0, 0)))
        rows = []
        for t in np.linspace(0, 1, 18):
            c = root + out * high * 1.12 * t + V(-0.16 * high * t * t, 0, 0)
            long = high * 0.46 * (1 - t) ** 0.80 + 0.008
            front, back = c + V(long, 0, 0), c - V(long * (1 - 0.42 * notch(t, 3) * (t < 0.99)), 0, 0)
            rows.append((front * [1, sd, 1], back * [1, sd, 1], 0.050 * (1 - t) ** 0.8 + 0.006, flank * [1, sd, 1]))
        c, t = sheet('flank', rows, 16)
        # its tip gives a little, with the next length of the tail
        FINS.append(c)
        c.held([bone, bone + 1], np.stack([1 - 0.6 * t, 0.6 * t], -1))

# at its cheeks
for i, sd in enumerate((-1, 1)):
    root, out = NECK + V(0.06, 0.37, 0.13), V(-0.50, 0.18, 0.16)
    long, out = np.linalg.norm(out), unit(out)
    up = askew(V(0.1, 0.15, 1), out)
    flank = np.cross(out, up)
    rows = []
    for t in np.linspace(0, 1, 16):
        c = root + out * long * 1.15 * t
        high = 0.20 * (1 - t) ** 0.7 * (0.55 + 1.3 * t) + 0.006
        rows.append(((c + up * high) * [1, sd, 1], (c - up * high * (0.75 - 0.30 * notch(t, 3))) * [1, sd, 1], 0.036 * (1 - t) ** 0.7 + 0.005, flank * [1, sd, 1]))
    c, _ = sheet('cheek', rows, 16)
    FINS.append(c.by(CHEEK + i))

# at the end of its tail, upright
end = V(TAIL_AT[7], 0, TAIL_Z)
rows = []
for u in np.linspace(-1, 1, 27):
    a = abs(u)
    high = 0.56 if u > 0 else 0.44
    c = end + V(0.05 - 0.42 * a**1.5, 0, u * high)
    wide = 0.190 * (1 - a**1.5) + 0.010
    rows.append((c + V(wide, 0, 0), c - V(wide * (1 - 0.35 * notch(a, 3)), 0, 0), 0.036 * (1 - a) + 0.007, V(0, 1, 0)))
t = np.linspace(-1, 1, 27)
s, _ = sheet('stern', rows, 18)
high = np.abs(s.p[:, 2] - TAIL_Z) / 0.5
s.color = mix(ramp(0.45 + 0.55 * high, GREEN), rgb(0x12803f), 0.15)
s.mat[:, 2] = 0.20 + 0.35 * np.clip(high, 0, 1)
FINS.append(s.by(STERN))

CLAWS = []
for i, sd in enumerate((-1, 1)):
    for way in ways():
        a, b, c = PALM + way * 0.05 + ALONG * 0.00, PALM + way * 0.54 - ALONG * 0.03, PALM + way * 0.36 + ALONG * CLAW
        at = lambda t: (1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c
        across = unit(np.cross(way, ALONG))
        rings, tone = [], []
        ts = [0, 0.07, 0.15, 0.25, 0.36, 0.48, 0.60, 0.71, 0.81, 0.90, 0.96, 1.0]
        for t in ts:
            d = unit(at(min(t + 0.03, 1)) - at(max(t - 0.03, 0)))
            out = np.cross(across, d)
            r = 0.104 * (1 - t) ** 0.72 * min(0.62 + t * 3.2, 1) + 0.004
            # a drop: an edge along the inside of the hook, round on its back
            for g in np.linspace(0, 2 * math.pi, 12, endpoint=False):
                x, y = math.sin(g), math.cos(g)
                rings.append(at(t) + across * r * 0.80 * x * (1 - 0.22 * max(-y, 0)) + out * r * (1.05 * y if y > 0 else 1.25 * y))
                tone.append((t, y))
        pts, faces = loft(np.array(rings).reshape(len(ts), 12, 3))
        p = Part(thing('claw', pts * [1, sd, 1], faces), crease=math.radians(70)).by(ARM + 5 * i + 4)
        tone = np.array(tone + [(0, 0), (1, 0)])
        p.color = ramp(tone[:, 0], [(0, 0x07382c), (0.14, 0x0f6a43), (0.42, 0x24b455), (0.75, 0x86ea4c), (1, 0xf2ffb0)])
        p.mat[:, 0], p.mat[:, 3] = 0.95, 0.5
        p.mat[:, 2] = 0.38 * smooth(tone[:, 0] * 1.2 - 0.25)
        CLAWS.append(p)

# splinters of steel, each on a bone of its own: along, across and up of it
SPLINTERS = []
for n in range(5):
    k = 1 + 0.25 * math.sin(n * 2.4)
    pts, faces = loft([[V(x * k, math.sin(a) * r, math.cos(a) * r * 0.5) for a in np.linspace(0.4, 2 * math.pi + 0.4, 5, endpoint=False)] for x, r in ((-0.13, 0.004), (-0.03, 0.062), (0.05, 0.050), (0.14, 0.004))])
    p = Part(thing('chip', pts + [0, 0, 6 + n], faces), crease=math.radians(20)).by(CHIPS + n)
    p.p = pts
    p.color[:] = rgb(0x9fe9ff)
    p.mat[:] = [0.9, 1, 0.1, 0]
    p.kind, p.group = 3, 'shard'
    SPLINTERS.append(p)

# ---------------------------------------------------------------- light in the corners, and out

say('light')
standing = [skin, MASK, CHIN, *HOLDS, *FINS, *CLAWS, *[t for t in TUSKS if t.group in ('body', 'whole')]]
for t in TUSKS:
    t.ob.hide_render = t.group not in ('body', 'whole')
bake_ao(standing, 0.55, int(opt('--samples', 48)))
skin.ao = mix(skin.ao, 1, by_vein * 0.8)
# the thin edges of what is stuck in the flesh see none at all where nobody looks
for p in (*FINS, *CLAWS):
    p.ao = mix(p.ao, 1, 0.25)
TUSKS[2].ao[:] = 0.9

parts = [skin, *ribs, MASK, CHIN, *EYES, *HOLDS, *FINS, *CLAWS, *TUSKS, *SPLINTERS]
os.makedirs(os.path.dirname(OUT), exist_ok=True)
write(OUT, parts, ['body', 'whole', 'broken', 'shard'])
if opt('--blend', None):
    for p in parts:
        me = p.ob.data
        for name, v in (('Col', np.c_[p.color, np.ones(len(p.color))]), ('Mat', p.mat), ('More', np.c_[p.run, p.rage, p.ao, np.ones(len(p.ao))])):
            a = me.color_attributes.get(name) or me.color_attributes.new(name, 'FLOAT_COLOR', 'POINT')
            a.data.foreach_set('color', np.asarray(v, F).ravel())
        for f in me.polygons:
            f.use_smooth = True
    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(opt('--blend', None)))
say('done')
