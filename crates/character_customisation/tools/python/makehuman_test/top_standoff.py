"""The lids' stand-off on viewer builds (mhbuild.mjs with FULL=1), against KOTOR's: link 8's lip.py (top_v4) read on our builds of the
top of the face. The stand-off is the skin's height 0.5 to 1.5 mm outside the opening, seen from the front, above the sphere through the
opening's edge, in four places: the upper lid, the lower lid, the inner corner and the outer corner. KOTOR's values are link 8's
(top_face_v4_inputs/link8/lip_all.json, "kotor").

The opening's edge is KOTOR's (link 4's landmarks, lm.json), which our openings follow within a few tenths of a millimetre since the
eyeballs sit at KOTOR's centres and the opening is link 8's curve on KOTOR's outline. The visible-skin edge of our own mesh lies deeper, at
the socket, and gave stand-offs of 9 mm. Our eye's centre is the mean of its eyeball-centre vertices (hq/lids/data/lid_edges.json).

Usage: python -I top_standoff.py <out.json> <label=full build dir> ...   Prints the median over the heads and eyes of each place, and
the median of each build's gap to KOTOR there."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(1, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "top_v4"))
sys.path.insert(2, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from lib import *
from top_lib import LOCAL, THEADS
from top_mesh import load
from top_rough import sample
from lip import lip, seen

E = json.load(open(need(os.path.join(LF, "hq/lids/data/lid_edges.json"))))["eyes"]
KL = json.load(open(need(os.path.join(DATA, "top_face_v4_inputs/link8/lip_all.json"))))
LM = json.load(open(need(os.path.join(DATA, "top_face_v4_inputs/link4/lm.json"))))
PLACES = ("upper", "lower", "inner", "outer")


def read(bdir, h, T, skin):
    full = f32(os.path.join(bdir, f"{h}.full.bin"))
    V = LOCAL(full)
    P = seen(sample(V, T[skin[T].all(1)], 0.3)[0])
    xm = LM[h]["mirror_x"]
    out = {}
    for k in "LR":
        c = V[E[k]["eyeball_centre_vertices"]].mean(0)
        s = "left" if c[0] > xm else "right"
        if f"rim_{s}" in LM[h]:
            out[s] = lip(P, np.array(LM[h][f"rim_{s}"]), c, xm, 1 if s == "left" else -1)
    return out


if __name__ == "__main__":
    out_f = sys.argv[1]
    srcs = [a.split("=", 1) for a in sys.argv[2:]]
    res = {}
    for lab, bdir in srcs:
        T, skin = load(bdir)
        res[lab] = {h: read(bdir, h, T, skin) for h in THEADS if h in LM}
    json.dump(res, open(out_f, "w"))
    print("| Build | " + " | ".join(f"{p} (gap)" for p in PLACES) + " |")
    print("|---" * (len(PLACES) + 1) + "|")
    rowk = {p: [] for p in PLACES}
    for h in THEADS:
        for s in ("left", "right"):
            for p in PLACES:
                v = KL.get(h, {}).get("kotor", {}).get(s, {}).get("off_" + p)
                if v is not None:
                    rowk[p].append(v)
    print("| KOTOR | " + " | ".join(f"{np.median(rowk[p]):.2f}" for p in PLACES) + " |")
    for lab, _ in srcs:
        cells = []
        for p in PLACES:
            v, g = [], []
            for h in THEADS:
                for s in ("left", "right"):
                    x = res[lab].get(h, {}).get(s, {}).get("off_" + p)
                    k = KL.get(h, {}).get("kotor", {}).get(s, {}).get("off_" + p)
                    if x is not None:
                        v.append(x)
                        if k is not None:
                            g.append(abs(x - k))
            cells.append(f"{np.median(v):.2f} ({np.median(g):.2f})")
        print(f"| {lab} | " + " | ".join(cells) + " |")
