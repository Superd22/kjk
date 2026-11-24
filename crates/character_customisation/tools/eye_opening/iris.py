# The iris read from the paint: within the visible eye (mask), the sclera is the light, low-chroma paint; the iris is the large
# non-sclera part near the middle. A circle is fitted to the iris's boundary points that touch the sclera (its sides), since the lids
# cut its top and bottom. Returns centre (mm, eyeball-centred, y up, temple to +x after the side's mirror) and radius in mm, or stops.
import numpy as np
from PIL import Image
from scipy import ndimage
def lab(rgb):
    a = rgb.astype(float) / 255
    a = np.where(a > 0.04045, ((a + 0.055) / 1.055) ** 2.4, a / 12.92)
    M = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]])
    xyz = a @ M.T / np.array([0.9505, 1.0, 1.089])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)
def iris(img_path, mask, mm, side, name=""):
    rgb = np.array(Image.open(img_path).convert("RGB"))
    if side == "neg": rgb = rgb[:, ::-1]
    L = lab(rgb); m = ndimage.binary_erosion(mask, iterations=3)
    Lm = L[..., 0][m]; ch = np.hypot(L[..., 1], L[..., 2])
    # sclera: the lightest third of the eye's pixels sets the reference; sclera is within 18 L* of it and low in chroma
    ref = np.percentile(Lm, 85)
    scl = m & (L[..., 0] > ref - 18) & (ch < np.percentile(ch[m], 60) + 6)
    non = m & ~scl
    non = ndimage.binary_opening(non, iterations=2)
    lab_, n = ndimage.label(non)
    if n == 0: raise SystemExit(f"{name} {side}: no iris found in the paint")
    c = mask.shape[0] / 2
    best = max(range(1, n + 1), key=lambda k: (lab_ == k).sum() / (1 + 0.002 * np.min(np.hypot(*(np.array(np.nonzero(lab_ == k)) - c)))))
    ir = ndimage.binary_fill_holes(lab_ == best)
    edge = ir & ~ndimage.binary_erosion(ir) & ndimage.binary_dilation(scl, iterations=3)
    ys, xs = np.nonzero(edge)
    if len(xs) < 30: raise SystemExit(f"{name} {side}: too few iris edge points against the sclera ({len(xs)})")
    A = np.stack([xs, ys, np.ones_like(xs)], 1).astype(float); b = (xs ** 2 + ys ** 2).astype(float)
    (p, q, r), *_ = np.linalg.lstsq(A, b, rcond=None)
    cx, cy = p / 2, q / 2; R = np.sqrt(r + cx ** 2 + cy ** 2)
    cc = mask.shape[0] / 2 - 0.5
    return dict(x=(cx - cc) * mm, y=(cc - cy) * mm, r=R * mm, n=int(len(xs))), ir, edge

def iris_daugman(img_path, mask, mm, side, name="", r_range=(3.5, 8.5)):
    """Daugman's operator: the circle across whose edge the paint's lightness rises most sharply from inside to outside, counting only
    the parts of the edge where both sides lie inside the visible eye. Stops when fewer than 20% of the circle can be read."""
    rgb = np.array(Image.open(img_path).convert("RGB"))
    if side == "neg": rgb = rgb[:, ::-1]
    Lc = ndimage.gaussian_filter(lab(rgb)[..., 0], 1.5 / mm * 0.1 + 2)
    m = ndimage.binary_erosion(mask, iterations=int(0.4 / mm))
    cc = mask.shape[0] / 2 - 0.5
    th = np.linspace(0, 2 * np.pi, 180, endpoint=False); ct, st = np.cos(th), np.sin(th)
    dr = 0.35 / mm
    def score(cx, cy, R):
        xi = cx + (R + dr) * ct; yi = cy + (R + dr) * st; xo = cx + (R - dr) * ct; yo = cy + (R - dr) * st
        ok = (xi > 0) & (yi > 0) & (xi < mask.shape[1] - 1) & (yi < mask.shape[0] - 1) & (xo > 0) & (yo > 0)
        ok &= m[yi.clip(0, m.shape[0] - 1).astype(int), xi.clip(0, m.shape[1] - 1).astype(int)] & m[yo.clip(0, m.shape[0] - 1).astype(int), xo.clip(0, m.shape[1] - 1).astype(int)]
        if ok.mean() < 0.2: return -1e9, ok.mean()
        g = ndimage.map_coordinates(Lc, [yi[ok], xi[ok]], order=1) - ndimage.map_coordinates(Lc, [yo[ok], xo[ok]], order=1)
        return g.mean(), ok.mean()
    best = (-1e9, 0, 0, 0, 0)
    ys, xs = np.nonzero(mask); mx, my = xs.mean(), ys.mean()
    for step, span, rstep in ((0.5, 4.0, 0.25), (0.1, 0.6, 0.05), (0.03, 0.12, 0.02)):
        cx0, cy0, R0 = (mx, my, None) if best[0] < -1e8 else best[1:4]
        rs = np.arange(*r_range, rstep) if R0 is None else np.arange(R0 - 3 * rstep, R0 + 3.5 * rstep, rstep)
        for dx in np.arange(-span, span + 1e-9, step):
            for dy in np.arange(-span, span + 1e-9, step):
                for R in rs:
                    s, f = score(cx0 + dx / mm, cy0 + dy / mm, R / mm)
                    if s > best[0]: best = (s, cx0 + dx / mm, cy0 + dy / mm, R, f)
    if best[0] < -1e8: raise SystemExit(f"{name} {side}: no iris circle could be read")
    s, cx, cy, R, f = best
    return dict(x=(cx - cc) * mm, y=(cc - cy) * mm, r=float(R), contrast=float(s), seen=float(f))
