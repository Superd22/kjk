"""Concatenates per-head builds (<dir>/<head>.bin) into one dump in the nose readings' head order, optionally lined up first.
Usage: python -I cat57.py <dir> <out.bin> [align: none | face | nose] [reference dir]
face: each head is turned and shifted onto the reference build of the same head (the presets with their start shapes) by least squares
on the face skin outside the nose and the mouth, which takes out the head's pose. nose: the same, on the nose zone only."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
R3 = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3"
order = json.load(open(need(f"{R3}/targets/meta.json")))["heads"]
src, out = sys.argv[1], sys.argv[2]
mode = sys.argv[3] if len(sys.argv) > 3 else "none"
ref = sys.argv[4] if len(sys.argv) > 4 else None
Z = zones()
sel = {"face": np.isin(Z, ["forehead", "brows", "around the eyes", "cheeks", "jaw"]), "nose": Z == "nose"}.get(mode)
parts = []
for h in order:
    p = f32(f"{src}/{h}.bin")
    if sel is not None:
        q = f32(f"{ref}/{h}.bin")
        R, t = rigid(p[sel], q[sel])
        p = p @ R.T + t
    parts.append(p)
np.concatenate(parts).astype(np.float32).tofile(out)
print(out, len(parts))
