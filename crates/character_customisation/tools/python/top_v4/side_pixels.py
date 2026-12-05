"""How much of each eyeball shows from the side, read from viewer 2's pictures (item 6 of the top of the face). `side_pixels.py <shots>
<out.json>` reads the shots of `shootn.mjs` named `<head>_<kotor|ours>_<view>_light.png`, with the views `Lprofile`, `L60`, `Rprofile` and
`R60` (each eye from its own side at 90 and 60 degrees, `eyes=shape`, the same camera for KOTOR and ours). With the lid pieces, the caruncle
and the eye's paint hidden, the eyeball is the only bluish white surface, so its pixels are those whose blue exceeds their red by more than
8 and whose sum of channels is over 400. The reading is our count over KOTOR's: below 1, our skin hides more of the eyeball."""
import sys, os, json, re
import numpy as np
from PIL import Image

SHOTS, OUT = sys.argv[1:3]
VIEWS = ("Lprofile", "L60", "Rprofile", "R60")


def eyeball(path):
    a = np.asarray(Image.open(path).convert("RGB")).astype(int)
    return int(((a[..., 2] > a[..., 0] + 8) & (a.sum(-1) > 400)).sum())


heads = sorted({m.group(1) for f in os.listdir(SHOTS) if (m := re.match(r"(.+)_kotor_Lprofile_light\.png$", f))})
res = {}
for h in heads:
    res[h] = {}
    for v in VIEWS:
        k, o = eyeball(f"{SHOTS}/{h}_kotor_{v}_light.png"), eyeball(f"{SHOTS}/{h}_ours_{v}_light.png")
        res[h][v] = {"kotor": k, "ours": o, "ratio": o / k if k else None}
json.dump(res, open(OUT, "w"), indent=0)
r = np.array([x["ratio"] for v in res.values() for x in v.values() if x["ratio"] is not None])
print(f"{len(heads)} heads, ours over KOTOR: median {np.median(r):.2f}, 10th {np.percentile(r, 10):.2f}, 90th {np.percentile(r, 90):.2f}")
