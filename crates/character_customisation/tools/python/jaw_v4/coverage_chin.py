"""Link 9's coverage check for the chin (version 4, section 9.4, step 1): every descriptor of KOTOR's chin that the readings can give, over the 57 heads,
with its spread, its noise (the head's left side against its right, or the cut moved 0.5 mm), how many of the 57 heads it can be read on, and which
other descriptors it follows. Reads `chin_k.json` of `chin_run.py`. `coverage_chin.py <scratch> <out.json>`."""
import sys, json, numpy as np
from common import LEFT_OUT

S, OUT = sys.argv[1:3]
D = json.load(open(f"{S}/chin_k.json"))
heads = [h for h in sorted(D) if "chin" not in LEFT_OUT.get(h, ())]
cols, noise, kind = {}, {}, {}


def add(name, vals, nz, what):
    cols[name] = np.array(vals, float); noise[name] = nz; kind[name] = what


# the profile on the middle cut: noise is the cut moved by 0.5 mm
for k, label in (("chin height", "chin height (fold above the chin to its bottom, mm)"), ("chin projection", "chin projection (its front against the fold, mm)"),
                 ("chin depth", "chin depth (front against bottom, front to back, mm)"), ("chin corner angle", "chin corner angle in profile (degrees)")):
    v = [D[h]["profile"][k] for h in heads]; m = [D[h]["moved"][k] for h in heads]
    add(label, v, float(np.nanmedian(np.abs(np.array(v) - np.array(m)))), "profile")
# squareness on level slices at three heights, on both sides: noise is the left against the right
for i, f in enumerate(("45%", "60%", "75%")):
    for j, (nm, un) in enumerate((("corner width", "mm"), ("corner turn", "degrees"))):
        L = np.array([D[h]["square"]["left"][i][j] for h in heads], float); R = np.array([D[h]["square"]["right"][i][j] for h in heads], float)
        add(f"chin {nm} at {f} of its height ({un})", (L + R) / 2, float(np.nanmedian(np.abs(L - R))), "slices")
for i, f in enumerate(("45%", "60%", "75%")):
    for j, off in enumerate((8, 16)):
        L = np.array([D[h]["drop"]["left"][i][j] for h in heads], float); R = np.array([D[h]["drop"]["right"][i][j] for h in heads], float)
        add(f"front falls back {off} mm out, at {f} of its height (mm)", (L + R) / 2, float(np.nanmedian(np.abs(L - R))), "slices")
for j, d in enumerate(range(2, 25, 2)):
    L = np.array([D[h]["below"]["left"][j] for h in heads], float); R = np.array([D[h]["below"]["right"][j] for h in heads], float)
    add(f"outline from below, {d} mm out from the tip (mm)", (L + R) / 2, float(np.nanmedian(np.abs(L - R))), "below")

names = list(cols)
X = np.array([cols[n] for n in names]).T
ok = {n: int(np.isfinite(cols[n]).sum()) for n in names}
C = np.full((len(names), len(names)), np.nan)
for a in range(len(names)):
    for b in range(len(names)):
        m = np.isfinite(X[:, a]) & np.isfinite(X[:, b])
        if m.sum() > 10: C[a, b] = np.corrcoef(X[m, a], X[m, b])[0, 1]
print(f"{len(heads)} heads (chin left out on {len(D) - len(heads)}).  descriptor: spread / noise (ratio), heads read, strongest other descriptor")
rows = []
for a, n in enumerate(names):
    sd = float(np.nanstd(cols[n])); ratio = sd / max(noise[n], 1e-9)
    other = np.where(np.arange(len(names)) != a, np.abs(np.nan_to_num(C[a])), 0).argmax()
    rows.append({"descriptor": n, "mean": float(np.nanmean(cols[n])), "spread": sd, "noise": noise[n], "ratio": ratio, "heads": ok[n], "follows": names[other], "r": float(C[a, other])})
    print(f"  {n[:62]:62s} {sd:6.2f} / {noise[n]:5.2f} ({ratio:4.1f})  {ok[n]:2d}  r={C[a, other]:5.2f} with {names[other][:36]}")
# independent modes among the descriptors that vary beyond noise: principal components of the standardized, mean-filled values
keep = [a for a, r in enumerate(rows) if r["ratio"] >= 2 and ok[names[a]] >= 40]
Z = X[:, keep].copy()
for k in range(Z.shape[1]):
    c = Z[:, k]; c[~np.isfinite(c)] = np.nanmean(c)
Z = (Z - Z.mean(0)) / Z.std(0)
w, V = np.linalg.eigh(np.cov(Z.T)); o = np.argsort(-w); w, V = w[o], V[:, o]
cum = np.cumsum(w) / w.sum()
print(f"\n{len(keep)} descriptors vary beyond their noise. Independent modes among them (share of the variance): " + ", ".join(f"{100 * x:.0f}%" for x in cum[:8]))
print("modes needed for 80%, 90%, 95%:", [int(np.searchsorted(cum, q) + 1) for q in (0.8, 0.9, 0.95)])
for m in range(4):
    top = np.argsort(-np.abs(V[:, m]))[:4]
    print(f"  mode {m + 1} ({100 * w[m] / w.sum():.0f}%): " + "; ".join(f"{names[keep[t]][:44]} {V[t, m]:+.2f}" for t in top))
json.dump({"rows": rows, "keep": [names[k] for k in keep], "variance_share": cum.tolist()}, open(OUT, "w"))
