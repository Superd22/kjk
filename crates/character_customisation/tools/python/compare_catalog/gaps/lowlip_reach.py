"""The lower lip's forward reach against the upper lip's (David on viewer 2 with ma32, 2026-11-27: Bastila's lower lip "looks too
'forward'").

What a person sees when it fails: from the side, the lower lip stands out about as far as the upper lip, or further, where KOTOR's sits
tucked behind it. The reverse is a lower lip sunk too far behind the upper lip.

Reading 120 (lowlip_full.py) reads the lower lip's roll against the line from the slit to the fold over the chin, so it does not see a lip
that is round enough but stands too far forward. The slider "Lower lip fullness" of ma32 made the lip round by pushing it and the skin
under it forward by about 2.5 mm, and reading 120 rewarded that.
On profiles at 0, 5 and 10 mm from the middle on each side (the front-most skin over a band 2.5 mm wide, face_place.profile), on KOTOR's
own mesh and on ours, mouth_lowlip.measure gives the "set back": how far the lower lip's crest stands behind the upper lip's crest. Per head
the reading is the mean of ours minus KOTOR's over the columns both read (at least two). Below 0 our lower lip stands too far forward.
Marks (marks.py): "off" is the gap from that KOTOR head to its nearest other KOTOR head (at least 1 mm); "broken" is the median gap between
any two KOTOR heads (1.2 mm). KOTOR's own left columns against its right columns differ by 0.13 mm at the median (0.51 mm at the 90th
percentile).

Usage: python -I lowlip_reach.py <label=build dir> ...   env OUT (json), PROOF=1"""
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
        try:
            m = ML.measure(*ML.prof(v, f, x), line(x))
        except ValueError:
            m = None
        out[str(x)] = None if m is None else m["set back"]
    return out


def gap(a, b):
    """The mean of a - b over the columns both read, or None under two."""
    d = [a[x] - b[x] for x in a if a[x] is not None and b.get(x) is not None]
    return float(np.mean(d)) if len(d) >= 2 else None


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "lowlip_reach_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    kl = lips(KLIPS)
    K = {}
    for h in names:
        if not kl.get(h):
            continue
        kv, kf = kotor_mesh(h)
        K[h] = columns(kv, kf, lambda x: ML.kline(kl[h], x))
    marks, noise, pairs = {}, {}, []
    for h in K:
        v = [abs(g) for o in K if o != h for g in [gap(K[h], K[o])] if g is not None]
        pairs += v
        marks[h] = max(1.0, min(v)) if v else None
        side = lambda s: [K[h][str(s * x)] for x in (5.0, 10.0) if K[h][str(s * x)] is not None]
        noise[h] = abs(np.mean(side(1)) - np.mean(side(-1))) if side(1) and side(-1) else None
    out = {"columns": K, "marks": marks, "noise": noise, "broken": broken_marks({"reach": pairs})["reach"]}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)
    if os.environ.get("PROOF"):
        nz = [x for x in K["noise"].values() if x is not None]
        mk = [x for x in K["marks"].values() if x is not None]
        print(f"KOTOR: left half against right {np.median(nz):.2f} mm (90th percentile {np.percentile(nz, 90):.2f}); off mark median "
              f"{np.median(mk):.2f} mm; broken mark {K['broken']:.2f} mm")
    out = {"kotor_mark": K["marks"], "broken_mark": K["broken"]}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        R, flags, broken = {}, {}, {}
        for h in names:
            if h not in K["columns"]:
                continue
            P = read_dir(d, h)
            c = columns(P, ML.FT, lambda x: ML.oline(P, x))
            g = gap(c, K["columns"][h])
            r = {"columns": c, "signed": g, "flags": [], "broken": []}
            if g is not None:
                way = "too far forward" if g < 0 else "too far back"
                if K["marks"][h] is not None and abs(g) > K["marks"][h]:
                    r["flags"].append(f"lower lip {abs(g):.1f} mm {way} (mark {K['marks'][h]:.1f})")
                if abs(g) > K["broken"]:
                    r["broken"].append(f"lower lip {abs(g):.1f} mm {way} (broken mark {K['broken']:.1f})")
            R[h] = r
            if r["flags"]:
                flags[h] = r["flags"]
            if r["broken"]:
                broken[h] = r["broken"]
        out[lab] = R
        sv = [R[h]["signed"] for h in R if R[h]["signed"] is not None]
        out[lab + "/summary"] = {"reach": {"median": float(np.median(np.abs(sv))), "off": len(flags), "broken": len(broken)}}
        print(f"{lab}: reach gap median {np.median(np.abs(sv)):.2f} mm, signed median {np.median(sv):+.2f} mm (negative: too far forward)")
        print(f"  {len(broken)} heads broken: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in sorted(broken.items(), key=lambda t: R[t[0]]['signed'])))
        print(f"  {len(flags)} heads flagged: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in flags.items()))
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()
