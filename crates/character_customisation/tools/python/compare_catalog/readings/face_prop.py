"""Proportions of the lower face that need no line-up: the height from the eye line down to the nose's base, to the line between the
lips and to the chin's bottom, each divided by the distance between the eyes, on KOTOR's own meshes and on our builds.

The eye line is the mean height of the two eyeball centres: on KOTOR's meshes the eyeballs fitted to KOTOR's openings (link 8's
kballs_rim, as top_eyes.py aims at), on ours the eyeball-centre vertices of the build, which are the eyeballs the page shows. The
distance between the eyes is the distance between those two centres. The other heights are face_place.py's picks on the middle
profile. Heights are read along the head frame's y (mm), the same axis on both meshes, so neither is moved onto the other.

Usage: python -I face_prop.py <out.json> <label=build dir> ...   (KOTOR is read from each head's own mesh)"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from face_place import *

E = json.load(open(need(os.path.join(LF, "hq/lids/data/lid_edges.json"))))["eyes"]
PICKS = ["nose base", "lip line", "chin bottom"]
SHOW = [h for h in ["p_bastilah", "pmhc04", "pmha06"] if h in heads()]


def kotor_eyes(h):
    kb = json.load(open(need(os.path.join(DATA, "top_face_v4_inputs/link8/kballs_rim", f"{h}.json"))))
    return LOCAL(np.array([b["centre"] for b in kb]))


def our_eyes(d, h):
    B = f32(os.path.join(d, f"{h}.bin"))
    return LOCAL(np.array([B[E[k]["eyeball_centre_vertices"]].mean(0) for k in "LR"]))


def props(eyes, L):
    apart = np.linalg.norm(eyes[0] - eyes[1]); y = eyes[:, 1].mean()
    out = {"apart": float(apart)}
    for n in PICKS:
        out[n] = None if L.get(n) is None else float((y - L[n][0]) / apart)
    return out


def main():
    FT = T[SKIN[T].all(1)]
    R = {"kotor": {}}
    for h in heads():
        kv, kf = kotor_mesh(h)
        R["kotor"][h] = props(kotor_eyes(h), landmarks(*profile(kv, kf), kotor_line(h)))
    labs = []
    for arg in sys.argv[2:]:
        lab, d = arg.split("=", 1); labs.append(lab); R[lab] = {}
        for h in heads():
            P = read_dir(d, h)
            R[lab][h] = props(our_eyes(d, h), landmarks(*profile(P, FT), our_line(P)))
    json.dump(R, open(sys.argv[1], "w"), indent=1)
    print("Heights below the eye line, divided by the distance between the eyes. Ours minus KOTOR's, and in brackets the same in mm at the head's own spacing.")
    for lab in ["kotor"] + labs:
        print(f"\n{lab}")
        for h in SHOW:
            r = R[lab][h]; k = R["kotor"][h]
            cells = []
            for n in PICKS:
                if r[n] is None: cells.append(f"{n} unread"); continue
                if lab == "kotor": cells.append(f"{n} {r[n]:.3f}")
                else: cells.append(f"{n} {r[n]:.3f} ({r[n] - k[n]:+.3f}, {(r[n] - k[n]) * k['apart']:+.1f} mm)")
            print(f"  {h:12s} eyes {r['apart']:.1f} mm   " + "   ".join(cells))
        dd = {n: np.array([R[lab][h][n] - R["kotor"][h][n] for h in heads() if R[lab][h][n] is not None and R["kotor"][h][n] is not None]) for n in PICKS}
        val = {n: np.array([R[lab][h][n] for h in heads() if R[lab][h][n] is not None]) for n in PICKS}
        ap = np.array([R[lab][h]["apart"] for h in heads()])
        line = f"  {'median':12s} eyes {np.median(ap):.1f} mm   " + "   ".join(f"{n} {np.median(val[n]):.3f}" for n in PICKS)
        if lab != "kotor":
            line += "\n  ours minus KOTOR's, median (median of the size)  " + "   ".join(f"{n} {np.median(dd[n]):+.3f} ({np.median(np.abs(dd[n])):.3f})" for n in PICKS)
        print(line)


if __name__ == "__main__":
    main()
