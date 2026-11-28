"""The sex-base test, step 3: packs solved groups into a set the test page reads (sliders.js, ?sexbase=<set>).

Per sex the base is the shared base plus the sex's move (sex_<m|f>.bin of the prep) plus the group's fixed base correction (dF.bin of
sexbase_solve.py). The control set "all" has no sex move, and both of its bases are the shared base plus the correction solved on all 57.

Usage: python -I sexbase_pack.py <prep dir> <out set dir> m=<solve dir> f=<solve dir>
       python -I sexbase_pack.py <prep dir> <out set dir> all=<solve dir>"""
import json, os, shutil, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

prep, out = sys.argv[1:3]
groups = dict(a.split("=", 1) for a in sys.argv[3:])
os.makedirs(out, exist_ok=True)
b = base()
values = {}
for k in ("m", "f"):
    src = groups.get(k) or groups["all"]
    move = f32(os.path.join(prep, f"sex_{k}.bin")) if k in groups else 0.0
    (b + move + f32(os.path.join(src, "dF.bin"))).astype(np.float32).tofile(os.path.join(out, f"base_{k}.bin"))
    values.update(json.load(open(need(os.path.join(src, "values.json")))))
json.dump(values, open(os.path.join(out, "values.json"), "w"))
shutil.copy(need(os.path.join(prep, "run.json")), os.path.join(out, "run.json"))
print(f"packed {len(values)} heads into {out}")
