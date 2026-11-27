"""The two marks of the catalog's outline readings (side_outline, turn34, back_slices, jaw_neck).

"Off" is the head's own mark: the gap from its KOTOR head to the nearest other KOTOR head (at least 1 mm). It reads likeness: past it, our
head looks more like another KOTOR head than its own. "Broken" is one mark per part for every head: the 90th percentile, over KOTOR's
heads, of the gap from each KOTOR head to its nearest other KOTOR head. Past it, our head is further from its own KOTOR head than nine KOTOR
heads in ten are from their nearest neighbour, which a person sees as a different head."""
import numpy as np


def broken_marks(raw):
    """raw: {head: {part: nearest-neighbour gap or None}}. The broken mark per part."""
    keys = {k for r in raw.values() for k in r}
    out = {}
    for k in keys:
        v = [r[k] for r in raw.values() if r.get(k) is not None]
        out[k] = float(np.percentile(v, 90)) if v else None
    return out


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
