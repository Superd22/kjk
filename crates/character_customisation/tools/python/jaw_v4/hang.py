# Removes the hair or hood that hangs below the chin: starts at the lowest tips of the mesh away from the middle, and spreads to connected
# vertices up to a little above the chin's bottom. Usage: python -I hang.py <head> <out.png> [margin in metres]
import sys, numpy as np
from PIL import Image, ImageDraw
D = "/Users/david/.claude/tools/likeness-fit-data/sliders/input"
name, out = sys.argv[1], sys.argv[2]
margin = float(sys.argv[3]) if len(sys.argv) > 3 else 0.01
v = np.fromfile(f"{D}/heads/{name}/kotor_v.bin", "<f8").reshape(-1, 3)
f = np.fromfile(f"{D}/heads/{name}/kotor_f.bin", "<u4").reshape(-1, 3)
skin = np.fromfile(f"{D}/extra/heads/{name}/kotor_skin.bin", "u1").astype(bool)
cx = 0.5 * (v[:, 0].min() + v[:, 0].max())
mid = skin & (np.abs(v[:, 0] - cx) < 0.01)
chin_y = v[mid, 1].min()
stop = chin_y + margin
# vertices at the same place are one vertex
key = {}; rep = np.arange(len(v))
for i, p in enumerate(np.round(v, 6)):
    rep[i] = key.setdefault(tuple(p), i)
nb = [set() for _ in v]
for t in f:
    for a in t:
        for b in t:
            if a != b: nb[rep[a]].add(rep[b])
# seeds: every tip below the chin, a vertex lower than all its neighbours, except the bottom of the neck in the middle
seeds = [i for i in set(rep) if v[i, 1] < chin_y and nb[i] and all(v[j, 1] > v[i, 1] for j in nb[i]) and abs(v[i, 0] - cx) > 0.03]
seeds = sorted(seeds, key=lambda i: v[i, 1])[:2]
print("tips", [tuple(np.round(v[i], 3)) for i in seeds])
# a strand hanging in front spreads freely. A tail hanging behind stays behind the back of the jaw's skin, because the hood's back
# panel joins the collar of the neck at the side.
low = skin & (v[:, 1] < chin_y + 0.02)
zback = v[low, 2].min() - 0.015
print(f"tails stay behind z {zback:.3f}")
gone = np.zeros(len(v), bool)
for seed in seeds:
    behind = v[seed, 2] < zback
    todo = [seed]
    while todo:
        i = todo.pop()
        if gone[i] or v[i, 1] > stop or (behind and v[i, 2] > zback): continue
        gone[i] = True; todo.extend(nb[i])
gone = gone[rep]
drop = gone[f].any(1)
np.save(out.replace(".png", ".npy"), drop)
print(f"{name}: chin bottom y {chin_y:.3f}, removed {drop.sum()} of {len(f)} triangles")
img = Image.new("RGB", (1300, 900), "white"); d = ImageDraw.Draw(img); S = 2400; lo = v.min(0)
def proj(view, p):
    x, y, z = p
    return (330 + (x - cx) * S, 870 - (y - lo[1]) * S) if view == 0 else (1150 - (z - lo[2]) * S * 0.9, 870 - (y - lo[1]) * S)
for view in (0, 1):
    k = v[f].mean(1)[:, 2] if view == 0 else -(v[f].mean(1)[:, 0] - cx)
    for i in np.argsort(k):
        d.polygon([proj(view, v[j]) for j in f[i]], fill=(240, 120, 160) if drop[i] else (200, 200, 200), outline=(90, 90, 90))
    d.line([(0, 870 - (stop - lo[1]) * S), (1300, 870 - (stop - lo[1]) * S)], fill=(0, 120, 255))
img.save(out)
