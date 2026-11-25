"""How far a mesh's skin lies from KOTOR's raw skin over the brow band and the forehead, in mm, for link 6.
`gap.py <scratch> <lm.json> <out.json> [heads...]` reads the mesh as `common.load` gives it (JAW_OURS, JAW_MESH or KOTOR itself).

KOTOR's raw triangles (`k0`) are sampled every 0.5 mm in two bands measured from the top of each eye's opening: the brow band, from 3 to
25 mm above it, and the forehead, from 25 to 55 mm, within 45 mm of the head's middle. Each sample's distance to the nearest point of the
mesh is taken on a dense sampling of the mesh, and the band's median and 90th percentile are reported. Heads whose brow or forehead link
2 left out are skipped for that band."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from lm import LEFT_OUT
from scipy.spatial import cKDTree


def sample(v, t, step):
    out = []
    for a, b, c in v[t]:
        e = max(np.linalg.norm(b - a), np.linalg.norm(c - b), np.linalg.norm(a - c))
        k = max(1, int(np.ceil(e / step)))
        u, w = np.meshgrid(np.arange(k + 1), np.arange(k + 1))
        m = u + w <= k
        u, w = u[m] / k, w[m] / k
        out.append(a + u[:, None] * (b - a) + w[:, None] * (c - a))
    return np.concatenate(out)


if __name__ == "__main__":
    S, J = sys.argv[1], json.load(open(sys.argv[2]))
    heads = sys.argv[4:] or sorted(J)
    out = {}
    for h in heads:
        j = J[h]
        top = np.mean([j[f"upper_top_{s}"][1] for s in ("left", "right") if f"upper_top_{s}" in j])
        xm = j["mirror_x"]
        # the export in `k0` is already in the head frame
        kv, kt = obj(f"{S}/k0/{h}_kotor.obj")
        c = kv[kt].mean(1)
        kt = kt[(c[:, 1] > top) & (c[:, 1] < top + 60) & (np.abs(c[:, 0] - xm) < 50) & (c[:, 2] > -10)]
        K = sample(kv, kt, 0.5)
        v, t = load(h, f"{S}/k0", f"{S}/k2all")
        near = np.abs(v[t].mean(1) - [xm, top + 30, K[:, 2].mean()]).max(1) < 60
        tree = cKDTree(sample(v, t[near], 0.3))
        r = {}
        for band, lo, hi in (("brow", 3, 25), ("forehead", 25, 55)):
            if band in LEFT_OUT.get(h, set()): continue
            P = K[(K[:, 1] > top + lo) & (K[:, 1] < top + hi) & (np.abs(K[:, 0] - xm) < 45)]
            d, _ = tree.query(P)
            r[band] = [float(np.median(d)), float(np.percentile(d, 90))]
        out[h] = r
    json.dump(out, open(sys.argv[3], "w"))
