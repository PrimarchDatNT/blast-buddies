"""What every boss modelled in Blender is made with: soft shapes (distance fields) melted
into one skin, lofts for what is forged or grown in one piece, the light that gets into
the corners, and the file the game reads (crates/client/src/mesh.rs).

Lengths are a boss's own, on the axes of its body in the game: forward, sideways (to the
right of the screen when it looks away from the viewer), up. Blender's y is the other way
round, so a mesh is turned over as it goes in and out.
"""

import gzip
import struct

import bmesh
import bpy
import numpy as np
import openvdb

F = np.float32


def unit(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def askew(q, d):
    """What of q is square to d, one long."""
    q, d = np.asarray(q, float), unit(d)
    return unit(q - (q * d).sum(-1, keepdims=True) * d)


def smooth(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (b - a) * t


def rgb(h):
    return np.array([(h >> 16) & 255, (h >> 8) & 255, h & 255], float) / 255


def ramp(t, stops):
    """Colours along t: stops are (t, 0xRRGGBB)."""
    at = [s[0] for s in stops]
    cols = np.array([rgb(s[1]) for s in stops])
    return np.stack([np.interp(t, at, cols[:, k]) for k in range(3)], -1)


# ---------------------------------------------------------------- distance fields

def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def smax(a, b, k):
    return -smin(-a, -b, k)


def ball(p, at, r, axes=None):
    """An ellipsoid; r along axes (rows), or along the body's own."""
    q = p - np.asarray(at, F)
    if axes is not None:
        q = q @ np.asarray(axes, F).T
    r = np.asarray(r, F)
    k0 = np.sqrt(((q / r) ** 2).sum(-1))
    k1 = np.sqrt(((q / (r * r)) ** 2).sum(-1))
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def rod(p, a, b, ra, rb):
    a, b = np.asarray(a, F), np.asarray(b, F)
    ab, ap = b - a, p - a
    t = np.clip((ap @ ab) / (ab @ ab), 0, 1)
    return np.sqrt(((ap - t[..., None] * ab) ** 2).sum(-1)) - (ra + (rb - ra) * t)


def rods(p, pts, radii, k):
    d = None
    for (a, b, ra, rb) in zip(pts[:-1], pts[1:], radii[:-1], radii[1:]):
        e = rod(p, a, b, ra, rb)
        d = e if d is None else smin(d, e, k)
    return d


def hull(p, stations, top=2.0, low=2.0):
    """A body along its forward axis: stations of (forward, up, half width, half height), its
    section above the middle a power `top`, below it `low`: under 2 like a roof, over it boxy."""
    st = np.array(sorted(stations), float)
    f = np.clip(p[..., 0], st[0, 0], st[-1, 0])
    z, w, h = (spline(f, st[:, 0], st[:, k]).astype(F) for k in (1, 2, 3))
    u, v = np.abs(p[..., 1]) / w, (p[..., 2] - z) / h
    e = np.where(v > 0, F(top), F(low))
    k = (u ** e + np.abs(v) ** e) ** (1 / e)
    d = (k - 1) * np.minimum(w, h) * F(0.92)
    off = np.abs(p[..., 0] - f)
    return np.where(off > 0, np.sqrt(np.maximum(d, 0) ** 2 + off ** 2) + np.minimum(d, 0), d).astype(F)


def spline(x, xs, ys):
    """Through the points, without overshooting (monotone cubic)."""
    xs, ys = np.asarray(xs, float), np.asarray(ys, float)
    h, d = np.diff(xs), np.diff(ys) / np.diff(xs)
    m = np.zeros_like(ys)
    m[1:-1] = np.where(d[1:] * d[:-1] > 0, 2 * d[1:] * d[:-1] / np.where(d[1:] + d[:-1] == 0, 1, d[1:] + d[:-1]), 0)
    m[0], m[-1] = d[0], d[-1]
    i = np.clip(np.searchsorted(xs, x) - 1, 0, len(h) - 1)
    t = np.clip((x - xs[i]) / h[i], 0, 1)
    return (2 * t**3 - 3 * t**2 + 1) * ys[i] + (t**3 - 2 * t**2 + t) * h[i] * m[i] + (-2 * t**3 + 3 * t**2) * ys[i + 1] + (t**3 - t**2) * h[i] * m[i + 1]


class Field:
    """A distance field on a grid, one half of it: the other is its mirror image."""

    def __init__(self, low, high, step):
        self.low, self.step = np.array(low, float), step
        self.n = np.ceil((np.array(high) - self.low) / step).astype(int) + 1
        ax = [(self.low[k] + np.arange(self.n[k]) * step).astype(F) for k in range(3)]
        self.p = np.stack(np.meshgrid(*ax, indexing='ij'), -1)
        self.d = None
        self.g = None

    def set(self, d):
        self.d, self.g = d.astype(F), None

    def near(self, far):
        return np.abs(self.d) < far

    def at(self, a, p):
        """The array `a` at points p, between the cells."""
        q = (p - self.low) / self.step
        i = np.clip(np.floor(q).astype(int), 0, self.n - 2)
        t = np.clip(q - i, 0, 1)
        out = 0
        for c in range(8):
            o = np.array([c >> 2 & 1, c >> 1 & 1, c & 1])
            w = np.prod(np.where(o == 1, t, 1 - t), -1)
            j = i + o
            v = a[j[:, 0], j[:, 1], j[:, 2]]
            out = out + (w[:, None] * v if v.ndim == 2 else w * v)
        return out

    def slope(self, p):
        if self.g is None:
            self.g = np.stack(np.gradient(self.d, self.step), -1).astype(F)
        return unit(self.at(self.g, p))

    def onto(self, p, rounds=10):
        """Points moved onto the surface."""
        p = np.array(p, float)
        for _ in range(rounds):
            p -= (self.at(self.d, p) * 0.9)[:, None] * self.slope(p)
        return p

    def bend(self, far=2):
        """How the surface bends: over 0 on edges, under it in folds."""
        d, k = self.d, far
        lap = -6 * d
        for ax in range(3):
            lap = lap + np.roll(d, k, ax) + np.roll(d, -k, ax)
        return lap / (k * self.step) ** 2

    def mesh(self):
        """Both halves as one mesh: points and quads."""
        whole = np.concatenate([self.d[:, :0:-1], self.d], 1)
        grid = openvdb.FloatGrid(background=1.0)
        grid.copyFromArray(whole)
        pts, quads = grid.convertToQuads(isovalue=0.0)
        low = self.low - np.array([0, (self.n[1] - 1) * self.step, 0])
        return pts * self.step + low, quads


# ---------------------------------------------------------------- meshes

def flip(p):
    return np.asarray(p, float) * np.array([1, -1, 1])


def thing(name, pts, faces):
    """A Blender object of them. The faces are turned to look outwards there."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(p) for p in flip(pts)], [], [tuple(int(i) for i in f) for f in faces])
    me.validate()
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(ob)
    return ob


def apply(ob, kind, **how):
    m = ob.modifiers.new(kind, kind)
    for k, v in how.items():
        setattr(m, k, v)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.modifier_apply(modifier=m.name)
    return ob


def points(ob):
    a = np.empty(len(ob.data.vertices) * 3)
    ob.data.vertices.foreach_get('co', a)
    return flip(a.reshape(-1, 3))


def faced(ob):
    """A normal to each of its points, that of the largest side it is on: flat sides are flat, and
    the ink line has no gaps."""
    ob.data.shade_smooth()
    apply(ob, 'WEIGHTED_NORMAL', mode='FACE_AREA', weight=100, keep_sharp=False)
    nor = np.empty(len(ob.data.loops) * 3, F)
    ob.data.corner_normals.foreach_get('vector', nor)
    vert = np.empty(len(ob.data.loops), int)
    ob.data.loops.foreach_get('vertex_index', vert)
    each = np.zeros((len(ob.data.vertices), 3))
    np.add.at(each, vert, nor.reshape(-1, 3))
    return flip(each)


def loft(rings, closed=(True, True)):
    """Rings of points (k, n, 3) skinned over, with a lid at each end."""
    rings = np.asarray(rings, float)
    k, n = rings.shape[:2]
    pts = rings.reshape(-1, 3)
    faces = [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(k - 1) for j in range(n)]
    extra = []
    for end, shut in zip((0, k - 1), closed):
        if shut:
            extra.append(rings[end].mean(0))
            c = len(pts) + len(extra) - 1
            faces += [(end * n + j, end * n + (j + 1) % n, c) for j in range(n)]
    return (np.concatenate([pts, extra]) if extra else pts), faces


# ---------------------------------------------------------------- what the game reads

class Part:
    """An object and what each of its points is: its colour, how it shines, what moves it."""

    def __init__(self, ob, normals=None, crease=None):
        self.ob, self.normals, self.crease = ob, normals, crease
        n = len(ob.data.vertices)
        self.p = points(ob)
        self.color = np.ones((n, 3)) * 0.5
        # gloss and metal (body.frag draws neither now), light of its own, light that goes through it
        self.mat = np.zeros((n, 4))
        # turns to the colour of rage; where on a run of light it is (0..1)
        self.rage, self.run = np.zeros(n), np.zeros(n)
        self.kind = 0
        self.bones, self.weights = np.zeros((n, 4), int), np.zeros((n, 4))
        self.ao = np.ones(n)
        self.group = 'body'

    def held(self, bones, weights):
        """By the four of the bones that hold it most. `weights`: (n, len(bones))."""
        w = np.asarray(weights, float)
        top = np.argsort(-w, 1)[:, :4]
        v = np.take_along_axis(w, top, 1)
        k = v.shape[1]
        self.bones[:, :k], self.weights[:, :k] = np.asarray(bones)[top], v / v.sum(1, keepdims=True)
        return self

    def by(self, bone):
        self.bones[:], self.weights[:] = bone, [1, 0, 0, 0]
        return self


def spread(ob, w, rounds):
    """Weights evened out over the mesh."""
    n = len(ob.data.vertices)
    e = np.empty(len(ob.data.edges) * 2, int)
    ob.data.edges.foreach_get('vertices', e)
    a, b = e[::2], e[1::2]
    deg = np.bincount(np.r_[a, b], minlength=n)[:, None]
    for _ in range(rounds):
        s = np.zeros_like(w)
        np.add.at(s, a, w[b])
        np.add.at(s, b, w[a])
        w = 0.5 * w + 0.5 * s / np.maximum(deg, 1)
    return w


def bake_ao(parts, far, samples=64):
    """How much of the sky each point sees, all parts standing together."""
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = samples
    sc.cycles.use_denoising = False
    world = sc.world or bpy.data.worlds.new('w')
    sc.world = world
    world.light_settings.distance = far
    for part in parts:
        me = part.ob.data
        if 'AO' in me.color_attributes:
            me.color_attributes.remove(me.color_attributes['AO'])
        a = me.color_attributes.new('AO', 'FLOAT_COLOR', 'POINT')
        me.color_attributes.active_color = a
        if not me.materials:
            me.materials.append(bpy.data.materials.new(part.ob.name))
        bpy.ops.object.select_all(action='DESELECT')
        part.ob.select_set(True)
        bpy.context.view_layer.objects.active = part.ob
        bpy.ops.object.bake(type='AO', target='VERTEX_COLORS')
        v = np.empty(len(me.vertices) * 4, F)
        me.color_attributes['AO'].data.foreach_get('color', v)
        part.ao = v.reshape(-1, 4)[:, 0].astype(float)


STRIDE = 28


def rows(part):
    """Its corners as the game's vertices, and the triangles of them."""
    me = part.ob.data
    me.calc_loop_triangles()
    tri = np.empty(len(me.loop_triangles) * 3, int)
    me.loop_triangles.foreach_get('loops', tri)
    vert = np.empty(len(me.loops), int)
    me.loops.foreach_get('vertex_index', vert)
    if part.normals is not None:
        nor = part.normals[vert]
    else:
        me.shade_smooth()
        if part.crease is not None:
            me.set_sharp_from_angle(angle=part.crease)
        nor = np.empty(len(me.loops) * 3, F)
        me.corner_normals.foreach_get('vector', nor)
        nor = flip(nor.reshape(-1, 3))
    b = lambda a: np.clip(np.round(np.asarray(a) * 255), 0, 255).astype(np.uint8)
    w = np.round(part.weights * 255).astype(int)
    w[:, 0] += 255 - w.sum(1)
    n = len(vert)
    out = np.zeros((n, STRIDE), np.uint8)
    pos = np.round(part.p[vert] * 10000).astype('<i2')
    out[:, 0:6] = pos.view(np.uint8).reshape(n, 6)
    out[:, 6] = b(part.ao)[vert]
    out[:, 7] = b(part.run)[vert]
    out[:, 8:11] = np.round(unit(nor) * 127).astype(np.int8).view(np.uint8)
    out[:, 11] = part.kind
    out[:, 12:15] = b(part.color)[vert]
    out[:, 15] = b(part.rage)[vert]
    out[:, 16:20] = b(part.mat)[vert]
    out[:, 20:24] = part.bones[vert].astype(np.uint8)
    out[:, 24:28] = w[vert].astype(np.uint8)
    some, back = np.unique(out, axis=0, return_inverse=True)
    return some, back.reshape(-1)[tri].reshape(-1, 3)


def write(path, parts, groups):
    """Packed with gzip, little-endian: 'BBM1', how many vertices, how many groups, the indices up to which
    each group goes, the vertices (STRIDE bytes each) and the indices (u16)."""
    verts, idx, ends, n, sizes = [], [], [], 0, {}
    for g in groups:
        for part in (p for p in parts if p.group == g):
            v, t = rows(part)
            verts.append(v)
            idx.append(t + n)
            sizes[part.ob.name.split('.')[0]] = sizes.get(part.ob.name.split('.')[0], 0) + len(v)
            n += len(v)
        ends.append(sum(len(t) for t in idx) * 3)
    assert n < 65536, n
    data = b'BBM1' + struct.pack(f'<II{len(ends)}I', n, len(ends), *ends) + np.concatenate(verts).tobytes() + np.concatenate(idx).astype('<u2').tobytes()
    # the same model is the same file: no date in it
    packed = gzip.compress(data, 9, mtime=0)
    with open(path, 'wb') as f:
        f.write(packed)
    print(f'WROTE {path}: {n} vertices, {ends[-1] // 3} triangles, {len(data) // 1024} KB, packed {len(packed) // 1024} KB; {sizes}')
