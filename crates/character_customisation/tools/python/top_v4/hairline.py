"""Each KOTOR head's hairline in the head frame, for the forehead's fit (`top_ceiling` with `CEILING_HAIRLINE`).
`hairline.py <shots> <out dir> [heads]` reads `jaw_v4/shootn.mjs`'s KOTOR shots of kinds "albedo" (the texture, unlit) and "pos" (the
place of each pixel), taken with KVERTS=1, POS_R and POS_UP, in the views "front" and "up". A pixel is hair when its texture's colour lies
more than HAIR_DE (Lab units) from the head's own skin, the median colour of its cheeks (10 to 35 mm from the middle, 25 to 5 mm under the
eyes' line). A fixed rule for dark pixels read dark skin and face paint as hair. Each pixel's place is carried into the head frame by lining KOTOR's face
mesh in the page up with KOTOR's own vertices (`k0`): the page's mesh carries more vertices, so the similarity is found by iterated
closest points, each round solved by Umeyama's method. Over every 2 mm column across the forehead, the
hairline is the lowest hair point at least 25 mm above the eyes' line with hair over most of the 6 mm above it, then a running median over
5 columns removes single columns caught by a bright patch (pmba01's brows). No file is written for a head whose line-up misses by more
than 0.5 mm, or for the bald heads in BALD whose face paint reads as hair. It writes
`<out>/<head>.json` as {"x": [...], "y": [...]} (mm) and `<out>/<head>.png`, the texture with the hair in blue and the hairline in red."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from PIL import Image
from scipy.spatial import cKDTree

SH, OUT = sys.argv[1:3]
K0 = os.path.expanduser("~/.claude/tools/likeness-fit-data/jaw_v4_scratch/k0")
HAIR_DE = float(os.environ.get("HAIR_DE", 25))
BALD = {"n_jedimalek", "n_zezkaiellh", "p_baodurh"}
os.makedirs(OUT, exist_ok=True)
heads = sys.argv[3:] or sorted(f[:-5] for f in os.listdir(SH) if f.endswith(".json"))


def umeyama(src, dst):
    ms, md = src.mean(0), dst.mean(0)
    a, b = src - ms, dst - md
    u, s, vt = np.linalg.svd(b.T @ a / len(src))
    d = np.eye(3); d[2, 2] = np.sign(np.linalg.det(u @ vt))
    r = u @ d @ vt
    c = (s * np.diag(d)).sum() / (a ** 2).sum(1).mean()
    return lambda p: c * (p - ms) @ r.T + md


def rgb2lab(c):
    c = np.where(c > 0.04045, ((c + 0.055) / 1.055) ** 2.4, c / 12.92)
    xyz = c @ np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]]).T / [0.9505, 1.0, 1.089]
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)


def line_up(w, kv):
    """The similarity taking the page's points `w` onto KOTOR's vertices `kv`, and the median distance left (mm)."""
    t = lambda p, c=np.sqrt(((kv - kv.mean(0)) ** 2).sum(1).mean() / ((w - w.mean(0)) ** 2).sum(1).mean()): c * (p - w.mean(0)) + kv.mean(0)
    for _ in range(40):
        tw = t(w)
        d, j = cKDTree(tw).query(kv)
        keep = d < np.percentile(d, 90)
        t = (lambda f, g: (lambda p: g(f(p))))(t, umeyama(tw[j[keep]], kv[keep]))
    return t, float(np.median(cKDTree(t(w)).query(kv)[0]))


for h in heads:
    m = json.load(open(f"{SH}/{h}.json"))["marks"]
    kv = obj(f"{K0}/{h}_kotor.obj")[0]
    w = np.array(m["kverts"])
    w = np.unique(np.round(w, 6), axis=0)
    to_head, fit_err = line_up(w, kv)
    pts, labs = [], []
    for view in ("front", "up"):
        al = np.asarray(Image.open(f"{SH}/{h}_kotor_{view}_albedo.png").convert("RGB")) / 255.0
        po = np.asarray(Image.open(f"{SH}/{h}_kotor_{view}_pos.png").convert("RGB")).astype(float) / 255.0
        on = al.max(2) > 0.02
        lab = rgb2lab(al)
        p = to_head(np.array(m["C"]) + (po[on] - 0.5) * m["R"])
        pts.append(p)
        labs.append(lab[on])
        if view == "front":
            front = ((al * 255).astype(np.uint8).copy(), on, p, len(labs[-1]))
    pts, labs = np.concatenate(pts), np.concatenate(labs)
    cheek = (np.abs(pts[:, 0]) > 10) & (np.abs(pts[:, 0]) < 35) & (pts[:, 1] > -25) & (pts[:, 1] < -5) & (pts[:, 2] > 0)
    skin = np.median(labs[cheek], 0)
    hair = np.linalg.norm(labs - skin, axis=1) > HAIR_DE
    xs, ys = [], []
    for x0 in np.arange(-60, 61, 2.0):
        col = (np.abs(pts[:, 0] - x0) < 1) & (pts[:, 2] > -30) & (pts[:, 1] > 25)
        if col.sum() < 20: continue
        py, ph = pts[col, 1], hair[col]
        for y in np.sort(py[ph]):
            above = (py >= y) & (py < y + 6)
            if ph[above].mean() > 0.7:
                xs.append(float(x0)); ys.append(float(y)); break
    if len(ys) >= 5:
        ys = [float(np.median(ys[max(0, i - 2):i + 3])) for i in range(len(ys))]
    if fit_err > 0.5 or h in BALD:
        for f in (f"{OUT}/{h}.json",):
            if os.path.exists(f): os.remove(f)
        print(f"{h}: left out ({'bald' if h in BALD else f'line-up misses by {fit_err:.2f} mm'})")
        continue
    json.dump({"x": xs, "y": ys}, open(f"{OUT}/{h}.json", "w"))
    img, on, p, nf = front
    mask = np.zeros(on.shape, bool); mask[on] = hair[:nf]
    img[mask] = (0.5 * img[mask] + [0, 0, 127]).astype(np.uint8)
    yy = np.full(on.shape, np.nan); yy[on] = p[:, 1]; xx = np.full(on.shape, np.nan); xx[on] = p[:, 0]
    for x0, y0 in zip(xs, ys):
        near = (np.abs(xx - x0) < 1) & (np.abs(yy - y0) < 0.6)
        img[near] = [255, 0, 0]
    Image.fromarray(img).save(f"{OUT}/{h}.png")
    print(f"{h}: line-up error median {fit_err:.2f} mm; hairline over {len(xs)} columns, middle {np.interp(0, xs, ys) if xs else float('nan'):.1f} mm")
