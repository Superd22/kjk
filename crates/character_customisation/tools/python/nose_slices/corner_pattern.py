"""KOTOR's wings slice minus ours as radii about the point 14 mm behind the front, with size taken out, and its main patterns. python corner_pattern.py <slices.json>"""
import json, sys
import numpy as np
D, N = 14.0, 18
ANG = np.radians(np.linspace(4, 76, N))
def radii(o):
    a = np.asarray(o, float); out = []
    for side in (-1, 1):
        r_side = []
        for t in ANG:
            d = np.array([side * np.sin(t), np.cos(t)]); best = np.nan
            for p, q in zip(a[:-1], a[1:]):
                p0, q0 = p - [0, -D], q - [0, -D]
                m = np.array([d, p0 - q0]).T
                if abs(np.linalg.det(m)) < 1e-12: continue
                r, s = np.linalg.solve(m, p0)
                if r > 0 and 0 <= s <= 1: best = r if np.isnan(best) else max(best, r)
            r_side.append(best)
        out.append(r_side)
    return np.array(out)
d = json.load(open(sys.argv[1]))['heads']
R = []
names = []
for h, r in d.items():
    k, l = r['kotor']['slices']['wings']['outline'], r['live']['slices']['wings']['outline']
    if not k or not l: continue
    rk, rl = radii(k), radii(l)
    # take the size out: scale our radii so their mean matches KOTOR's
    for s in (0, 1):
        x = rk[s] - rl[s] * np.nanmean(rk[s]) / np.nanmean(rl[s])
        R.append(x); names.append((h, s))
R = np.array(R); ok = ~np.isnan(R).any(1); R = R[ok]
print('heads x sides', len(R))
print('angle  ', ' '.join(f'{a:5.0f}' for a in np.degrees(ANG)))
print('median ', ' '.join(f'{v:5.2f}' for v in np.median(R, 0)))
print('mean|.|', ' '.join(f'{v:5.2f}' for v in np.abs(R).mean(0)))
U, S, Vt = np.linalg.svd(R - 0*R.mean(0), full_matrices=False)
print('share of variance', np.round(S**2 / (S**2).sum(), 2)[:5])
for i in range(3):
    v = Vt[i] * np.sign(Vt[i][np.argmax(abs(Vt[i]))])
    print(f'pc{i}    ', ' '.join(f'{x:5.2f}' for x in v))
