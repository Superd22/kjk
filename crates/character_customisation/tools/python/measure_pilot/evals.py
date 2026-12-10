"""Shading reading against David's 2026-11-23 verdicts, its wobble (KOTOR's front picture against its own mirror) and its floor (the
free-fit root at the root). python -I evals.py <shade.json> <shots dir>"""
import sys, json, numpy as np
sys.path.insert(0, ".")
from david import V, rho, KINKS
import shade
from scipy.ndimage import binary_erosion

S = json.load(open(sys.argv[1])); D = sys.argv[2]; shade.D = D
heads = sorted({t.rsplit("_", 1)[0] for t in S})
get = lambda b, h, v, p, k: (S.get(f"{h}_{b}", {}).get(v, {}).get(p, {}) or {}).get(k)


def wobble(h):
    """KOTOR's front normals against their own mirror about the face's middle, per part: median angle."""
    tag = f"{h}_live"
    m = json.load(open(f"{D}/{tag}.json"))["marks"]
    nk, sk = shade.normals(f"{D}/{tag}_kotor_front_normal.png")
    x, y, sp = shade.positions(f"{D}/{tag}_kotor_front_pos.png", m)
    ok = binary_erosion(sk & sp, iterations=3)
    H, W = ok.shape
    out = {}
    # mirror by head-frame x: for each pixel, find the pixel in the same row whose x is the opposite
    ang = np.full((H, W), np.nan)
    for r in range(H):
        xs = np.where(ok[r])[0]
        if len(xs) < 10: continue
        xr = x[r, xs]; order = np.argsort(xr)
        j = np.interp(-xr, xr[order], xs[order].astype(float)).round().astype(int)
        good = (-xr >= xr.min()) & (-xr <= xr.max())
        a, b = nk[r, xs[good]], nk[r, j[good]] * np.array([-1, 1, 1])
        ang[r, xs[good]] = np.degrees(np.arccos(np.clip((a * b).sum(-1), -1, 1)))
    for p, f in shade.PARTS.items():
        sel = ok & f(x, y) & np.isfinite(ang)
        out[p] = float(np.median(ang[sel])) if sel.sum() > 50 else np.nan
    return out


rated = [h for h in V if f"{h}_rebuilt" in S]
print(f"{len(heads)} heads read, {len(rated)} of David's 25 rated heads")
print("old reading, root-top plus nose kinks: rho %.2f [%.2f, %.2f]" % rho(KINKS))
for v in ("front", "three"):
    for p in shade.PARTS:
        for k in ("median", "over10", "patch15"):
            sc = {h: get("rebuilt", h, v, p, k) for h in rated}
            r = rho(sc)
            print(f"{v:5s} {p:6s} {k:7s} rho {r[0]:5.2f} [{r[1]:5.2f}, {r[2]:5.2f}]   medians: live {np.nanmedian([get('live', h, v, p, k) or np.nan for h in heads]):.2f} rebuilt {np.nanmedian([get('rebuilt', h, v, p, k) or np.nan for h in heads]):.2f}")
# both views together, root
for k in ("median", "over10", "patch15"):
    sc = {h: (get("rebuilt", h, "front", "root", k) or 0) + (get("rebuilt", h, "three", "root", k) or 0) for h in rated}
    r = rho(sc); print(f"both views root {k:7s} rho {r[0]:5.2f} [{r[1]:5.2f}, {r[2]:5.2f}]")
W = {h: wobble(h) for h in heads}
print("wobble (KOTOR front against its own mirror), median over heads:", {p: round(float(np.nanmedian([W[h][p] for h in heads])), 2) for p in shade.PARTS})
print("ours against KOTOR, front, median over heads, live / rebuilt:", {p: (round(float(np.nanmedian([get('live', h, 'front', p, 'median') or np.nan for h in heads])), 2), round(float(np.nanmedian([get('rebuilt', h, 'front', p, 'median') or np.nan for h in heads])), 2)) for p in shade.PARTS})
fr = [h for h in V if f"{h}_fitroot" in S]
if fr:
    print("free-fit root, root part, median over", len(fr), "heads: front", round(float(np.nanmedian([get("fitroot", h, "front", "root", "median") for h in fr])), 2),
          "three", round(float(np.nanmedian([get("fitroot", h, "three", "root", "median") for h in fr])), 2))
print("\nper head, root part, front median / three median / three patch15, rebuilt, with David's verdict and the kinks:")
for h in sorted(rated, key=lambda h: -(get("rebuilt", h, "front", "root", "median") or 0)):
    print(f"  {h:22s} {['fine', 'a bit off', 'broken'][V[h]]:9s} kinks {KINKS[h]:4.2f}  front {get('rebuilt', h, 'front', 'root', 'median'):5.2f}  three {get('rebuilt', h, 'three', 'root', 'median'):5.2f}  patch {get('rebuilt', h, 'three', 'root', 'patch15'):6d}  live front {get('live', h, 'front', 'root', 'median'):5.2f}")
