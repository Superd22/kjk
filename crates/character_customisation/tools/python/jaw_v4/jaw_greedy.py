"""Searches for the next named chin handles (version 4 section 9.4 step 4, done by count): `jaw_greedy.py <design.npz> <steps> <radius>`.
It starts from the ten handles of `jaw_local.py`, then tries every chin vertex of the right half (as a mirrored pair, or alone on the middle) with each of the axes
x, y and z. For each candidate it builds the fields of the whole set as `jaw_local.py` does (ridge regression, no smoothing), solves each head's values by least
squares on the chin box and counts the leftover. It prints the best candidates of each step and adds the best one to the set."""
import sys, numpy as np
from scipy.spatial import cKDTree
d = np.load(sys.argv[1]); STEPS, RAD = int(sys.argv[2]), float(sys.argv[3])
Ts, ref, ev = d["Ts"], d["ref"], d["evalv"]; H = len(Ts)
cx, cy, cz = ref.T
m = np.zeros(len(ref), bool); m[ev] = True
cm = m & (np.abs(cx) < 34) & (cy < -82) & (cz > -6)
CV = np.where(cm)[0]; P = ref[CV]; Y = Ts[:, CV, :]            # H x n x 3
unit = lambda v: np.array(v, float) / np.linalg.norm(v)
B, C, F = np.array([0, -116.4, 8.7]), np.array([0, -111.9, 23.5]), np.array([0, -95.4, 29.5])
tree = cKDTree(ref); near = lambda p: ref[int(tree.query(p)[1])]
H0 = [("Chin height", [B], unit([0, -1, 0]), 22.0), ("Chin depth", [B], unit([0, 0, -1]), 16.0), ("Chin corner angle", [C], unit([0, -1, 1]), 10.0),
      ("Chin projection", [F], unit([0, 0, 1]), 14.0),
      ("Chin pointedness from below", [np.array([9, -104, 27.0]), np.array([-9, -104, 27.0])], unit([0, 0, -1]), 12.0),
      ("Chin side corner sharpness", [np.array([17, -106, 20.0]), np.array([-17, -106, 20.0])], unit([1, 0, 1]), 11.0),
      ("Chin width", [np.array([25, -108, 8.0]), np.array([-25, -108, 8.0])], unit([1, 0, 0]), 14.0),
      ("Chin sides forward", [np.array([22, -100, 15.0]), np.array([-22, -100, 15.0])], unit([0, 0, 1]), 15.0),
      ("Chin underside forward", [np.array([14, -112, 0.0]), np.array([-14, -112, 0.0])], unit([0, 0, 1]), 14.0),
      ("Chin underside height", [np.array([0, -118, -15.0])], unit([0, 1, 0]), 16.0)]


def prep(h):
    name, pts, dr, R = h
    pts = [near(p) for p in pts]
    ds = [dr * np.array([1 if (len(pts) == 1 or i == 0) else -1, 1, 1]) for i in range(len(pts))]
    val = np.array([np.mean([Ts[k, int(tree.query(p)[1])] @ dd for p, dd in zip(pts, ds)]) for k in range(H)])
    dist = np.min([np.linalg.norm(P - p, axis=1) for p in pts], 0)
    return val, dist, R


def fields(hs, ridge=0.02):
    pr = [prep(h) for h in hs]; V = np.array([p[0] for p in pr]).T; dist = np.array([p[1] for p in pr]); Rs = np.array([p[2] for p in pr])
    K = len(hs); M = np.zeros((K, len(CV), 3))
    for v in range(len(CV)):
        cov = np.where(dist[:, v] < Rs)[0]
        if len(cov) == 0: continue
        X = V[:, cov]; lam0 = ridge * np.trace(X.T @ X) / len(cov)
        pen = np.diag([lam0 * (1 + 4 * (dist[k, v] / Rs[k]) ** 2) for k in cov])
        mm = np.linalg.solve(X.T @ X + pen, X.T @ Y[:, v, :])
        for j, k in enumerate(cov): M[k, v] = mm[j] * (1 - (dist[k, v] / Rs[k]) ** 2) ** 2
    return M


def leftover(hs):
    M = fields(hs); K = len(hs); A = M.reshape(K, -1).T; E = Y.reshape(H, -1)
    vals = np.linalg.solve(A.T @ A + 1e-6 * np.eye(K), A.T @ E.T).T
    r = np.linalg.norm((E - vals @ A.T).reshape(H, -1, 3), axis=2)
    return r.mean(), np.median(r.mean(1)), r.mean(1).max()


import os
SC = float(os.environ.get("RSCALE", 1)); H0 = [(a, b, c, r * SC) for a, b, c, r in H0]
import json
if os.environ.get("EXTRA_HANDLES"): H0 += [(n, [np.array(q, float) for q in pp], np.array(dd, float), float(r)) for n, pp, dd, r in json.load(open(os.environ["EXTRA_HANDLES"]))]
cur = list(H0)
print("start", "mean %.3f median-per-head %.3f worst %.3f" % leftover(cur))
cands = []
for i in np.where((cx[CV] >= 0))[0]:
    p = P[i]
    for ax in range(3):
        dr = np.eye(3)[ax]
        if abs(p[0]) < 2.5:
            if ax == 0: continue
            cands.append((p, [p], dr))
        else:
            cands.append((p, [p, p * [-1, 1, 1]], dr))
print(len(cands), "candidates")
for step in range(STEPS):
    res = []
    for p, pts, dr in cands:
        for sgn in (1,):
            res.append((leftover(cur + [("cand", pts, dr, RAD)])[0], p, dr, pts))
    res.sort(key=lambda t: t[0])
    for r in res[:6]: print("  step", step + 1, "%.3f" % r[0], r[1].round(0), r[2])
    b = res[0]
    cur.append((f"new{step + 1}", b[3], b[2], RAD))
    print("added", b[1].round(1), b[2], "->", "mean %.3f median %.3f worst %.3f" % leftover(cur))
