"""Median over heads of |our reading - KOTOR's reading| for the chin's profile readings and the outline from below: `chin_read_table.py <kotor chin_k.json> <tag>=<chin json of chin_run.py> ...`"""
import sys, json, numpy as np
K = json.load(open(sys.argv[1])); sets = {a.split("=")[0]: json.load(open(a.split("=")[1])) for a in sys.argv[2:]}
keys = ["chin height", "chin depth", "chin corner angle", "chin projection"]
print(f"{'reading':28s}" + "".join(f"{t:>10s}" for t in sets))
for k in keys:
    print(f"{k:28s}" + "".join(f"{np.nanmedian([abs(S[h]['profile'][k] - K[h]['profile'][k]) for h in K if h in S]):10.2f}" for S in sets.values()))
def below(d, h):
    a = np.array([d[h]["below"]["left"], d[h]["below"]["right"]], float)
    return np.nanmean(a, 0)
print(f"{'outline below, mean over 2-24 mm':28s}" + "".join(f"{np.nanmedian([np.nanmean(np.abs(below(S, h) - below(K, h))) for h in K if h in S]):10.2f}" for S in sets.values()))
