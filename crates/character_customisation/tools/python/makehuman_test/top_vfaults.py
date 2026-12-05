"""Faults of the top of the face on the viewer's own mesh: the builds of mhbuild.mjs with FULL=1, which hold the 4,750 positions, every new
vertex of the finer triangles (the eyes' refinement below the lower lids, the jaw's split and the brow's split) and the triangles the viewer
draws. top_faults.py reads the brow's split alone, which also holds faces the eyes' finer triangles replace in the viewer.

The skin read is top_mesh.region. A triangle is turned when it faces the other way from the same head at rest. The crease is the largest
rise of the angle between two neighbouring triangles against the head at rest.

Usage: python -I top_vfaults.py <build dir> <rest dir> [out.json]   (both made with FULL=1, with the same sets)"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, THEADS

bdir, rdir = sys.argv[1:3]
from top_mesh import load, region, pairs, normals, angles
T, skin = load(bdir)
if not np.array_equal(T, load(rdir)[0]):
    raise SystemExit("the two folders do not draw the same triangles")


def full(d, h):
    return LOCAL(f32(os.path.join(d, f"{h}.full.bin")))


rows, bad = [], {}
for h in THEADS:
    V, V0 = full(bdir, h), full(rdir, h)
    F = region(T, skin, V0)
    P = pairs(F)
    n, n0 = normals(V, F), normals(V0, F)
    tu = (n * n0).sum(1) < 0
    rise = angles(n, P) - angles(n0, P)
    k = int(np.argmax(rise))
    rows.append({"head": h, "turned": int(tu.sum()), "rise": float(rise[k]), "at": V0[F[P[k, 0]]].mean(0).tolist(),
                 "creases": int((rise > 45).sum()), "turned_at": V0[F[tu]].mean(1).tolist()})
tu = [r["turned"] for r in rows]
print(f"{bdir}: turned triangles {sum(tu)} on {sum(t > 0 for t in tu)} heads; crease rise over 45 degrees on {sum(r['rise'] > 45 for r in rows)} heads")
for r in sorted(rows, key=lambda r: -r["rise"])[:8]:
    a = r["at"]
    print(f"  {r['head']:20s} turned {r['turned']:3d}  crease rise {r['rise']:5.1f} deg at ({a[0]:.0f}, {a[1]:.0f}, {a[2]:.0f}) mm, {r['creases']} edges over 45")
if len(sys.argv) > 3:
    json.dump(rows, open(sys.argv[3], "w"))
