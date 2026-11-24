"""Check 3, symmetry at the ends (proposal v4, section 10, test 8). Every slider at each end of its range on three heads, with every other
slider at the head's preset. Each build's tip (and the whole nose) is read for its left-to-right difference with asym2.py's reading: the
depth is mirrored about its best vertical line and the 95th percentile of the difference over the tip is the head's value.
python sym.py <out dir>   writes sym.json"""
import sys, json, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib, readings as rd, pics
out = sys.argv[1]
S, P = lib.load(); names = lib.names_of(P)
T, _, _ = lib.skin_triangles(4750)
H = len(lib.HEADS)
tests = [(n, e) for n in names for e in ("low", "high")]
rows = []
pre = lib.dump(P, "preset", out)
pre_t = [rd.asym(rd.tip_depth(pre[i], T)) for i in range(H)]; pre_w = [rd.asym(rd.tip_depth(pre[i], T), wide=True) for i in range(H)]
for r in range(3):
    page = json.loads(json.dumps(P)); key = {}
    tt = {}
    for i, h in enumerate(lib.HEADS):
        j = (i + 19 * r) % H
        if j < len(tests): tt[h] = {tests[j][0]: S[tests[j][0]][tests[j][1]]}; key[i] = tests[j]
    E = lib.dump(lib.make_page(P, tt), f"sym_{r}", out)
    for i, (n, e) in key.items():
        t, w = rd.asym(rd.tip_depth(E[i], T)), rd.asym(rd.tip_depth(E[i], T), wide=True)
        rows.append({"head": lib.HEADS[i], "slider": n, "end": e, "tip": t[0], "tip_med": t[1], "nose": w[0], "preset_tip": pre_t[i][0], "preset_nose": pre_w[i][0]})
json.dump(rows, open(out + "/sym.json", "w"))
