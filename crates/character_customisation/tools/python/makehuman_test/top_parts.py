"""Draws the parts of the top of the face (top_add.parts) on the mean target and on one KOTOR head's target, from the front and at three
quarters. Usage: python -I top_parts.py <out.png> [head]"""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from top_lib import *
from top_add import lab, MEAN, PARTS
from PIL import Image, ImageDraw

out = sys.argv[1]
head = sys.argv[2] if len(sys.argv) > 2 else "pmha02"
COL = np.array([[0.82, 0.82, 0.82], [0.95, 0.55, 0.35], [0.95, 0.85, 0.35], [0.55, 0.8, 0.4], [0.35, 0.75, 0.85], [0.55, 0.45, 0.85],
                [0.9, 0.45, 0.7], [0.45, 0.6, 0.95], [0.6, 0.9, 0.75], [0.85, 0.65, 0.5]])
T = triangles()
T = T[~HIDDEN[T].any(1)]
c = COL[lab]
tiles = []
for V, name in ((MEAN, "the mean target"), (target(head), head)):
    for yaw, tag in ((0, "front"), (35, "three quarters")):
        img = render(V, T, rot(yaw), np.array([0, 25, 0]), size=420, scale=2.6, colour=c)
        tiles.append(label(img, f"{name}, {tag}"))
grid = np.concatenate([np.concatenate(tiles[:2], 1), np.concatenate(tiles[2:], 1)], 0)
key = np.full((grid.shape[0], 260, 3), 255, np.uint8)
im = Image.fromarray(np.concatenate([grid, key], 1))
d = ImageDraw.Draw(im)
for k, p in enumerate(PARTS):
    y = 20 + 22 * k
    d.rectangle([grid.shape[1] + 10, y, grid.shape[1] + 24, y + 14], fill=tuple(int(255 * x) for x in COL[k + 1]))
    d.text((grid.shape[1] + 30, y + 1), p, fill=(0, 0, 0))
im.save(out)
print("wrote", out)
