"""The readings of the guard (proposal v4, section 11.2) on all 57 builds of one version, per head:
kinks     the root-top kinks on KOTOR's own triangles (lib.root_kinks)
trough    the mesh trough of the root in viewer 2's light, ours minus KOTOR's (trough2.py's reading, on the mesh normals)
turned    triangles of the nose turned inside out against the base head, with z > 0 in the head frame
brow      the largest distance the brow's vertices (|x| < 40, y 12 to 35) moved from the base head (mm)
shade     the median angle between our nose's normals and the head's own KOTOR nose's, on a 0.5 mm grid (degrees)
rank      how many KOTOR noses are nearer in that angle than the head's own, plus one (identity test)
asym      the tip's left-to-right difference: 95th percentile over the tip of the depth against its mirror image (mm), asym2.py's reading
place     the nose part's median place gap to KOTOR's cuts (mm), zone_cutscore.py
gap       the nose part's median shape-only gap to KOTOR's cuts (mm), zone_cutscore.py
python readings.py <dump.bin> <out.npz> [cache dir]
"""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib, pics
from scipy.ndimage import gaussian_filter1d
from concurrent.futures import ProcessPoolExecutor
import zone_cutscore as ZC
from zonecommon import kotor as zc_kotor

RX, RY = np.meshgrid(np.arange(-14, 14.01, 0.25), np.arange(-10, 22.01, 0.25))  # the root's grid
NX, NY = np.meshgrid(np.arange(-22, 22.01, 0.5), np.arange(-50, -6.01, 0.5))  # the nose's grid
AX, AY = np.meshgrid(np.arange(-16, 16.01, 0.5), np.arange(-50, -10.01, 0.5))  # the tip's depth grid
LO, HI, REACH = -2, 14, 8


def trough(s, xl, xh):
    """The deepest trough of the shading's row means, as trough2.py reads it."""
    r = np.nanmean(s[:, (RX[0] >= xl) & (RX[0] <= xh)], 1); ok = np.isfinite(r); y = RY[:, 0]
    r = gaussian_filter1d(np.interp(y, y[ok], r[ok]), 4); n = int(REACH / 0.25); best = 0.0; top = y[ok].max()
    for i in np.where((y >= LO) & (y <= min(HI, top - 1)))[0]:
        up = r[i:i + n][ok[i:i + n]].max(); dn = r[max(i - n, 0):i + 1].max()
        best = max(best, min(up, dn) - r[i])
    return best


def mirrored(D, xs, m):
    out = np.full(D.shape, np.nan)
    for j in range(D.shape[0]):
        r = D[j]; ok = ~np.isnan(r)
        if ok.sum() < 4: continue
        out[j] = np.interp(2 * m - xs, xs[ok], r[ok], left=np.nan, right=np.nan)
    return out


def asym(D, s=0.5, x0=-16.0, wide=False):
    """asym2.py's reading: mirror the tip's depth about its best vertical line (within 3 mm, in 0.1 mm steps) and read the difference
    over the tip: 11 mm to each side, 5 mm above and below its front point, down to 6 mm behind the front."""
    ny, nx = D.shape; xs = x0 + np.arange(nx) * s
    j0, i0 = np.unravel_index(np.nanargmax(np.where(np.isnan(D), -1e9, D)), D.shape); tipz = D[j0, i0]
    ys = (np.arange(ny) - j0) * s
    if wide:  # the whole nose: 15 mm to each side, 15 mm above and below the tip, down to 15 mm behind the front
        sel = (np.abs(ys) <= 15)[:, None] & (np.abs(xs) <= 15)[None, :] & (D > tipz - 15)
    else:
        sel = (np.abs(ys) <= 5)[:, None] & (np.abs(xs) <= 11)[None, :] & (D > tipz - 6)
    best = None
    for m in np.arange(-3, 3.01, 0.1):
        M = mirrored(D, xs, m); d = np.abs(D - M)[sel & ~np.isnan(M)]
        if len(d) < 50: continue
        sc = np.median(d)
        if best is None or sc < best[0]: best = (sc, d)
    return float(np.percentile(best[1], 95)), float(np.median(best[1]))


def nose_normals(V, F):
    return pics.oriented(pics.sample(V, F, NX, NY, 0.5)[0])


def tip_depth(V, F):
    d = pics.sample(V, F, AX, AY, 0.5)[1]; d[np.isinf(d)] = np.nan; return d


def kotor_side(i):
    h = lib.HEADS[i]; v, f = lib.kotor_obj(f"{lib.KOTOR_RAW}/{h}_kotor.obj")
    return {"root": pics.oriented(pics.sample(v, f, RX, RY, 0.25)[0]), "nose": nose_normals(v, f), "tip": tip_depth(v, f)}


def ours_side(args):
    V, i, T = args
    return {"root": pics.oriented(pics.sample(V, T, RX, RY, 0.25)[0]), "nose": nose_normals(V, T), "tip": tip_depth(V, T)}


def gap_one(args):
    """The nose part's place and shape gaps to KOTOR's cuts, median over the cuts (zone_cutscore.py)."""
    V, i, T = args
    kr = ZC.read(zc_kotor(lib.R + "/obj", lib.HEADS[i])); b = ZC.bounds(kr)
    o = ZC.read(V[T])
    s = np.array([ZC.score(o[c], kr[c], b)[0] for c in range(len(lib.XS))])
    return np.nanmedian(s[:, 0]), np.nanmedian(s[:, 1])


def read_all(D, cache):
    """D: (57, 4750, 3). Returns a dict of arrays, one value per head, and the matrix of nose shading angles."""
    base = lib.builds(lib.R, [f"b={lib.R}/root.bin"])["b"]; T, _, _ = lib.skin_triangles(base.shape[1])
    kc = cache + "/kotor_grids.npz"
    with ProcessPoolExecutor(8) as ex:
        if os.path.exists(kc):
            Z = np.load(kc, allow_pickle=True)["k"]; K = list(Z)
        else:
            K = list(ex.map(kotor_side, range(len(lib.HEADS)))); np.savez(kc, k=np.array(K, dtype=object))
        O = list(ex.map(ours_side, [(D[i], i, T) for i in range(len(lib.HEADS))]))
    Kn = np.array([k["nose"] for k in K]); On = np.array([o["nose"] for o in O])
    ang = np.degrees(np.arccos(np.clip(np.einsum("hijc,kijc->hkij", On, Kn), -1, 1)))
    med = np.nanmedian(ang.reshape(57, 57, -1), axis=2); own = np.diag(med); rank = (med < own[:, None]).sum(1) + 1
    trk = np.array([trough(pics.game(o["root"]), -2, 2) - trough(pics.game(k["root"]), -2, 2) for o, k in zip(O, K)])
    asy = np.array([asym(o["tip"]) for o in O]); asyk = np.array([asym(k["tip"]) for k in K])
    nb = [np.cross(base[i][T[:, 1]] - base[i][T[:, 0]], base[i][T[:, 2]] - base[i][T[:, 0]]) for i in range(57)]
    turned, brow = [], []
    for i in range(57):
        c = base[i][T].mean(1); zone = (np.abs(c[:, 0]) < 25) & (c[:, 1] > -52) & (c[:, 1] < 12) & (c[:, 2] > 0)
        nv = np.cross(D[i][T[:, 1]] - D[i][T[:, 0]], D[i][T[:, 2]] - D[i][T[:, 0]])
        turned.append(int(((nv * nb[i]).sum(1) < 0)[zone].sum()))
        bm = (np.abs(base[i][:, 0]) < 40) & (base[i][:, 1] > 12) & (base[i][:, 1] < 35)
        brow.append(float(np.linalg.norm(D[i][bm] - base[i][bm], axis=1).max()))
    kinks = np.array([lib.root_kinks(np.array([lib.profile(D[i][T], x)[1] for x in lib.XS]), lib.kotor_profiles(cache + "/kotor_prof.npz")[i]) for i in range(57)])
    with ProcessPoolExecutor(8) as ex: gp = np.array(list(ex.map(gap_one, [(D[i], i, T) for i in range(57)])))
    return dict(place=gp[:, 0], gap=gp[:, 1], kinks=kinks, trough=trk, turned=np.array(turned), brow=np.array(brow), shade=own, rank=rank, asym=asy[:, 0], asym_med=asy[:, 1],
                kotor_asym=asyk[:, 0], kotor_asym_med=asyk[:, 1], shade_matrix=med)


if __name__ == "__main__":
    D = lib.builds(lib.R, [f"x={sys.argv[1]}"])["x"]
    r = read_all(D, sys.argv[3] if len(sys.argv) > 3 else os.path.dirname(sys.argv[1]))
    np.savez(sys.argv[2], **r)
    for k, v in r.items():
        if k != "shade_matrix": print(f"{k:16s} median {np.median(v):.3f} max {np.max(v):.3f}")
