"""Link 3, local shading over the top of the face. For each head and view, each normal picture minus its own blur (SIG mm, masked so the
background does not leak in), ours against KOTOR's, in degrees: the fault reading that found the craters at the nose's root
(`measure_pilot/local.py`). It is read per part and per side of the picture, because David names the side he sees.
Usage: `local.py <shots dir> <out.json> [sig mm]`. The shots are viewer 2's, from `top_v4/mkjobs.py` and `jaw_v4/shootn.mjs`.

Parts, in the head frame (mm, eye line y = 0, x from the head's middle):
- brow: 8 to 55 mm out, 4 to 30 mm up, over each eye;
- between: within 10 mm of the middle, 0 to 30 mm up;
- forehead: within 55 mm of the middle, 30 to 60 mm up;
- eye: 12 to 50 mm out, 12 mm down to 4 mm up, around each opening."""
import sys, os, json, numpy as np
sys.path[:0] = [os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "measure_pilot")]
import shade
from scipy.ndimage import gaussian_filter, label, binary_erosion

PARTS = {"brow": (8, 55, 4, 30), "between": (0, 10, 0, 30), "forehead": (0, 55, 30, 60), "eye": (12, 50, -12, 4)}
VIEWS = ("front", "three", "above")


def hp(n, ok, sig_px):
    w = gaussian_filter(ok.astype(float), sig_px)
    b = np.stack([gaussian_filter(n[..., i] * ok, sig_px) for i in range(3)], -1) / np.maximum(w, 1e-6)[..., None]
    return n - b


def read(shots, h, view, sig):
    m = json.load(open(f"{shots}/{h}.json"))["marks"]
    no, so = shade.normals(f"{shots}/{h}_ours_{view}_normal.png")
    nk, sk = shade.normals(f"{shots}/{h}_kotor_{view}_normal.png")
    x, y, sp = shade.positions(f"{shots}/{h}_ours_{view}_pos.png", m)
    both = binary_erosion(so & sk & sp, iterations=3)
    gx = np.abs(np.diff(x, axis=1))[both[:, 1:] & both[:, :-1]]
    ppm = 1 / np.median(gx[gx > 0])
    ho, hk = hp(no, so, sig * ppm), hp(nk, sk, sig * ppm)
    if os.environ.get("LOCAL_ONE_SIDED"):
        # only the relief that ours has more of than KOTOR at the same place: a bump of ours, not a hair card or a facet of KOTOR's
        d = np.degrees(np.maximum(np.linalg.norm(ho, axis=-1) - np.linalg.norm(hk, axis=-1), 0))
    else:
        d = np.degrees(np.linalg.norm(ho - hk, axis=-1))
    return d, both, x, y, ppm


def scores(d, both, x, y, ppm):
    out = {}
    for part, (x0, x1, y0, y1) in PARTS.items():
        for side, sel_x in (("pic_left", x < 0), ("pic_right", x >= 0)) if part != "between" and part != "forehead" else (("all", np.ones_like(x, bool)),):
            sel = both & sel_x & (np.abs(x) >= x0) & (np.abs(x) < x1) & (y >= y0) & (y < y1)
            a = d[sel]
            if len(a) < 50: continue
            lab, n = label(sel & (d > 10))
            patch = (np.bincount(lab.ravel())[1:].max() if n else 0) / ppm ** 2
            out[f"{part}_{side}"] = {"p90": float(np.percentile(a, 90)), "over10": float((a > 10).mean()), "patch_mm2": float(patch)}
    return out


if __name__ == "__main__":
    shots, out = sys.argv[1], sys.argv[2]
    sig = float(sys.argv[3]) if len(sys.argv) > 3 else 3.0
    heads = sorted(f[:-5] for f in os.listdir(shots) if f.endswith(".json"))
    R = {}
    for h in heads:
        R[h] = {}
        for v in VIEWS:
            try: R[h][v] = scores(*read(shots, h, v, sig))
            except Exception as e: print(h, v, "unread:", e)
    json.dump(R, open(out, "w"))
    print(len(R), "heads")
