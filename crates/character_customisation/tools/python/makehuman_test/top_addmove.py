"""Adds a movement given on top_lib's N vertices to every head of a finished build, for readings of a shape that is not yet a slider
(round 4 of the top of the face: the brow bar of the targets against the brow bar slider, both on the same heads).

Each vertex of the viewer's own mesh (<build dir>/<head>.full.bin) is matched to the N vertex at the same place on that head, read from
<head>.bin and the head's values (meta.json), within 0.001 mm. Vertices with no match (the eyes' and the jaw's finer triangles) do not move.
The other files of the build are linked, so the readings take the out dir as a build.

Usage: python -I top_addmove.py <build dir> <move.npz: heads, D (heads, N, 3) head-frame mm> <out dir> [scale, default 1]"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, FR, FSC, FO, ext_all, extra_for

src, mf, out = sys.argv[1:4]
scale = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
mv = np.load(need(mf))
heads = [str(h) for h in mv["heads"]]
bm = json.load(open(need(os.path.join(src, "meta.json"))))
km = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
os.makedirs(out, exist_ok=True)
for f in os.listdir(src):
    if not f.endswith(".full.bin") and not os.path.exists(os.path.join(out, f)):
        os.symlink(os.path.join(src, f), os.path.join(out, f))
for f in os.listdir(src):
    if not f.endswith(".full.bin"):
        continue
    h = f[:-len(".full.bin")]
    full = f32(os.path.join(src, f))
    if h in heads:
        vals = dict(zip(km, bm["values"][h]))
        P = ext_all(f32(os.path.join(src, f"{h}.bin")), extra_for(vals))
        Fl = LOCAL(full)
        d, j = cKDTree(P).query(Fl)
        ok = d < 1e-3
        Fl[ok] += scale * mv["D"][heads.index(h)][j[ok]]
        full = (Fl / FSC) @ FR + FO
    full.astype(np.float32).tofile(os.path.join(out, f))
print("moved", len(heads), "heads into", out)
