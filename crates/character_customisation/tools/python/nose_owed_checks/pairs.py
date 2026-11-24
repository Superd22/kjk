"""Checks 1 and 2: pair corners and the middle of each half of the range.
python pairs.py fields <out dir>   the movement field of every slider at each end (all 57 heads at once)
python pairs.py corners <out dir>  every pair of sliders at its four corners, on three heads each; writes pairs.json
python pairs.py singles <out dir>  every slider at each end alone on all 57 heads (the baseline that tells which slider of a pair caused a fault); writes singles.json
python pairs.py travel <out dir>   every slider at a quarter and at three quarters of its range, on three heads each; writes travel.json
"""
import sys, json, itertools, time, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib

cmd, out = sys.argv[1], sys.argv[2]
S, P = lib.load(); names = lib.names_of(P)
pre = lib.dump(P, "preset", out)
R = lib.Reader(pre, out + "/kotor_prof.npz")
T = R.T
H = len(lib.HEADS)


def read_all(tests, tag):
    """tests: list of (head index, {slider: value}) . Builds them 57 at a time (the same head cannot be set twice in a dump)."""
    res = [None] * len(tests); todo = list(range(len(tests))); k = 0
    while todo:
        batch, used, rest = [], set(), []
        for t in todo:
            (rest if tests[t][0] in used else batch).append(t); used.add(tests[t][0])
        page = lib.make_page(P, {lib.HEADS[tests[t][0]]: tests[t][1] for t in batch})
        E = lib.dump(page, f"{tag}_{k}", out); k += 1
        for t in batch: res[t] = R.read(E[tests[t][0]], tests[t][0])
        todo = rest
    return res


if cmd == "fields":
    # per slider and end, the median over the 57 heads of the distance each vertex moves
    F = {}
    for n in names:
        for e in ("low", "high"):
            page = lib.make_page(P, {h: {n: S[n][e]} for h in lib.HEADS})
            E = lib.dump(page, "field", out)
            F[f"{n}|{e}"] = np.median(np.linalg.norm(E - pre, axis=2), axis=0)
        print(n, flush=True)
    np.savez(out + "/fields.npz", names=np.array(list(F)), f=np.array(list(F.values())))

elif cmd == "corners":
    Fz = np.load(out + "/fields.npz"); fld = dict(zip(Fz["names"], Fz["f"]))
    skin = np.unique(T)
    wt = {n: np.maximum(fld[f"{n}|low"], fld[f"{n}|high"])[skin] for n in names}
    mx = {n: wt[n].max() for n in names}
    pairs = list(itertools.combinations(names, 2)); tests, meta = [], []
    for p, (a, b) in enumerate(pairs):
        ov = float(np.minimum(wt[a] / mx[a], wt[b] / mx[b]).sum())
        for c, (ea, eb) in enumerate(itertools.product(("low", "high"), repeat=2)):
            for r in range(3):
                i = (p * 7 + c * 13 + r * 19 + 3 * p * c) % H
                tests.append((i, {a: S[a][ea], b: S[b][eb]})); meta.append((a, b, ea, eb, ov))
    t0 = time.time(); res = read_all(tests, "pair"); print("read", len(res), "in", time.time() - t0)
    for r, m in zip(res, meta): r.update(a=m[0], b=m[1], ea=m[2], eb=m[3], overlap=m[4])
    json.dump(res, open(out + "/pairs.json", "w"))

elif cmd == "singles":
    tests, meta = [], []
    for k in range(len(names) * 2):
        for i in range(H):
            n, e = names[((i + k) % (len(names) * 2)) // 2], ("low", "high")[((i + k) % (len(names) * 2)) % 2]
            tests.append((i, {n: S[n][e]})); meta.append((n, e))
    res = read_all(tests, "single")
    for r, m in zip(res, meta): r.update(slider=m[0], end=m[1])
    json.dump(res, open(out + "/singles.json", "w"))

elif cmd == "travel":
    tests, meta = [], []
    for s, n in enumerate(names):
        lo, hi = S[n]["low"], S[n]["high"]
        for q, f in (("quarter", 0.25), ("three quarters", 0.75)):
            for r in range(3):
                i = (s * 5 + (f > .5) * 11 + r * 19) % H
                tests.append((i, {n: lo + f * (hi - lo)})); meta.append((n, q))
    res = read_all(tests, "travel")
    for r, m in zip(res, meta): r.update(slider=m[0], where=m[1])
    json.dump(res, open(out + "/travel.json", "w"))
