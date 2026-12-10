"""How sharp the brow bar is, on KOTOR's heads and on ours (round 3 of the top of the face, head-notes/
kjk-makehuman-slider-test-2026-11-25.md). KOTOR's brow is a hard bar: in profile, the skin comes forward over the upper lid and turns back
over a few millimetres at the bar. Round 2's fairing spread that turn out, and the judges saw the bar go soft.

The skin is cut by planes front to back (constant x, as link 4's slices), at SLICES mm from the middle on both sides. Each cut is read as
the profile seen from the side: in each 0.5 mm step of height, the frontmost point of the skin within 0.35 mm of the plane. At each
height y of the brow band (BAND, 9 to 32 mm over the eyes' line, above the upper lid and its crease, below the hairline less 3 mm), the turn is the angle between the chord
from y - s to y and the chord from y to y + s, positive where the profile turns back (the convex bar). The reading of a cut is its largest
turn in the band:
- sharp: the turn with s = SHARP (3) mm, so the bend within 6 mm, which is what a hard bar has and a soft one spreads out;
- broad: the turn with s = BROAD (10) mm, the whole bend of the brow, which a soft brow keeps.
A head's reading is the median over its cuts. KOTOR is read on its raw skin (jaw_v4_scratch/k0), ours on the viewer's own mesh.

Usage: python -I top_browbar.py <out.json> <label=full build dir> ...   (made with FULL=1; KOTOR is added as "kotor"; HEADS=a,b reads only those; TARGET=1 adds the old chain's targets as "target")
Prints per head the sharp and broad turns, and per build the median and the heads softer than KOTOR by SOFT (10) degrees or more."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, THEADS, hairline_y
from top_mesh import load
from top_rough import objf, sample, K0

SLICES = [float(x) for x in os.environ.get("SLICES", "18,24,30,36,42").split(",")]
BAND = tuple(float(x) for x in os.environ.get("BAND", "9,32").split(","))
SHARP = float(os.environ.get("SHARP", "3"))
BROAD = float(os.environ.get("BROAD", "10"))
SOFT = float(os.environ.get("SOFT", "10"))
DY = 0.5
YS = np.arange(-12.0, 48.0, DY)


def profile(P, c):
    """The side profile z(y) of the skin points P near the plane x = c: the frontmost z in each DY step of height, nan where none."""
    s = P[np.abs(P[:, 0] - c) < 0.35]
    s = s[s[:, 2] > -10]
    z = np.full(len(YS), np.nan)
    k = np.floor((s[:, 1] - YS[0]) / DY).astype(int)
    ok = (k >= 0) & (k < len(YS))
    np.fmax.at(z, k[ok], s[ok, 2])
    good = np.isfinite(z)
    if good.sum() > 4:
        z = np.interp(YS, YS[good], z[good], left=np.nan, right=np.nan)
    return z


def turns(z, s, top, where=False):
    """The largest convex turn (degrees) of the profile z over chords of s mm, at heights in the band below top (and its height, with
    where)."""
    n = int(round(s / DY))
    best, at = np.nan, np.nan
    for i in range(n, len(YS) - n):
        y = YS[i]
        if y < BAND[0] or y > min(BAND[1], top):
            continue
        a, b, c = z[i - n], z[i], z[i + n]
        if not np.isfinite([a, b, c]).all():
            continue
        t1 = np.arctan2(b - a, s)
        t2 = np.arctan2(c - b, s)
        t = np.degrees(t1 - t2)
        if not np.isfinite(best) or t > best:
            best, at = t, y
    return (best, at) if where else best


def crest_line(P, h):
    """The brow bar's line on the skin points P of head h: for each cut (x, mm), the height where its profile turns most sharply."""
    out = []
    for side in (1, -1):
        for c in SLICES:
            top = hairline_y(h, np.array([side * c]))[0] - 3
            t, y = turns(profile(P, side * c), SHARP, top - SHARP, where=True)
            if np.isfinite(y):
                out.append((side * c, y))
    return np.array(out).reshape(-1, 2)


def near(V, T):
    """The triangles of T that can meet a cut: their centre between the first and last cut, at the height of the brow band, in front."""
    c = V[T].mean(1)
    x = np.abs(c[:, 0])
    return T[(x > min(SLICES) - 8) & (x < max(SLICES) + 8) & (c[:, 1] > -14) & (c[:, 1] < 50) & (c[:, 2] > -12)]


def read(P, h):
    out = []
    for side in (1, -1):
        for c in SLICES:
            z = profile(P, side * c)
            top = hairline_y(h, np.array([side * c]))[0] - 3
            out.append((turns(z, SHARP, top - SHARP), turns(z, BROAD, top - BROAD)))
    return np.array(out)


if __name__ == "__main__":
    out_f = sys.argv[1]
    srcs = [a.split("=", 1) for a in sys.argv[2:]]
    mesh = {}
    rows = {}
    for h in [x for x in os.environ.get("HEADS", "").split(",") if x] or THEADS:
        kv, kt = objf(os.path.join(K0, f"{h}_kotor.obj"))
        KP, _ = sample(kv, near(kv, kt), 0.3)
        row = {"kotor": read(KP, h)}
        for lab, bdir in srcs:
            if bdir not in mesh:
                mesh[bdir] = load(bdir)
            T, skin = mesh[bdir]
            V = LOCAL(f32(os.path.join(bdir, f"{h}.full.bin")))
            P, _ = sample(V, near(V, T[skin[T].all(1)]), 0.3)
            row[lab] = read(P, h)
        if os.environ.get("TARGET") == "1":
            from top_lib import target, triangles, HIDDEN
            TT = triangles()
            P, _ = sample(target(h), near(target(h), TT[~HIDDEN[TT].any(1)]), 0.3)
            row["target"] = read(P, h)
        rows[h] = {lab: {"sharp": float(np.nanmedian(r[:, 0])), "broad": float(np.nanmedian(r[:, 1])),
                         "cuts": [[None if not np.isfinite(x) else round(float(x), 2) for x in c] for c in r]} for lab, r in row.items()}
        print(h, " ".join(f"{lab}:{v['sharp']:.1f}/{v['broad']:.1f}" for lab, v in rows[h].items()), flush=True)
    json.dump({"slices": SLICES, "sharp_mm": SHARP, "broad_mm": BROAD, "rows": rows}, open(out_f, "w"), indent=0)
    labs = ["kotor"] + (["target"] if os.environ.get("TARGET") == "1" else []) + [s[0] for s in srcs]
    print(f"\nThe brow bar's turn (degrees), median over the heads; heads softer than KOTOR by {SOFT} degrees or more")
    print("| Build | Sharp turn (within " + f"{2 * SHARP:g} mm) | Broad turn (within {2 * BROAD:g} mm) | Softer than KOTOR, sharp | Sharper than KOTOR by as much |")
    print("|---|---|---|---|---|")
    for lab in labs:
        sh = np.array([rows[h][lab]["sharp"] for h in rows])
        br = np.array([rows[h][lab]["broad"] for h in rows])
        k = np.array([rows[h]["kotor"]["sharp"] for h in rows])
        print(f"| {lab} | {np.nanmedian(sh):.1f} | {np.nanmedian(br):.1f} | {int((sh < k - SOFT).sum())} | {int((sh > k + SOFT).sum())} |")
