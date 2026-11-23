"""Bend matcher on the root slices. Vertical cuts every 2 mm from -12 to 12 mm (zone_cutscore's), read from 10 mm below the eye line to
22 mm above it, and horizontal cuts every 2 mm from 4 mm below the eye line to 10 mm above it, read from -18 to 18 mm across.
A bend is a peak of the turn of the line's direction over 0.75 mm each side, at least TURN degrees. A bend is real on its own head when a
bend of the same sign stays within 1 mm of it after the line is smoothed again by COARSE mm, at at least half its turn.
KOTOR's real bends are matched to ours of the same sign within NEAR mm. Readings per part:
missing (KOTOR's real bend with no bend of ours), misplaced (matched, but more than 1 mm off or with under half or over twice the turn),
extra (our real bend with no KOTOR bend of the same sign within NEAR mm, at any turn). Each is also summed in degrees.
python -I bends.py <targets dir> <kotor folder> <out.json> name=dump.bin ..."""
import os, sys, json, numpy as np
sys.path.insert(0, os.path.expanduser("~/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_rebuild"))
from scipy.ndimage import gaussian_filter1d
from zonecommon import meta, kotor, skin_triangles, builds
import zone_cuts
from zone_cutscore import XS, bounds, read as vread, YS

STEP, WIN = 0.25, 0.75
TURN = float(os.environ.get("TURN", 8))
COARSE = float(os.environ.get("COARSE", 1.5))
NEAR = float(os.environ.get("NEAR", 2.0))
HYS = np.arange(-4, 10.01, 2.0)
HXS = np.arange(-18, 18.001, 0.25)


def hprofile(P, Y):
    """The front of the cut of P by the plane y = Y, as z(x) every 0.25 mm (nan where no skin)."""
    Q = P[:, :, [1, 0, 2]]  # swap x and y, so zone_cuts' x-plane cut becomes a y-plane cut read along x
    old = zone_cuts.YLO, zone_cuts.YHI
    zone_cuts.YLO, zone_cuts.YHI = -19, 19
    f = zone_cuts.front(zone_cuts.cut(Q, Y))
    zone_cuts.YLO, zone_cuts.YHI = old
    prof = np.full(len(HXS), np.nan)
    if len(f):
        b = np.round((f[:, 0] - HXS[0]) / 0.25).astype(int)
        ok = (b >= 0) & (b < len(HXS))
        for k in np.unique(b[ok]): prof[k] = f[ok][b[ok] == k, 1].max()
    return prof


def turns(prof, extra=0.0):
    """Turn of the line z(s) in degrees over WIN mm each side at each sample, after an extra smoothing of `extra` mm."""
    ok = np.isfinite(prof)
    if ok.sum() < 20: return None
    idx = np.arange(len(prof))
    z = np.interp(idx, idx[ok], prof[ok])
    if extra: z = gaussian_filter1d(z, extra / STEP)
    k = int(round(WIN / STEP))
    t = np.full(len(z), np.nan)
    for i in range(k, len(z) - k):
        a = np.array([k * STEP, z[i] - z[i - k]]); b = np.array([k * STEP, z[i + k] - z[i]])
        t[i] = np.degrees(np.arctan2(a[0] * b[1] - a[1] * b[0], a @ b))
    t[~ok] = np.nan
    return t


def peaks(t):
    out = []
    if t is None: return out
    k = int(round(WIN / STEP))
    a = np.abs(np.nan_to_num(t))
    for i in range(1, len(t) - 1):
        if a[i] >= TURN and a[i] == a[max(0, i - k):i + k + 1].max():
            out.append((i, float(t[i])))
    return out


def real_bends(prof):
    """Bends that survive the extra smoothing: (index, signed turn)."""
    fine, coarse = peaks(turns(prof)), turns(prof, COARSE)
    if coarse is None: return []
    r = int(round(1.0 / STEP))
    out = []
    for i, t in fine:
        w = coarse[max(0, i - r):i + r + 1]
        w = w[np.isfinite(w)]
        if len(w) and (np.sign(t) * w).max() >= 0.5 * abs(t): out.append((i, t))
    return out


def match(kb, ob, parts):
    """Readings per part, from KOTOR's real bends kb and ours ob (index, turn), parts a list of (lo, hi) index ranges."""
    n = int(round(NEAR / STEP)); one = int(round(1.0 / STEP))
    res = np.zeros((len(parts), 6))  # missing, misplaced, extra, and their degrees
    used = set()
    for i, t in kb:
        p = next((q for q, (lo, hi) in enumerate(parts) if lo <= i < hi), None)
        if p is None: continue
        c = [(abs(j - i), j, u) for j, u in ob if np.sign(u) == np.sign(t) and abs(j - i) <= n]
        if not c:
            res[p, 0] += 1; res[p, 3] += abs(t); continue
        _, j, u = min(c); used.add(j)
        if abs(j - i) > one or not (0.5 <= abs(u) / abs(t) <= 2):
            res[p, 1] += 1; res[p, 4] += abs(abs(u) - abs(t)) + 5 * abs(j - i) * STEP
    allk = peaks_all = kb
    for j, u in ob:
        p = next((q for q, (lo, hi) in enumerate(parts) if lo <= j < hi), None)
        if p is None or j in used: continue
        if not any(np.sign(t) == np.sign(u) and abs(i - j) <= n for i, t in kb):
            res[p, 2] += 1; res[p, 5] += abs(u)
    return res


if __name__ == "__main__":
    S, K, out = sys.argv[1], sys.argv[2], sys.argv[3]
    m, *_ = meta(S); heads = m["heads"]
    B = builds(S, sys.argv[4:])
    T, _, _ = skin_triangles(next(iter(B.values())).shape[1])
    res = {"heads": heads, "parts": ["nose", "root top", "brow"], "hparts": ["root"], "builds": {}}
    KP = {}
    for h in heads:
        P = kotor(K, h)
        kr = vread(P)
        b = bounds(kr)
        vparts = [(int(round((lo - YS[0]) / STEP)), int(round((hi - YS[0]) / STEP))) for lo, hi in zip(b[:-1], b[1:])]
        KP[h] = (P, kr, vparts)
    for name, D in list(B.items()) + [("kotor_mirror", None)]:
        R = {}
        for i, h in enumerate(heads):
            P, kr, vparts = KP[h]
            if D is None:
                Q = P.copy(); Q[:, :, 0] *= -1  # KOTOR against its own mirror: the wobble
            else:
                Q = D[i][T]
            orr = vread(Q)
            v = np.zeros((len(XS), 3, 6))
            for c in range(len(XS)):
                v[c] = match(real_bends(kr[c][1]), real_bends(orr[c][1]), vparts)
            hv = np.zeros((len(HYS), 1, 6))
            for c, Y in enumerate(HYS):
                hv[c] = match(real_bends(hprofile(P, Y)), real_bends(hprofile(Q, Y)), [(0, len(HXS))])
            R[h] = {"v": v.tolist(), "h": hv.tolist()}
        res["builds"][name] = R
        print("read", name)
    json.dump(res, open(out, "w"))
