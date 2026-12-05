import sys, json, numpy as np
sys.path.insert(0, sys.argv[1])
from common import STUBS
K, O, W = (json.load(open(f)) for f in ("seam_k.json", "seam_o.json", "seam_w.json"))
H = sorted(K)
def vals(D, h, name):
    L, R = D[h]["left"], D[h]["right"]
    if name in ("turn", "sharp"):
        k = ("turn", "sharp").index(name); a, b = np.array(L["edge"])[:, k], np.array(R["edge"])[:, k]
        return (a + b) / 2, np.nanmean(np.abs(a - b)), a, b
    k = ("height", "depth").index(name); a, b = np.array(L["path"])[:, k], np.array(R["path"])[:, k]
    return (a + b) / 2, np.nanmean(np.abs(a - b)), a, b
gap = lambda x, y: np.nanmean(np.abs(np.asarray(x) - np.asarray(y)))
for skip in ([], STUBS):
    hs = [h for h in H if h not in skip]
    print("without stubs" if skip else "all 57")
    for n in ("turn", "sharp", "height", "depth"):
        kv = [vals(K, h, n) for h in hs]
        noise = np.nanmedian([x[1] for x in kv])
        D = np.array([[gap(a[0], b[0]) for b in kv] for a in kv]); spread = np.nanmedian(D[~np.eye(len(hs), dtype=bool)])
        # identity: is a head's own other side its nearest match among all heads' sides?
        own = 0
        for i, (m, _, a, b) in enumerate(kv):
            others = [gap(a, kv[j][2]) for j in range(len(hs)) if j != i] + [gap(a, kv[j][3]) for j in range(len(hs)) if j != i]
            own += gap(a, b) < np.nanmin(others)
        go = [gap(vals(O, h, n)[0], x[0]) for h, x in zip(hs, kv)]; gw = [gap(vals(W, h, n)[0], x[0]) for h, x in zip(hs, kv)]
        lower = np.mean([np.nanmean(vals(O, h, n)[0]) < np.nanmean(x[0]) for h, x in zip(hs, kv)])
        km = np.nanmedian([np.nanmean(x[0]) for x in kv]); om = np.nanmedian([np.nanmean(vals(O, h, n)[0]) for h in hs])
        print(f"  {n:7s} noise {noise:6.2f} spread {spread:6.2f} ratio {spread/noise:4.1f} own nearest {own}/{len(hs)} gap ours {np.nanmedian(go):6.2f} wrap {np.nanmedian(gw):6.2f} ours lower {lower:4.0%} kotor {km:7.1f} ours {om:7.1f}")
