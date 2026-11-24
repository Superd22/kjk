"""With JAW_SPLIT=<fits dir> (and a fifth argument) it also writes the file of the new vertices of the split: `jaw_ceiling`'s `split1_parents.json`,
the faces that replace the split triangles (with each one's old triangle) and, per slider, how far each new vertex moves beyond the mean of its two
parents (the viewer puts a new vertex at its parents' midpoint, where the sliders have already moved the parents).

Writes the jaw's new handle sliders of `jaw_design.py` as viewer 2's slider and page files, in place of the old 5 jaw sliders. Each
slider is of kind "after": its movement is added after the build's smoothing, so a head's build is its rest build plus the movements.

Usage: jaw_package.py <design.npz> <names.json> <out sliders.json> <out page.json>. `names.json` maps "<vertex>,<axis>" to
[name, sign, group, hint]; a handle without a name is called "Jaw handle <n>"."""
import json, os, sys
import numpy as np
from jaw_design_frame import GROUP, LOCAL, WORLD, N0, PARENTS, TRIS

d = np.load(sys.argv[1]); names = json.load(open(sys.argv[2])) if sys.argv[2] != "-" else {}
o = WORLD(np.zeros((1, 3)))[0]
sliders, cols = [], []
KN = len(d["M"])
for k in range(KN):
    if "names" in d: name, sign, grp, hint = str(d["names"][k]), float(d["signs"][k]), str(d["groups"][k]), str(d["hints"][k])
    else: i, a = d["handles"][k]; name, sign, grp, hint = names.get(f"{i},{a}", [f"Jaw handle {k + 1}", 1, "jaw", ""])
    move = (WORLD(sign * d["M"][k][:N0]) - o)[GROUP]
    keep = np.where(np.abs(move).max(1) > 1e-9)[0]
    vals = sign * d["values"][:, k]
    # RANGE_PCT="<low>,<high>" sets a slider's range from those percentiles of the heads' values instead of their lowest and highest, so that one
    # outlying head (Keanu's modelled beard, pfhc02) does not stretch a slider to where it creases the skin; a head keeps its own value
    lo, hi = (np.percentile(vals, [float(a) for a in os.environ["RANGE_PCT"].split(",")]) if os.environ.get("RANGE_PCT") else (vals.min(), vals.max()))
    # the base, which every head has at 1, is written as a fixed movement that viewer 2 always applies and does not list
    sliders.append({"name": name, "kind": "after", "zone": "jaw", "unit": "1 mm", "low": float(min(lo, 0)), "high": float(max(hi, 0)),
                    "vertices": keep.tolist(), "moves": [float(x) for x in move[keep].ravel()], "hint": hint, "measure": "", "keys": [], **({"fixed": True} if name == "Jaw base" else {}),
                    "group": grp})
    cols.append(vals)
json.dump({"vertex_count": len(GROUP), "sliders": sliders, "fields": []}, open(sys.argv[3], "w"))
V = np.array(cols).T
json.dump({"note": f"Jaw rebuilt on 2026-11-24 from the free fits to KOTOR: {len(sliders)} handle sliders. Each moves one point of the jaw by 1 mm per unit, and the rest of the skin follows as it does across the KOTOR heads.",
           "counts": [len(sliders)], "sliders": [{"name": s["name"]} for s in sliders],
           "heads": [{"name": str(h), "solved": {"full": {"counts": {str(len(sliders)): {"values": V[j].tolist()}}}}} for j, h in enumerate(d["heads"])]},
          open(sys.argv[4], "w"))
print("wrote", len(sliders), "sliders")
if PARENTS is not None:
    n0, P = N0, PARENTS
    faces = [f for f in TRIS.tolist() if max(f) >= n0]
    old = []
    for f in faces:
        c = set()
        for v in f: c |= {v} if v < n0 else set(P[v - n0].tolist())
        assert len(c) == 3, (f, c)
        old.append(sorted(c))
    extra = []
    for k in range(len(sliders)):
        sign = float(d["signs"][k]) if "names" in d else names.get(f"{d['handles'][k][0]},{d['handles'][k][1]}", [0, 1])[1]
        m = sign * d["M"][k]
        e = WORLD(m[n0:] - m[:n0][P].mean(1)) - o
        keep = np.where(np.abs(e).max(1) > 1e-9)[0]
        extra.append({"j": keep.tolist(), "d": [float(x) for x in e[keep].ravel()]})
    json.dump({"n0": n0, "parents": P.tolist(), "faces": faces, "old": old, "extra": extra}, open(sys.argv[5], "w"))
    print("wrote", len(P), "new vertices,", len(faces), "faces")
