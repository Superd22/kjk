"""Step 9 for the nose: KOTOR's nose next to the three solved sets on all 57 heads, front at three quarters and in profile, in pages of 10
heads. The order: heads with a fault in any set first (turned triangles in the nose against the shared base at rest, a trough over 0.15
or root kinks over 0.38), then the ten worst by the identity rank (the highest rank of the three sets), then pmha02, pmha04, pmhc04 and
Bastila, then the rest. Each set's head is lined up on its preset by the face skin, so the nose shows where the face puts it.

Usage: python -I nose_sheet.py <scratch dir> <out prefix>   (writes <out prefix>_1.png and so on, and <out prefix>.json with the order)"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

S, outp = sys.argv[1:3]
R3 = os.path.join(DATA, "makehuman_test/inputs/rebuild3")
KR = os.path.join(DATA, "makehuman_test/inputs/kotor_raw")
M = json.load(open(need(f"{R3}/targets/meta.json")))
AX, O, SC = np.array(M["frame"]["axes"]), np.array(M["frame"]["origin"]), M["frame"]["scale"]
# SETS="Label=tag,..." picks the solved sets to draw (b_sn_<tag> and r_sn_<tag>_face.npz); ONLY="head,..." draws only those heads
SETS = [tuple(x.split("=")) for x in os.environ.get("SETS", "Ours=nose,MakeHuman=mh_nose,Both=nose+mh_nose").split(",")]
order_r = M["heads"]
Z, T = zones(), tris()
skin = u8("skin").astype(bool)
TV = T[skin[T].all(1)]
NT = T[skin[T].all(1) & (Z[T] == "nose").any(1)]
pose = np.isin(Z, ["forehead", "brows", "around the eyes", "cheeks", "jaw"])
z0 = f32(f"{S}/resp/j0000.bin")


def normals(V, F):
    n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


n0 = normals(z0, NT)
reads = {k: np.load(need(f"{S}/r_sn_{k}_face.npz")) for _, k in SETS}
info = {}
for h in heads():
    i = order_r.index(h)
    row = {}
    for lab, k in SETS:
        r = reads[k]
        b = f32(f"{S}/b_sn_{k}/{h}.bin")
        row[lab] = {"rank": int(r["rank"][i]), "place": float(r["place"][i]), "trough": float(r["trough"][i]), "kinks": float(r["kinks"][i]),
                    "turned": int(((normals(b, NT) * n0).sum(1) < 0).sum())}
    info[h] = row
fault = [h for h in heads() if any(v["turned"] > 0 or v["trough"] > 0.15 or v["kinks"] > 0.38 for v in info[h].values())]
rest = [h for h in heads() if h not in fault]
worst = sorted(rest, key=lambda h: -max(v["rank"] for v in info[h].values()))[:10]
named = [h for h in ["pmha02", "pmha04", "pmhc04", "p_bastilah"] if h not in fault + worst]
order = fault + worst + named + [h for h in rest if h not in worst + named]
if os.environ.get("ONLY"):
    order = [h for h in order if h in os.environ["ONLY"].split(",") or h in fault]
json.dump({"order": order, "fault": fault, "worst": worst, "info": info}, open(outp + ".json", "w"), indent=0)


def kotor(h):
    v, f = [], []
    for l in open(need(f"{KR}/{h}_kotor.obj")):
        if l.startswith("v "): v.append([float(a) for a in l.split()[1:4]])
        elif l.startswith("f "): f.append([int(a.split("/")[0]) - 1 for a in l.split()[1:4]])
    return np.array(v), np.array(f)


def ours(k, h):
    p, q = f32(f"{S}/b_sn_{k}/{h}.bin"), f32(f"{S}/b_starts/{h}.bin")
    R, t = rigid(p[pose], q[pose])
    return ((p @ R.T + t - O) @ AX.T) * SC


SIZE, SCALE = 230, 4.2
VIEWS = [rot(30, 0), rot(90, 0)]
centre = np.array([0.0, -30.0, 20.0])
rows = []
for h in order:
    tiles = []
    kv, kf = kotor(h)
    for k, R in enumerate(VIEWS):
        im = Image.fromarray(render(kv, kf, R, centre, size=SIZE, scale=SCALE, two_sided=True))
        ImageDraw.Draw(im).text((4, 4), f"{h} KOTOR" if k == 0 else "KOTOR", fill=(0, 0, 0))
        tiles.append(np.asarray(im))
    for lab, key in SETS:
        v = ours(key, h)
        x = info[h][lab]
        for k, R in enumerate(VIEWS):
            im = Image.fromarray(render(v, TV, R, centre, size=SIZE, scale=SCALE))
            d = ImageDraw.Draw(im)
            d.text((4, 4), lab, fill=(0, 0, 0))
            if k == 0:
                d.text((4, SIZE - 30), f"rank {x['rank']}  place {x['place']:.1f} mm", fill=(0, 0, 0))
                flags = [f"turned {x['turned']}"] * (x["turned"] > 0) + [f"trough {x['trough']:.2f}"] * (x["trough"] > 0.15) + [f"kinks {x['kinks']:.2f}"] * (x["kinks"] > 0.38)
                if flags: d.text((4, SIZE - 16), " ".join(flags), fill=(200, 0, 0))
            tiles.append(np.asarray(im))
    rows.append(np.concatenate(tiles, 1))
for p in range(0, len(rows), 10):
    Image.fromarray(np.concatenate(rows[p:p + 10], 0)).save(f"{outp}_{p // 10 + 1}.png")
print(f"{len(fault)} heads with a fault: {fault}")
print(f"ten worst by rank: {worst}")
print(f"pages: {(len(rows) + 9) // 10}")
