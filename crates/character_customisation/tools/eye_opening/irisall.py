# Iris per head and side, read from the paint (KOTOR: unlit texture render; ours: lit render), and where each arch crosses the iris's
# column: lower = height of the lower arch at the iris's centre column minus the iris's bottom (positive: the lid covers the bottom of
# the iris; negative: white shows under it); upper = the iris's top minus the upper arch there, with the lids variant.
import sys, json
import numpy as np
sys.path.insert(0, sys.argv[0].rsplit("/", 1)[0])
from outline import load, EXCLUDED
from iris import iris_daugman
d, dot, out = sys.argv[1], sys.argv[2], sys.argv[3]
whos = sys.argv[4].split(",") if len(sys.argv) > 4 else ["k"]
meta = json.load(open(f"{d}/meta.json"))
heads = sorted({k.rsplit("_", 1)[0] for k in meta} - EXCLUDED)
res = {}
def arch_at(mask, mm, x):
    c = mask.shape[0] / 2 - 0.5; col = int(round(c + x / mm))
    ys = np.nonzero(mask[:, col])[0]
    if len(ys) == 0: return None, None
    return (c - ys.min()) * mm, (c - ys.max()) * mm
for h in heads:
    for who in whos:
        for side in ("pos", "neg"):
            mb, mm = load(d, h, who, side, "bare", meta); ml, _ = load(d, h, who, side, "lids", meta)
            img = f"{d}/{h}_kt_{side}_bare.png" if who == "k" else f"{dot}/{h}_ot_{side}_bare.png"
            r = iris_daugman(img, mb, mm, side, h)
            topb, botb = arch_at(mb, mm, r["x"]); topl, _ = arch_at(ml, mm, r["x"])
            r.update(lower=botb - (r["y"] - r["r"]), upper_bare=(r["y"] + r["r"]) - topb, upper=(r["y"] + r["r"]) - topl)
            res[f"{h}|{who}|{side}"] = r
json.dump(res, open(out, "w"))
print("wrote", out, len(res))
