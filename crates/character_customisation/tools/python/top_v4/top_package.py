"""The top of the face for viewer 2: link 8's openings and link 9's sliders, as the jaw's `jaw_package.py` packages the jaw.
`JAW_SPLIT=<fits> top_package.py <design.npz> <start dir> <fitted dir> <viewer 2 data dir> <name>`.

It writes four files into the data dir (viewer 2's `hq/nose/data`):
- `eyes/page_<name>.json`: the eyes' page with each head's eye values. The eye position sliders, which put the eyeball at KOTOR's
  centre, come from link 8's builds (`<start dir>/<head>_values.json`). Those files keep today's curve handles, so the ten handles
  fitted to KOTOR's opening, and the right eye's differences of a head whose eyes are split, come from `<fitted dir>/<head>.json`.
  Upper lid fullness and Eye prominence are left out of the set (`GONE`): the builds have them at rest and the 14 sliders do their job.
- `eyes/sliders_<name>.json`: the eyes' sliders, with each range widened to take every head's new value, and ten curve sliders more
  whose measure is a handle followed by " right": the right eye's difference from the shared handle, 0 when the eyes are the same.
- `brow/sliders_<name>.json` and `brow/page_<name>.json`: the 14 sliders of `top_design.py` in place of today's 8 brow sliders, of kind
  "after" (added after the build's smoothing), and the shared shift as the fixed "Top base", which viewer 2 always applies at 1.
- `brow/split_<name>.json`: the new vertices of the brow's split in the format of the jaw's split file.
A slider's range runs over the heads' values, with 0 inside it."""
import json, os, sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from jaw_design_frame import GROUP, WORLD, N0, PARENTS, TRIS

DESIGN, START6, FITTED, DATA, NAME = sys.argv[1:6]
d = np.load(DESIGN)
heads = [str(h) for h in d["heads"]]
o = WORLD(np.zeros((1, 3)))[0]

# (design name, shown name, group, hint)
SHOWN = {
    "Forehead slope": ("Forehead slope", "forehead", "Moves the top of the forehead forward or back, so the forehead leans more or less."),
    "Forehead roundness": ("Forehead roundness", "forehead", "Moves the middle of the forehead forward or back, so the forehead is rounder or flatter."),
    "Forehead width": ("Forehead width", "forehead", "Moves the sides of the forehead outward or inward."),
    "Forehead sides": ("Forehead sides", "forehead", "Moves the forehead above the middle of each brow forward or back."),
    "Forehead side depth": ("Forehead side depth", "forehead", "Moves the sides of the forehead, where they turn toward the temples, forward or back."),
    "Temple depth": ("Temple depth", "temples", "Moves the temples forward or back."),
    "Under the inner corner depth": ("Under the inner corner depth", "lids", "Moves the skin below the inner corner of the eye, beside the nose, forward or back."),
    "Nose to inner corner line": ("Nose to inner corner line", "brow", "Moves the skin along the line from the top of the nose to the inner corner of the eye forward or back."),
    "V pattern 1": ("Nose top V", "brow", "Moves the skin from the top of the nose to the inner corners of the eyes, deepening or flattening the V that the brows' underside draws there."),
    "V pattern 2": ("Nose top V, second shape", "brow", "A second way the skin between the top of the nose and the inner corners of the eyes differs from head to head."),
    "Upper forehead": ("Upper forehead", "forehead", "Moves the middle of the upper forehead forward or back."),
    "Upper forehead sides": ("Upper forehead sides", "forehead", "Moves the upper forehead above the middle of each brow forward or back."),
    "Hairline": ("Hairline", "forehead", "Moves the middle of the forehead at the hairline forward or back."),
    "Hairline sides": ("Hairline sides", "forehead", "Moves the forehead at the hairline, above the middle of each brow, forward or back."),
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
    "Nose bridge depth": ("Nose bridge depth", "brow", "Moves the top of the nose's bridge, between the eyes, forward or back."),
    "Bridge side depth": ("Bridge side depth", "brow", "Moves the skin between the nose's bridge and the inner corners of the eyes forward or back."),
    "Inner corner skin height": ("Inner corner skin height", "lids", "Moves the skin between the nose's bridge and the inner corner of the eye up or down."),
    "Inner corner hollow": ("Inner corner hollow", "lids", "Moves the skin just inside the inner corner of the eye, beside the nose, forward or back."),
    "Side of the nose depth": ("Side of the nose depth", "brow", "Moves the side of the nose's bridge, below the inner corners of the eyes, forward or back."),
    "Inner corner height": ("Inner corner skin lift", "lids", "Moves the skin just inside the inner corner of the eye up or down."),
    "Skin above the inner corner height": ("Skin above the inner corner height", "lids", "Moves the skin above the inner corner of the eye, under the start of the brow, up or down."),
}

# the old eye sliders that the 14 sliders replace; the builds and fits in <start dir> and <fitted dir> must have them at 0
GONE = ("Upper lid fullness", "Eye prominence")

# the eyes
ep = json.load(open(f"{DATA}/eyes/page_curve.json"))
es = json.load(open(f"{DATA}/eyes/sliders_curve.json"))
meta = json.load(open(f"{FITTED}/{heads[0]}.json"))["meta"]
eye_at = [k for k, m in enumerate(meta) if m["feature"] == "eyes" and not m["measure"].endswith(" right") and m["name"] not in GONE]
es["sliders"] = [s for s in es["sliders"] if s["name"] not in GONE]
order = [s["name"] for s in ep["sliders"] if s["name"] not in GONE]
assert [meta[k]["name"] for k in eye_at] == order
curve = {s["name"]: s for s in es["sliders"] if s["kind"] == "curve"}
for name, s in list(curve.items()):
    es["sliders"].append({**s, "name": f"{name} (right eye)", "measure": f"{s['measure']} right", "mid": 0.0, "low": -1.0, "high": 1.0,
                          "hint": f"How much the right eye's {name.lower()} differs from the left eye's. At 0 both eyes are the same."})
    order.append(f"{name} (right eye)")
ep["sliders"] = [{"name": n} for n in order]
new_eye = {}
for h in heads:
    start = np.array(json.load(open(f"{START6}/{h}_values.json"))["values"])
    fv = json.load(open(f"{FITTED}/{h}.json"))
    fitted = dict(zip((m["measure"] for m in fv["meta"]), fv["values"]))
    assert all(abs(fitted.get(n, 0.0)) < 1e-9 and abs(start[k]) < 1e-9 for k, n in enumerate(m["name"] for m in meta) if n in GONE), h
    row = [fitted[meta[k]["measure"]] if meta[k]["kind"] == "curve" else start[k] for k in eye_at]
    row += [fitted.get(f"{curve[n]['measure']} right", 0.0) for n in curve]
    new_eye[h] = np.array(row)
for hh in ep["heads"]:
    if hh["name"] not in new_eye: continue
    hh.setdefault("solved", {}).setdefault("full", {}).setdefault("counts", {})
    for kind in ("full", "held_out"):
        s = hh["solved"].get(kind)
        if s is not None: s["counts"] = {str(len(order)): {"values": new_eye[hh["name"]].tolist()}}
ep["counts"] = [len(order)]
V = np.array(list(new_eye.values()))
# Eye depth and Eyeball size go on past their end keys (`Slider::extend`): the heads whose eyeballs sit at KOTOR's centre need them
# deeper and larger than the keys reach (comm_a_f, pfha05 and six more)
for s in es["sliders"]:
    if s["name"] in ("Eye depth", "Eyeball size"): s["extend"] = True
for s in es["sliders"]:
    j = order.index(s["name"])
    s["low"], s["high"] = float(min(s["low"], V[:, j].min())), float(max(s["high"], V[:, j].max()))
ep["note"] = f"Link 8's openings of the top of the face (2026-11-25): eye positions from {START6}, the curve's handles from {FITTED}."
json.dump(ep, open(f"{DATA}/eyes/page_{NAME}.json", "w"))
json.dump(es, open(f"{DATA}/eyes/sliders_{NAME}.json", "w"))

# the brow
names = [str(n) for n in d["names"]]
fields = [("Top base", d["base"], np.ones(len(heads)), "brow", "")] + [
    (*SHOWN.get(n, (n, "brow", "A test field."))[:1], d["M"][k], d["values"][:, k], *SHOWN.get(n, (n, "brow", "A test field."))[1:]) for k, n in enumerate(names)]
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
