"""How far each zone of our head lies from the KOTOR head, for several shapes, over the 57 heads (mm).
The free fit's measure (freefit/zone_dist.py) for the MakeHuman-sliders-alone test: a shape is a set of the test's sets folder (MHONLY_SETS),
or today's slider heads, and the means are also given for the male and the female heads apart. A vertex is read against KOTOR's own
surface, or, on the skull of a head with a bald reference, against that reference where it is filled. The ears, the hidden insides and the
neck below KOTOR's mesh are left out, and so is the skin within 20 mm of the eyeballs' centres on the base (our lids, where KOTOR has only a slit), and the inside of the eye socket behind the eyeball's centre. The mouth's bag (extra/mouth_bag, the inside of the mouth and throat) is left out too. The neck is not read. Usage: zone_dist.py <out.json> label=<set> ...  (set: today, old, or a free fit set)"""
import sys, os, json
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from sexbase_prep import sexes
from lib import *
from skull_lib import sample, HAIRED, FR, FSC
from scipy.spatial import cKDTree
first = np.fromfile(os.path.join(INPUT, "first.bin"), np.uint32).astype(int)
ears = np.fromfile(os.path.join(INPUT, "extra/ears.bin"), np.uint8).astype(bool)
bag = np.fromfile(os.path.join(INPUT, "extra/mouth_bag.bin"), np.uint8).astype(bool)
z = zones()
e = base_eyes(); o = e.mean(0)
CAPS = os.path.join(DATA, "makehuman_test/skull2/bald_caps"); REF = os.path.join(DATA, "top_face_v4_inputs/bald/ref")
def bald(h):
    for d in (CAPS, REF):
        f = os.path.join(d, f"{h}_ref.bin")
        if os.path.exists(f):
            r = np.fromfile(f).reshape(-1, 3); real = np.fromfile(os.path.join(d, f"{h}_real.bin"), np.uint8).astype(bool)
            return (r / FSC) @ FR + o, real   # head frame mm -> fit frame metres
    return None
def shape(lbl, h):
    if lbl == "today": return f32(os.path.join(DATA, "freefit2/today/builds", h + ".bin"))
    if lbl == "old": return head_array(h, "fit_smooth").astype(np.float64)
    return f32(os.path.join(os.environ.get("MHONLY_SETS") or os.path.join(DATA, "mhonly/sets"), lbl, h + ".bin"))
bb = base() * 1000; eye_band = np.min([np.linalg.norm(bb - x, axis=1) for x in base_eyes() * 1000], 0)
# the inside of the eye socket: within 26 mm of an eyeball's centre and behind it, where KOTOR has no surface
socket = (eye_band < 26) & (bb[:, 2] < base_eyes()[:, 2].mean() * 1000)
out = sys.argv[1]; sets = [a.split("=") for a in sys.argv[2:]]
mtris = None
res = {}
ZS = [k for k in ZONE_ORDER if k not in ("ears and sides", "eye area", "neck")]
for h in heads():
    kv = head_array(h, "kotor_v") * 1000; kf = head_array(h, "kotor_f").astype(int)
    kp, _ = sample(kv, kf, 0.7); kt = cKDTree(kp)
    b = bald(h)
    if b is not None:
        group = np.fromfile(os.path.join(INPUT, "group.bin"), np.uint32).astype(int)
        T = group[tris()]; T = T[(T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2])]
        ff = ~b[1][T].all(1)
        bp, _ = sample(b[0] * 1000, T[ff], 0.7); bt = cKDTree(bp)
        filled = ~b[1][np.fromfile(os.path.join(INPUT, "group.bin"), np.uint32).astype(int)]
    ymin = kv[:, 1].min() + 5
    row = {}
    for lbl, s in sets:
        p = shape(s, h) * 1000
        d = kt.query(p)[0]
        if b is not None:
            d = np.where(filled, bt.query(p)[0], d)
        keep = (~ears) & (z != "hidden") & (p[:, 1] > ymin) & (eye_band > 20.0) & ~socket & ~bag
        row[lbl] = {k: float(np.mean(d[keep & (z == k)])) if (keep & (z == k)).any() else None for k in ZS}
    res[h] = row
    print(h, " ".join(f"{k[:5]}:" + "/".join(f"{row[l][k]:.2f}" if row[l][k] is not None else "-" for l, _ in sets) for k in ZS), flush=True)
json.dump(res, open(out, "w"), indent=0)
sx = sexes()
for title, grp in (("all 57 heads", "mf"), ("the 32 male heads", "m"), ("the 25 female heads", "f")):
    print(f"mean over {title}, " + " / ".join(l for l, _ in sets))
    hs = [h for h in res if sx[h] in grp]
    for k in ZS + ["all zones"]:
        val = lambda h, l: np.mean([v for v in res[h][l].values() if v is not None]) if k == "all zones" else res[h][l][k]
        print(f"{k:16s} " + "  ".join(f"{np.mean([val(h, l) for h in hs if val(h, l) is not None]):.2f}" for l, _ in sets))
