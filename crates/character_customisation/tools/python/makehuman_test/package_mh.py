"""Step 3: turns MakeHuman's 180 sliders into slider files that viewer 2 reads, one feature (one tab) per zone of the MakeHuman note
(kjk-slider-review-makehuman-2026-11-25.md, section 4). Our own 14 early eye controls in the same file are left out.

Each slider is one signed value from -1 to 1. Below 0 it moves the skin by MakeHuman's decrease target, above 0 by its increase target,
never both, as MakeHuman's own interface does. In the kit's format that is a slider with three keys: the decrease field at -1, nothing at 0
and the increase field at 1, blended in between. A one-sided slider has keys at 0 and 1 only. "extend" lets a value past 1 go on along the
same line, for the run with the range widened to 1.5. Offsets are scaled by 0.96, because MakeHuman's head is larger than our base.

Usage: python -I package_mh.py <out folder>   (writes sliders_<key>.json, page_<key>.json and features.json there)"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
sys.path.insert(0, LF)
from head import Head

OUR_EYES = {"eye-upper-lid", "eye-lower-lid", "eye-width", "eye-tilt", "eye-lid-fold", "eye-socket", "eye-shift"}
# MakeHuman's groups, as the note groups them, and the tab each becomes
TABS = [("mh_nose", "MakeHuman nose", ["nose"]), ("mh_mouth", "MakeHuman mouth", ["mouth"]),
        ("mh_head", "MakeHuman head shape", ["head"]), ("mh_brow", "MakeHuman forehead and brows", ["forehead", "eyebrows"]),
        ("mh_eyes", "MakeHuman eyes", ["eyes"]), ("mh_cheeks", "MakeHuman cheeks", ["cheek"]), ("mh_chin", "MakeHuman chin and jaw", ["chin"]),
        ("mh_ears", "MakeHuman ears", ["ears"]), ("mh_neck", "MakeHuman neck", ["neck"]), ("mh_asym", "MakeHuman asymmetry", ["asym"])]

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
H = Head(os.path.join(DATA, "likeness"))
if H.dense(0).shape != (VC, 3):
    raise SystemExit(f"MakeHuman targets have shape {H.dense(0).shape}, the base {VC} vertices")


def field(t):
    d = H.dense(t) * MH_SCALE
    v = np.nonzero(np.abs(d).max(1) > 1e-7)[0]
    return {"vertices": v.tolist(), "moves": [round(float(x), 7) for x in d[v].ravel()]}


features, total = [], 0
for key, title, groups in TABS:
    sliders, fields = [], []
    for m in H.modifiers:
        if m["group"] not in groups:
            continue
        stem = m["name"][:-2] if m["name"][-2:] in ("-L", "-R") else m["name"]
        if stem in OUR_EYES:
            continue
        name = m["label"] + {"L": " (left)", "R": " (right)"}.get(m["side"], "")
        if len(groups) > 1:
            name = f"{m['group'].capitalize()}: {name[0].lower()}{name[1:]}"
        keys = []
        if m["neg"] >= 0:
            fields.append(field(m["neg"]))
            keys.append({"value": -1.0, "fields": [len(fields) - 1], "weights": [1.0]})
        keys.append({"value": 0.0, "fields": [], "weights": []})
        if m["pos"] < 0:
            raise SystemExit(f"{m['name']} has no increase target")
        fields.append(field(m["pos"]))
        keys.append({"value": 1.0, "fields": [len(fields) - 1], "weights": [1.0]})
        low = -1.0 if m["neg"] >= 0 else 0.0
        sliders.append({"name": name, "kind": "shape", "zone": key, "unit": "", "low": low, "high": 1.0, "vertices": [], "moves": [],
                        "hint": f"MakeHuman's {m['name']}.", "measure": m["name"], "group": m["group"], "keys": keys, "extend": True})
    names = [s["name"] for s in sliders]
    if len(set(names)) != len(names):
        raise SystemExit(f"{key}: two sliders share a name")
    json.dump({"vertex_count": VC, "sliders": sliders, "fields": fields}, open(os.path.join(out, f"sliders_{key}.json"), "w"))
    json.dump({"heads": []}, open(os.path.join(out, f"page_{key}.json"), "w"))
    features.append({"key": key, "title": title, "sliders": f"mhtest/sliders_{key}.json", "page": f"mhtest/page_{key}.json", "count": len(sliders)})
    total += len(sliders)
    print(f"{key}: {len(sliders)} sliders, {len(fields)} fields")
json.dump(features, open(os.path.join(out, "features.json"), "w"), indent=1)
print("total", total)
