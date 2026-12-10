"""Ear masks for the free-fit test viewer: our ear vertices (the kit's extra/ears) and, per head, KOTOR's ear triangles in the viewer's own
material order. A KOTOR triangle is an ear's when its centre lies in the box of our ear on that side (grown by GROW mm) and stands more
than OFF mm from our slider head's skin outside the ear. Usage: ears_prep.py <out dir>"""
import sys, os, json, base64
sys.path.insert(0, "/Users/david/perso/kjk/.claude/worktrees/free-fit-v2/crates/character_customisation/tools/python/makehuman_test")
from lib import *
from scipy.spatial import cKDTree
VD = "/Users/david/perso/kjk/.claude/worktrees/head-paint/crates/character_customisation/tools/viewer-data/heads"
GROW, OFF = 6.0, 3.0
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
ears = np.fromfile(os.path.join(INPUT, "extra/ears.bin"), np.uint8).astype(bool)
hidden = np.fromfile(os.path.join(INPUT, "hidden.bin"), np.uint8).astype(bool)
group = np.fromfile(os.path.join(INPUT, "group.bin"), np.uint32).astype(int)
json.dump({"ears": np.where(ears)[0].tolist()}, open(os.path.join(out, "ours.json"), "w"))
for h in heads():
    b = f32(os.path.join(DATA, "freefit2/today/builds", h + ".bin")) * 1000
    rest = cKDTree(b[~ears & ~hidden[group]])
    boxes = []
    for side in (1, -1):
        e = b[ears & (np.sign(b[:, 0]) == side)]
        boxes.append((e.min(0) - GROW, e.max(0) + GROW))
    d = json.load(open(os.path.join(VD, h + ".json")))
    mats = []
    n = 0
    for m in d["kotor"]["materials"]:
        p = np.frombuffer(base64.b64decode(m["pos"]), np.float32).reshape(-1, 3, 3) * 1000
        c = p.mean(1)
        inbox = np.zeros(len(c), bool)
        for lo, hi in boxes:
            inbox |= np.all((c > lo) & (c < hi), 1)
        far = rest.query(c)[0] > OFF
        k = np.where(inbox & far)[0]
        mats.append(k.tolist()); n += len(k)
    json.dump({"kotor": mats}, open(os.path.join(out, h + ".json"), "w"))
    print(h, n, "KOTOR ear triangles")
