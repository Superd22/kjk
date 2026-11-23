"""What the nose sliders can change in the wings slice, and how much of KOTOR's difference from ours that covers, read linearly.

Each outline is read as radii from the point on the mirror line at the slice's depth (14 mm behind the front), on 24 rays per side
from 5 to 90 degrees off the forward direction. python dof.py <dof.json>
"""
import json, sys, statistics as st
import numpy as np

D, N = 14.0, 24
ANG = np.radians(np.linspace(5, 90, N))

def radii(o):
    a = np.asarray(o, float)
    out = []
    for side in (-1, 1):
        for t in ANG:
            d = np.array([side * np.sin(t), np.cos(t)])
            best = np.nan
            for p, q in zip(a[:-1], a[1:]):
                p0, q0 = p - [0, -D], q - [0, -D]
                m = np.array([d, p0 - q0]).T
                if abs(np.linalg.det(m)) < 1e-12: continue
                r, s = np.linalg.solve(m, p0)
                if r > 0 and 0 <= s <= 1: best = r if np.isnan(best) else max(best, r)
            out.append(best)
    return np.array(out)

d = json.load(open(sys.argv[1]))['heads']
ranks, before, after, names, resid = [], [], [], None, []
for h, r in d.items():
    if not r['live'] or not r['kotor']: continue
    r0, rk = radii(r['live']), radii(r['kotor'])
    cols, nm = [], []
    for m in r['moved']:
        if not m['outline'] or m['by'] == 0: continue
        cols.append((radii(m['outline']) - r0) / m['by']); nm.append(m['slider'])
    A = np.array(cols).T
    ok = ~np.isnan(rk - r0) & ~np.isnan(A).any(axis=1)
    A, y = A[ok], (rk - r0)[ok]
    sv = np.linalg.svd(A * [abs(1) for _ in nm], compute_uv=False)
    ranks.append(int((sv >= 0.1 * sv[0]).sum()))
    x, *_ = np.linalg.lstsq(A, y, rcond=None)
    res = y - A @ x
    before.append(np.sqrt((y ** 2).mean())); after.append(np.sqrt((res ** 2).mean()))
    full = np.full(2 * N, np.nan); full[ok] = res; resid.append(full)
    names = nm
print('sliders that move the wings slice:', len(names))
print('independent changes per head (singular values at least 10% of the largest): median', st.median(ranks), 'range', min(ranks), max(ranks))
print('RMS radius gap to KOTOR, live %.2f mm, after the best linear mix of every nose slider %.2f mm (median over %d heads)' % (st.median(before), st.median(after), len(before)))
R = np.nanmean(np.abs(np.array(resid)), axis=0)
print('mean leftover by ray angle (deg off forward), one side then the other:')
print('  ', ' '.join(f'{a:.0f}:{v:.2f}' for a, v in zip(np.degrees(ANG), R[:N])))
print('  ', ' '.join(f'{a:.0f}:{v:.2f}' for a, v in zip(np.degrees(ANG), R[N:])))

# within each slider's range, and with only the strong changes
from scipy.optimize import lsq_linear
sset = json.load(open(sys.argv[2])); rng = {s['name']: (s['low'], s['high']) for s in sset['sliders']}
lv = json.load(open(sys.argv[3])); live_names = [s['name'] for s in json.load(open(sys.argv[4]))['sliders']]
bounded, trunc, without_new = [], [], []
for h, r in d.items():
    if not r['live'] or not r['kotor']: continue
    vals = dict(zip(live_names, lv['values'][h][:len(live_names)]))
    r0, rk = radii(r['live']), radii(r['kotor'])
    cols, lo, hi, nm = [], [], [], []
    for m in r['moved']:
        if not m['outline'] or m['by'] == 0: continue
        cols.append((radii(m['outline']) - r0) / m['by']); nm.append(m['slider'])
        cur = vals.get(m['slider'], 0.0); a, b = rng[m['slider']]
        lo.append(a - cur); hi.append(b - cur)
    A = np.array(cols).T; ok = ~np.isnan(rk - r0) & ~np.isnan(A).any(axis=1); A, y = A[ok], (rk - r0)[ok]
    res = lsq_linear(A, y, bounds=(np.minimum(lo, -1e-9), np.maximum(hi, 1e-9)))
    bounded.append(np.sqrt(((y - A @ res.x) ** 2).mean()))
    keep = [i for i, n in enumerate(nm) if n != 'Upper wing width']
    res2 = lsq_linear(A[:, keep], y, bounds=(np.minimum(np.array(lo)[keep], -1e-9), np.maximum(np.array(hi)[keep], 1e-9)))
    without_new.append(np.sqrt(((y - A[:, keep] @ res2.x) ** 2).mean()))
    U, S, Vt = np.linalg.svd(A, full_matrices=False); k = int((S >= 0.1 * S[0]).sum())
    yp = U[:, :k] @ (U[:, :k].T @ y); trunc.append(np.sqrt(((y - yp) ** 2).mean()))
print('RMS gap after the best mix within each slider range: %.2f mm (live sliders only %.2f mm); with only the strong changes, unbounded: %.2f mm' % (st.median(bounded), st.median(without_new), st.median(trunc)))
