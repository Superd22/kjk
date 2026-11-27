"""The skull top's height against KOTOR's: our highest skin vertex minus KOTOR's highest, on the bald reference where KOTOR has one. It is
the top part of skull4_tops.py (branch mh-skull-2), without the gap to the free fits, which needs the skull work's own fits.

What a person sees when it fails: the top of the head sits higher or lower than KOTOR's, from the front or the side. It reads only the
highest point, so it cannot see the dome's shape: a dome of the right height with the wrong curve reads 0.

Usage: python -I skull_top.py <makehuman_test dir of mh-skull-2> <label=build dir> ...   env MARK (mm either way, 5), OUT (json)"""
import json, os, sys
import numpy as np
sys.path.insert(0, sys.argv[1])
os.environ.update(NAPE="1", EAR_BOX="0", FOREHEAD_TOP="75", NAPE_Y="-240")
from skull_lib import *
from skull_measure import kotor_surface

MARK = float(os.environ.get("MARK", "5"))
HID = u8("hidden").astype(bool)
kt = {h: float(kotor_surface(h)[0][:, 1].max()) for h in heads()}
out = {"kotor": kt}
for lab, d in (x.split("=", 1) for x in sys.argv[2:]):
    t = {h: float(build(d, h)[~HID, 1].max() - kt[h]) for h in heads()}
    out[lab] = t
    off = sorted(((v, h) for h, v in t.items() if abs(v) > MARK), key=lambda q: -abs(q[0]))
    print(f"{lab}: skull top median {np.median(list(t.values())):+.1f} mm, over {MARK:g} mm either way on {len(off)} heads")
    print("heads flagged: " + "; ".join(f"{h} ({'higher' if v > 0 else 'lower'} by {abs(v):.1f} mm)" for v, h in off))
if os.environ.get("OUT"):
    json.dump(out, open(os.environ["OUT"], "w"), indent=1)
