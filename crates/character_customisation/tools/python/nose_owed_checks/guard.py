"""Check 4, the three-part guard of proposal v4 section 11.2: the validated nose against the previous accepted version (the rebuild), head by
head. python guard.py <readings of the candidate .npz> <readings of the accepted version .npz> <out.json>
Every reading is read so that a higher value is worse. A head is worse on a reading when it rises by more than the reading's wobble."""
import sys, json, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib

# name: (wobble, pass marks that count as a crossing, what it reads)
READINGS = {
    "kinks": (0.01, [0.38, 0.24], "root-top kinks"),
    "trough": (0.04, [0.15, 0.178], "mesh trough of the root"),
    "turned": (0.5, [0.5], "turned triangles in the nose"),
    "brow": (0.1, [0.5], "brow shift in mm"),
    "shade": (None, [], "nose shading against its own KOTOR nose, degrees"),
    "rank": (0.5, [3.5], "rank of its own KOTOR nose"),
    "asym": (0.3, [0.8], "tip left-to-right difference in mm"),
    "place": (None, [], "nose place gap in mm"),
    "gap": (None, [], "nose shape gap in mm"),
}


def main():
    new, old = np.load(sys.argv[1]), np.load(sys.argv[2])
    wb = json.load(open(sys.argv[4]))
    heads = lib.HEADS; res = {"readings": {}}; worse_on = {h: [] for h in heads}
    print(f"{'reading':8s} {'median old':>10s} {'median new':>10s} {'band':>6s} {'wobble':>6s} {'crossings worse':>15s} {'crossings better':>16s} {'worse':>5s} {'better':>6s}")
    for k, (wob, marks, what) in READINGS.items():
        wob = wb[k] if wob is None else wob
        o, n = old[k].astype(float), new[k].astype(float)
        band = np.percentile(o, 90) - np.percentile(o, 10)
        d = n - o; worse = d > wob; better = d < -wob
        cw = sorted({h for m in marks for h, a, b in zip(heads, o, n) if a <= m < b}); cb = sorted({h for m in marks for h, a, b in zip(heads, o, n) if b <= m < a})
        for h, w in zip(heads, worse):
            if w: worse_on[h].append(k)
        moved = abs(np.median(n) - np.median(o))
        res["readings"][k] = {"what": what, "median_old": float(np.median(o)), "median_new": float(np.median(n)), "band": float(band), "wobble": wob,
                              "crossings_worse": cw, "crossings_better": cb, "heads_worse": [h for h, w in zip(heads, worse) if w],
                              "heads_better": int(better.sum()), "median_moved_over_tenth_band": bool(moved > band / 10), "more_than_five_worse": bool(worse.sum() > 5),
                              "worst": [(heads[i], float(d[i])) for i in np.argsort(-d)[:5]]}
        print(f"{k:8s} {np.median(o):10.3f} {np.median(n):10.3f} {band:6.3f} {wob:6.2f} {len(cw):15d} {len(cb):16d} {worse.sum():5d} {better.sum():6d}"
              + ("  MEDIAN MOVED" if moved > band / 10 else "") + ("  >5 WORSE" if worse.sum() > 5 else ""))
    three = {h: v for h, v in worse_on.items() if len(v) >= 3}
    res["worse_on_three_or_more"] = three
    print("heads worse on three or more readings:", three)
    json.dump(res, open(sys.argv[3], "w"), indent=1)


if __name__ == "__main__":
    main()
