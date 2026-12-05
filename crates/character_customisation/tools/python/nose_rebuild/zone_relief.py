"""Shaded reliefs of the zone's depth maps, one row per head: KOTOR, then each build. Lit from the upper left and the front, with a
line every 1 mm of depth. python zone_relief.py <maps.npz> <out.png> <head,head,...> [build ...]"""
import sys, numpy as np
from PIL import Image, ImageDraw

d = np.load(sys.argv[1])
heads = sys.argv[3].split(",")
cols = ["kotor"] + (sys.argv[4:] or ["live", "rebuilt", "fitroot"])
step = float(d["xs"][1] - d["xs"][0])
UP = 8
L = np.array([-0.45, 0.55, 0.7]); L /= np.linalg.norm(L)


def relief(Z):
    gy, gx = np.gradient(Z, step)
    n = np.dstack([-gx, -gy, np.ones_like(Z)])
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    s = np.clip(n @ L, 0, 1) * 0.85 + 0.15
    img = np.dstack([s * 225, s * 200, s * 180])
    img[~np.isfinite(Z)] = [40, 60, 110]
    img = np.repeat(np.repeat(img[::-1], UP, 0), UP, 1)
    lv = np.floor(np.nan_to_num(Z, nan=-99))[::-1]
    lv = np.repeat(np.repeat(lv, UP, 0), UP, 1)
    edge = (np.diff(lv, axis=0, prepend=lv[:1]) != 0) | (np.diff(lv, axis=1, prepend=lv[:, :1]) != 0)
    img[edge] *= 0.55
    return img.astype(np.uint8)


H, W = len(d["ys"]) * UP, len(d["xs"]) * UP
sheet = Image.new("RGB", (W * len(cols) + 10 * len(cols), (H + 24) * len(heads) + 24), (20, 20, 20))
dr = ImageDraw.Draw(sheet)
names = list(d["heads"])
for c, col in enumerate(cols):
    dr.text((c * (W + 10) + 4, 4), col, fill=(255, 255, 255))
for r, h in enumerate(heads):
    i = names.index(h)
    y0 = 24 + r * (H + 24)
    dr.text((4, y0 + 2), h, fill=(255, 255, 0))
    for c, col in enumerate(cols):
        im = Image.fromarray(relief(d[col][i]))
        x0 = c * (W + 10)
        sheet.paste(im, (x0, y0 + 16))
        # the eye line and the middle
        mid = x0 + W // 2
        eye = y0 + 16 + int((d["ys"][-1]) / step * UP)
        dr.line([(mid, y0 + 16), (mid, y0 + 16 + 6)], fill=(255, 80, 80))
        dr.line([(x0, eye), (x0 + 6, eye)], fill=(255, 80, 80))
sheet.save(sys.argv[2])
