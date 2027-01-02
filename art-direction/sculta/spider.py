"""The workshop's boss, a machine spider, for the game: Sculta builds it (spider.sculta), and
this puts each of its parts on a bone, breaks its edges, works out how much light gets into
its corners and writes web/assets/bosses/spider.mesh (crates/client/src/mesh.rs).

    /Applications/Blender.app/Contents/MacOS/Blender -b -P art-direction/sculta/spider.py

What is on the body is written as it stands, a part of a leg on the axes of its bone: where
the bones are is bosses/spider.rs's to know.
"""

import math
import os
import shutil
import subprocess
import sys
import tempfile

import bmesh
import bpy
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(os.path.join(HERE, '../blender'))
from kit import Part, apply, bake_ao, flip, points, rgb, write  # noqa: E402

args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
opt = lambda name, other: args[args.index(name) + 1] if name in args else other
OUT = opt('--out', os.path.join(HERE, '../../web/assets/bosses/spider.mesh'))

# as in bosses/spider.rs. Blender's y is the other way round, so what is L there is the first here
BONES = {'chest': 0, 'head': 1, 'fangL': 2, 'fangR': 3, 'abdomen': 4, 'coil': 5, 'caseL': 6, 'caseR': 7}
LEGS = 8
SEGMENT = {'thigh': 0, 'shin': 1, 'blade': 2}
# the first two legs end in scythes, the others in blades
FIRST = {'blade_edge': 2}
# the part of each piece of a leg that lies as its bone does: of two that are the same but for
# a turn and a size Sculta writes one, turned
LIES = {'thigh': ['thigh_frame'], 'shin': ['shin_frame'], 'blade': ['blade_scythe', 'blade_edge']}

# as in body.frag
PLAIN, VEINS, LENS, STEEL = 0, 1, 2, 3
# its colour, what it is, and how much light of its own it has
STUFF = {
    'frame': (0x0E1D15, PLAIN, 0.0), 'plate': (0x1D5A30, PLAIN, 0.0), 'paint': (0xFFC40A, PLAIN, 0.06), 'steel': (0xB4C4B2, STEEL, 0.0),
    'neon': (0xFFFFFF, VEINS, 1.0), 'sign': (0xFFFFFF, VEINS, 1.0), 'lens': (0xFF2E38, LENS, 1.0),
}
# where on the run of light from the feet (0) over the chest (0.5) to the end of the pod (1) it is
SIGN = 1.0


def build():
    """What Sculta makes of it, as objects."""
    sculta = shutil.which('sculta') or os.path.expanduser('~/.local/bin/sculta')
    with tempfile.TemporaryDirectory() as tmp:
        glb = os.path.join(tmp, 'spider.glb')
        with open(os.path.join(HERE, 'spider.sculta')) as script:
            subprocess.run([sculta, 'eval', '--strict', '--scene', '--out', glb], stdin=script, check=True, stdout=subprocess.DEVNULL)
        bpy.ops.import_scene.gltf(filepath=glb, merge_vertices=True)
    return [ob for ob in bpy.context.scene.objects if ob.type == 'MESH']


def edges_broken(ob):
    """Its flat sides in one piece each, and what light catches on between them."""
    ob.data = ob.data.copy()
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(1.0), verts=bm.verts, edges=bm.edges)
    bm.to_mesh(ob.data)
    bm.free()


def bone_of(segment, leg):
    """Where the bone of a piece of leg `leg` lies, as it stands."""
    for name in LIES[segment]:
        ob = bpy.data.objects.get(f'{name}_{leg - FIRST.get(name, 0)}')
        if ob:
            at = np.array(ob.matrix_world)
            assert np.allclose(at[:3, :3].T @ at[:3, :3], np.eye(3), atol=1e-4), f'{ob.name} is written by the size of another'
            return at
    raise KeyError((segment, leg))


def part(ob):
    name = ob.name.split('.')[0]
    stuff = ob.data.materials[0].name.split('.')[0]
    edges_broken(ob)
    color, kind, own = STUFF[stuff]
    scale = np.array(ob.matrix_world.to_scale())
    if stuff not in ('neon', 'sign', 'lens'):
        apply(ob, 'BEVEL', width=0.009 / max(scale), segments=1, limit_method='ANGLE', angle_limit=math.radians(28), use_clamp_overlap=True)
    ob.data.shade_smooth()
    # a normal to each point, that of the largest side it is on: the ink line has no gaps then
    apply(ob, 'WEIGHTED_NORMAL', mode='FACE_AREA', weight=100, keep_sharp=False)
    nor = np.empty(len(ob.data.loops) * 3, np.float32)
    ob.data.corner_normals.foreach_get('vector', nor)
    vert = np.empty(len(ob.data.loops), int)
    ob.data.loops.foreach_get('vertex_index', vert)
    each = np.zeros((len(ob.data.vertices), 3))
    np.add.at(each, vert, nor.reshape(-1, 3))
    p = Part(ob, normals=flip(each))
    p.color[:] = rgb(color)
    p.mat[:, 2] = own
    p.kind = kind
    words = name.split('_')
    # on the body as it stands, or on the axes of its bone
    to = np.array(ob.matrix_world)
    if words[0] in SEGMENT:
        leg, n = int(words[-1]) + FIRST.get('_'.join(words[:2]), 0), SEGMENT[words[0]]
        to = np.linalg.inv(bone_of(words[0], leg)) @ to
    p.normals = flip(each @ np.linalg.inv(to[:3, :3]))
    p.p = flip(flip(p.p) @ to[:3, :3].T + to[:3, 3])
    if words[0] in SEGMENT:
        p.by(LEGS + 3 * leg + n)
        p.run = np.clip(0.34 * (1 - ([0.0, 0.66, 1.40][n] + p.p[:, 0]) / 2.0), 0, 1)
    else:
        p.by(BONES[words[0]])
        p.run = np.clip(0.36 - 0.34 * p.p[:, 0], 0, 1)
    if stuff == 'sign':
        p.run[:] = SIGN
    if stuff == 'lens':
        # the lids come from above and from below
        z = p.p[:, 2]
        p.run = (z - z.min()) / (z.max() - z.min())
    p.rage[:] = kind in (VEINS, LENS)
    return p


bpy.ops.wm.read_factory_settings(use_empty=True)
parts = [part(ob) for ob in sorted(build(), key=lambda ob: ob.name)]
bake_ao(parts, 0.55, 48)
for p in parts:
    # corners deep, but never black: it is dark enough
    p.ao = 0.25 + 0.75 * np.clip(p.ao, 0, 1) ** 0.9
write(OUT, parts, ['body'])
