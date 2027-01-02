"""Pháo Đài Dung Nham, the boss of the volcano, as a solid model: a tortoise in black armour
with lava in the seams of its shell and three mortars on its back.

  /Applications/Blender.app/Contents/MacOS/Blender -b -P art-direction/blender/fortress.py -- [--blend FILE]

writes web/assets/bosses/fortress.mesh, what the game draws it from. It is modelled as it
stands, and is all of stiff parts but for its neck: where its bones are is the same in
crates/client/src/bosses/fortress.rs.
"""

import math
import os
import sys

import bpy
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import Part, apply, bake_ao, faced, flip, loft, mix, rgb, smooth, thing, unit, write  # noqa: E402

args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
opt = lambda name, other: args[args.index(name) + 1] if name in args else other
OUT = opt('--out', os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../web/assets/bosses/fortress.mesh'))
bpy.ops.wm.read_factory_settings(use_empty=True)
V = lambda *a: np.array(a, float)
PI, TAU = math.pi, 2 * math.pi
D = math.radians

# ---------------------------------------------------------------- its bones, as it stands

BODY, NECK, HEAD, JAW, TAIL, CANNON, PLATE, LEG = 0, 1, 3, 4, 5, 7, 10, 18
# the neck comes out of the shell at the first, bends at the second, and holds the head at the third
SPINE = [V(0.68, 0, 0.50), V(0.86, 0, 0.58), V(1.00, 0, 0.69)]
CHIN = V(1.04, 0, 0.60)
BIG = 1.12
RUMP = [V(-0.84, 0, 0.44), V(-1.10, 0, 0.34)]
# hip, knee, ankle and where the foot stands, of the front and the hind leg on one side
LEGS = [(V(0.55, 0.56, 0.52), V(0.77, 0.79, 0.44), V(0.80, 0.82, 0.15), V(0.82, 0.84, 0.0)),
        (V(-0.55, 0.54, 0.52), V(-0.75, 0.74, 0.43), V(-0.77, 0.76, 0.15), V(-0.77, 0.77, 0.0))]
# a mortar: where it stands on the shell, which way it points, how large it is
MORTARS = [(D(-66), 0.52, D(36), 1.0), (D(66), 0.52, D(36), 1.0), (PI, 0.42, D(20), 1.14)]

# as in body.frag
PLAIN, VEINS, LENS, STEEL = 0, 1, 2, 3
PLATES, EDGE, RIM = 0x2C2C32, 0x5C5C66, 0x25252A
GREAVE, GUN, BORE = 0x2D2D34, 0x28282D, 0x151517
EMBER = 0xD8380A
SKIN, HIDE = 0x6A5B41, 0x453A2A
BEAK, CLAW, EYE = 0x8A909E, 0x6B707D, 0xFFD21A

parts = []


def part(name, pts, faces, bone, color, bevel=0.0, kind=PLAIN, own=0.0, angle=28):
    """What is stiff: on one bone, of one colour."""
    ob = thing(name, pts, faces)
    if bevel:
        apply(ob, 'BEVEL', width=bevel, segments=1, limit_method='ANGLE', angle_limit=D(angle), use_clamp_overlap=True)
    p = Part(ob, normals=faced(ob)).by(bone)
    p.color[:] = rgb(color)
    p.kind, p.mat[:, 2] = kind, own
    parts.append(p)
    return p


def lava(name, pts, faces, bone, hot):
    """Light of its own, all of it: `hot` (0..1) at each point, from red to yellow."""
    p = part(name, pts, faces, bone, 0xFFFFFF, kind=VEINS, own=1.0)
    p.run = np.clip(hot(p.p), 0, 1)
    return p


def turned(rings, at, way, n=20, first=0.0):
    """Rings of (radius, how far along) turned about the line from `at` going `way`."""
    way = unit(way)
    a = unit(np.cross(way, V(0, 1, 0) if abs(way[1]) < 0.9 else V(1, 0, 0)))
    b = np.cross(way, a)
    g = first + np.arange(n) * TAU / n
    return loft([[at + way * l + r * (math.cos(t) * a + math.sin(t) * b) for t in g] for r, l in rings])


# ---------------------------------------------------------------- the shell

LONG, WIDE, HIGH, FOOT = 1.00, 0.90, 0.72, 0.60


def dome(q, s=1.0):
    """The points of the shell over `q`, a map of it seen from above: (0, 0) its top, 1 away from
    there its rim, as far on the map as along the shell."""
    q = np.atleast_2d(np.asarray(q, float))
    t = np.linalg.norm(q, axis=1)
    way = q / np.maximum(t, 1e-9)[:, None]
    r = np.sin(np.clip(t, 0, 1.1) * PI / 2)
    up = np.maximum(1 - np.abs(r) ** 2.5, 0) ** (1 / 1.9)
    return np.stack([LONG * s * r * way[:, 0], WIDE * s * r * way[:, 1], FOOT + HIGH * s * up - (1 - s) * 0.05], 1)


def spot(phi, t):
    return V(t * math.cos(phi), t * math.sin(phi))


def inset(poly, d):
    """A convex outline (going round to the left) drawn in by `d`, of one or of each of its sides."""
    d = np.broadcast_to(d, len(poly))
    n, lines = len(poly), []
    for i in range(n):
        a, b = poly[i], poly[(i + 1) % n]
        e = unit(b - a)
        side = V(-e[1], e[0])
        lines.append((side, side @ a + d[i]))
    return np.array([np.linalg.solve([lines[i - 1][0], lines[i][0]], [lines[i - 1][1], lines[i][1]]) for i in range(n)])


def along(poly, k):
    """`k` points to each side of an outline."""
    return np.concatenate([[mix(a, b, i / k) for i in range(k)] for a, b in zip(poly, np.roll(poly, -1, 0))])


def scute(n, poly, crack=None):
    """A plate of the shell: it stands out of the lava, its edge broken, its top nearly flat. Its
    side `crack` lies close against the next one."""
    k = 5
    shut = np.arange(len(poly)) == (-1 if crack is None else crack)
    gap, edge = np.where(shut, 0.003, 0.034), np.where(shut, 0.014, 0.040)
    ring = lambda d, s: dome(along(inset(poly, d), k), s)
    top = ring(gap + edge, 1.045)
    mid = top.mean(0)
    normal = np.linalg.svd(top - mid)[2][2]
    normal = normal if normal[2] > 0 else -normal
    flat = lambda p, by: p - ((p - mid) @ normal)[:, None] * normal * by
    rings = [ring(gap, 0.90), ring(gap, 1.0), flat(top, 0.55)]
    rings += [flat(mix(mid, top, f), 0.55) + normal * 0.020 * (1 - f) for f in (0.84, 0.45)]
    pts, faces = loft(rings)
    p = part('scute', pts, faces, PLATE + n, PLATES)
    m = len(top)
    p.color[2 * m:3 * m] = rgb(EDGE)
    p.color[m:2 * m] = mix(rgb(PLATES), rgb(EDGE), 0.35)
    # the lava shines on its sides
    p.color[:m], p.mat[:m, 2] = rgb(EMBER), 1.0
    return p


ROUND = [D(30 + 60 * i) for i in range(6)]
# the one at the top is cracked across, which shows as the two halves part
top = [spot(a, 0.37) for a in ROUND]
fore, aft = mix(top[0], top[5], 0.36), mix(top[2], top[3], 0.30)
scute(0, np.array([fore, top[0], top[1], top[2], aft]), crack=4)
scute(1, np.array([aft, top[3], top[4], top[5], fore]), crack=4)
for i in range(6):
    a, b = D(60 * i - 30), D(60 * i + 30)
    scute(2 + i, np.array([spot(a, 0.37), spot(a, 0.84), spot((a + b) / 2, 0.90), spot(b, 0.84), spot(b, 0.37)]))

# what is under them: brighter here, darker there, and hottest at the top
ts, n = np.linspace(0.02, 0.97, 22), 56
blotch = lambda p: 0.5 + 0.5 * np.sin(p[:, 0] * 7.0 + 1.3) * np.cos(p[:, 1] * 8.0 + 0.4)
lava('core', *loft([dome([spot(TAU * i / n, t) for i in range(n)], 0.945) for t in ts]), BODY, lambda p: 0.18 + 0.50 * (p[:, 2] - FOOT) / HIGH + 0.32 * blotch(p))

# its rim: blocks side by side, higher over the head
BLOCKS = 14
SECTION = [(0.86, -0.02), (1.05, -0.13), (1.155, -0.09), (1.165, 0.06), (1.05, 0.145), (0.90, 0.10)]
for i in range(BLOCKS):
    a, b = TAU * (i + 0.5) / BLOCKS + 0.014, TAU * (i + 1.5) / BLOCKS - 0.014
    rings = []
    for g in np.linspace(a, b, 6):
        lift = 0.060 * max(math.cos(g), 0) ** 6 + 0.025 * max(-math.cos(g), 0) ** 6
        rings.append([V(LONG * r * math.cos(g), WIDE * r * math.sin(g), FOOT + z + lift) for r, z in SECTION])
    p = part('rim', *loft(rings), BODY, RIM, bevel=0.018, angle=24)
    high = smooth((p.p[:, 2] - FOOT - 0.06) / 0.07)
    p.color[:] = mix(rgb(RIM), rgb(EDGE), high[:, None] * 0.55)

# its belly
ring = lambda s, z: [V(0.92 * s * math.cos(g), 0.82 * s * math.sin(g), z) for g in np.linspace(0, TAU, 28, endpoint=False)]
part('belly', *loft([ring(0.74, 0.235), ring(0.92, 0.27), ring(1.0, 0.36), ring(1.0, 0.56)]), BODY, HIDE, bevel=0.02)
# which it shows as it rears up: lava, and plates over it, two and two
oval = lambda s: [V(0.72 * s * math.cos(g), 0.60 * s * math.sin(g), 0) for g in np.linspace(0, TAU, 24, endpoint=False)]
lava('hearth', *loft([[p + V(0, 0, z) for p in oval(s)] for s, z in ((1.0, 0.26), (0.97, 0.222))]), BODY, lambda p: 0.95 - 0.75 * np.linalg.norm(p[:, :2], axis=1) / 0.72)
for a, b in ((-0.70, -0.27), (-0.23, 0.23), (0.27, 0.70)):
    for sd in (-1, 1):
        edge = lambda x: 0.60 * math.sqrt(max(1 - (x / 0.74) ** 2, 0.02))
        corners = [(a, 0.022), (b, 0.022), (b, edge(b)), ((a + b) / 2, edge((a + b) / 2)), (a, edge(a))]
        mid = np.mean(corners, 0)
        rings = [[V(*(mid + (np.array(c) - mid) * s), z) * [1, sd, 1] for c in corners] for s, z in ((1.0, 0.25), (1.0, 0.212), (0.88, 0.190))]
        p = part('plastron', *loft(rings), BODY, PLATES, bevel=0.010)
        p.color[:] = mix(rgb(EDGE), rgb(PLATES), smooth((p.p[:, 2] - 0.19) / 0.03)[:, None])

# ---------------------------------------------------------------- the mortars

for i, (phi, t, lean, size) in enumerate(MORTARS):
    at = dome(spot(phi, t))[0]
    way = V(math.sin(lean) * math.cos(phi), math.sin(lean) * math.sin(phi), math.cos(lean))
    # the ring it turns in stays on the shell
    p = part('collar', *turned([(0.235 * size, -0.12), (0.235 * size, 0.035), (0.205 * size, 0.075), (0.150 * size, 0.075)], at, way, 16), BODY, RIM, bevel=0.012)
    p.color[:] = mix(rgb(RIM), rgb(EDGE), 0.25)
    # the hole it leaves as it breaks off
    lava('vent', *turned([(r * size, l * size) for r, l in ((0.003, 0.05), (0.138, 0.05), (0.138, 0.082), (0.003, 0.092))], at, way, 16), BODY, lambda p, at=at, size=size: 1.0 - 0.7 * np.linalg.norm(p - at, axis=1) / (0.16 * size))
    barrel = [(0.02, -0.08), (0.158, -0.08), (0.166, 0.12), (0.192, 0.13), (0.192, 0.180), (0.158, 0.190), (0.152, 0.315), (0.190, 0.330), (0.200, 0.435), (0.186, 0.460),
              (0.145, 0.460), (0.135, 0.38), (0.02, 0.38)]
    p = part('barrel', *turned([(r * size, l * size) for r, l in barrel], at, way, 22), CANNON + i, GUN)
    far = (p.p - at) @ way / size
    wide = np.linalg.norm((p.p - at) - ((p.p - at) @ way)[:, None] * way, axis=1) / size
    p.color[:] = np.where(((wide > 0.175) & (far > 0.11))[:, None], mix(rgb(GUN), rgb(EDGE), 0.6), rgb(GUN))
    p.color[(far > 0.37) & (wide < 0.147)] = rgb(BORE)
    lava('bore', *turned([(r * size, l * size) for r, l in ((0.003, 0.36), (0.139, 0.36), (0.139, 0.405), (0.085, 0.422), (0.003, 0.428))], at, way, 22),
         CANNON + i, lambda p, at=at, way=way, size=size: 1.0 - 0.62 * np.linalg.norm((p - at) - ((p - at) @ way)[:, None] * way, axis=1) / (0.139 * size))

# ---------------------------------------------------------------- neck and head

mid = [V(0.52, 0, 0.47), V(0.64, 0, 0.49), V(0.75, 0, 0.53), V(0.85, 0, 0.58), V(0.93, 0, 0.635), V(1.00, 0, 0.69), V(1.07, 0, 0.73)]
radii = [0.285, 0.28, 0.27, 0.255, 0.24, 0.225, 0.19]
rings = []
for k, (c, r) in enumerate(zip(mid, radii)):
    d = unit(mid[min(k + 1, 6)] - mid[max(k - 1, 0)])
    up = V(-d[2], 0, d[0])
    rings.append([c + r * (1.06 * math.cos(g) * V(0, 1, 0) + 0.90 * math.sin(g) * up) for g in np.linspace(0, TAU, 20, endpoint=False)])
neck = part('neck', *loft(rings), NECK, SKIN)
on = lambda at: smooth((neck.p @ unit(SPINE[2] - SPINE[0]) - at @ unit(SPINE[2] - SPINE[0])) / 0.14 + 0.5)
w = [on(at) for at in SPINE]
neck.held([BODY, NECK, NECK + 1, HEAD], np.stack([1 - w[0], w[0] * (1 - w[1]), w[1] * (1 - w[2]), w[2]], 1) + 1e-4)
neck.color[:] = mix(rgb(HIDE), rgb(SKIN), smooth((neck.p[:, 2] - 0.36) / 0.30)[:, None])
# plates over the nape
for bone, c, k in ((NECK, V(0.79, 0, 0.555), 1.0), (NECK + 1, V(0.935, 0, 0.645), 0.93)):
    d = unit(SPINE[2] - SPINE[0])
    up = V(-d[2], 0, d[0])
    arch = lambda f, r: [c + d * f + up * (0.012 + r * k * math.cos(g) * 0.94) + V(0, r * k * math.sin(g) * 1.06, 0) for g in np.linspace(D(-80), D(80), 8)]
    shell = [arch(-0.075, 0.255), arch(-0.070, 0.300), arch(0.050, 0.288), arch(0.065, 0.245)]
    part('nape', *loft(np.array(shell).transpose(1, 0, 2)), bone, GREAVE, bevel=0.012)


def block(name, stations, bone, color, bevel=0.016, kind=PLAIN, side=0.0, **how):
    """A form of flat sides along the way it looks: stations of (forward, half width at the top
    and below, top, middle, bottom), its corners cut."""
    rings = []
    for f, wt, wb, top, mid_, low in stations:
        half = [(wt * 0.62, top), (wt, mix(top, mid_, 0.42)), (wb, mid_), (wb * 0.72, low)]
        rings.append([V(f, side + y, z) for y, z in half] + [V(f, side - y, z) for y, z in half[::-1]])
    return part(name, *loft(rings), bone, color, bevel=bevel, kind=kind, **how)


# forward, half width above and below, top, middle, bottom: its forehead slopes, for the face to
# be seen from above
block('skull', [(0.96, 0.175, 0.215, 0.870, 0.73, 0.585), (1.06, 0.250, 0.290, 0.985, 0.75, 0.585), (1.17, 0.245, 0.300, 0.990, 0.76, 0.590), (1.39, 0.160, 0.245, 0.835, 0.72, 0.605)], HEAD, GREAVE)
beak = block('beak', [(1.345, 0.180, 0.252, 0.868, 0.72, 0.597), (1.45, 0.140, 0.200, 0.822, 0.70, 0.580), (1.55, 0.086, 0.130, 0.745, 0.655, 0.550), (1.625, 0.040, 0.062, 0.640, 0.590, 0.500), (1.660, 0.006, 0.010, 0.515, 0.490, 0.445)],
             HEAD, BEAK, kind=STEEL)
beak.color[:] = mix(rgb(0x5A5E69), rgb(BEAK), smooth((beak.p[:, 0] - 1.38) / 0.2)[:, None])
jaw = block('jaw', [(0.97, 0.205, 0.185, 0.590, 0.53, 0.470), (1.14, 0.245, 0.215, 0.586, 0.515, 0.450), (1.34, 0.190, 0.160, 0.576, 0.505, 0.450), (1.48, 0.100, 0.082, 0.560, 0.512, 0.470), (1.565, 0.016, 0.013, 0.545, 0.530, 0.512)], JAW, GREAVE, bevel=0.012)
jaw.color[:] = mix(rgb(GREAVE), rgb(0x666A75), smooth((jaw.p[:, 0] - 1.22) / 0.2)[:, None])
# the fire in its throat lies on the jaw, and shows as that opens
lava('throat', *loft([[V(f, y, z) for y, z in ((w_, 0.575), (w_ * 0.9, 0.600), (-w_ * 0.9, 0.600), (-w_, 0.575))] for f, w_ in ((1.02, 0.180), (1.20, 0.190), (1.38, 0.125), (1.48, 0.055))]), JAW, lambda p: 1.05 - 0.9 * (p[:, 0] - 1.02) / 0.5)
for sd in (-1, 1):
    # the eye, on the corner of the forehead, slanting down to the beak
    look = unit(V(0.56, sd * 0.46, 0.70))
    a = unit(np.cross(np.cross(look, V(-0.62, sd * 0.72, 0.30)), look))
    b = np.cross(a, look)
    b = b if b[2] > 0 else -b
    c = V(1.300, sd * 0.158, 0.868)
    eye = [[c + look * d + r * (0.108 * math.cos(g) * a + 0.060 * math.sin(g) * b) for g in np.linspace(0, TAU, 18, endpoint=False)] for r, d in ((1.0, -0.03), (1.0, 0.026), (0.72, 0.050), (0.1, 0.060))]
    p = part('eye', *loft(eye), HEAD, EYE, kind=LENS, own=1.0)
    z = (p.p - c) @ b
    p.run, p.rage[:] = np.clip((z + 0.060) / 0.120, 0, 1), 1
    # the brow over it, a wedge of armour that goes on behind as a horn
    line = [(c - a * 0.165 + b * 0.040, 0.030), (c - a * 0.060 + b * 0.078, 0.052), (c + a * 0.090 + b * 0.088, 0.060), (V(1.06, sd * 0.325, 1.010), 0.050), (V(0.93, sd * 0.365, 1.075), 0.032), (V(0.82, sd * 0.385, 1.150), 0.004)]
    hood = [[at + look * (0.020 + r * x_) + b * r * y for x_, y in ((1.0, -0.9), (1.0, 0.8), (-1.2, 1.0), (-1.2, -0.9))] for at, r in line]
    p = part('brow', *loft(hood), HEAD, EDGE, bevel=0.008)
    p.color[:] = mix(rgb(0x3C3C44), rgb(0x757782), smooth((1.10 - p.p[:, 0]) / 0.25)[:, None])
    # a cheek guard
    cheek = [[V(f, sd * y, z) for y, z in ((0.22, hi), (0.325, hi - 0.03), (0.325, lo + 0.03), (0.22, lo))] for f, hi, lo in ((1.00, 0.77, 0.57), (1.13, 0.78, 0.50), (1.26, 0.70, 0.54))]
    part('cheek', *loft(cheek), HEAD, PLATES, bevel=0.012)
# a ridge down the middle of its forehead
part('crest', *loft([[V(f, y, z) for y, z in ((0.030 * k, top), (0.050 * k, top - 0.05), (-0.050 * k, top - 0.05), (-0.030 * k, top))] for f, top, k in ((0.97, 0.90, 0.7), (1.08, 1.030, 1.0), (1.18, 1.025, 1.0), (1.38, 0.870, 0.6))]), HEAD, EDGE, bevel=0.008)

# all of it a little larger than it was drawn
for p in parts:
    if p.bones[0][0] in (HEAD, JAW) and p is not neck:
        p.p = SPINE[2] + (p.p - SPINE[2]) * BIG
        p.ob.data.vertices.foreach_set('co', flip(p.p).astype(np.float32).ravel())

# ---------------------------------------------------------------- the tail

stations = [(-0.72, 0.44, 0.17), (-0.86, 0.42, 0.155), (-1.00, 0.375, 0.130), (-1.14, 0.325, 0.100), (-1.28, 0.285, 0.066), (-1.38, 0.275, 0.030)]
tail = part('tail', *loft([[V(f, r * 1.1 * math.cos(g), z + r * math.sin(g)) for g in np.linspace(0, TAU, 12, endpoint=False)] for f, z, r in stations]), TAIL, SKIN)
x = tail.p[:, 0]
w = np.stack([smooth((x + 0.90) / 0.14), (1 - smooth((x + 0.90) / 0.14)) * smooth((x + 1.16) / 0.14), 1 - smooth((x + 1.16) / 0.14)], 1)
tail.held([BODY, TAIL, TAIL + 1], np.maximum(w, 1e-4))
for bone, f, z, r in ((TAIL, -1.00, 0.44, 0.125), (TAIL + 1, -1.22, 0.36, 0.095)):
    part('ridge', *loft([[V(f + d, y * r, z + h) for y, h in ((1, -0.06), (0.55, 0.05), (-0.55, 0.05), (-1, -0.06))] for d, r in ((0.09, r), (-0.09, r * 0.8))]), bone, GREAVE, bevel=0.012)

# ---------------------------------------------------------------- the legs

for pair, (hip, knee, ankle, foot) in enumerate(LEGS):
    for n, sd in enumerate((-1, 1)):
        bone, m = LEG + 3 * (2 * pair + n), V(1, sd, 1)
        h, k, a, f = hip * m, knee * m, ankle * m, foot * m
        fore = 1 if pair == 0 else -1
        # thigh: thick and bare
        way = unit(k - h)
        rings = [(0.05, -0.16), (0.17, -0.10), (0.215, 0.02), (0.205, 0.16), (0.180, 0.30), (0.120, 0.40), (0.03, 0.43)]
        p = part('thigh', *turned(rings, h, way, 16), bone, SKIN)
        p.color[:] = mix(rgb(HIDE), rgb(SKIN), smooth((p.p[:, 2] - 0.40) / 0.22)[:, None])
        # a greave of eight flat sides, wider below, with a peak over the knee
        out = unit(V(0.45 * fore, sd, 0))
        side = V(-out[1], out[0], 0)
        up = unit(k - a)
        base = f * V(1, 1, 0)
        cut = [(1.0, 0.42), (1.0, -0.42), (0.52, -1.0), (-0.62, -1.0), (-1.0, -0.5), (-1.0, 0.5), (-0.62, 1.0), (0.52, 1.0)]
        level = lambda r, z, peak: [mix(a, k, (z - a[2]) / (k[2] - a[2])) * V(1, 1, 0) + out * x_ * r + side * y * r * 0.94 + V(0, 0, z + peak * max(x_, 0)) for x_, y in cut]
        p = part('greave', *loft([level(0.168, 0.115, 0), level(0.214, 0.125, 0), level(0.222, 0.215, 0), level(0.196, 0.43, 0.035), level(0.160, 0.475, 0.055)]), bone + 1, GREAVE, bevel=0.016, angle=20)
        p.color[:] = mix(rgb(GREAVE), rgb(EDGE), smooth((p.p[:, 2] - 0.43) / 0.05)[:, None] * 0.6)
        # a seam of lava where it opens over the knee
        lava('seam', *loft([level(r, z, 0.050) for r, z in ((0.10, 0.44), (0.150, 0.455), (0.140, 0.478), (0.05, 0.478))]), bone + 1, lambda p: 0.35 + 0.3 * blotch(p))
        # the foot, and three claws
        rings = [[base + V(0.015 * fore, 0, 0) + r * (math.cos(g) * out * 1.10 + math.sin(g) * side) + V(0, 0, z) for g in np.linspace(0, TAU, 18, endpoint=False)] for r, z in ((0.175, 0.0), (0.215, 0.03), (0.210, 0.09), (0.165, 0.155), (0.08, 0.19))]
        p = part('foot', *loft(rings), bone + 2, SKIN)
        p.color[:] = mix(rgb(HIDE), rgb(SKIN), smooth((p.p[:, 2] - 0.01) / 0.10)[:, None])
        ahead = unit(V(1, sd * (0.45 if pair == 0 else 0.25), 0))
        for g in (-0.62, 0.0, 0.62):
            d = ahead * math.cos(g) + V(-ahead[1], ahead[0], 0) * math.sin(g)
            c = base + d * 0.165
            across = V(-d[1], d[0], 0)
            claw = [[c + d * l + across * r * math.cos(t) * 0.9 + V(0, 0, z + r * math.sin(t)) for t in np.linspace(PI / 6, PI / 6 + TAU, 6, endpoint=False)] for l, z, r in ((-0.03, 0.070, 0.062), (0.07, 0.066, 0.058), (0.145, 0.040, 0.034), (0.20, 0.012, 0.005))]
            part('claw', *loft(claw), bone + 2, CLAW, kind=STEEL)

# ---------------------------------------------------------------- light in the corners, and out

bake_ao(parts, 0.50, int(opt('--samples', 48)))
for p in parts:
    # corners deep, but never black: it is dark enough
    p.ao = 0.22 + 0.78 * np.clip(p.ao, 0, 1) ** 0.9
os.makedirs(os.path.dirname(OUT), exist_ok=True)
write(OUT, parts, ['body'])
if opt('--blend', None):
    for p in parts:
        me = p.ob.data
        a = me.color_attributes.get('Col') or me.color_attributes.new('Col', 'FLOAT_COLOR', 'POINT')
        a.data.foreach_set('color', np.c_[p.color, np.ones(len(p.color))].astype(np.float32).ravel())
    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(opt('--blend', None)))
