"""The leftover of slider sets per part, against the targets of a design: `part_leftover.py <coverage_targets.json> <targets design.npz> <tag>=<set.npz> ...`.
Each number is the median over the heads of each head's mean distance (mm) from its target, over the part's vertices as `coverage_targets.py` labelled them.
A vertex that no slider of a set moves is counted, and the share of such vertices is printed for each set."""
import sys, json, numpy as np
from parts import PARTS

lab = np.array(json.load(open(sys.argv[1]))["label"])
d = np.load(sys.argv[2]); Ts = d["Ts"]
masks = {PARTS[k]: lab == k for k in range(1, len(PARTS))}; masks["whole feature"] = lab >= 1
print(f"{'set':8s} " + " ".join(f"{k[:14]:>14s}" for k in masks) + "   unmoved")
for a in sys.argv[3:]:
    tag, path = a.split("=", 1); z = np.load(path)
    R = np.linalg.norm(Ts - np.tensordot(z["values"], z["M"], 1), axis=2)
    moved = np.linalg.norm(z["M"], axis=2).max(0) > 1e-6
    print(f"{tag:8s} " + " ".join(f"{np.median(R[:, m].mean(1)):14.2f}" for m in masks.values()) + f"   {100 * (~moved[lab >= 1]).mean():.0f}%")
