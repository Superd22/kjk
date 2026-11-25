"""How far back the eyeball's white stays in sight from the side, ours against KOTOR's, read from viewer 2's pictures (item 6 of the top of
the face). `corner_white.py <shots> <out.json>` reads `shootn.mjs` shots named `<head>_<kotor|ours>_<view>_light.png`, taken with
`eyeCloseUp(0.12, yaw, 0, side)` so the camera aims at our eyeball (KOTOR's sits at the same centre) and both are seen alike: views `Lprofile`
and `L60` (the left eye, yaw 90 and 60) and `Rprofile` and `R60` (the right eye, yaw -90 and -60), with `eyes=shape`.

David marked KOTOR's outer corner tip in profile where KOTOR's white ends toward the back of the head, and on ours a fold of skin hiding it
(2026-11-25). The eyeball's pixels are the bluish white ones (blue over red by more than 8, channels summing over 400). The back of the head is
to the right of the picture for the left eye and to the left for the right eye. The reading is how many pixels further forward our white
ends than KOTOR's, in a picture 560 pixels wide: above 0, our skin hides the end of the eyeball. KOTOR heads with hair modelled over the eye
read wrong and must be left out by eye."""
import sys, os, json, re
import numpy as np
from PIL import Image

SHOTS, OUT = sys.argv[1:3]


def back_edge(path, back):
    a = np.asarray(Image.open(path).convert("RGB")).astype(int)
    m = (a[..., 2] > a[..., 0] + 8) & (a.sum(-1) > 400)
    xs = np.nonzero(m.any(0))[0]
    if not len(xs): return None, 0
    return (int(xs.max()) if back > 0 else int(xs.min())), int(m.sum())


heads = sorted({m.group(1) for f in os.listdir(SHOTS) if (m := re.match(r"(.+)_kotor_Lprofile_light\.png$", f))})
res = {}
for h in heads:
    res[h] = {}
    for v in ("Lprofile", "L60", "Rprofile", "R60"):
        back = 1 if v.startswith("L") else -1
        (k, kn), (o, on) = back_edge(f"{SHOTS}/{h}_kotor_{v}_light.png", back), back_edge(f"{SHOTS}/{h}_ours_{v}_light.png", back)
        res[h][v] = {"kotor": k, "ours": o, "kotor_px": kn, "ours_px": on, "forward": (k - o) * back if k is not None and o is not None else None}
json.dump(res, open(OUT, "w"), indent=0)
