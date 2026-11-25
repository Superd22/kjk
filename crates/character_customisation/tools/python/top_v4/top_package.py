"""The top of the face for viewer 2: link 8's openings and link 9's sliders, as the jaw's `jaw_package.py` packages the jaw.
`JAW_SPLIT=<fits> top_package.py <design.npz> <start6 dir> <viewer 2 data dir> <name>`.

It writes four files into the data dir (viewer 2's `hq/nose/data`):
- `eyes/page_<name>.json`: the eyes' page with each head's eye values from link 8's builds (`<start6>/<head>_values.json`): the ten curve
  handles fitted to KOTOR's opening and the eye position sliders that put the eyeball at KOTOR's centre. Upper lid fullness and Eye
  prominence keep the values of those builds, because the sliders were learned on top of them.
- `eyes/sliders_<name>.json`: the eyes' sliders, with each range widened to take every head's new value.
- `brow/sliders_<name>.json` and `brow/page_<name>.json`: the 14 sliders of `top_design.py` in place of today's 8 brow sliders, of kind
  "after" (added after the build's smoothing), and the shared shift as the fixed "Top base", which viewer 2 always applies at 1.
- `brow/split_<name>.json`: the new vertices of the brow's split in the format of the jaw's split file.
A slider's range runs over the heads' values, with 0 inside it."""
import json, os, sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from jaw_design_frame import GROUP, WORLD, N0, PARENTS, TRIS

DESIGN, START6, DATA, NAME = sys.argv[1:5]
d = np.load(DESIGN)
heads = [str(h) for h in d["heads"]]
o = WORLD(np.zeros((1, 3)))[0]

# (design name, shown name, group, hint)
SHOWN = {
    "Forehead slope": ("Forehead slope", "forehead", "Moves the top of the forehead forward or back, so the forehead leans more or less."),
    "Forehead roundness": ("Forehead roundness", "forehead", "Moves the middle of the forehead forward or back, so the forehead is rounder or flatter."),
    "Forehead width": ("Forehead width", "forehead", "Moves the sides of the forehead outward or inward."),
    "Brow depth": ("Brow depth", "brow", "Moves the brows forward or back above the eyes."),
    "Brow ridge": ("Brow ridge", "brow", "Moves the ridge above the brows forward or back."),
    "Brow height": ("Brow height", "brow", "Moves the brows up or down."),
    "Brow tilt": ("Brow tilt", "brow", "Moves the outer ends of the brows up or down."),
    "Brow ridge sharpness": ("Brow ridge sharpness", "brow", "Moves the lower edge of the brow forward or back, so the brow's edge is sharper or softer."),
    "Glabella depth": ("Between the brows depth", "brow", "Moves the skin between the brows forward or back."),
    "Glabella width": ("Between the brows width", "brow", "Moves the inner ends of the brows apart or together."),
    "Temple width": ("Temple width", "temples", "Moves the temples outward or inward."),
    "Temple hollow": ("Temple hollow", "temples", "Moves the skin beside the outer corner of the eye outward or inward, filling or hollowing the temple."),
    "Upper lid fullness": ("Skin over the lid", "lids", "Moves the skin between the brow and the upper lid forward or back."),
    "Under-eye fullness": ("Under-eye fullness", "lids", "Moves the skin below the lower lid forward or back."),
}

# the eyes
ep = json.load(open(f"{DATA}/eyes/page_curve.json"))
es = json.load(open(f"{DATA}/eyes/sliders_curve.json"))
any_meta = json.load(open(next(os.path.join(START6, "..", "fitted_c2", f) for f in sorted(os.listdir(os.path.join(START6, "..", "fitted_c2"))))))["meta"]
eye_at = [k for k, m in enumerate(any_meta) if m["feature"] == "eyes"]
eye_names = [any_meta[k]["name"] for k in eye_at]
order = [s["name"] for s in ep["sliders"]]
assert eye_names == order, (eye_names, order)
new_eye = {h: np.array(json.load(open(f"{START6}/{h}_values.json"))["values"])[eye_at] for h in heads}
last = str(ep["counts"][-1])
for hh in ep["heads"]:
    if hh["name"] not in new_eye: continue
    for kind in ("full", "held_out"):
        s = hh.get("solved", {}).get(kind)
        if s and last in s.get("counts", {}): s["counts"][last]["values"] = new_eye[hh["name"]].tolist()
V = np.array(list(new_eye.values()))
for k, s in enumerate(es["sliders"]):
    j = order.index(s["name"])
    s["low"], s["high"] = float(min(s["low"], V[:, j].min())), float(max(s["high"], V[:, j].max()))
ep["note"] = f"Link 8's openings of the top of the face (2026-11-25): each head's eye values from {START6}."
json.dump(ep, open(f"{DATA}/eyes/page_{NAME}.json", "w"))
json.dump(es, open(f"{DATA}/eyes/sliders_{NAME}.json", "w"))

# the brow
names = [str(n) for n in d["names"]]
fields = [("Top base", d["base"], np.ones(len(heads)), "brow", "")] + [
    (SHOWN[n][0], d["M"][k], d["values"][:, k], SHOWN[n][1], SHOWN[n][2]) for k, n in enumerate(names)]
sliders, cols = [], []
for name, m, vals, grp, hint in fields:
    move = (WORLD(m[:N0]) - o)[GROUP]
    keep = np.where(np.abs(move).max(1) > 1e-9)[0]
    sliders.append({"name": name, "kind": "after", "zone": "brow", "unit": "1 mm", "low": float(min(vals.min(), 0)), "high": float(max(vals.max(), 0)),
                    "vertices": keep.tolist(), "moves": [float(x) for x in move[keep].ravel()], "hint": hint, "measure": "", "keys": [], "group": grp,
                    **({"fixed": True} if name == "Top base" else {})})
    cols.append(vals)
json.dump({"vertex_count": len(GROUP), "sliders": sliders, "fields": []}, open(f"{DATA}/brow/sliders_{NAME}.json", "w"))
V = np.array(cols).T
json.dump({"note": "The top of the face rebuilt with version 4 (2026-11-25): 14 sliders learned from the free fits to KOTOR, and the shared shift as a fixed base.",
           "counts": [len(sliders)], "sliders": [{"name": s["name"]} for s in sliders],
           "heads": [{"name": h, "solved": {"full": {"counts": {str(len(sliders)): {"values": V[j].tolist()}}}}} for j, h in enumerate(heads)]},
          open(f"{DATA}/brow/page_{NAME}.json", "w"))
print("wrote", len(sliders), "brow sliders, eyes for", len(new_eye), "heads")

n0, P = N0, PARENTS
faces = [f for f in TRIS.tolist() if max(f) >= n0]
old = []
for f in faces:
    c = set()
    for v in f: c |= {v} if v < n0 else set(P[v - n0].tolist())
    assert len(c) == 3, (f, c)
    old.append(sorted(c))
extra = []
for name, m, *_r in fields:
    e = WORLD(m[n0:] - m[:n0][P].mean(1)) - o
    keep = np.where(np.abs(e).max(1) > 1e-9)[0]
    extra.append({"j": keep.tolist(), "d": [float(x) for x in e[keep].ravel()]})
json.dump({"n0": n0, "parents": P.tolist(), "faces": faces, "old": old, "extra": extra}, open(f"{DATA}/brow/split_{NAME}.json", "w"))
print("wrote", len(P), "new vertices,", len(faces), "faces")
