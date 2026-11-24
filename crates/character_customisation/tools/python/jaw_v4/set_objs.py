"""Writes each head's build of a slider set (its rest build plus the sliders at the head's values) as an .obj in KOTOR's own coordinates, for
`stage_split.py`: `set_objs.py <set.npz> <out dir>`, with JAW_SPLIT as for the set."""
import os, sys
import numpy as np
from jaw_design_frame import TRIS, WORLD

z = np.load(sys.argv[1]); out = sys.argv[2]; os.makedirs(out, exist_ok=True)
for i, h in enumerate(z["heads"]):
    v = WORLD(z["rest"][i] + np.tensordot(z["values"][i], z["M"], 1))
    with open(f"{out}/{h}.obj", "w") as f:
        f.writelines(f"v {a:.7f} {b:.7f} {c:.7f}\n" for a, b, c in v)
        f.writelines(f"f {a + 1} {b + 1} {c + 1}\n" for a, b, c in TRIS)
