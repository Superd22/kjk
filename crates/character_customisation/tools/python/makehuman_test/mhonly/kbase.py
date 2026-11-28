"""MakeHuman sliders alone, from scratch: the KOTOR-average base of each sex, with no part of today's heads in it.

The first version of the test (starts.py, set mhk0) averaged free-fit-v2's version 5. Those fits start from today's slider heads and
hold the eye area on them, so the average carried today's eyes, lips, lids and nostrils. Here the free fit (free-fit-v2's free_fit)
starts from MakeHuman's own sex base (set mhs0) and holds nothing round the eyes (FF_EYE_HOLD=0, FF_EYE_FREE=0.001). The male start is
the average of the 32 male heads' fits, and the female start the average of the 25 female heads'. Nothing is faded.

Usage: python -I kbase.py <free fit set dir> <sets dir> <out set>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from lib import heads, f32
from sexbase_prep import sexes

fits, sets, out = sys.argv[1:4]
sx = sexes()
names = heads()
d = os.path.join(sets, out)
os.makedirs(d, exist_ok=True)
for k in "mf":
    group = [h for h in names if sx[h] == k]
    np.mean([f32(os.path.join(fits, h + ".bin")) for h in group], 0).astype(np.float32).tofile(os.path.join(d, f"start_{k}.bin"))
    print(f"{k}: the average of {len(group)} fits")
json.dump({"note": f"the average of each sex's free fits from MakeHuman's sex base ({fits})", "sex": {h: sx[h] for h in names}, "values": {}},
          open(os.path.join(d, "mhonly.json"), "w"))
