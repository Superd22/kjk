"""Pictures for the shading reading: KOTOR and ours in the game's light, and the angle map (0 to 30 degrees) with the parts outlined.
python -I sheet.py <shots dir> <out.png> tag view [tag view ...]"""
import sys, numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import binary_erosion
sys.path.insert(0, ".")
import shade
D, OUT = sys.argv[1], sys.argv[2]
rows = []
args = sys.argv[3:]
for tag, view in zip(args[::2], args[1::2]):
    shade.D = D
    r, ang, both, x, y = shade.read(tag, view)
    k = Image.open(f"{D}/{tag}_kotor_{view}_light.png").convert("RGB")
    o = Image.open(f"{D}/{tag}_ours_{view}_light.png").convert("RGB")
    t = np.clip(ang / 30, 0, 1)
    heat = np.stack([t, 1 - np.abs(t - 0.5) * 2, 1 - t], 2) * 255
    heat[~both] = 40
    for name, f in shade.PARTS.items():
        m = both & f(x, y)
        edge = m & ~binary_erosion(m, iterations=2)
        heat[edge] = 255
    h = Image.fromarray(heat.astype(np.uint8))
    d = ImageDraw.Draw(h)
    d.text((8, 8), f"{tag} {view}  root {r['root']['median']:.1f}  tip {r['tip']['median']:.1f}  wings {r['wings']['median']:.1f}", fill=(255, 255, 255))
    w, hh = k.size
    row = Image.new("RGB", (w * 3, hh))
    for i, im in enumerate((k, o, h)): row.paste(im, (i * w, 0))
    rows.append(row)
S = Image.new("RGB", (rows[0].width, sum(r.height for r in rows)))
yy = 0
for r in rows: S.paste(r, (0, yy)); yy += r.height
S.thumbnail((1600, 1600 * len(rows)))
S.save(OUT)
