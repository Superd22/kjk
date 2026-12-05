"""Where the iris sits in the opening seen from the front, ours against KOTOR's (David, 2026-11-25: on pmhc04 and pmhc01 "the eyes looking
too high at the sky in ours vs the original"). `gaze.py <shots> <out.json>` reads `shootn.mjs` shots `<head>@shape_<kotor|ours>_<L|R>_light.png`
(viewer 2 with `eyes=shape`, so the eyeball is plain and marks the opening) and `<head>@paint_...` (the same camera with the eye paint), taken
with `eyeCloseUp(0.09, 0, 0, side)`.

The opening is the plain shot's pixels that are not clearly redder than blue: the eyeball, lit or in the lid's shadow (skin is always redder). In the painted shot, the iris is the opening's pixels much darker than its
brightest tenth. The lids can cover the iris's top, so its centre is its lowest visible row minus half its width, and its column is the middle
of its widest row. The reading is how far the iris centre sits above the opening's middle at that column, as a share of the opening's
height there: 0 is centred, positive looks up."""
import sys, os, json, re
import numpy as np
from PIL import Image

SHOTS, OUT = sys.argv[1:3]


def read(h, who, side):
    a = np.asarray(Image.open(f"{SHOTS}/{h}@shape_{who}_{side}_light.png").convert("RGB")).astype(int)
    b = np.asarray(Image.open(f"{SHOTS}/{h}@paint_{who}_{side}_light.png").convert("RGB")).astype(int)
    m = (a[..., 2] >= a[..., 0] - 3) & (a.sum(-1) > 60)
    if m.sum() < 200: return None
    br = b.sum(-1)
    dark = m & (br < 0.7 * np.percentile(br[m], 90))
    rows = np.nonzero(dark.any(1))[0]
    if not len(rows): return None
    widths = [(dark[r].sum(), r) for r in rows]
    w, r = max(widths)
    cols = np.nonzero(dark[r])[0]; cx = int(np.median(cols))
    col = np.nonzero(dark[:, cx])[0]
    if not len(col): return None
    cy = col.max() - w / 2
    oc = np.nonzero(m[:, cx])[0]
    top, bot = oc.min(), oc.max()
    return {"up": float(((top + bot) / 2 - cy) / (bot - top)), "iris_w": int(w), "open_h": int(bot - top)}


heads = sorted({m.group(1) for f in os.listdir(SHOTS) if (m := re.match(r"(.+)@shape_kotor_L_light\.png$", f))})
res = {h: {s: {w: read(h, w, s) for w in ("kotor", "ours")} for s in ("L", "R")} for h in heads}
json.dump(res, open(OUT, "w"), indent=0)
