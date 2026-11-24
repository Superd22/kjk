"""Builds each head from the jaw's new sliders of `jaw_design.py`: the rest build plus each slider's movement times the head's solved value.
Writes `<out>/<head>.obj` (merged vertices in KOTOR's own coordinates, metres, as `jaw_ceiling` writes its fits) and `<out>/<head>.bin` (the
4,750 vertices as float32, for `fitjob.py`). Usage: jaw_build.py <design.npz> <out dir>"""
import sys, os, numpy as np
from jaw_design_frame import WORLD, GROUP, TRIS

z = np.load(sys.argv[1]); out = sys.argv[2]; os.makedirs(out, exist_ok=True)
for h, rest, v in zip(z["heads"], z["rest"], z["values"]):
    p = WORLD(rest + np.tensordot(v, z["M"], 1))
    with open(f"{out}/{h}.obj", "w") as f:
        f.write("".join(f"v {a:.7f} {b:.7f} {c:.7f}\n" for a, b, c in p)); f.write("".join(f"f {a + 1} {b + 1} {c + 1}\n" for a, b, c in TRIS))
    p[GROUP].astype("<f4").tofile(f"{out}/{h}.bin")
print(len(z["heads"]), "heads built")
