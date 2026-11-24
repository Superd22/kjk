# Shape overlay: KOTOR's bare opening filled grey, ours live as a red line and ours fitted as a green line. Each opening is moved to its
# own centroid and scaled to the same area, so only the shape differs. The -x eye is drawn mirrored, temple to the right.
import sys, json
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
d, heads, out, res = sys.argv[1], sys.argv[2].split(","), sys.argv[3], json.load(open(sys.argv[4]))["out"]
score = {x["head"]: x for x in res}
G, SPAN, T = 640, 1.5, 3
def norm(m):
    ys, xs = np.nonzero(m); cx, cy, s = xs.mean(), ys.mean(), np.sqrt(len(xs))
    gx = np.linspace(-SPAN, SPAN, G); gy = np.linspace(-0.5 * SPAN, 0.5 * SPAN, G // 2); U, V = np.meshgrid(gx, gy)
    X = np.clip(np.round(cx + U * s).astype(int), 0, m.shape[1] - 1); Y = np.clip(np.round(cy + V * s).astype(int), 0, m.shape[0] - 1)
    return m[Y, X]
def ring(m): return m & ~ndimage.binary_erosion(m, iterations=T)
tiles = []
for h in heads:
    a = np.array(Image.open(f"{d}/{h}_live_neg.png").convert("RGB")); b = np.array(Image.open(f"{d}/{h}_fit_neg.png").convert("RGB"))
    k = norm(a[..., 0] > 127)[:, ::-1]; ol = norm(a[..., 1] > 127)[:, ::-1]; of = norm(b[..., 1] > 127)[:, ::-1]
    img = np.full(k.shape + (3,), 25, np.uint8); img[k] = (200, 200, 200)
    img[ring(ol)] = (235, 40, 40); img[ring(of)] = (40, 220, 60)
    im = Image.fromarray(img); s = score[h]
    ImageDraw.Draw(im).text((6, 4), f"{h}   live {s['start']['shape']:.0f}%   fitted {s['end']['shape']:.0f}%", fill=(255, 220, 0))
    tiles.append(im)
cols = 2; W, H = tiles[0].size; rows = (len(tiles) + cols - 1) // cols
sheet = Image.new("RGB", (W * cols, H * rows))
for i, t in enumerate(tiles): sheet.paste(t, ((i % cols) * W, (i // cols) * H))
sheet.save(out)
