"""The skull's solve guard: each head takes its values from the weakest hold at which its build turns no triangle and raises no crease by
more than 45 degrees (skull_faults.py), or, if none passes, from the strength with the fewest faults.

Usage: python -I skull_guard.py <out values.json> <run dir>:<faults.json> ...   (runs from the weakest hold to the strongest)"""
import json, sys

out_f, runs = sys.argv[1], [a.split(":") for a in sys.argv[2:]]
V = [json.load(open(f"{r}/v_sol.json")) for r, _ in runs]
F = [json.load(open(f)) for _, f in runs]
pick, vals = {}, {}
for h in V[0]:
    score = [(sum(x["turned"] for x in f[h].values()), sum(x["crease"] > 45 for x in f[h].values())) for f in F]
    ok = [k for k, s in enumerate(score) if s == (0, 0)]
    k = ok[0] if ok else min(range(len(score)), key=lambda k: score[k])
    pick[h] = k; vals[h] = V[k][h]
json.dump(vals, open(out_f, "w"))
print("heads per strength: " + ", ".join(f"{runs[k][0].rsplit('/', 1)[-1]} {sum(p == k for p in pick.values())}" for k in range(len(runs))))
print("taking a stronger hold: " + ", ".join(f"{h} ({runs[k][0].rsplit('/', 1)[-1]})" for h, k in pick.items() if k))
