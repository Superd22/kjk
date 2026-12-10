"""The jaw edge's turn and the jaw line's place on each stage's own mesh, with the landmarks found on that mesh (`lm_some.py` with JAW_MESH, into
`<scratch>/lmS_<stage>/lm.json`), against KOTOR's flat-mesh reading and KOTOR's own jaw line. `edge_own.py <scratch> <out.json> <stage>=<path with {h}> ... -- <head> ...`
Per stage it prints the median turn and sharp turn, their gaps to KOTOR's, and the median chamfer distance (mm) between the stage's jaw line
and KOTOR's, per side."""
import sys, json, numpy as np
from scipy.spatial import cKDTree
from common import obj, frame
from edge import read
from lm import smooth_line

S, OUT = sys.argv[1:3]
cut = sys.argv.index("--"); stages = [a.split("=", 1) for a in sys.argv[3:cut]]; heads = sys.argv[cut + 1:]
K = json.load(open(f"{S}/flatread/edge_k.json")); JK = json.load(open(f"{S}/lm.json"))
out = {}
for tag, tpl in stages:
    J = json.load(open(f"{S}/lmS_{tag}/lm.json")); out[tag] = {}
    for h in heads:
        if h not in J or J[h].get("jaw_ridge_left") is None: continue
        v, t = obj(tpl.format(h=h)); v = frame(h, f"{S}/k0")(v)
        r = np.array([read(v, t, J[h], s) for s in ("left", "right")]).reshape(-1, 2)
        kt = np.array(K[h]["left"] + K[h]["right"])
        ch = []
        for s in ("left", "right"):
            a = smooth_line(np.array(J[h][f"jaw_ridge_{s}"])[:, :3]); b = smooth_line(np.array(JK[h][f"jaw_ridge_{s}"])[:, :3])
            d1 = cKDTree(b).query(a)[0]; d2 = cKDTree(a).query(b)[0]
            ch.append(0.5 * (np.mean(d1) + np.mean(d2)))
        out[tag][h] = {"turn": float(np.nanmedian(r[:, 0])), "sharp": float(np.nanmedian(r[:, 1])), "turn_gap": float(np.nanmedian(np.abs(r[:, 0] - kt[:, 0]))),
                       "sharp_gap": float(np.nanmedian(np.abs(r[:, 1] - kt[:, 1]))), "line_gap": float(np.mean(ch))}
json.dump(out, open(OUT, "w"))
kturn = np.nanmedian([np.nanmedian(np.array(K[h]["left"] + K[h]["right"])[:, 0]) for h in heads]); ksharp = np.nanmedian([np.nanmedian(np.array(K[h]["left"] + K[h]["right"])[:, 1]) for h in heads])
print(f"KOTOR: turn {kturn:.1f}, sharp {ksharp:.1f}")
print("stage      heads  turn  sharp  turn_gap sharp_gap  line_gap_mm")
for tag, _ in stages:
    m = lambda k: np.nanmedian([x[k] for x in out[tag].values()])
    print(f"{tag:10s} {len(out[tag]):4d} {m('turn'):6.1f} {m('sharp'):6.1f} {m('turn_gap'):8.1f} {m('sharp_gap'):9.1f} {m('line_gap'):9.2f}")
