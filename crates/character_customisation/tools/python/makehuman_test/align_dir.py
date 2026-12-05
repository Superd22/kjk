"""Writes each head of a build folder lined up on its preset with the start shapes, by a turn and a shift fitted on the face skin outside
the nose and the mouth, so that readings in a fixed frame read the feature where the face puts it.
Usage: python -I align_dir.py <in dir> <reference dir> <out dir>"""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
src, ref, out = sys.argv[1:4]
os.makedirs(out, exist_ok=True)
sel = np.isin(zones(), ["forehead", "brows", "around the eyes", "cheeks", "jaw"])
for h in heads():
    p, q = f32(f"{src}/{h}.bin"), f32(f"{ref}/{h}.bin")
    R, t = rigid(p[sel], q[sel])
    (p @ R.T + t).astype(np.float32).tofile(f"{out}/{h}.bin")
print(out)
