"""The lower lip's fullness, read in profiles across the mouth (David's fault a, 2026-11-27: "the lips are still wrong, especially the plump
of the lower one"; Bastila "a bit wrong", Female B4 "totally wrong" at three quarters and from the side).

What a person sees when it fails: the lower lip is flatter or fuller than KOTOR's. From the side and at three quarters, KOTOR's lower lip is
a round roll standing out of the line from the slit to the fold over the chin; ours lies closer to that line.

mouth_lowlip.py (reading 55, branch mh-mouth) measures this as "round" but never scores it: its score counts a lip too tall, too far
forward, a drop too steep and a fold too shallow, all faults of a lip that is too big. This reading scores the other way too.
On profiles at 0, 5 and 10 mm from the middle on each side (the front-most skin over a band 2.5 mm wide, face_place.profile), on KOTOR's own
mesh and on ours, with mouth_lowlip.measure:
- fullness ("round"): how far the lower lip stands in front of the straight line from the line between the lips to the fold over the chin;
- depth: how far the fold lies behind the lower lip's crest.
A column where no lower lip crest is found on our head while KOTOR has one reads as fullness 0 (the lip is flat there).
Per head the reading is the mean |ours - KOTOR's| fullness over the five columns, with the signed mean ("flatter" or "fuller").
Marks (marks.py): "off" is the gap from that KOTOR head to its nearest other KOTOR head (at least 1 mm); "broken" is the median gap between
any two KOTOR heads. KOTOR's noise is its columns on the left against the same columns on the right.

Usage: python -I lowlip_full.py <label=build dir> ...   env OUT (json), PROOF=1"""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.path.join(WT, "mh-mouth", "crates/character_customisation/tools/python/makehuman_test"))
import mouth_lowlip as ML
from mouth_lib import *
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import broken_marks

CAT = os.path.join(DATA, "catalog")
XS = (-10.0, -5.0, 0.0, 5.0, 10.0)
KLIPS = os.path.join(DATA, "makehuman_test/mouth/values/lips_kotor.json")


def columns(v, f, line):
    out = {}
    for x in XS:
        m = ML.measure(*ML.prof(v, f, x), line(x))
        out[str(x)] = None if m is None else {"round": m["round"], "depth": m["depth"]}
    return out


def full(c):
    return np.array([np.nan if c[str(x)] is None else c[str(x)]["round"] for x in XS])


NOFOLD = 2.0


def kfull(c):
    """KOTOR's fullness, leaving out a column whose fold lies less than NOFOLD mm behind the lower lip's crest. On comm_b_f, old_b_f,
    pfha06 and pfhb04 (one or two columns each) the fold landmark lands on a dent 0 to 0.5 mm behind the crest, where KOTOR's lip and chin
    form one flat front, while the same head's other columns read 5 to 14 mm deep: pfhb04 read 1.8, 1.1, 9.3, 9.5 and 0.6 mm."""
    return np.array([np.nan if c[str(x)] is None or c[str(x)]["depth"] < NOFOLD else c[str(x)]["round"] for x in XS])


def gap(a, b, flat_missing=False):
    """Mean |a - b| and the signed mean over the columns both read. With flat_missing, a column a misses while b reads counts as 0."""
    a = a.copy()
    if flat_missing:
        a[np.isnan(a) & ~np.isnan(b)] = 0.0
    m = ~np.isnan(a) & ~np.isnan(b)
    if m.sum() < 2:  # pfhb04 keeps only its two middle columns of KOTOR (kfull)
        return None, None
    return float(np.abs(a[m] - b[m]).mean()), float((a[m] - b[m]).mean())


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "lowlip_full_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    kl = lips(KLIPS)
    K = {}
    for h in names:
        if not kl.get(h):
            continue
        kv, kf = kotor_mesh(h)
        K[h] = columns(kv, kf, lambda x: ML.kline(kl[h], x))
    F = {h: kfull(K[h]) for h in K}
    marks, noise, pairs = {}, {}, []
    for h in K:
        v = [gap(F[h], F[o])[0] for o in K if o != h]
        v = [x for x in v if x is not None]
        pairs += v
        marks[h] = max(1.0, min(v)) if v else None
        a = F[h]
        noise[h] = None if np.isnan(a[[0, 1, 3, 4]]).any() else float(np.abs(a[[0, 1]] - a[[4, 3]]).mean())
    out = {"columns": K, "marks": marks, "noise": noise, "broken": broken_marks({"fullness": pairs})["fullness"]}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)
    if os.environ.get("PROOF"):
        nz = [x for x in K["noise"].values() if x is not None]
        mk = [x for x in K["marks"].values() if x is not None]
        print(f"KOTOR: fullness median {np.nanmedian([kfull(c)[2] for c in K['columns'].values()]):.2f} mm in the middle; left against right "
              f"{np.median(nz):.2f} mm (90th percentile {np.percentile(nz, 90):.2f}); off mark median {np.median(mk):.2f} mm; broken mark {K['broken']:.2f} mm")
    out = {"kotor_mark": K["marks"], "broken_mark": K["broken"]}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        R, flags, broken = {}, {}, {}
        for h in names:
            if h not in K["columns"]:
                continue
            P = read_dir(d, h)
            c = columns(P, ML.FT, lambda x: ML.oline(P, x))
            g, s = gap(full(c), kfull(K["columns"][h]), flat_missing=True)
            r = {"columns": c, "gap": g, "signed": s, "flags": [], "broken": []}
            if g is not None:
                way = "flatter" if s < 0 else "fuller"
                if K["marks"][h] is not None and g > K["marks"][h]:
                    r["flags"].append(f"fullness {g:.1f} mm {way} (mark {K['marks'][h]:.1f})")
                if g > K["broken"]:
                    r["broken"].append(f"fullness {g:.1f} mm {way} (broken mark {K['broken']:.1f})")
            R[h] = r
            if r["flags"]:
                flags[h] = r["flags"]
            if r["broken"]:
                broken[h] = r["broken"]
        out[lab] = R
        v = [R[h]["gap"] for h in R if R[h]["gap"] is not None]
        sv = [R[h]["signed"] for h in R if R[h]["signed"] is not None]
        out[lab + "/summary"] = {"fullness": {"median": float(np.median(v)), "off": len(flags), "broken": len(broken)}}
        print(f"{lab}: fullness gap median {np.median(v):.2f} mm, signed median {np.median(sv):+.2f} mm (negative: flatter than KOTOR)")
        print(f"  {len(broken)} heads broken: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in sorted(broken.items(), key=lambda t: -R[t[0]]['gap'])))
        print(f"  {len(flags)} heads flagged: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in flags.items()))
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()
