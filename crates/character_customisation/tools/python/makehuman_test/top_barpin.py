"""Each head's value of a set's brow bar slider that best gives the bar measured on its KOTOR skin (top_bar.py's bar_targets.npz): the
least-squares score of the measured bar on the slider's movement, over top_lib's N vertices (round 4 of the top of the face). top_solve.py
pins the bar there with PIN.

Usage: TOPSET=<set> TOPDIR=<dir> python -I top_barpin.py <slider name> <out.json>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import *

name, out_f = sys.argv[1:3]
s = [x for x in top_sliders if x["name"] == name][0]
m = np.zeros((len(group), 3)); m[np.array(s["vertices"], int)] = np.array(s["moves"]).reshape(-1, 3)
B = ext_move_all(m, EXTRA[f"brow:{name}"])
bt = np.load(need(os.path.join(LASTING, "bar_targets.npz")))
vals = {str(h): float((D * B).sum() / (B * B).sum()) for h, D in zip(bt["heads"], bt["D"])}
json.dump(vals, open(out_f, "w"), indent=0)
v = np.array(list(vals.values()))
print(f"measured bar on {name}: median {np.median(v):.2f}, from {v.min():.2f} to {v.max():.2f}")
