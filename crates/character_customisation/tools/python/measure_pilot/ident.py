"""Identity test by shading. Each front normal picture is resampled onto a grid in millimetres from the eye line and the middle of the face
(no scaling), so any of our noses can be compared with any KOTOR nose. For our head h, the reading is the median angle per part between our
normals and KOTOR head k's, for every k. The identity holds when KOTOR's own h is the nearest.
python -I ident.py <shots dir> <out.npz>"""
import sys, glob, os, json, numpy as np
sys.path.insert(0, ".")
import shade

D, OUT = sys.argv[1], sys.argv[2]
shade.D = D
GX = np.arange(-20, 20.01, 0.5); GY = np.arange(-42, 14.01, 0.5)


def grid(tag, who, view="front"):
    m = json.load(open(f"{D}/{tag}.json"))["marks"]
    n, s = shade.normals(f"{D}/{tag}_{who}_{view}_normal.png")
    x, y, sp = shade.positions(f"{D}/{tag}_{who}_{view}_pos.png", m)
    from scipy.ndimage import binary_erosion
    ok = binary_erosion(s & sp, iterations=3)
    ix = np.round((x[ok] - GX[0]) / 0.5).astype(int); iy = np.round((y[ok] - GY[0]) / 0.5).astype(int)
    inb = (ix >= 0) & (ix < len(GX)) & (iy >= 0) & (iy < len(GY))
    acc = np.zeros((len(GY), len(GX), 3)); cnt = np.zeros((len(GY), len(GX)))
    np.add.at(acc, (iy[inb], ix[inb]), n[ok][inb]); np.add.at(cnt, (iy[inb], ix[inb]), 1)
    g = acc / np.maximum(cnt, 1)[..., None]
    g /= np.linalg.norm(g, axis=2, keepdims=True) + 1e-9
    g[cnt == 0] = np.nan
    return g


heads = sorted({os.path.basename(f)[:-5].rsplit("_", 1)[0] for f in glob.glob(f"{D}/*_live.json")} &
               {os.path.basename(f)[:-5].rsplit("_", 1)[0] for f in glob.glob(f"{D}/*_rebuilt.json")})
K = np.array([grid(f"{h}_live", "kotor") for h in heads])
O = {b: np.array([grid(f"{h}_{b}", "ours") for h in heads]) for b in ("live", "rebuilt")}
XX, YY = np.meshgrid(GX, GY)
masks = {name: f(XX, YY) for name, f in shade.PARTS.items()}


def med_angle(a, b, m):
    d = np.degrees(np.arccos(np.clip((a * b).sum(-1), -1, 1)))[m]
    d = d[np.isfinite(d)]
    return np.median(d) if len(d) > 50 else np.nan


res = {"heads": np.array(heads), "parts": np.array(list(masks))}
for b, Ob in list(O.items()) + [("kotor", K)]:
    M = np.full((len(heads), len(heads), len(masks)), np.nan)
    for i in range(len(heads)):
        for k in range(len(heads)):
            for p, m in enumerate(masks.values()):
                M[i, k, p] = med_angle(Ob[i], K[k], m)
    res[b] = M
    print("done", b)
np.savez(OUT, **res)
