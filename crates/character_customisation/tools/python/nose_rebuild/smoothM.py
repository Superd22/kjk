"""Smooths each slider's movement field over the mesh, then re-solves each head's values on its target."""
import json, sys, numpy as np
S, src, out, rounds = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
d = dict(np.load(src))
meta = json.load(open(f"{S}/targets/meta.json")); tris = np.array(json.load(open(f"{S}/targets/triangles.json")))
n = meta["merged"]; held = np.array(meta["held"]); zone = np.array(meta["zone"])
nb = [set() for _ in range(n)]
for a, b, c in tris:
    nb[a] |= {b, c}; nb[b] |= {a, c}; nb[c] |= {a, b}
rows = np.repeat(np.arange(n), [len(x) for x in nb]); cols = np.concatenate([np.array(sorted(x), dtype=int) for x in nb])
deg = np.array([max(len(x), 1) for x in nb], float)
free = (zone > 0.02) & ~held
M = d["M"].copy()
ref = d["ref"]
nr = np.zeros_like(ref)
fn = np.cross(ref[tris[:, 1]] - ref[tris[:, 0]], ref[tris[:, 2]] - ref[tris[:, 0]])
for c in range(3):
    np.add.at(nr, tris[:, c], fn)
nr /= np.linalg.norm(nr, axis=1, keepdims=True) + 1e-12
normal_rounds = int(sys.argv[5]) if len(sys.argv) > 5 else rounds
Mn = (M * nr[None]).sum(2, keepdims=True) * nr[None]
Mt = M - Mn
def smooth(F, r):
    for _ in range(r):
        avg = np.zeros_like(F)
        np.add.at(avg, (slice(None), rows), F[:, cols])
        avg /= deg[None, :, None]
        F = np.where(free[None, :, None], 0.5 * F + 0.5 * avg, F)
    return F
M = smooth(Mt, rounds) + smooth(Mn, normal_rounds)
for _ in range(0):
    avg = np.zeros_like(M)
    np.add.at(avg, (slice(None), rows), M[:, cols])
    avg /= deg[None, :, None]
    M = np.where(free[None, :, None], 0.5 * M + 0.5 * avg, M)
ev = d["evalv"]; Ts = d["Ts"]; K = len(M)
A = M[:, ev, :].reshape(K, -1).T
d["values"] = np.array([np.linalg.lstsq(A, Ts[h, ev].reshape(-1), rcond=None)[0] for h in range(len(Ts))])
d["M"] = M
np.savez(out, **d)
