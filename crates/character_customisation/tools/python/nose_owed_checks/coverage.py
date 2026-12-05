"""Check 6, the slider map and the coverage check (proposal v4, section 9.4, step 1), written after the fact.
Reads a set of descriptors of the nose on KOTOR's 57 raw noses and on our builds, from the depth of the front-most skin on a 0.5 mm grid
(x -30 to 30, y -62 to 8, head frame). For each slider, its low and high end are built on all 57 heads and each descriptor's mean change from
the head's preset is read. A descriptor is set by a slider when the slider's end moves it by at least half of KOTOR's standard deviation.
python coverage.py <out dir>   writes coverage.json"""
import sys, os, json, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib, pics
from concurrent.futures import ProcessPoolExecutor

GX, GY = np.meshgrid(np.arange(-30, 30.01, 0.5), np.arange(-62, 8.01, 0.5))
XS = GX[0]; YS = GY[:, 0]
T = lib.skin_triangles(4750)[0]
DESC = {
    "tip_y": "Height of the tip above the eye line, mm (nose length)",
    "tip_proj": "How far the tip stands out of the cheeks, mm",
    "nasion_y": "Height of the nasion (the deepest point at the root), mm",
    "root_depth": "How far the nasion sits behind the bridge below it, mm",
    "bridge_proj": "How far the middle of the bridge stands out of the cheeks, mm",
    "dorsum_bend": "How far the bridge's middle bulges from the straight line from nasion to tip, mm",
    "bridge_width": "Width of the bridge at its middle, 1.5 mm below the crest, mm",
    "tip_width": "Width of the tip, 3 mm behind its front, mm",
    "wing_width": "Width of the nose 8 mm above the tip's height, 3 mm above the cheeks, mm",
    "root_width": "Width of the root 2 mm above the nasion, 2 mm below its middle, mm",
    "base_drop": "How far the underside falls from the tip towards the lip, mm (height where the profile has dropped 8 mm)",
    "side_proj": "How far the nose's sides stand out of the cheeks, 5 to 9 mm from the middle and 8 to 14 mm below the nasion, mm",
    "wing_y": "Height of the widest row of the wings above the eye line, mm",
    "wing_proj": "How far the wings stand out of the cheeks, 10 to 14 mm from the middle at the tip's height, mm",
    "crease_depth": "How far the cheek beside the wings sits behind the cheeks further out, 16 to 20 mm from the middle at the tip's height, mm",
}


def grid(V, F):
    D = pics.sample(V, F, GX, GY, 0.5)[1]; D[np.isinf(D)] = np.nan; return D


def width(row, z0, mid=0.0):
    """Width of the run of grid points around the middle whose depth is above z0."""
    i0 = int(np.argmin(abs(XS - mid)))
    if not np.isfinite(row[i0]) or row[i0] < z0: return np.nan
    a = i0
    while a > 0 and np.isfinite(row[a - 1]) and row[a - 1] >= z0: a -= 1
    b = i0
    while b < len(row) - 1 and np.isfinite(row[b + 1]) and row[b + 1] >= z0: b += 1
    return (b - a) * 0.5 + 0.5


def describe(D):
    m = D[:, int(np.argmin(abs(XS)))]
    cheek = np.nanmean(np.where((abs(XS) >= 24)[None, :], D, np.nan), axis=1)
    sel = (YS >= -55) & (YS <= -20) & np.isfinite(m); jt = np.where(sel)[0][np.argmax(m[sel])]
    tip_y, tip_z = YS[jt], m[jt]
    sel = (YS >= -6) & (YS <= 12) & np.isfinite(m); jn = np.where(sel)[0][np.argmin(m[sel])]
    nas_y, nas_z = YS[jn], m[jn]
    jm = (jt + jn) // 2
    out = {"tip_y": tip_y, "tip_proj": tip_z - cheek[jt], "nasion_y": nas_y}
    out["bridge_proj"] = m[jm] - cheek[jm]
    out["root_depth"] = m[min(jn + 20, len(m) - 1)] - nas_z
    line = nas_z + (tip_z - nas_z) * (jm - jn) / (jt - jn) if jt != jn else np.nan
    out["dorsum_bend"] = m[jm] - line
    out["bridge_width"] = width(D[jm], m[jm] - 1.5)
    out["tip_width"] = width(D[jt], tip_z - 3)
    jw = int(np.argmin(abs(YS - (tip_y + 8)))); out["wing_width"] = width(D[jw], cheek[jw] + 3)
    jr = min(jn + 4, len(YS) - 1); out["root_width"] = width(D[jr], D[jr, int(np.argmin(abs(XS)))] - 2)
    below = np.where((YS < tip_y) & np.isfinite(m) & (m < tip_z - 8))[0]
    out["base_drop"] = tip_y - YS[below.max()] if len(below) else np.nan
    ys_ = (YS >= nas_y - 14) & (YS <= nas_y - 8); xs_ = (abs(XS) >= 5) & (abs(XS) <= 9)
    out["side_proj"] = np.nanmedian(D[np.ix_(ys_, xs_)]) - np.nanmedian(cheek[ys_])
    rows = np.where((YS >= tip_y - 14) & (YS <= tip_y + 14))[0]
    ww = np.array([width(D[j], cheek[j] + 3) for j in rows]); ww[~np.isfinite(ww)] = 0
    out["wing_y"] = YS[rows[int(np.argmax(ww))]]
    jt2 = np.where((YS >= tip_y - 2) & (YS <= tip_y + 2))[0]
    out["wing_proj"] = np.nanmedian(D[np.ix_(jt2, (abs(XS) >= 10) & (abs(XS) <= 14))]) - np.nanmedian(cheek[jt2])
    out["crease_depth"] = np.nanmedian(D[np.ix_(jt2, (abs(XS) >= 16) & (abs(XS) <= 20))]) - np.nanmedian(cheek[jt2])
    return out


def one(a):
    V, F = a
    return describe(grid(V, F))


def vec(r): return [r[k] for k in DESC]


def main():
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    S, P = lib.load(); names = lib.names_of(P)
    with ProcessPoolExecutor(8) as ex:
        K = np.array([vec(r) for r in ex.map(one, [(lib.kotor_obj(f"{lib.KOTOR_RAW}/{h}_kotor.obj")) for h in lib.HEADS])])
        pre = lib.dump(P, "preset", out)
        O = np.array([vec(r) for r in ex.map(one, [(pre[i], T) for i in range(57)])])
        eff = {}
        for n in names:
            for e in ("low", "high"):
                E = lib.dump(lib.make_page(P, {h: {n: S[n][e]} for h in lib.HEADS}), "cov", out)
                R = np.array([vec(r) for r in ex.map(one, [(E[i], T) for i in range(57)])])
                eff[f"{n}|{e}"] = np.nanmean(R - O, axis=0)
            print(n, flush=True)
    sd = np.nanstd(K, axis=0)
    res = {"descriptors": DESC, "kotor_mean": np.nanmean(K, 0).tolist(), "kotor_sd": sd.tolist(), "kotor_p10": np.nanpercentile(K, 10, 0).tolist(), "kotor_p90": np.nanpercentile(K, 90, 0).tolist(),
           "ours_sd": np.nanstd(O, 0).tolist(), "ours_mean": np.nanmean(O, 0).tolist(), "effect": {k: v.tolist() for k, v in eff.items()}, "names": names, "keys": list(DESC)}
    json.dump(res, open(out + "/coverage.json", "w"))


if __name__ == "__main__":
    main()
