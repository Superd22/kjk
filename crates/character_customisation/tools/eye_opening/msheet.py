# Mask sheet: per head, KOTOR's visible eye (white fill) with our outline in red, both lined up on the eyeball's centre, +x side mirrored
# like the -x side so the temple is on the right. Usage: msheet.py <mask dir> <variant> <heads,> <out.png> [cols]
import sys, json
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
sys.path.insert(0, sys.argv[0].rsplit("/", 1)[0])
from outline import load, shift
d, var, heads, out = sys.argv[1], sys.argv[2], sys.argv[3].split(","), sys.argv[4]
cols = int(sys.argv[5]) if len(sys.argv) > 5 else 4
FRAME = sys.argv[6] if len(sys.argv) > 6 else "ball"
meta = json.load(open(f"{d}/meta.json"))
tiles = []
for h in heads:
    k, mm = load(d, h, "k", "neg", var, meta); o, _ = load(d, h, "o", "neg", var, meta)
    if FRAME == "head":
        dx, dy = shift(meta, h, "k", "neg", var)
        k = np.roll(np.roll(k, int(round(dx / mm)), 1), -int(round(dy / mm)), 0)
    a = np.zeros(k.shape + (3,), np.uint8); a[k] = (225, 225, 225)
    e = o & ~ndimage.binary_erosion(o, iterations=2); a[e] = (255, 40, 40)
    c = k.shape[0] // 2; a[c - 1:c + 2, :] = np.maximum(a[c - 1:c + 2, :], 60); a[:, c - 1:c + 2] = np.maximum(a[:, c - 1:c + 2], 60)
    im = Image.fromarray(a).crop((120, 240, 760, 600)).resize((480, 270))
    ImageDraw.Draw(im).text((6, 4), h, fill=(255, 220, 0))
    tiles.append(im)
W, H = tiles[0].size; rows = (len(tiles) + cols - 1) // cols
s = Image.new("RGB", (W * cols, H * rows), (40, 40, 40))
for i, t in enumerate(tiles): s.paste(t, ((i % cols) * W, (i // cols) * H))
s.save(out)
