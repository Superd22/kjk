"""Close-ups of the ends that break: the shared base at rest, then each listed end, from the front, at three quarters and from below.
The worst crease's place is ringed in red.

Usage: python -I endpics.py <ends.json> <builds dir> <jobs.json> <out.png> <label> ...   (a label may be "worst:<n>:<prefix>" to take the
n ends with the sharpest creases among the labels starting with prefix)"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

ends_f, bdir, jobs_f, out = sys.argv[1:5]
want = sys.argv[5:]
rows = {r["label"]: r for r in json.load(open(need(ends_f)))}
jobs = {j["label"]: j for j in json.load(open(need(jobs_f)))}
labels = []
for w in want:
    if w.startswith("worst:"):
        _, n, pre = w.split(":", 2)
        labels += [r["label"] for r in sorted(rows.values(), key=lambda r: -r["crease"]) if r["label"].startswith(pre)][:int(n)]
    else:
        labels.append(w)
Z = zones()
T = tris()
skin = u8("skin").astype(bool)
TV = T[skin[T].all(1)]
R0 = f32(os.path.join(bdir, jobs["zero"]["name"] + ".bin")) * 1000
VIEWS = [("front", 0, 0), ("three quarters", 35, 0), ("below", 0, -45)]
SIZE, SCALE = 300, 6.0


def tile(V, zone, mark, text):
    c = V[Z == zone].mean(0)
    ims = []
    for name, yaw, pitch in VIEWS:
        R = rot(yaw, pitch)
        img = Image.fromarray(render(V, TV, R, c, size=SIZE, scale=SCALE))
        d = ImageDraw.Draw(img)
        if mark is not None:
            q = (mark - c) @ R.T
            x, y = SIZE / 2 + q[0] * SCALE, SIZE / 2 - q[1] * SCALE
            d.ellipse([x - 14, y - 14, x + 14, y + 14], outline=(220, 0, 0), width=2)
        d.text((4, 4), text if name == "front" else name, fill=(0, 0, 0))
        ims.append(np.asarray(img))
    return np.concatenate(ims, 1)


blocks = []
for lab in labels:
    r, j = rows[lab], jobs[lab]
    E = f32(os.path.join(bdir, j["name"] + ".bin")) * 1000
    # the crease's place: the vertex whose neighbourhood bends most more than at rest
    n0 = np.cross(R0[TV[:, 1]] - R0[TV[:, 0]], R0[TV[:, 2]] - R0[TV[:, 0]]); n0 /= np.linalg.norm(n0, axis=1, keepdims=True) + 1e-12
    n1 = np.cross(E[TV[:, 1]] - E[TV[:, 0]], E[TV[:, 2]] - E[TV[:, 0]]); n1 /= np.linalg.norm(n1, axis=1, keepdims=True) + 1e-12
    turn = np.degrees(np.arccos(np.clip((n0 * n1).sum(1), -1, 1)))
    front = np.isin(Z[TV].astype(str), ["nose", "mouth", "cheeks", "chin", "around the eyes"]).any(1)
    mark = E[TV[np.argmax(np.where(front, turn, 0))]].mean(0)
    vals = ", ".join(f"{k.split(':', 1)[1]} {v:+g}" for k, v in r["values"].items())
    text = f"{vals}: crease {r['crease']:.0f} deg, turned {r['turned']}"
    blocks.append(np.concatenate([tile(R0, j["zone"], None, "at rest"), tile(E, j["zone"], mark, text)], 1))
Image.fromarray(np.concatenate(blocks, 0)).save(out)
print(out, len(blocks))
