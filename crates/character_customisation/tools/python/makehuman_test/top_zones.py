"""The old chain's zone readings on builds of the top of the face (top_v4: vfront.py with VF_DOWN=1, nasion.py and fold.py), summarised as
the old note reported them.

- The inverted V (vfront.py): how much higher the border between the skin facing down and the skin facing up sits at the bridge than near
  the inner corners, in mm; the count is the heads more than 2 mm over their KOTOR head, and pmha02's value (KOTOR's is 1.8).
- The crease at the top of the nose (nasion.py): the sharpest bend over 1.5 mm on five slices through the top of the nose; the count is the
  heads more than 10 degrees sharper than today's viewer 2 build (label "own"). The targets' nose top was fitted with the old nose, and the
  validated nose of decision 85 differs there, so they are no longer the reference.
- The fold under the brow (fold.py, on each build's visible skin with all the viewer's finer triangles, written as .obj by `export`): the
  heads whose skin climbs at less than 13 degrees 4 mm or more above the opening. The walks start at KOTOR's openings (link4/lm.json),
  which the builds' openings follow within a millimetre since the eyeballs sit at KOTOR's centres.

Usage: python -I top_zones.py export <full build dir> <out dir>   (writes <head>.obj of the visible skin, world metres)
       python -I top_zones.py summary <v.json> <n.json> <fold dir with <label>.json> <labels...>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

if sys.argv[1] == "export":
    from top_lib import THEADS
    from top_mesh import load
    src, out = sys.argv[2:4]
    os.makedirs(out, exist_ok=True)
    T, skin = load(src)
    F = T[skin[T].all(1)]
    for h in THEADS:
        V = f32(os.path.join(src, f"{h}.full.bin"))
        with open(os.path.join(out, f"{h}.obj"), "w") as fo:
            fo.write("".join(f"v {a:.7f} {b:.7f} {c:.7f}\n" for a, b, c in V))
            fo.write("".join(f"f {a + 1} {b + 1} {c + 1}\n" for a, b, c in F))
    print("exported", len(THEADS), "heads to", out)
    sys.exit(0)

vf, nf, fdir = sys.argv[2:5]
labels = sys.argv[5:]
V = json.load(open(need(vf)))["mean"]
Nn = json.load(open(need(nf)))
print("| Build | V over KOTOR's by 2 mm or more | pmha02's V (KOTOR 1.8) | Crease over today's by 10 degrees or more | Crease, median degrees (KOTOR's median) | Crease over KOTOR's by 10 degrees or more | Heads that fold under the brow |")
print("|---|---|---|---|---|---|---|")
for lab in labels:
    v = [h for h in V if lab in V[h] and "kotor" in V[h] and V[h][lab]["line"] - V[h]["kotor"]["line"] > 2]
    pv = V.get("pmha02", {}).get(lab, {}).get("line", float("nan"))
    n = [h for h in Nn if lab in Nn[h] and "own" in Nn[h] and Nn[h][lab]["bend"] - Nn[h]["own"]["bend"] > 10]
    fo = os.path.join(fdir, f"{lab}.json")
    fold = "not read"
    if os.path.exists(fo):
        F = json.load(open(fo))
        bad = sorted({h for h, r in F.items() for k, x in r.items() if x["height"] >= 4 and x["lowest"] < 13})
        fold = f"{len(bad)}" + (f" ({', '.join(bad[:6])})" if bad else "")
    bends = [Nn[h][lab]["bend"] for h in Nn if lab in Nn[h]]
    kb = [Nn[h]["kotor"]["bend"] for h in Nn if "kotor" in Nn[h]]
    nk = [h for h in Nn if lab in Nn[h] and "kotor" in Nn[h] and Nn[h][lab]["bend"] - Nn[h]["kotor"]["bend"] > 10]
    print(f"| {lab} | {len(v)} | {pv:.1f} | {len(n)} ({', '.join(sorted(n)[:5])}) | {np.median(bends):.0f} ({np.median(kb) if kb else float('nan'):.0f}) | {len(nk)} | {fold} |")
