"""Close-ups of the turned triangles. `JAW_SPLIT=<fits> turned_draw.py <scratch> <fits> <out.jpg> <column>... -- <head>...`.

Each column is a label and a mesh path with `{h}` for the head, as `Target=<dir>/{h}_target.obj`, or `KOTOR` for KOTOR's own skin. Each
row is a head, centred on its largest turned patch of the last column (`turned.py`), seen in clay from three quarters on that side, 24 mm
across. The turned triangles of each column (against the fit's start, slivers left out) are marked with red dots."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import importlib.util
import numpy as np
from common import obj, frame
from jaw_design_frame import HIDDEN, TRIS, LOCAL, WORLD, EXT
from PIL import Image, ImageDraw, ImageFont

_sp = importlib.util.spec_from_file_location("jd", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4", "draw.py"))
jd = importlib.util.module_from_spec(_sp); _sp.loader.exec_module(jd)

S, FITS, OUT = sys.argv[1:4]
rest = sys.argv[4:]
cols = [c.split("=", 1) if "=" in c else (c, None) for c in rest[:rest.index("--")]]
heads = rest[rest.index("--") + 1:]
font = ImageFont.truetype("/System/Library/Fonts/Supplemental/Arial.ttf", 16)
vis = ~HIDDEN[TRIS].any(1)
normals = lambda p: np.cross(p[TRIS[:, 1]] - p[TRIS[:, 0]], p[TRIS[:, 2]] - p[TRIS[:, 0]])
W = 320
rows = []
for h in heads:
    f = frame(h, f"{S}/k0")
    start = LOCAL(EXT(obj(f"{FITS}/{h}_start.obj")[0]))
    n0 = normals(start)
    keep = vis & (np.linalg.norm(n0, axis=1) / 2 >= 0.05)
    meshes = []
    for lab, path in cols:
        if path is None:
            meshes.append((lab, *obj(f"{S}/k0/{h}_kotor.obj"), np.zeros(0, int)))
            continue
        p = LOCAL(obj(path.format(h=h))[0])
        bad = np.flatnonzero(((n0 * normals(p)).sum(1) < 0) & keep)
        meshes.append((lab, f(WORLD(p)), TRIS[vis], bad))
    bad = meshes[-1][3]
    if len(bad):
        # the largest patch: the turned triangle with the most turned neighbours within 3 mm
        c = start[TRIS[bad]].mean(1)
        centre_l = c[np.argmax(((c[:, None] - c[None]) ** 2).sum(-1).__lt__(9).sum(1))]
    else:
        centre_l = np.array([30.0, 5.0, 15.0])
    centre = f(WORLD(centre_l[None]))[0]
    side = 1 if centre_l[0] > 0 else -1
    R = jd.rot(-35 * side, 10)
    r = Image.new("RGB", (W * len(cols), W + 24), "white"); d = ImageDraw.Draw(r)
    for ci, (lab, v, t, b) in enumerate(meshes):
        img, at = jd.render(v, t, R, centre, size=W, scale=W / float(os.environ.get("ACROSS", 24)))
        dd = ImageDraw.Draw(img)
        p = LOCAL(obj(cols[ci][1].format(h=h))[0]) if cols[ci][1] else None
        for k in b:
            (x, y), seen = at(f(WORLD(p[TRIS[k]].mean(0)[None]))[0])
            if seen: dd.ellipse([x - 3, y - 3, x + 3, y + 3], fill=(220, 30, 30))
        r.paste(img, (ci * W, 24))
        d.text((ci * W + 6, 4), f"{h}  {lab}  ({len(b)} turned)" if cols[ci][1] else f"{h}  {lab}", fill="black", font=font)
    rows.append(r)
o = Image.new("RGB", (rows[0].width, sum(x.height for x in rows)), "white"); y = 0
for x in rows: o.paste(x, (0, y)); y += x.height
o.save(OUT, quality=88)
