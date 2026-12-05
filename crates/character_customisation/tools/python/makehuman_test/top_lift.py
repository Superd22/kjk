"""Each head's lift of the lids' edges (the brow set's "Upper lid lift" and "Lower lid lift", head_eye_curve's Sizes::lift), fitted to
KOTOR's stand-off as link 8 fitted it (link8/lifts_fit.json), but on builds from the shared base.

The input is top_standoff.py's json for builds of every head at a few lifts, labelled lift<value> (lift0, lift2, lift5: the value of
both sliders). For each head and lid (upper, lower), the stand-off is the mean of the two eyes, read at each lift, and the lift is the
value at which the line through those readings meets KOTOR's mean stand-off, held within 0 to 5.

Usage: python -I top_lift.py <standoff.json> <out lifts.json>   Writes { head: { "brow:Upper lid lift": v, "brow:Lower lid lift": v } }."""
import json, sys
import numpy as np
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from top_standoff import KL

src, out_f = sys.argv[1:3]
R = json.load(open(src))
labs = sorted(R, key=lambda l: float(l[4:]))
xs = np.array([float(l[4:]) for l in labs])
out, hit = {}, {"upper": [], "lower": []}
for h in R[labs[0]]:
    out[h] = {}
    for lid, key in (("upper", "brow:Upper lid lift"), ("lower", "brow:Lower lid lift")):
        k = [KL.get(h, {}).get("kotor", {}).get(s, {}).get("off_" + lid) for s in ("left", "right")]
        ys = [[R[l][h].get(s, {}).get("off_" + lid) for s in ("left", "right")] for l in labs]
        k = [x for x in k if x is not None]
        ys = np.array([np.mean([x for x in y if x is not None]) if any(x is not None for x in y) else np.nan for y in ys])
        if not k or np.isnan(ys).any():
            out[h][key] = 0.0
            continue
        a, b = np.polyfit(xs, ys, 1)
        v = float(np.clip((np.mean(k) - b) / a, 0, 5)) if abs(a) > 1e-6 else 0.0
        out[h][key] = v
        hit[lid].append((v, np.mean(k) - (a * v + b)))
json.dump(out, open(out_f, "w"), indent=1)
for lid in hit:
    v = np.array([x[0] for x in hit[lid]]); r = np.array([x[1] for x in hit[lid]])
    print(f"{lid} lid: lift median {np.median(v):.2f}, at 5 on {(v >= 5 - 1e-6).sum()} heads, at 0 on {(v <= 1e-6).sum()}; "
          f"stand-off still short of KOTOR's by {np.median(r):.2f} mm (median)")
