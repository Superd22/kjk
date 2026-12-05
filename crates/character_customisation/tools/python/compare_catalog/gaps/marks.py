"""The two marks of the catalog's outline readings (side_outline, turn34, back_slices, jaw_neck).

"Off" is the head's own mark: the gap from its KOTOR head to the nearest other KOTOR head (at least 1 mm). It reads likeness: past it, our
head looks more like another KOTOR head than its own. "Broken" is one mark per part for every head: the median, over all pairs of KOTOR's
heads, of the gap between any two KOTOR heads. Past it, our head is further from its own KOTOR head than half of all pairs of KOTOR heads are
from each other, which a person sees as a different head. (The 90th percentile of the gap from each KOTOR head to its nearest other head was
tried first. Near twins such as comm_a_f and comm_a_f2 pull it down, and it flagged 41 to 54 heads per reading in skull wr2.)"""
import numpy as np


def broken_marks(pairs):
    """pairs: {part: the gaps between every two KOTOR heads}. The broken mark per part."""
    return {k: float(np.median([x for x in v if x is not None])) if any(x is not None for x in v) else None for k, v in pairs.items()}


def summary(R, keys, field, label=lambda k: k):
    """The median gap per part over the heads, and how many heads are off and broken there."""
    out = {}
    for k in keys:
        name = label(k)
        v = [R[h][field][k] for h in R if R[h][field].get(k) is not None]
        out[name] = {"median": float(np.median(v)) if v else None,
                     "off": sum(1 for h in R if any(w.startswith(name + " ") for w in R[h]["flags"])),
                     "broken": sum(1 for h in R if any(w.startswith(name + " ") for w in R[h]["broken"]))}
    return out


def report(lab, R, flags, broken):
    print(f"  {len(broken)} heads broken: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in broken.items()))
    print(f"  {len(flags)} heads flagged: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in flags.items()))
