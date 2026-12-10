"""The neck's end held where KOTOR's body meets it (viewer 2 reads jaw/neck_pin_<name>.json at every build).

Our drawn neck edge (ring.npy: the 4,750's vertices on the open lower edge of viewer 2's mesh) is pinned: every slider's movement is scaled
by a weight, 0 on and below the edge and 1 from FADE mm above it along the skin (40 by default). A fixed movement, the same for every head,
puts the pinned skin on the median of the 57 KOTOR necks, along our normal, faded out above by the same weight. The skin below the edge
is the skin under the edge's height at the same angle around the neck.

Usage: python -I neck_pin.py <ring.npy> <name>   (writes the jaw folder's neck_pin_<name>.json, JAWDIR as for jaw_lib.py)"""
import sys, os, json, base64
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_lib import *
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
D = os.path.expanduser("~/.claude/tools/likeness-fit/hq/parallel/jawtest/served/viewer2/data/heads/")
W = JAWDIR + "/"
arr = lambda x: np.frombuffer(base64.b64decode(x), np.float32) if isinstance(x, str) else np.array(x, np.float32)
ring_file, name = sys.argv[1:3]
FADE = float(os.environ.get("FADE", "40"))
AX = np.array([0, -93.0])
B = base(); L = LOCAL(B); skin = u8("skin").astype(bool)
ring = np.load(ring_file); ring = ring[~((L[ring, 1] > -125) & (L[ring, 2] > -20))]
ang = lambda P: np.degrees(np.arctan2(P[:, 0] - AX[0], P[:, 2] - AX[1]))
per = lambda a, xs, ys: np.interp(a, np.r_[xs - 360, xs, xs + 360], np.r_[ys, ys, ys])
ra = ang(L[ring]); o = np.argsort(ra); ring, ra = ring[o], ra[o]
a = ang(L)
ry = per(a, ra, L[ring, 1])
below = L[:, 1] <= ry + 0.5
below[L[:, 1] > -95] = False
T = tris(); e = np.unique(np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1), axis=0)
G = coo_matrix((np.linalg.norm(L[e[:, 0]] - L[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(len(L),) * 2).tocsr()
d = dijkstra(G + G.T, indices=np.nonzero(below)[0], min_only=True)
t = np.clip(d / FADE, 0, 1); wgt = t * t * (3 - 2 * t); wgt[below] = 0
w = wgt
fn = np.cross(L[T[:, 1]] - L[T[:, 0]], L[T[:, 2]] - L[T[:, 0]]); nrm = np.zeros_like(L)
for k in range(3): np.add.at(nrm, T[:, k], fn)
nrm /= np.linalg.norm(nrm, axis=1, keepdims=True) + 1e-12
reg = np.nonzero(w < 1)[0]
off = []
for f in sorted(os.listdir(D)):
    d = json.load(open(D + f))
    P = max([LOCAL(arr(m["pos"]).reshape(-1, 3).astype(float)) for m in d["kotor"]["materials"]], key=lambda p: (p[:, 1] < -110).sum())
    Tk = P.reshape(-1, 3, 3); ww = np.random.default_rng(0).dirichlet([1, 1, 1], (len(Tk), 30))
    Sp = np.einsum("tkc,tsk->tsc", Tk, ww).reshape(-1, 3)
    dist, i = cKDTree(Sp).query(L[reg])
    s = ((Sp[i] - L[reg]) * nrm[reg]).sum(1)
    off.append(np.where((dist < 15) & skin[reg], s, np.nan))
off = np.array(off)
cnt = (~np.isnan(off)).sum(0)
med = np.full(len(reg), np.nan); med[cnt >= 20] = np.nanmedian(off[:, cnt >= 20], 0)  # where at least 20 KOTOR necks reach
known = ~np.isnan(med)
nb = [[] for _ in range(len(B))]
for a, b in e: nb[a].append(b); nb[b].append(a)
f = np.zeros(len(B)); f[reg[known]] = np.clip(med[known], -12, 12)
inr = np.zeros(len(B), bool); inr[reg] = True
for it in range(300):  # fill the unmeasured skin of the region from its neighbours
    g = f.copy()
    for v in reg[~known]:
        q = [u for u in nb[v] if inr[u]]
        if q: g[v] = np.mean(f[q])
    f = g
for it in range(6):  # then smooth all of it a little
    g = f.copy()
    for v in reg:
        q = [u for u in nb[v] if inr[u]]
        if q: g[v] = 0.5 * f[v] + 0.5 * np.mean(f[q])
    f = g
mv_local = (f * (1 - w))[:, None] * nrm  # mm in the head frame
print("movement: max %.1f mm, median over the region %.1f mm" % (np.linalg.norm(mv_local, axis=1).max(), np.median(np.linalg.norm(mv_local[reg], axis=1))))
mv_world = (mv_local / FSC) @ FR  # back to world metres
v = np.nonzero(w < 1)[0]
json.dump({"vertices": v.tolist(), "weights": w[v].round(5).tolist(), "moves": mv_world[v].ravel().round(7).tolist()}, open(W + f"neck_pin_{name}.json", "w"))
