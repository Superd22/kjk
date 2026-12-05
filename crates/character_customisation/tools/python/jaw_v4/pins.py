"""Pins for the jaw's free fit (`jaw_ceiling` with CEILING_PINS): a fixed row of our vertices held on each head's KOTOR seam between the
jaw and the neck (`neck_seam_*` of `lm.json`), so that the crease runs along our mesh's edges instead of zigzagging across our triangles,
which are about 9 mm wide there.

The row is one path of our mesh's edges, the same on every head, so that the sliders learn one correspondence. Every head's seam is
carried onto our mesh through its free fit (the nearest point of the fit and its triangle), and the path runs from the right end of the
seams through their middle to the left end, over the edges nearest them. Each head's row is then pinned along its own seam: the middle
vertex on the throat's corner, and each half spaced along its half of the seam in the proportions of the path's lengths.

With PER_HEAD=1, each head gets its own row instead: the path over its own fit's edges nearest its own seam, and each vertex of it is
pinned on the nearest point of the seam, so no vertex slides further than about half a triangle. One shared row slid vertices a median
of 13 mm on pmha02 and folded the skin beside it, because the seams cross our mesh along different rows on different heads.

Usage: pins.py <scratch> <fits dir> <lambda> <out dir>; writes <out dir>/<head>.json and <out dir>/row.json."""
import sys, os, json, heapq, numpy as np
from scipy.spatial import cKDTree
from common import obj, frame, unframe
from jaw_design_frame import TRIS, LOCAL, WORLD, FIRST, HIDDEN, N

S, FITS, LAM, OUT = sys.argv[1:5]
os.makedirs(OUT, exist_ok=True)
J = json.load(open(f"{S}/lm.json"))
heads = sorted(J)
rest = np.array([LOCAL(np.fromfile(f"{S}/ceil/rest/{h}.bin", "<f4").reshape(-1, 3).astype(float)[FIRST]) for h in heads])
ref = rest.mean(0)


def halves(h):
    """The head's seam in the fit's frame (metres): the left and the right half, each from the throat's corner out."""
    to = unframe(h, f"{S}/k0")
    return [to(np.array(J[h][f"neck_seam_{s}"])[:, :3]) for s in ("left", "right")]


def resample(c, step):
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]
    u = np.arange(0, cum[-1] + 1e-9, step)
    return np.stack([np.interp(u, cum, c[:, k]) for k in range(3)], 1), cum[-1]


def edges(pos, near_curve):
    """Our mesh's edges with their cost: the length, raised by how far the edge's middle lies from the curve's points (a tree)."""
    nb = [dict() for _ in range(N)]
    for t in TRIS:
        if HIDDEN[t].any(): continue
        for i, j in ((0, 1), (1, 2), (2, 0)):
            u, v = t[i], t[j]; mid = (pos[u] + pos[v]) / 2
            c = np.linalg.norm(pos[u] - pos[v]) * (1 + (near_curve.query(mid)[0] / 1.5) ** 2)
            nb[u][v] = nb[v][u] = c
    return nb


def path(nb, a, b):
    dist = {a: 0.0}; prev = {}; pq = [(0.0, a)]
    while pq:
        d, u = heapq.heappop(pq)
        if u == b: break
        if d > dist[u]: continue
        for v, c in nb[u].items():
            if d + c < dist.get(v, np.inf): dist[v] = d + c; prev[v] = u; heapq.heappush(pq, (d + c, v))
    out = [int(b)]
    while out[-1] != a: out.append(int(prev[out[-1]]))
    return out[::-1]


if os.environ.get("PER_HEAD"):
    rows = {}
    for h in heads:
        fit = LOCAL(obj(f"{FITS}/{h}_split0_l{LAM}.obj")[0])
        hv = [LOCAL(resample(c, 0.0005)[0]) for c in halves(h)]
        nb = edges(fit, cKDTree(np.concatenate(hv)))
        near = lambda p: int(np.argmin(np.linalg.norm(fit - p, axis=1) + 1e3 * HIDDEN))
        mid = near(hv[0][0]); pins = []
        for s, c in zip(("left", "right"), hv):
            r = path(nb, mid, near(c[-1])); rows[f"{h} {s}"] = r
            tree = cKDTree(c)
            for v in r:
                if s == "right" and v == mid: continue
                pins.append([int(v), *WORLD(c[tree.query(fit[v])[1]][None])[0].tolist()])
        json.dump(pins, open(f"{OUT}/{h}.json", "w"))
    json.dump(rows, open(f"{OUT}/row.json", "w"))
    print(len(heads), "heads pinned, each on its own row")
    sys.exit()


# every head's seam carried onto our mesh through its fit: the nearest of a dense set of points on the fit's triangles
a, b = np.meshgrid(np.arange(9), np.arange(9)); m = a + b <= 8
W3 = np.c_[1 - (a[m] + b[m]) / 8, a[m] / 8, b[m] / 8]
cloud, ends = [], {"left": [], "right": [], "middle": []}
for h in heads:
    fv, _ = obj(f"{FITS}/{h}_split0_l{LAM}.obj")
    pts = np.einsum("pk,tkc->tpc", W3, fv[TRIS]).reshape(-1, 3)
    tri = np.repeat(np.arange(len(TRIS)), len(W3)); w = np.tile(W3, (len(TRIS), 1))
    tree = cKDTree(pts)
    for s, half in zip(("left", "right"), halves(h)):
        q, _ = resample(half, 0.002)
        _, i = tree.query(q)
        on = np.einsum("pk,pkc->pc", w[i], ref[TRIS[tri[i]]])
        cloud.append(on); ends[s].append(on[-1]); ends["middle"].append(on[0])
cloud = np.concatenate(cloud); ct = cKDTree(cloud)
ends = {k: np.mean(v, 0) for k, v in ends.items()}

# the path over our edges nearest the carried seams
nb = [dict() for _ in range(N)]
for t in TRIS:
    if HIDDEN[t].any(): continue
    for i, j in ((0, 1), (1, 2), (2, 0)):
        u, v = t[i], t[j]; mid = (ref[u] + ref[v]) / 2
        c = np.linalg.norm(ref[u] - ref[v]) * (1 + (ct.query(mid)[0] / 1.5) ** 2)
        nb[u][v] = nb[v][u] = c


def path(a, b):
    dist = {a: 0.0}; prev = {}; pq = [(0.0, a)]
    while pq:
        d, u = heapq.heappop(pq)
        if u == b: break
        if d > dist[u]: continue
        for v, c in nb[u].items():
            if d + c < dist.get(v, np.inf): dist[v] = d + c; prev[v] = u; heapq.heappush(pq, (d + c, v))
    out = [int(b)]
    while out[-1] != a: out.append(int(prev[out[-1]]))
    return out[::-1]


near = lambda p: int(np.argmin(np.linalg.norm(ref - p, axis=1) + 1e3 * HIDDEN))
mid = near(ends["middle"])
row = {"left": path(mid, near(ends["left"])), "right": path(mid, near(ends["right"]))}
json.dump({"middle": mid, **row}, open(f"{OUT}/row.json", "w"))
print("row:", len(row["left"]), "vertices to the left and", len(row["right"]), "to the right of the middle", mid)

# each head's pins: the row's halves spaced along the head's own halves of the seam
for h in heads:
    pins = []
    for s, half in zip(("left", "right"), halves(h)):
        r = row[s]
        frac = np.r_[0, np.cumsum(np.linalg.norm(np.diff(ref[r], axis=0), axis=1))]; frac /= frac[-1]
        cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(half, axis=0), axis=1))]; cum /= cum[-1]
        for v, f in zip(r, frac):
            if s == "right" and v == mid: continue
            pins.append([int(v), *[float(np.interp(f, cum, half[:, k])) for k in range(3)]])
    json.dump(pins, open(f"{OUT}/{h}.json", "w"))
print(len(heads), "heads pinned")
