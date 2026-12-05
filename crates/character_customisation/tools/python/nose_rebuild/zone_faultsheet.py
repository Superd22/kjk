"""Our zone's relief with its faults in red, beside KOTOR's relief, for chosen heads and builds.
python zone_faultsheet.py <maps.npz> <out.png> head:build,head:build,..."""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
from zone_faults import faults

d = np.load(sys.argv[1]); xs, ys = d["xs"], d["ys"]; step = float(xs[1] - xs[0]); UP = 8
zone = (np.abs(xs)[None, :] <= 12) & (np.abs(ys)[:, None] <= 8)
L = np.array([-0.45, 0.55, 0.7]); L /= np.linalg.norm(L)


def relief(Z, e=None):
    gy, gx = np.gradient(Z, step)
    n = np.dstack([-gx, -gy, np.ones_like(Z)]); n /= np.linalg.norm(n, axis=2, keepdims=True)
    s = np.nan_to_num(np.clip(n @ L, 0, 1) * 0.85 + 0.15)
    img = np.dstack([s * 225, s * 200, s * 180])
    if e is not None:
        t = np.clip(e / 0.4, 0, 1)[..., None]
        img = img * (1 - t) + np.array([255, 30, 30]) * t
    img = np.repeat(np.repeat(img[::-1], UP, 0), UP, 1)
    return img.astype(np.uint8)


pairs = [p.split(":") for p in sys.argv[3].split(",")]
names = list(d["heads"]); H, W = len(ys) * UP, len(xs) * UP
sheet = Image.new("RGB", (2 * W + 10, (H + 20) * len(pairs)), (20, 20, 20)); dr = ImageDraw.Draw(sheet)
for r, (h, b) in enumerate(pairs):
    i = names.index(h); score, e = faults(d[b][i], d["kotor"][i], zone, step)
    y0 = r * (H + 20)
    dr.text((4, y0 + 3), f"{h}  KOTOR | {b}, faults {score:.1f} mm²", fill=(255, 255, 0))
    sheet.paste(Image.fromarray(relief(d["kotor"][i])), (0, y0 + 18))
    sheet.paste(Image.fromarray(relief(d[b][i], e)), (W + 10, y0 + 18))
    for x0 in (0, W + 10):
        dr.rectangle([x0 + int((xs.max() - 12) / step * UP), y0 + 18 + int((ys.max() - 8) / step * UP), x0 + int((xs.max() + 12) / step * UP), y0 + 18 + int((ys.max() + 8) / step * UP)], outline=(90, 160, 255))
sheet.save(sys.argv[2])
