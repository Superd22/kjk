# The visible eye opening's outline from the front, read from the masks of em.js.
# For each head, side and variant, it reads the mask (white = eye shows), keeps the connected part that holds the most pixels near
# the eyeball's centre, and turns it into numbers in millimetres, in a frame centred on the eyeball's centre, with x running from the
# inner corner (negative) to the outer corner (positive) and y up. It stops on a missing file or an empty mask.
import json, sys
import numpy as np
from PIL import Image
from scipy import ndimage

# Heads left out, by name: mod_jaesa's eye on the +x side draws nothing in the island mask.
EXCLUDED = {"mod_jaesa"}
NS = 19                       # arch samples across the length, at s = 0.05 .. 0.95
SS = np.linspace(0.05, 0.95, NS)

def load(d, head, who, side, var, meta):
    m = meta[f"{head}_{var}"]
    a = np.array(Image.open(f"{d}/{head}_{who}_{side}_{var}.png").convert("L")) > 127
    px = m["px"]; mm = 2 * m["half"] * 1000 / px          # mm per pixel
    lab, n = ndimage.label(a)
    if n == 0: raise SystemExit(f"{head} {who} {side} {var}: the mask is empty")
    # the part nearest the centre pixel
    c = px // 2
    best, bd = None, 1e9
    for k in range(1, n + 1):
        ys, xs = np.nonzero(lab == k)
        if len(xs) < 50: continue
        dd = np.min((xs - c) ** 2 + (ys - c) ** 2)
        if dd < bd: bd, best = dd, k
    if best is None: raise SystemExit(f"{head} {who} {side} {var}: no part of the mask is large enough")
    a = lab == best
    if side == "neg": a = a[:, ::-1]                   # mirror so +x is toward the temple on both sides
    return a, mm

def shift(meta, head, who, side, var):
    """The offset in mm that moves a mask centred on its own eyeball into the head's frame centred on our eyeball (x mirrored on -x)."""
    m = meta[f"{head}_{var}"]; me = m["kotor" if who == "k" else "ours"][side]["c"]; ref = m["ours"][side]["c"]
    dx, dy = (me[0] - ref[0]) * 1000, (me[1] - ref[1]) * 1000
    return (-dx if side == "neg" else dx), dy

def describe(a, mm, off=(0.0, 0.0)):
    px = a.shape[0]; c = px / 2 - 0.5 - 0.0
    c_x = c - off[0] / mm; c_y = c + off[1] / mm      # a pixel's place in the head frame
    ys, xs = np.nonzero(a)
    X = (xs - c_x) * mm; Y = (c_y - ys) * mm           # y up
    cols = np.unique(xs)
    top = np.array([Y[xs == x].max() for x in cols]); bot = np.array([Y[xs == x].min() for x in cols]); cx = (cols - c_x) * mm
    xi, xo = cx[0], cx[-1]
    k = max(1, int(round(0.3 / mm)))                   # corner height: mean over the last 0.3 mm
    yi = ((top[:k] + bot[:k]) / 2).mean(); yo = ((top[-k:] + bot[-k:]) / 2).mean()
    L = xo - xi
    xs_s = xi + SS * L
    up = np.interp(xs_s, cx, top); lo = np.interp(xs_s, cx, bot)
    area = a.sum() * mm * mm
    H = (top - bot).max()
    # shape: arches measured from the line through both corners, in units of the length
    line = yi + (xs_s - xi) / L * (yo - yi)
    return dict(area=area, L=L, H=H, xi=xi, yi=yi, xo=xo, yo=yo, top=top.max(), bot=bot.min(),
                tilt=float(np.degrees(np.arctan2(yo - yi, L))), round=H / L, fill=area / (L * H),
                below=float(((line - lo) * (L / NS)).sum() / area),
                up=up.tolist(), lo=lo.tolist(), su=((up - line) / L).tolist(), sl=((lo - line) / L).tolist())

def run(d, heads, variants=("bare", "lids"), whos=("k", "o"), frame="ball"):
    meta = json.load(open(f"{d}/meta.json"))
    out = {}
    for h in heads:
        for var in variants:
            if f"{h}_{var}" not in meta: raise SystemExit(f"{h} {var}: not in meta.json")
            for who in whos:
                for side in ("pos", "neg"):
                    a, mm = load(d, h, who, side, var, meta)
                    out[f"{h}|{who}|{side}|{var}"] = describe(a, mm, shift(meta, h, who, side, var) if frame == "head" else (0.0, 0.0))
    return out

if __name__ == "__main__":
    d = sys.argv[1]
    meta = json.load(open(f"{d}/meta.json"))
    heads = sorted({k.rsplit("_", 1)[0] for k in meta} - EXCLUDED)
    frame = sys.argv[3] if len(sys.argv) > 3 else "ball"
    json.dump(run(d, heads, frame=frame), open(sys.argv[2], "w"))
    print("wrote", sys.argv[2], len(heads), "heads")
