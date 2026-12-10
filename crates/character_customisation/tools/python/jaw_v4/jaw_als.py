"""How far the fields of a handle layout could go if the heads' values were solved instead of read from one point: `jaw_als.py <design.npz> <radius>`. It takes the ten handles
of `jaw_greedy.py` and the eight that its greedy search adds at the radius, and alternates: fields by ridge regression on the values, values by least squares on the chin box."""
import sys, numpy as np
sys.argv = [sys.argv[0], sys.argv[1], "0", sys.argv[2]]
exec(open(__file__.replace("jaw_als.py", "jaw_greedy.py")).read().split("cur = list(H0)")[0])
extra = {14: [([7.6, -109.4, 21.3], 1), ([25, -106.7, 0.9], 2), ([2.8, -118, -2.2], 2), ([21.3, -106.1, 11.1], 1), ([12.4, -94.1, 24.5], 0), ([18.3, -111.8, 1.3], 1), ([11.1, -111.3, 15.5], 2), ([17.2, -100.6, 20.1], 1)],
         22: [([14.4, -113.9, 2], 2), ([14.4, -104.3, 20.8], 1), ([18.9, -111, 3.5], 1), ([14.9, -95.8, 22.8], 0), ([11.2, -110.3, 17.6], 2), ([22.2, -109.6, 0.5], 2), ([24.3, -104.9, 6.4], 0), ([26.6, -98.4, 10.1], 1)]}[int(RAD)]
hs = list(H0)
for p, ax in extra:
    p = np.array(p); hs.append(("n", [p, p * [-1, 1, 1]] if p[0] > 2.5 else [p], np.eye(3)[ax], RAD))
pr = [prep(h) for h in hs]; V = np.array([p[0] for p in pr]).T; dist = np.array([p[1] for p in pr]); Rs = np.array([p[2] for p in pr]); K = len(hs)
E = Y.reshape(H, -1)
for it in range(12):
    M = np.zeros((K, len(CV), 3))
    for v in range(len(CV)):
        cov = np.where(dist[:, v] < Rs)[0]
        X = V[:, cov]; lam0 = 0.02 * np.trace(X.T @ X) / len(cov)
        pen = np.diag([lam0 * (1 + 4 * (dist[k, v] / Rs[k]) ** 2) for k in cov])
        mm = np.linalg.solve(X.T @ X + pen, X.T @ Y[:, v, :])
        for j, k in enumerate(cov): M[k, v] = mm[j] * (1 - (dist[k, v] / Rs[k]) ** 2) ** 2
    A = M.reshape(K, -1).T
    V = np.linalg.solve(A.T @ A + 1e-6 * np.eye(K), A.T @ E.T).T
    r = np.linalg.norm((E - V @ A.T).reshape(H, -1, 3), axis=2)
    print(it, "mean %.3f median %.3f worst %.3f" % (r.mean(), np.median(r.mean(1)), r.mean(1).max()))
