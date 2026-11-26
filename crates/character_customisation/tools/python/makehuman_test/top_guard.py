"""The solve guard of version 4, section 11.2, for the top of the face: each head keeps its own solved values unless its build folds, and
then takes the weakest roughness penalty (top_solve.py's BEND) at which it does not.

The runs <run dir>_<B> were made by top_run.sh with BEND=<B>, and each was read by top_vfaults.py into <scratch>/vf_<tag>_<B>.json. A head
passes at a strength when its build turns no triangle and no crease rises by more than RISE (60) degrees. The weakest passing strength is
kept; a head that passes at none keeps the strongest. Writes the chosen values ({head: values}) and the choice per head.

Usage: python -I top_guard.py <scratch dir> <tag> <B,B,...> <out values.json> <out choice.json>"""
import json, os, sys
import numpy as np

S, tag, bs, out_v, out_c = sys.argv[1:6]
RISE = float(os.environ.get("RISE", "60"))
bs = [b for b in bs.split(",")]
vf = {b: {r["head"]: r for r in json.load(open(os.path.join(S, f"vf_{tag}_{b}.json")))} for b in bs}
vals = {b: json.load(open(os.path.join(S, f"r_{tag}_{b}", "v_sol.json"))) for b in bs}
gaps = {b: {r["head"]: r["gap"] for r in json.load(open(os.path.join(S, f"r_{tag}_{b}", "read.json")))} for b in bs}
out, choice = {}, {}
for h in vals[bs[0]]:
    pick = bs[-1]
    for b in bs:
        r = vf[b].get(h)
        if r is None or (r["turned"] == 0 and r["rise"] <= RISE):
            pick = b
            break
    out[h] = vals[pick][h]
    choice[h] = {"bend": pick, "gap": gaps[pick].get(h), "gap_free": gaps[bs[0]].get(h), "turned": vf[pick].get(h, {}).get("turned"),
                 "rise": vf[pick].get(h, {}).get("rise")}
json.dump(out, open(out_v, "w"))
json.dump(choice, open(out_c, "w"), indent=1)
from collections import Counter
c = Counter(x["bend"] for x in choice.values())
print("heads per strength: " + ", ".join(f"{b}: {c.get(b, 0)}" for b in bs))
print(f"heads still failing at the strongest: {sum(1 for x in choice.values() if x['bend'] == bs[-1] and (x['turned'] or (x['rise'] or 0) > RISE))}")
