"""Writes the jaw's new handle sliders of `jaw_design.py` as viewer 2's slider and page files, in place of the old 5 jaw sliders. Each
slider is of kind "after": its movement is added after the build's smoothing, so a head's build is its rest build plus the movements.

Usage: jaw_package.py <design.npz> <names.json> <out sliders.json> <out page.json>. `names.json` maps "<vertex>,<axis>" to
[name, sign, group, hint]; a handle without a name is called "Jaw handle <n>"."""
import json, sys
import numpy as np
from jaw_design_frame import GROUP, LOCAL, WORLD

d = np.load(sys.argv[1]); names = json.load(open(sys.argv[2])) if sys.argv[2] != "-" else {}
o = WORLD(np.zeros((1, 3)))[0]
sliders, cols = [], []
for k, (i, a) in enumerate(d["handles"]):
    name, sign, grp, hint = names.get(f"{i},{a}", [f"Jaw handle {k + 1}", 1, "jaw", ""])
    move = (WORLD(sign * d["M"][k]) - o)[GROUP]
    keep = np.where(np.abs(move).max(1) > 1e-9)[0]
    vals = sign * d["values"][:, k]
    sliders.append({"name": name, "kind": "after", "zone": "jaw", "unit": "1 mm", "low": float(vals.min()), "high": float(vals.max()),
                    "vertices": keep.tolist(), "moves": [float(x) for x in move[keep].ravel()], "hint": hint, "measure": "", "keys": [],
                    "group": grp})
    cols.append(vals)
json.dump({"vertex_count": len(GROUP), "sliders": sliders, "fields": []}, open(sys.argv[3], "w"))
V = np.array(cols).T
json.dump({"note": f"Jaw rebuilt on 2026-11-24 from the free fits to KOTOR: {len(sliders)} handle sliders. Each moves one point of the jaw by 1 mm per unit, and the rest of the skin follows as it does across the KOTOR heads.",
           "counts": [len(sliders)], "sliders": [{"name": s["name"]} for s in sliders],
           "heads": [{"name": str(h), "solved": {"full": {"counts": {str(len(sliders)): {"values": V[j].tolist()}}}}} for j, h in enumerate(d["heads"])]},
          open(sys.argv[4], "w"))
print("wrote", len(sliders), "sliders")
