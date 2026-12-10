"""Each local skull slider at its low end, at the head's own value and at its high end, on chosen heads, in clay from the front and at three
quarters, on the viewer's own mesh (skull_ends.py's builds).

Usage: python -I skull_endpics.py <out.jpg> <sliders.json> <solved build dir> <ends dir> <head,head>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_lib import *
from PIL import Image

out_f, sl_f, sdir, edir = sys.argv[1:5]
hs = sys.argv[5].split(",")
T = np.fromfile(need(os.path.join(sdir, "full_tris.bin")), np.uint32).reshape(-1, 3).astype(np.int64)
c = np.array([0, -25.0, -50])
rows = []
for s in json.load(open(sl_f))["sliders"]:
    if s.get("fixed"):
        continue
    nm = s["name"].replace(" ", "_")
    tiles = []
    for h in hs:
        for tag, f in (("low", f"{nm}__low__{h}"), ("solved", None), ("high", f"{nm}__high__{h}")):
            V = LOCAL(f32(os.path.join(edir, f + ".full.bin"))) if f else build_full(sdir, h)[0]
            for yaw in (0, 40):
                img = render(V, T, rot(yaw), c, size=220, scale=1.15)
                tiles.append(label(img, f"{h} {s['name']} {tag}" + (f" {s[tag]:+.1f}" if tag != "solved" else "")))
    rows.append(np.concatenate(tiles, 1))
Image.fromarray(np.concatenate(rows, 0)).save(out_f, quality=85)
print(out_f)
