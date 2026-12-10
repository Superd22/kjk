"""Link 2, the reference check of the top of the face. `refcheck.py <scratch>` reads `lm.json` and `paint.json`, and writes
`<scratch>/refcheck.json` with, for each KOTOR head:
- hair_brow and hair_forehead: the share of the front picture covered by hair or cloth (a textured surface more than 1 mm in front of the
  bare skin), over the brow band (from the rim's top to 30 mm above it, across both eyes) and over the forehead (30 to 55 mm above it);
- ball_kept: per eye, the share of the eyeball's triangles that lie on its sphere (below 0.75 the other eye is mirrored in its place);
- holes: the number of open edges of KOTOR's skin inside the region, which would be a hole or a loose flap;
- mask_gap: the largest gap between the rim's corners, top or bottom and the paint mask's, in mm, over both eyes;
- paint_read: how many of the 8 columns read a painted brow.
Pictures are drawn with `draw.py` and TOP_PLAIN=1."""
import sys, json, os
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *
from collections import Counter
from lm import KE
from brow_paint import picture, kotor_textured, skin_depth, WIN, MM

MASKS = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "eye_opening", "results", "o1.json")))


def mask_gap(j):
    worst = 0.0
    for side, sk, s in (("left", "pos", 1), ("right", "neg", -1)):
        o = MASKS.get(f"{j['name']}|k|{sk}|bare")
        if not o or f"rim_{side}" not in j: continue
        R = np.array(j[f"rim_{side}"]) - np.array(j[f"eye_centre_{side}"]); R[:, 0] *= s
        ours = [R[:, 0].min(), R[:, 0].max(), R[:, 1].max(), R[:, 1].min()]
        theirs = [float(o[k]) for k in ("xi", "xo", "top", "bot")]
        worst = max(worst, max(abs(a - b) for a, b in zip(ours, theirs)))
    return worst


def holes(name, S, j):
    v, t = obj(f"{S}/k0/{name}_kotor.obj")
    xm = j["mirror_x"]
    edges = Counter()
    for a, b, c in t:
        for e in ((a, b), (b, c), (c, a)): edges[(min(e), max(e))] += 1
    n = 0
    for (a, b), k in edges.items():
        if k != 1: continue
        m = (v[a] + v[b]) / 2
        if abs(m[0] - xm) < 55 and -12 < m[1] < 55 and m[2] > -15: n += 1
    return n


def hair(name, S, j):
    xm = j["mirror_x"]
    img, zb = picture(kotor_textured(name, f"{S}/k0"), xm)
    cover = zb > skin_depth(name, S, xm) + 1.0
    x0, x1, y0, y1 = WIN
    ry = max(j.get("upper_top_left", [0, 3, 0])[1], j.get("upper_top_right", [0, 3, 0])[1])
    xs = [j[k][0] - xm for k in ("outer_corner_left", "outer_corner_right") if k in j]
    half = max(abs(x) for x in xs) + 3 if xs else 50
    cols = slice(int((-half - x0) / MM), int((half - x0) / MM))
    def share(lo, hi):
        rows = slice(int((y1 - hi) / MM), int((y1 - lo) / MM))
        return float(cover[rows, cols].mean())
    return share(ry, ry + 30), share(ry + 30, min(ry + 55, y1 - 1))


if __name__ == "__main__":
    S = sys.argv[1]
    J = json.load(open(f"{S}/lm.json")); P = json.load(open(f"{S}/paint.json"))
    out = {}
    for h in sorted(J):
        j = dict(J[h], name=h)
        kept = []
        for e in KE[h]:
            raw = np.array(e["ball"]); rr = np.linalg.norm(raw - np.array(e["centre"]), axis=2) / e["radius"]
            kept.append(float(((rr > 0.8) & (rr < 1.2)).all(1).mean()))
        hb, hf = hair(h, S, j)
        out[h] = {"hair_brow": hb, "hair_forehead": hf, "ball_kept": kept, "holes": holes(h, S, j), "mask_gap": mask_gap(j),
                  "paint_read": len(P.get(h, {}))}
        o = out[h]
        print(f"{h:24s} hair brow {hb:.2f} forehead {hf:.2f}  balls {min(kept):.2f}  holes {o['holes']:3d}  mask {o['mask_gap']:.1f}  "
              f"paint {o['paint_read']}/8", flush=True)
    json.dump(out, open(f"{S}/refcheck.json", "w"))
