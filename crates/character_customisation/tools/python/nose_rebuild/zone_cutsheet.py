"""Side views of the vertical cuts for chosen heads: one row per head, one panel per cut, KOTOR's cut in black and each build's in
colour. The face looks to the right. Each build's kinks (zone_cutscore.py) are drawn as red marks on its line, sized by how far its bend
exceeds KOTOR's, and the dashed lines are the nasion and the glabella that split the cuts into parts. python zone_cutsheet.py <targets dir> <kotor folder> <out.png> <heads> <xs> name=dump.bin ..."""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
from zonecommon import meta, kotor, skin_triangles, builds
from zone_cuts import cut, YLO, YHI
from zone_cutscore import profile, kinks, bounds, read, YS

S, K, out, heads, XS = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4].split(","), [float(x) for x in sys.argv[5].split(",")]
m, *_ = meta(S)
B = builds(S, sys.argv[6:])
T, _, _ = skin_triangles(next(iter(B.values())).shape[1])
COL = [(230, 120, 30), (220, 30, 60), (40, 140, 230), (40, 170, 70)]
PX = 9  # pixels per mm
ZSPAN = 26
W, H = int(ZSPAN * PX), int((YHI - YLO) * PX)
sheet = Image.new("RGB", ((W + 6) * len(XS), (H + 22) * len(heads) + 20), (250, 250, 248))
dr = ImageDraw.Draw(sheet)
dr.text((4, 4), "black KOTOR, " + ", ".join(f"{['orange', 'red', 'blue', 'green'][j]} {n}" for j, n in enumerate(B)) + "; face looks right; grid every 2 mm, thick line at the eye line", fill=(0, 0, 0))
for r, h in enumerate(heads):
    i = m["heads"].index(h)
    meshes = [kotor(K, h)] + [B[b][i][T] for b in B]
    zmax = max(cut(meshes[0], 0.0)[:, :, 1].max(), 0)
    b = bounds(read(meshes[0]))
    y0 = 20 + r * (H + 22)
    for c, X in enumerate(XS):
        x0 = c * (W + 6)
        dr.text((x0 + 4, y0 + 2), f"{h}  x = {X:g} mm", fill=(0, 0, 120))
        top = y0 + 18
        for g in np.arange(np.ceil(YLO / 2) * 2, YHI + 1e-9, 2):
            yy = top + int((YHI - g) * PX)
            dr.line([(x0, yy), (x0 + W, yy)], fill=(150, 150, 150) if g == 0 else (228, 228, 228), width=2 if g == 0 else 1)
        for g in range(0, ZSPAN + 1, 2):
            xx = x0 + W - int(g * PX) - 10
            dr.line([(xx, top), (xx, top + H)], fill=(235, 235, 235))
        to = lambda y, z: (x0 + W - 10 - (zmax - z) * PX, top + (YHI - y) * PX)
        for g in b[1:3]:
            yy = top + int((YHI - g) * PX)
            for xx in range(x0, x0 + W, 12): dr.line([(xx, yy), (xx + 6, yy)], fill=(90, 90, 200))
        pk = profile(meshes[0], X)[1]
        for j, P in enumerate(meshes):
            for p, q in cut(P, X):
                if min(p[0], q[0]) < YLO: continue
                dr.line([to(*p), to(*q)], fill=(0, 0, 0) if j == 0 else COL[j - 1], width=3 if j == 0 else 2)
            if j == 0: continue
            pa = profile(P, X)[1]
            e = kinks(pa, pk)
            if e is None: continue
            for y, z, v in zip(YS, pa, e):
                if v > 0 and np.isfinite(z) and YLO <= y <= YHI:
                    r = 2 + min(v / 0.1, 6)
                    cx, cy = to(y, z)
                    dr.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(200, 0, 0) if j == 1 else (150, 0, 150), width=2)
sheet.save(out)
