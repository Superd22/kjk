"""Tables from skull_measure.py readings: the proof of each measure on KOTOR's heads, and every build against its KOTOR head.

The outline's gap of a build is the mean absolute difference of its radius from its KOTOR head's, per plane and part, on rays that land on
real skin in both. Its yardstick is KOTOR's own spread: for each KOTOR head, the gap to the nearest other KOTOR head. A build's plane fails
when its gap over the plane is larger than the gap from its KOTOR head to the nearest other KOTOR head there, with at least 1 mm: the
build then looks more like another head than its own on that plane. On the eyes' plane only the side is read, because the front and the
corner cross the eye's opening, which belongs to the eye's construction. A head's outline is "nearest" when, over all planes, its
build lies nearer its own KOTOR head than any other KOTOR head.

Bulges are read per region on the stand-off from KOTOR's skin (skull_measure.py): "out" is the 95th percentile of the stand-off, how far
the skin stands outside KOTOR's at its worst, and "bulge" the 95th percentile of the local stand-off, which leaves out a skull that is
only too large. The marks come from KOTOR's own heads: each KOTOR head read against its nearest other KOTOR head (skull_measure.py pairs),
and the mark is the 95th percentile of those 57 readings, so a build fails where it stands out more than all but the three most different
pairs of real heads. Skin that a bald reference filled is read with 4 mm more, the fill's own uncertainty.

Usage: python -I skull_report.py <kotor.json> name=<build.json> ...   (env PROOF=1 prints the proofs, JSON=<out> saves the per-head reading,
       NEAREST=<out> saves each KOTOR head's nearest other head by the outline, for skull_measure.py pairs)"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *

K = json.load(open(sys.argv[1]))
PAIRS = json.load(open(sys.argv[2])) if len(sys.argv) > 2 and "=" not in sys.argv[2] else None
builds = [(a.split("=", 1)[0], json.load(open(a.split("=", 1)[1]))) for a in sys.argv[2 + (PAIRS is not None):]]
names = heads()
PLANES = list(next(iter(K.values()))["outline"].keys())
deg = np.degrees(np.abs(ANG))
PART_OF = {p: (deg >= lo) & (deg < hi) for p, (lo, hi) in PARTS.items()}


def valid(k):
    """The rays that are read on a KOTOR head and plane: real skin, in front of the ear's root."""
    out = {}
    for pl in PLANES:
        r = np.array(k["outline"][pl], float)
        z = np.array(k["z"][pl], float)
        ok = np.isfinite(r) & (z > EAR_Z)
        if "filled" in k:
            ok &= ~np.array(k["filled"][pl], bool)
        if pl == "eyes":
            ok &= PART_OF["side"]
        out[pl] = ok
    return out


VALID = {h: valid(K[h]) for h in names}


def gaps(rb, h, signed=False):
    """Gaps of the radii rb (dict plane -> list) against KOTOR head h: {plane: {part: mm}}."""
    out = {}
    for pl in PLANES:
        a = np.array(rb[pl], float); b = np.array(K[h]["outline"][pl], float)
        ok = VALID[h][pl] & np.isfinite(a)
        d = a - b
        out[pl] = {p: (float(np.mean(d[ok & m])) if signed else float(np.mean(np.abs(d[ok & m])))) if (ok & m).sum() >= 3 else np.nan
                   for p, m in PART_OF.items()}
    return out


def plane_gap(gp):
    v = [x for x in gp.values() if np.isfinite(x)]
    return float(np.mean(v)) if v else np.nan


def whole(g):
    v = [x for pl in g.values() for x in pl.values() if np.isfinite(x)]
    return float(np.mean(v)) if v else np.nan


# KOTOR against KOTOR: the gap from each head to every other
KK = {h: {o: gaps(K[o]["outline"], h) for o in names if o != h} for h in names}
NEAREST = {}
for h in names:
    o = min(KK[h], key=lambda o: whole(KK[h][o]))
    NEAREST[h] = (o, KK[h][o])
if os.environ.get("NEAREST"):
    json.dump({h: NEAREST[h][0] for h in names}, open(os.environ["NEAREST"], "w"))

# the bulge marks per region, from the 36 heads whose skull shows
skull36 = [h for h in names if h not in HAIRED]
def bulge_stats(b):
    """Per region: the bump (97th percentile of the heights over the local mean, mm) and the dent (3rd percentile)."""
    hv = np.array(b["h"]); reg = np.array(b["region"]); fl = np.array(b["filled"], bool)
    out = {}
    for g in REGIONS:
        m = (reg == g) & ~fl
        out[g] = (float(np.percentile(hv[m], 3)), float(np.percentile(hv[m], 97))) if m.sum() >= 20 else None
    return out


KB = {h: bulge_stats(K[h]["bulge"]) for h in names}
MARK = {g: (min(KB[h][g][0] for h in skull36), max(KB[h][g][1] for h in skull36)) for g in REGIONS}


def standoff_stats(b):
    """Per region: "out" and "bulge" (mm) on real skin and on filled skin, or None where fewer than 20 points are read."""
    so = np.array(b["standoff"]); lo = np.array(b["local"]); reg = np.array(b["region"]); kf = np.array(b["kfilled"], bool)
    out = {}
    for g in REGIONS:
        for fill in (False, True):
            m = (reg == g) & (kf == fill)
            out[(g, fill)] = {"out": float(np.percentile(so[m], 95)), "bulge": float(np.percentile(lo[m], 95))} if m.sum() >= 20 else None
    return out


if PAIRS:
    PS = [standoff_stats(PAIRS[h]["bulge"]) for h in names]
    SMARK = {g: {k: float(np.percentile([p[(g, False)][k] for p in PS if p[(g, False)]], 95)) for k in ("out", "bulge")} for g in REGIONS}


def bulge_fail(b, h=None):
    """Per region: the stand-off readings and whether they pass their marks."""
    out = {}
    st = standoff_stats(b)
    for g in REGIONS:
        r, f = st[(g, False)], st[(g, True)]
        fail = bool(r and (r["out"] > SMARK[g]["out"] or r["bulge"] > SMARK[g]["bulge"]))
        fail |= bool(f and (f["out"] > SMARK[g]["out"] + 4 or f["bulge"] > SMARK[g]["bulge"] + 4))
        out[g] = {"real": r, "filled": f, "fail": fail}
    return out


ROUGH = ["width", "length", "height", "back slope"]
RSPREAD = {k: float(np.nanstd([K[h]["rough"][k] for h in names])) for k in ROUGH}


def report(name, B):
    per = {}
    for h in names:
        g = gaps(B[h]["outline"], h)
        gs = gaps(B[h]["outline"], h, signed=True)
        ng = NEAREST[h][1]
        fails = [pl for pl in PLANES if plane_gap(g[pl]) > max(1.0, plane_gap(ng[pl]))]
        cs = lambda gp: {k: gp[k] for k in ("corner", "side")}
        fails_cs = [pl for pl in PLANES if plane_gap(cs(g[pl])) > max(1.0, plane_gap(cs(ng[pl])))]
        d_own = whole(g)
        nearer = sum(whole(gaps(B[h]["outline"], o)) < d_own for o in names if o != h)
        bf = bulge_fail(B[h]["bulge"])
        bfails = [g_ for g_, x in bf.items() if x and x["fail"]]
        rough = {k: B[h]["rough"][k] - K[h]["rough"][k] for k in ROUGH}
        per[h] = {"gap": g, "signed": gs, "whole": d_own, "fails": fails, "fails_cs": fails_cs,
                  "cs": float(np.nanmean([g[pl][k] for pl in PLANES for k in ("corner", "side")])), "nearest": nearer == 0, "bulge": bf, "bulge_fails": bfails,
                  "rough": rough, "props": B[h]["props"]}
    print(f"\n## {name}")
    print("| Plane | Front | Corner | Side | Front, signed | Corner, signed | Side, signed | Heads failing | Heads failing on the corner and side |")
    print("|---|---|---|---|---|---|---|---|---|")
    for pl in PLANES:
        row = [np.nanmedian([per[h]["gap"][pl][p] for h in names]) for p in PARTS]
        srow = [np.nanmedian([per[h]["signed"][pl][p] for h in names]) for p in PARTS]
        nf = sum(pl in per[h]["fails"] for h in names)
        nfc = sum(pl in per[h]["fails_cs"] for h in names)
        print(f"| {pl} | " + " | ".join(f"{x:.2f}" for x in row) + " | " + " | ".join(f"{x:+.2f}" for x in srow) + f" | {nf} | {nfc} |")
    print(f"corner and side {np.median([per[h]['cs'] for h in names]):.2f} mm; whole outline {np.median([per[h]['whole'] for h in names]):.2f} mm; own KOTOR outline nearest on {sum(per[h]['nearest'] for h in names)} of 57; "
          f"heads with any failing part {sum(bool(per[h]['fails']) for h in names)}")
    print("bulges, heads failing per region: " + ", ".join(f"{g} {sum(g in per[h]['bulge_fails'] for h in names)}" for g in REGIONS)
          + f"; any region {sum(bool(per[h]['bulge_fails']) for h in names)}")
    def med(g, k, src):
        v = [per[h]["bulge"][g][src][k] for h in names if per[h]["bulge"][g][src]]
        return f"{np.median(v):.1f}" if v else "-"
    print("stand-off per region, median over heads of out / bulge (mm), on real skin; on filled skin: " + ", ".join(
        f"{g} {med(g, 'out', 'real')} / {med(g, 'bulge', 'real')}; {med(g, 'out', 'filled')} / {med(g, 'bulge', 'filled')}" for g in REGIONS))
    print("rough skull, median signed difference (mm or degrees) [KOTOR's spread]: " + ", ".join(
        f"{k} {np.nanmedian([per[h]['rough'][k] for h in names]):+.1f} [{RSPREAD[k]:.1f}]" for k in ROUGH))
    return per


if os.environ.get("PROOF") == "1":
    print("## Proof of the outline measure on KOTOR's heads")
    ng = [whole(NEAREST[h][1]) for h in names]
    print(f"gap from each KOTOR head to its nearest other KOTOR head: median {np.median(ng):.2f} mm, from {min(ng):.2f} to {max(ng):.2f}")
    for pl in PLANES:
        print(f"  {pl}: " + ", ".join(f"{p} {np.nanmedian([NEAREST[h][1][pl][p] for h in names]):.2f}" for p in PARTS))
    # the same skin read twice: the haired heads' raw mesh against their bald reference, on real skin
    from skull_measure import outline
    rr = []
    for h in HAIRED:
        kv, kt = kotor(h)
        rb = {pl: outline(kv, kt, y)[0].tolist() for pl, y in heights(h).items()}
        rr.append(whole(gaps(rb, h)))
    print(f"the same skin read twice (raw mesh against bald reference, 21 haired heads): median {np.median(rr):.2f} mm, worst {max(rr):.2f}")
    # the proportions vary between KOTOR heads
    for pl in PLANES:
        W = [K[h]["props"][pl][0] for h in names]; D = [K[h]["props"][pl][1] for h in names]
        print(f"  {pl}: half width {np.nanmedian(W):.1f} mm (spread {np.nanstd(W):.1f}), front depth {np.nanmedian(D):.1f} mm (spread {np.nanstd(D):.1f})")
    print("## Bulge marks per region (mm, out / bulge: 95th percentile over each KOTOR head read against its nearest other)")
    for g in REGIONS:
        print(f"  {g}: {SMARK[g]['out']:.2f} / {SMARK[g]['bulge']:.2f}")
    kf = {h: [g for g, x in bulge_fail(PAIRS[h]["bulge"]).items() if x["fail"]] for h in names}
    print(f"KOTOR heads read against their nearest other that fail: {sum(bool(v) for v in kf.values())} " + str({h: v for h, v in kf.items() if v}))
    print("rough skull on KOTOR: " + ", ".join(f"{k} median {np.nanmedian([K[h]['rough'][k] for h in names]):.1f} spread {RSPREAD[k]:.1f}" for k in ROUGH))

allper = {n: report(n, B) for n, B in builds}
if os.environ.get("JSON"):
    json.dump(allper, open(os.environ["JSON"], "w"))
