"""Local shading: each normal picture minus its own blur (SIG mm, masked so the background does not leak in), our local part against
KOTOR's, as an angle-like size |hp_ours - hp_kotor| in degrees. Read on the root and the other parts, against David's verdicts."""
import sys, os, json, numpy as np; sys.path.insert(0, ".")
import shade; shade.D = "shots"
from david import V, rho
from scipy.ndimage import gaussian_filter, label, binary_erosion
PX = None


def hp(n, ok, sig_px):
    w = gaussian_filter(ok.astype(float), sig_px)
    b = np.stack([gaussian_filter(n[..., i] * ok, sig_px) for i in range(3)], -1) / np.maximum(w, 1e-6)[..., None]
    return n - b


def read(tag, view, sig_mm):
    m = json.load(open(f"shots/{tag}.json"))["marks"]
    no, so = shade.normals(f"shots/{tag}_ours_{view}_normal.png")
    nk, sk = shade.normals(f"shots/{tag}_kotor_{view}_normal.png")
    x, y, sp = shade.positions(f"shots/{tag}_ours_{view}_pos.png", m)
    both = binary_erosion(so & sk & sp, iterations=3)
    # pixels per mm, from the position picture's gradient
    gx = np.abs(np.diff(x, axis=1))[both[:, 1:] & both[:, :-1]]
    ppm = 1 / np.median(gx[gx > 0])
    d = np.degrees(np.linalg.norm(hp(no, so, sig_mm * ppm) - hp(nk, sk, sig_mm * ppm), axis=-1))
    return d, both, x, y


if __name__ == "__main__":
    ver = sys.argv[1] if len(sys.argv) > 1 else "rebuilt"
    rated = [h for h in V if os.path.exists(f"shots/{h}_{ver}.json")]
    print(len(rated), "rated heads")
    res = {}
    for sig in (1.5, 3.0):
        for v in ("front", "three"):
            R = {h: read(f"{h}_{ver}", v, sig) for h in rated}
            for lo, hi, w in [(-4, 12, 9), (-2, 8, 7), (0, 10, 9)]:
                out = []
                for k in ("p90", "over10", "patch10"):
                    sc = {}
                    for h, (d, both, x, y) in R.items():
                        sel = both & (np.abs(x) < w) & (y >= lo) & (y < hi); a = d[sel]
                        if len(a) < 50: sc[h] = np.nan; print('empty', h, v); continue
                        if k == "p90": sc[h] = np.percentile(a, 90)
                        elif k == "over10": sc[h] = (a > 10).mean()
                        else:
                            lab, n = label(sel & (d > 10)); sc[h] = np.bincount(lab.ravel())[1:].max() if n else 0
                        res.setdefault(f"{sig}_{v}_{lo}_{hi}_{w}_{k}", {})[h] = float(sc[h])
                    r = rho(sc); out.append(f"{k} {r[0]:5.2f} [{r[1]:5.2f},{r[2]:5.2f}]")
                print(f"blur {sig} mm {v:5s} y {lo:3d}..{hi:3d} |x|<{w:2d}  " + "   ".join(out))
    json.dump(res, open(f"local_{ver}.json", "w"))
