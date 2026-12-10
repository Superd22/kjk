"""Fault maps of the zone, one row per head: KOTOR's curvature, then each build's. Red is concave (a crease or a pit), blue is convex
(a ridge or a peak), drawn from the stronger of the two principal curvatures. python zone_faultmap.py <maps.npz> <out.png> <heads> [builds]"""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
from zone_bend import curvatures

SIGMA = float(os.environ.get("SIGMA", 0.75))
FULL = float(os.environ.get("FULL", 0.6))
d = np.load(sys.argv[1]); heads = sys.argv[3].split(","); cols = ["kotor"] + (sys.argv[4:] or ["live", "rebuilt", "fitroot"])
step = float(d["xs"][1] - d["xs"][0]); UP = 8
names = list(d["heads"])


def draw(Z):
    k1, k2 = curvatures(Z, SIGMA, step)
    k = np.where(np.abs(k1) > np.abs(k2), k1, k2)
    t = np.clip(k / FULL, -1, 1)
    img = np.full(Z.shape + (3,), 235.0)
    img[..., 1] -= np.abs(t) * 200
    img[..., 2] -= np.clip(t, 0, 1) * 200
    img[..., 0] -= np.clip(-t, 0, 1) * 200
    img[~np.isfinite(k)] = [60, 60, 60]
    return np.repeat(np.repeat(img[::-1], UP, 0), UP, 1).astype(np.uint8)


H, W = len(d["ys"]) * UP, len(d["xs"]) * UP
sheet = Image.new("RGB", (W * len(cols) + 10 * len(cols), (H + 24) * len(heads) + 24), (20, 20, 20))
dr = ImageDraw.Draw(sheet)
for c, col in enumerate(cols): dr.text((c * (W + 10) + 4, 4), col, fill=(255, 255, 255))
for r, h in enumerate(heads):
    i = names.index(h); y0 = 24 + r * (H + 24)
    dr.text((4, y0 + 2), h, fill=(255, 255, 0))
    for c, col in enumerate(cols):
        sheet.paste(Image.fromarray(draw(d[col][i])), (c * (W + 10), y0 + 16))
sheet.save(sys.argv[2])
