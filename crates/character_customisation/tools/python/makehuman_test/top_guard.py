"""The solve guard of version 4, section 11.2, for the top of the face: each head keeps its own solved values unless its build folds, and
then takes the weakest roughness penalty (top_solve.py's BEND) at which it does not.

The runs <run dir>_<B> were made by top_run.sh with BEND=<B>, and each was read by top_vfaults.py into <scratch>/vf_<tag>_<B>.json. A head
passes at a strength when its build turns no triangle and no crease rises by more than RISE (60) degrees. The weakest passing strength is
kept; a head that passes at none keeps the strongest. Writes the chosen values ({head: values}) and the choice per head.

With ZONES=1 (round 5), a head also needs no fold under the brow (fold.py's reading <scratch>/fold_<tag>_<B>.json: no walk 4 mm or more
above the opening climbs at less than 13 degrees) and a crease where the nose meets the brow within CREASE_MAX (10) degrees of today's
viewer 2 (nasion.py's reading <scratch>/n_<tag>_<B>.json, labels "own" and "lab"). A head that passes at no strength takes the one with
the fewest faults, the weakest among equals, since a stronger one only costs gap there (without ZONES, the strongest, as before).

Usage: python -I top_guard.py <scratch dir> <tag> <B,B,...> <out values.json> <out choice.json>"""
import json, os, sys
import numpy as np

S, tag, bs, out_v, out_c = sys.argv[1:6]
RISE = float(os.environ.get("RISE", "60"))
bs = [b for b in bs.split(",")]
ZONES = os.environ.get("ZONES") == "1"
CREASE_MAX = float(os.environ.get("CREASE_MAX", "10"))
if ZONES:
    fold = {b: json.load(open(os.path.join(S, f"fold_{tag}_{b}.json"))) for b in bs}
    crease = {b: json.load(open(os.path.join(S, f"n_{tag}_{b}.json"))) for b in bs}


def faults(h, b):
    r = vf[b].get(h)
    n = 0 if r is None else int(r["turned"] > 0) + int(r["rise"] > RISE)
    if ZONES:
        n += int(any(x["height"] >= 4 and x["lowest"] < 13 for x in fold[b].get(h, {}).values()))
        c = crease[b].get(h)
        n += int(c is not None and c["lab"]["bend"] - c["own"]["bend"] > CREASE_MAX)
    return n
vf = {b: {r["head"]: r for r in json.load(open(os.path.join(S, f"vf_{tag}_{b}.json")))} for b in bs}
vals = {b: json.load(open(os.path.join(S, f"r_{tag}_{b}", "v_sol.json"))) for b in bs}
gaps = {b: {r["head"]: r["gap"] for r in json.load(open(os.path.join(S, f"r_{tag}_{b}", "read.json")))} for b in bs}
out, choice = {}, {}
for h in vals[bs[0]]:
    pick = min(bs, key=lambda b: faults(h, b)) if ZONES else bs[-1]
    for b in bs:
        if faults(h, b) == 0:
            pick = b
            break
    out[h] = vals[pick][h]
    choice[h] = {"bend": pick, "gap": gaps[pick].get(h), "gap_free": gaps[bs[0]].get(h), "turned": vf[pick].get(h, {}).get("turned"),
                 "rise": vf[pick].get(h, {}).get("rise"), "faults": faults(h, pick)}
json.dump(out, open(out_v, "w"))
json.dump(choice, open(out_c, "w"), indent=1)
from collections import Counter
c = Counter(x["bend"] for x in choice.values())
print("heads per strength: " + ", ".join(f"{b}: {c.get(b, 0)}" for b in bs))
print(f"heads that pass at no strength: {sum(1 for x in choice.values() if x['faults'])}")
