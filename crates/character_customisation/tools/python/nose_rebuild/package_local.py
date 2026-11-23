"""Writes the local nose (design_local.py) as viewer 2's slider and page files: the kept root sliders as they are, the whole-nose
sliders, then the local handle sliders. Each range is KOTOR's spread of that slider plus MARGIN of it on each side.

Usage: package_local.py <rebuild dir> <design.npz> <live sliders.json> <live page.json> <out sliders.json> <out page.json>
"""
import json
import sys
import numpy as np

S, src, live_s, live_p, out_s, out_p = sys.argv[1:7]
d = np.load(src)
meta = json.load(open(f"{S}/targets/meta.json"))
group = np.array(meta["group"])
axes, scale = np.array(meta["frame"]["axes"]), meta["frame"]["scale"]
import os
ROOT = [] if os.environ.get("NO_ROOT") else os.environ["KEEP_ROOT"].split(",") if os.environ.get("KEEP_ROOT") else ["Root height", "Root dip", "Root place", "Root width"]

# name, sign (so that a higher value means more of the name), group, hint, keyed by (vertex, axis) of the handle
NAMES = {
    (2311, 2): ("Root height", 1, "root", "How far the top of the nose stands out between the eyes."),
    (2311, 1): ("Root place", 1, "root", "How high the dip at the top of the nose sits between the eyes."),
    (2313, 2): ("Root dip", -1, "root", "How deep the dip is at the top of the nose, between the eyes."),
    (2689, 1): ("Nostril end height", 1, "wings", "How high the outer end of each nostril sits, seen from the front. A lower value brings the wings' lower edge level with the middle of the nose."),
    (2422, 0): ("Root width", 1, "root", "How wide the top of the nose is between the eyes."),
    (2304, 2): ("Bridge height", 1, "bridge", "How far the middle of the bridge stands out from the face."),
    (2468, 0): ("Bridge width", 1, "bridge", "How broad the bridge is, halfway between the eyes and the tip."),
    (2302, 2): ("Lower bridge height", 1, "bridge", "How far the bridge stands out just above the tip. A higher value gives a hump there, a lower value a dip."),
    (2641, 0): ("Side width", 1, "bridge", "How wide the sides of the nose are, just above the wings."),
    (2299, 2): ("Tip projection", 1, "tip", "How far the tip stands out from the face."),
    (2299, 1): ("Tip height", 1, "tip", "How high the tip sits. A lower value makes the nose longer."),
    (2490, 0): ("Tip width", 1, "tip", "How wide the tip is, seen from the front."),
    (2490, 2): ("Tip roundness", 1, "tip", "How far the sides of the tip come forward. A higher value gives a full, round tip, a lower value a narrow, pointed one."),
    (2663, 0): ("Wing width", 1, "wings", "How wide the nose is across its wings."),
    (2561, 0): ("Upper wing width", 1, "wings", "How wide the front of the wings is, beside the tip."),
    (2591, 1): ("Wing height", 1, "wings", "How high the top of each wing sits."),
    (2585, 2): ("Wing projection", 1, "wings", "How far forward the front of each wing sits."),
    (2735, 1): ("Wing base height", 1, "wings", "How high the bottom of each wing sits, where it meets the cheek."),
    (2827, 2): ("Wing crease depth", -1, "wings", "How deep the crease is where each wing meets the cheek."),
    (2290, 1): ("Underside height", 1, "base", "How high the underside of the tip sits between the nostrils, seen from the side."),
    (2288, 2): ("Nose base projection", 1, "base", "How far forward the bottom of the nose sits, where it meets the upper lip."),
    (2631, 0): ("Upper side width", 1, "bridge", "How wide the sides of the nose are just below the eyes' inner corners."),
    (2477, 2): ("Upper side depth", 1, "bridge", "How far the sides of the upper bridge stand out, beside the eyes."),
}
GLOBAL = {"Nose depth": ("whole", "How far forward the whole nose sits on the face."), "Nose height": ("whole", "How high the whole nose sits on the face."), "Nose width": ("whole", "How wide the whole nose is, from the root to the wings.")}
ORDER = list(GLOBAL) + [n[0] for n in NAMES.values()]
MARGIN = float(os.environ.get("MARGIN", "0.15"))

live = json.load(open(live_s))
fields = live["fields"]
sliders = [s for s in live["sliders"] if s["name"] in ROOT]
values_new = {}
made = []
for g, gname in enumerate(d["gnames"]):
    move = (d["G"][g] @ axes / scale)[group]
    keep = np.where(np.abs(move).max(1) > 1e-9)[0]
    vals = d["gvalues"][:, g]; pad = MARGIN * (vals.max() - vals.min())
    made.append({"name": str(gname), "kind": "after", "zone": "nose", "unit": "1 mm", "low": float(vals.min() - pad), "high": float(vals.max() + pad),
                 "vertices": keep.tolist(), "moves": [float(x) for x in move[keep].ravel()], "hint": GLOBAL[str(gname)][1], "measure": "", "keys": [], "group": "bridge"})
    values_new[str(gname)] = vals
for k, h in enumerate(d["handles"]):
    name, sign, grp, hint = NAMES[(int(h[0]), int(h[1]))]
    move = sign * d["M"][k] @ axes / scale  # local mm per mm of the handle, to world metres
    move = move[group]  # every vertex takes its merged vertex's movement
    keep = np.where(np.abs(move).max(1) > 1e-9)[0]
    vals = sign * d["values"][:, k]
    made.append({
        "name": name, "kind": "after", "zone": "nose", "unit": "1 mm", "low": float(vals.min() - MARGIN * np.ptp(vals)), "high": float(vals.max() + MARGIN * np.ptp(vals)),
        "vertices": keep.tolist(), "moves": [float(x) for x in move[keep].ravel()], "hint": hint, "measure": "", "keys": [], "group": grp,
    })
    values_new[name] = vals
made.sort(key=lambda s: ORDER.index(s["name"]))
sliders += made
json.dump({"vertex_count": live["vertex_count"], "sliders": sliders, "fields": fields if ROOT else []}, open(out_s, "w"))

page = json.load(open(live_p))
names_live = [s["name"] for s in page["sliders"]]
last = str(page["counts"][-1])
heads = []
for i, h in enumerate(meta["heads"]):
    r = next(x for x in page["heads"] if x["name"] == h)
    s = r["solved"].get("full") or r["solved"].get("held_out")
    lv = s["counts"][last]["values"]
    vals = [lv[names_live.index(n)] for n in ROOT] + [float(values_new[m["name"]][i]) for m in made]
    heads.append({"name": h, "solved": {"full": {"counts": {str(len(sliders)): {"values": vals}}}}})
json.dump({
    "note": "Local nose of 2026-11-23 from the free fits to KOTOR: " + ("the four root sliders as before, then " if ROOT else "") + f"{len(made)} local sliders. Each moves one point of the nose by about 1 mm per unit, and only the skin within a few millimetres of it.",
    "counts": [len(sliders)], "sliders": [{"name": s["name"]} for s in sliders], "heads": heads,
}, open(out_p, "w"))
print("wrote", len(sliders), "sliders:", [s["name"] for s in sliders])
