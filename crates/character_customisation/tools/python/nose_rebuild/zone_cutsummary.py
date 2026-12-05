"""Summary of zone_cutscore.py's output: per part, KOTOR's wobble and spread for each reading, and per build the medians, where the
named heads rank and the worst heads. python zone_cutsummary.py <cuts.npz> [head,head,...]"""
import sys, numpy as np
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from zone_cutscore import PARTS

d = np.load(sys.argv[1]); H = list(d["heads"]); xs = d["xs"]
named = sys.argv[2].split(",") if len(sys.argv) > 2 else ["pmha04", "old_a_m", "n_terenaadareh", "p_bastilah"]
game = [i for i in range(len(H)) if not H[i].startswith("mod_")]
builds = [k for k in d.files if k not in ("heads", "xs", "split", "kotor_wobble", "kotor_spread")]


def agg(A, cols, part):
    return np.c_[np.nanmean(A[:, cols, part, 0], 1), np.nanmean(A[:, cols, part, 1], 1), np.nansum(A[:, cols, part, 2], 1)]


for part, pn in enumerate(PARTS):
    w, s = agg(d["kotor_wobble"][game], xs >= 0, part), agg(d["kotor_spread"], xs >= 0, part)
    print(f"{pn}: " + " | ".join(f"{n} wobble {np.nanmedian(w[:, j]):.2f} spread {np.nanmedian(s[:, j]):.2f}" for j, n in enumerate(("place", "shape", "kinks"))))
    for b in builds:
        A = agg(d[b], np.ones(len(xs), bool), part)
        rk = lambda j, h: int((A[:, j] > A[H.index(h), j]).sum()) + 1
        print(f"  {b:8s} medians place {np.nanmedian(A[:, 0]):.2f} shape {np.nanmedian(A[:, 1]):.2f} kinks {np.nanmedian(A[:, 2]):.2f}; kink ranks "
              + " ".join(f"{h} #{rk(2, h)}" for h in named) + " | worst kinks: " + ", ".join(f"{H[i]} {A[i, 2]:.2f}" for i in np.argsort(-A[:, 2])[:6]))
