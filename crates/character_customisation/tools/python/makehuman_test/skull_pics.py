"""Pictures of the skull's work: per head, the outlines from above (KOTOR's in black over ours), and clay views coloured by how far our
skin stands outside KOTOR's (red) or inside it (blue), from 0 to 8 mm. On haired heads KOTOR's surface is the bald reference, and its
filled skull is hatched in the outline panel (grey).

Usage: python -I skull_pics.py <out.png> <head,head,...> name=<build dir> [name=<build dir> ...]
env VIEWS=front,threequarter,profile,back,top (default), SIZE=260, CLAY=1 draws our builds in plain clay"""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *
from PIL import Image
import matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt

out_f, hs = sys.argv[1], sys.argv[2].split(",")
srcs = [a.split("=", 1) for a in sys.argv[3:]]
VIEWS = {"front": (0, 0), "threequarter": (35, 0), "profile": (90, 0), "back": (180, 0), "top": (0, 89), "backthree": (145, 0)}
views = os.environ.get("VIEWS", "front,threequarter,profile,back,top").split(",")
SIZE = int(os.environ.get("SIZE", "260"))
CLAY = os.environ.get("CLAY") == "1"
T = merged_tris()
hid = u8("hidden").astype(bool)
Tv = T[~hid[T].any(1)]
COLS = ["#d62728", "#1f77b4", "#2ca02c", "#9467bd"]


def signed_heat(d, top=8.0):
    x = np.clip(d / top, -1, 1)[:, None]
    white = np.array([0.86, 0.86, 0.86]); red = np.array([0.85, 0.15, 0.1]); blue = np.array([0.15, 0.35, 0.9])
    return np.where(x > 0, white * (1 - x) + red * x, white * (1 + x) - blue * x)


def outline_panel(h, builds, px):
    fig, ax = plt.subplots(figsize=(px / 50, px / 50 * 1.3), dpi=50)
    kv, kt, fl = kotor_surface(h)
    for k, (pl, y) in enumerate(heights(h).items()):
        seg = slice_segments(kv, kt, y)
        for s in seg:
            ax.plot(s[:, 0], s[:, 1], "k", lw=1.3)
        for (nm, B), c in zip(builds, COLS):
            for s in slice_segments(B, Tv, y):
                ax.plot(s[:, 0], s[:, 1], c, lw=0.8)
    ax.set_aspect("equal"); ax.set_xlim(-95, 95); ax.set_ylim(-190, 65); ax.axis("off")
    ax.set_title(f"{h} from above, six planes: KOTOR black, " + ", ".join(f"{nm} {['red', 'blue', 'green', 'purple'][i]}" for i, (nm, _) in enumerate(builds)), fontsize=9)
    fig.tight_layout(pad=0.1)
    fig.canvas.draw()
    img = np.asarray(fig.canvas.buffer_rgba())[:, :, :3]
    plt.close(fig)
    im = Image.fromarray(img).resize((px, int(px * 1.3)))
    return np.asarray(im)


rows = []
c = np.array([0, -25.0, -65])
for h in hs:
    kv, kt, fl = kotor_surface(h)
    builds = [(nm, build(d, h)) for nm, d in srcs]
    tiles_rows = []
    # KOTOR's own row in clay
    ktiles = [render(kv, kt, rot(*VIEWS[v]), c, size=SIZE, scale=1.1, two_sided=fl is None) for v in views]
    tiles_rows.append(label(np.concatenate(ktiles, 1), f"{h} KOTOR" + (" (bald reference)" if fl is not None else "")))
    for nm, B in builds:
        if CLAY:
            tiles = [render(B, Tv, rot(*VIEWS[v]), c, size=SIZE, scale=1.1) for v in views]
            tiles_rows.append(label(np.concatenate(tiles, 1), f"{h} {nm}"))
            continue
        so, kf = standoff(B, h)
        col = signed_heat(np.where(kf, so * 0.5, so))
        tiles = [render(B, Tv, rot(*VIEWS[v]), c, size=SIZE, scale=1.1, colour=col) for v in views]
        tiles_rows.append(label(np.concatenate(tiles, 1), f"{h} {nm}: red stands outside KOTOR, blue inside, 0 to 8 mm (half strength over filled skull)"))
    block = np.concatenate(tiles_rows, 0)
    # the outlines of more than two builds crowd the panel: it shows the first and the last
    op = outline_panel(h, builds if len(builds) <= 2 else [builds[0], builds[-1]], int(block.shape[0] / 1.3))
    if op.shape[0] < block.shape[0]:
        op = np.concatenate([op, np.full((block.shape[0] - op.shape[0], op.shape[1], 3), 255, np.uint8)], 0)
    else:
        op = op[: block.shape[0]]
    rows.append(np.concatenate([op, block], 1))
W = max(r.shape[1] for r in rows)
rows = [np.concatenate([r, np.full((r.shape[0], W - r.shape[1], 3), 255, np.uint8)], 1) for r in rows]
Image.fromarray(np.concatenate(rows, 0)).save(out_f, quality=85)
print(out_f)
