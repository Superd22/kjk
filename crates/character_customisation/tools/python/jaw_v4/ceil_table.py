"""The gap to KOTOR of each scored mesh of one head, reading by reading: `ceil_table.py <score folder> <name> ...`, with kotor.json in
the folder. Side readings are the mean of the two sides. The last column is the median KOTOR noise of each reading, from the link 4
proofs, for scale."""
import sys, json, numpy as np

F = sys.argv[1]; names = sys.argv[2:]
K = json.load(open(f"{F}/kotor.json"))
NOISE = {"jaw edge turn": 3.3, "jaw edge sharp": 4.3, "back edge turn": None, "back edge sharp": 4.6, "seam turn": 3.8, "seam sharp": 3.6,
         "seam height": 1.35, "seam depth": 2.2, "jaw corner 25": 5.75, "jaw line height": 0.66, "jaw half-width": None,
         "jaw outline below": None, "chin outline below": 0.69, "chin height": 0.07, "chin depth": 0.2, "chin projection": 0.05,
         "chin corner angle": 0.64, "underside slope": 0.16, "underside length": 0.19, "throat angle": 0.22}


def readings(r):
    side = lambda f: np.array([f(r["left"]), f(r["right"])], float)
    o = {}
    for key, k in (("edge", "jaw edge"), ("back", "back edge"), ("seam", "seam")):
        for c, w in ((0, "turn"), (1, "sharp")):
            o[f"{k} {w}"] = side(lambda s: np.array(s[key])[:, c]).mean(0)
    for c, w in ((0, "height"), (1, "depth")):
        o[f"seam {w}"] = side(lambda s: np.array(s["seam path"])[:, c]).mean(0)
    o["jaw corner 25"] = side(lambda s: [s["corner25"]]).mean(0)
    sl = side(lambda s: np.array(s["slices"]))
    o["jaw line height"] = sl[:, :, 1].mean(0)
    o["jaw half-width"] = sl[:, :, 0].mean(0)
    o["jaw outline below"] = o["jaw half-width"] - o["jaw half-width"][0]
    o["chin outline below"] = side(lambda s: s["below"]).mean(0)
    for k, x in r["chin"].items(): o[k] = np.array([x], float)
    return o


k = readings(K)
rows = {n: readings(json.load(open(f"{F}/{n}.json"))) for n in names}
print(f"{'reading':20s} {'kotor':>8s} " + " ".join(f"{n[:11]:>11s}" for n in names) + "   noise")
for key in NOISE:
    km = np.nanmean(k[key])
    gaps = [np.nanmean(np.abs(rows[n][key] - k[key])) for n in names]
    print(f"{key:20s} {km:8.1f} " + " ".join(f"{g:11.2f}" for g in gaps) + f"   {NOISE[key] if NOISE[key] else ''}")
print(f"{'(mean value)':20s}")
for key in ("jaw edge sharp", "back edge sharp", "seam sharp", "jaw edge turn", "seam turn"):
    print(f"{key:20s} {np.nanmean(k[key]):8.1f} " + " ".join(f"{np.nanmean(rows[n][key]):11.1f}" for n in names))
