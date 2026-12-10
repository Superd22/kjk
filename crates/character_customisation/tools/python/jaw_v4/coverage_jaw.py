"""Link 9's coverage check for every part of the jaw but the chin (version 4, section 9.4, step 1), as `coverage_chin.py` did for the chin.
Every descriptor of KOTOR's heads that the readings give, grouped in families (one reading taken at several places), with its spread over
the heads, its noise (the head's left side against its right, or the cut moved 0.5 mm), and how many heads it can be read on. Then, per
part and for the whole feature with the chin, the number of independent modes among the descriptors that vary beyond their noise.

Reads `lm.json`, `edge_k.json` (edge_run.py), `back_k.json` (back_run.py), `seam_k.json` (seam_run.py), `chin_k.json` (chin_run.py),
`neck_k.json` (neck_read.py) and `coverage_chin_extra.json`. `coverage_jaw.py <scratch> <out.json>`."""
import sys, json, numpy as np
from common import LEFT_OUT, STUBS
from jawline import slices

S, OUT = sys.argv[1:3]
J = json.load(open(f"{S}/lm.json"))
E, B, SM, C, N = (json.load(open(f"{S}/{f}.json")) for f in ("edge_k", "back_k", "seam_k", "chin_k", "neck_k"))
heads = sorted(J)
H = len(heads)
rows = []


def gone(h, what):
    return what in LEFT_OUT.get(h, ())


def add(part, family, name, L, R=None, moved=None, unit="mm"):
    """One descriptor: from both sides (noise is the median left against right) or from the middle (noise is the median against `moved`)."""
    L = np.array(L, float)
    if R is not None:
        R = np.array(R, float); v = (L + R) / 2; nz = float(np.nanmedian(np.abs(L - R)))
    else:
        v = L; nz = float(np.nanmedian(np.abs(L - np.array(moved, float))))
    rows.append({"part": part, "family": family, "name": f"{name} ({unit})", "v": v, "noise": nz})


def mask(vals, what):
    return [np.nan if gone(h, what) else x for h, x in zip(heads, vals)]


# the jaw line, on slices: the lower edge's height and half-width every 4 mm behind its start, the back edge's half-width and depth every
# 4 mm above where it starts
SL = {h: {s: slices(J[h], s) for s in ("left", "right")} for h in heads}
for i in range(12):
    for k, fam in ((1, "lower edge height"), (0, "lower edge half-width")):
        L = [SL[h]["left"][0][i, k] for h in heads]; R = [SL[h]["right"][0][i, k] for h in heads]
        if i < 4: L, R = mask(L, "jaw_line_front"), mask(R, "jaw_line_front")
        add("jaw line", fam, f"{fam}, {4 * i} mm behind its start", L, R)
for i in range(8):
    for k, fam in ((0, "back edge half-width"), (1, "back edge depth")):
        L = mask([SL[h]["left"][1][i, k] for h in heads], "back of the jaw"); R = mask([SL[h]["right"][1][i, k] for h in heads], "back of the jaw")
        add("jaw line", fam, f"{fam}, {4 * i} mm above its start", L, R)
# the jaw's corner: its place, and its angle seen from the side
for k, ax in enumerate(("half-width", "height", "depth")):
    L = [J[h]["jaw_corner_left"][k] - (J[h]["mirror_x"] if k == 0 else 0) for h in heads]
    R = [(J[h]["mirror_x"] - J[h]["jaw_corner_right"][k]) if k == 0 else J[h]["jaw_corner_right"][k] for h in heads]
    add("back of the jaw", "jaw corner place", f"jaw corner {ax}", mask(L, "jaw_corner"), mask(R, "jaw_corner"))
for key, nm in (("corner", "jaw corner angle over 15 mm"), ("corner25", "jaw corner angle over 25 mm")):
    add("back of the jaw", "jaw corner angle", nm, mask([B[h]["left"][key] for h in heads], "jaw_corner"),
        mask([B[h]["right"][key] for h in heads], "jaw_corner"), unit="degrees")
# the jaw edge: the turn from the cheek to the underside, and the sharpest turn within 8 mm
for i, f in enumerate(("30%", "45%", "60%", "75%")):
    for k, fam in ((0, "jaw edge turn"), (1, "jaw edge sharp turn")):
        add("jaw to cheek", fam, f"{fam} at {f} of the lower edge", [E[h]["left"][i][k] for h in heads], [E[h]["right"][i][k] for h in heads], unit="degrees")
for i, f in enumerate(("20%", "40%", "60%")):
    for k, fam in ((0, "back edge turn"), (1, "back edge sharp turn")):
        add("back of the jaw", fam, f"{fam} at {f} of the back edge", mask([B[h]["left"]["edge"][i][k] for h in heads], "back of the jaw"),
            mask([B[h]["right"]["edge"][i][k] for h in heads], "back of the jaw"), unit="degrees")
# under the chin: the underside on the middle cut, and the throat's corner
for k, unit in (("underside slope", "degrees"), ("underside length", "mm"), ("throat angle", "degrees")):
    add("under the chin", k, k, [C[h]["profile"][k] for h in heads], moved=[C[h]["moved"][k] for h in heads], unit=unit)
for k, nm in ((0, "throat corner height"), (1, "throat corner depth")):
    add("under the chin", nm, nm, [N[h]["corner"][k] for h in heads], moved=[N[h]["corner_moved"][k] for h in heads])
# under the jaw: the seam line's height and depth every 4 mm out from the middle, and the turn across it
for i in range(11):
    for k, fam in ((0, "seam height"), (1, "seam depth")):
        add("under the jaw", fam, f"{fam}, {4 * (i + 1)} mm out", [SM[h]["left"]["path"][i][k] for h in heads], [SM[h]["right"]["path"][i][k] for h in heads])
for i, f in enumerate(("20%", "35%", "50%", "65%")):
    for k, fam in ((0, "seam turn"), (1, "seam sharp turn")):
        add("under the jaw", fam, f"{fam} at {f} of the seam", [SM[h]["left"]["edge"][i][k] for h in heads], [SM[h]["right"]["edge"][i][k] for h in heads], unit="degrees")
# the throat: the neck front's depth below the throat's corner, against the corner's own depth, in the middle and 12 and 24 mm out, and
# the neck's half-width on level slices
for i, d in enumerate((5, 10, 15, 20, 25, 30, 35)):
    zc = np.array([N[h]["corner"][1] for h in heads]); zcm = np.array([N[h]["corner_moved"][1] for h in heads])
    add("neck", "neck front, middle", f"neck front {d} mm below the throat corner, middle", mask(np.array([N[h]["middle"][i] for h in heads]) - zc, "neck"),
        moved=np.array([N[h]["middle_moved"][i] for h in heads]) - zcm)
    for o in ("12", "24"):
        add("neck", f"neck front, {o} mm out", f"neck front {d} mm below the throat corner, {o} mm out",
            mask(np.array([N[h][f"left_{o}"][i] for h in heads]) - zc, "neck"), mask(np.array([N[h][f"right_{o}"][i] for h in heads]) - zc, "neck"))
for i, d in enumerate((10, 20, 30)):
    add("neck", "neck half-width", f"neck half-width {d} mm below the throat corner", mask([N[h]["widths"][i][0] for h in heads], "neck"),
        mask([N[h]["widths"][i][1] for h in heads], "neck"))
# the chin's own descriptors (coverage_chin.py), for the count over the whole feature
for k, unit in (("chin height", "mm"), ("chin depth", "mm"), ("chin corner angle", "degrees"), ("chin projection", "mm")):
    add("chin", k, k, mask([C[h]["profile"][k] for h in heads], "chin"), moved=mask([C[h]["moved"][k] for h in heads], "chin"), unit=unit)
for j in range(12):
    add("chin", "outline from below", f"outline from below, {2 * (j + 1)} mm out", mask([C[h]["below"]["left"][j] for h in heads], "chin"),
        mask([C[h]["below"]["right"][j] for h in heads], "chin"))

for r in rows:
    r["spread"] = float(np.nanstd(r["v"])); r["ratio"] = r["spread"] / max(r["noise"], 1e-9); r["heads"] = int(np.isfinite(r["v"]).sum())
    r["kept"] = r["ratio"] >= 2 and r["heads"] >= 40


def corr(a, b):
    m = np.isfinite(a) & np.isfinite(b)
    return np.corrcoef(a[m], b[m])[0, 1] if m.sum() > 10 else np.nan


def modes(rs):
    """Shares of the variance carried by the first modes of the standardized, mean-filled descriptors."""
    Z = np.array([r["v"] for r in rs]).T.copy()
    for k in range(Z.shape[1]):
        c = Z[:, k]; c[~np.isfinite(c)] = np.nanmean(c)
    Z = (Z - Z.mean(0)) / Z.std(0)
    w, V = np.linalg.eigh(np.cov(Z.T)); o = np.argsort(-w)
    return np.cumsum(w[o]) / w.sum(), V[:, o], w[o] / w.sum()


def need(cum):
    return [int(np.searchsorted(cum, q) + 1) for q in (0.8, 0.9, 0.95)]


report = {"families": [], "parts": {}}
parts = list(dict.fromkeys(r["part"] for r in rows))
for p in parts:
    fams = list(dict.fromkeys(r["family"] for r in rows if r["part"] == p))
    print(f"\n== {p}")
    for f in fams:
        rs = [r for r in rows if r["part"] == p and r["family"] == f]
        kept = [r for r in rs if r["kept"]]
        cs = [corr(a["v"], b["v"]) for i, a in enumerate(kept) for b in kept[i + 1:]]
        fam = {"part": p, "family": f, "readings": len(rs), "kept": len(kept), "spread": float(np.median([r["spread"] for r in rs])),
               "noise": float(np.median([r["noise"] for r in rs])), "ratio": float(np.median([r["ratio"] for r in rs])),
               "heads": int(np.median([r["heads"] for r in rs])), "inner r": [float(np.nanmin(cs)), float(np.nanmax(cs))] if cs else None,
               "modes": need(modes(kept)[0]) if len(kept) > 1 else [len(kept)] * 3}
        report["families"].append(fam)
        ir = f"r {fam['inner r'][0]:.2f} to {fam['inner r'][1]:.2f}" if cs else ""
        print(f"  {f:28s} {len(kept):2d}/{len(rs):2d} kept  spread {fam['spread']:6.2f}  noise {fam['noise']:5.2f}  ratio {fam['ratio']:5.1f}  heads {fam['heads']:2d}  {ir:18s} modes 80/90/95% {fam['modes']}")
    kept = [r for r in rows if r["part"] == p and r["kept"]]
    if len(kept) > 1:
        cum, V, sh = modes(kept)
        report["parts"][p] = {"kept": len(kept), "modes": need(cum), "shares": sh[:6].tolist()}
        print(f"  part: {len(kept)} descriptors kept, modes for 80/90/95%: {need(cum)}; first shares " + ", ".join(f"{100 * x:.0f}%" for x in sh[:6]))
        for m in range(min(4, len(kept))):
            # the families that load most on this mode
            load = {}
            for r, x in zip(kept, V[:, m]): load[r["family"]] = load.get(r["family"], 0) + x * x
            top = sorted(load.items(), key=lambda kv: -kv[1])[:3]
            print(f"    mode {m + 1} ({100 * sh[m]:.0f}%): " + "; ".join(f"{k} {100 * v:.0f}%" for k, v in top))

# the whole feature: one descriptor per family (the family's mean of its kept readings, standardized), so that a family read at many
# places does not outweigh one read once
fam_v = {}
for f in report["families"]:
    kept = [r for r in rows if r["part"] == f["part"] and r["family"] == f["family"] and r["kept"]]
    if not kept: continue
    Z = np.array([(r["v"] - np.nanmean(r["v"])) / np.nanstd(r["v"]) for r in kept])
    # sign each reading to the family's first so they do not cancel
    for k in range(1, len(Z)):
        if corr(Z[0], Z[k]) < 0: Z[k] = -Z[k]
    fam_v[(f["part"], f["family"])] = {"v": np.nanmean(Z, 0)}
keys = list(fam_v)
cum, V, sh = modes([fam_v[k] for k in keys])
print(f"\n== whole feature: {len(keys)} families, modes for 80/90/95%: {need(cum)}; shares " + ", ".join(f"{100 * x:.0f}%" for x in sh[:12]))
for m in range(6):
    top = np.argsort(-np.abs(V[:, m]))[:4]
    print(f"  mode {m + 1} ({100 * sh[m]:.0f}%): " + "; ".join(f"{keys[t][0]}/{keys[t][1]} {V[t, m]:+.2f}" for t in top))
# families that follow each other across parts
print("\nfamily pairs with |r| >= 0.6:")
pairs = []
for i, a in enumerate(keys):
    for b in keys[i + 1:]:
        r = corr(fam_v[a]["v"], fam_v[b]["v"])
        if abs(r) >= 0.6: pairs.append((a, b, r)); print(f"  {a[0]}/{a[1]}  ~  {b[0]}/{b[1]}  r={r:+.2f}")
report["whole"] = {"families": [list(k) for k in keys], "modes": need(cum), "shares": sh.tolist()}
report["pairs"] = [[list(a), list(b), float(r)] for a, b, r in pairs]
report["rows"] = [{k: (v if k != "v" else None) for k, v in r.items() if k != "v"} for r in rows]
json.dump(report, open(OUT, "w"), default=float)
