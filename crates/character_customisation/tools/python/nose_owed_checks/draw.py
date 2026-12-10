"""Draws the worst tests of a result file: per test one row with the preset and the test from the front, turned and from below, in viewer 2's
light with no paint and no hair.
python draw.py <results.json> <pairs|travel|sym> <out.png> <how many> <work dir> [offset]"""
import sys, json
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib, pics
from concurrent.futures import ProcessPoolExecutor

BOX = (-32, 32, -62, 6)
T = lib.skin_triangles(4750)[0]


def one(j):
    if len(j) == 3: return pics.picture(j[0], T, "front", box=j[2], st=0.08, width=170)
    return pics.picture(j[0], T, j[1], box=BOX, st=0.25, width=170)


def severity(x):
    if "pairsev" in x: return x["pairsev"]
    return x["crease"] + 20 * x["turned"] + 80 * max(x["kinks"], 0)


def pair_note(x):
    if "sa" not in x: return ""
    return f" (alone: {x['a']} turned {x['sa']['turned']} crease +{x['sa']['crease']:.0f}; {x['b']} turned {x['sb']['turned']} crease +{x['sb']['crease']:.0f})"


def main():
    res, kind, out, n, work = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
    off = int(sys.argv[6]) if len(sys.argv) > 6 else 0
    S, P = lib.load()
    rows = json.load(open(res))

    def setting(x):
        if kind == "pairs": return {x["a"]: S[x["a"]][x["ea"]], x["b"]: S[x["b"]][x["eb"]]}
        if kind == "sym": return {x["slider"]: S[x["slider"]][x["end"]]}
        f = 0.25 if x["where"] == "quarter" else 0.75
        return {x["slider"]: S[x["slider"]]["low"] + f * (S[x["slider"]]["high"] - S[x["slider"]]["low"])}

    def label(x):
        if kind == "pairs": return f"{x['a']} {x['ea']} + {x['b']} {x['eb']} on {x['head']}"
        if kind == "sym": return f"{x['slider']} {x['end']} on {x['head']}"
        return f"{x['slider']} at {x['where']} of its range on {x['head']}"

    pick = sorted(rows, key=lambda x: -(severity(x) if kind != "sym" else x["tip"]))[off:off + n]
    pre = lib.dump(P, "preset", work)
    builds = [None] * len(pick); todo = list(range(len(pick))); k = 0
    while todo:
        batch, used, rest = [], set(), []
        for t in todo: (rest if pick[t]["head"] in used else batch).append(t); used.add(pick[t]["head"])
        E = lib.dump(lib.make_page(P, {pick[t]["head"]: setting(pick[t]) for t in batch}), f"draw_{k}", work); k += 1
        for t in batch: builds[t] = E[lib.HEADS.index(pick[t]["head"])]
        todo = rest
    jobs = []
    for x, E in zip(pick, builds):
        i = lib.HEADS.index(x["head"])
        for v in ("front", "turned", "below"): jobs += [(pre[i], v), (E, v)]
        if kind != "sym":
            cx, cy = x["crease_at"][0], x["crease_at"][1]; cb = (cx - 8, cx + 8, cy - 8.4, cy + 8.4)
            jobs += [(pre[i], "front", cb), (E, "front", cb)]
    with ProcessPoolExecutor(8) as ex: ims = list(ex.map(one, jobs))
    w = 6 if kind == "sym" else 8
    rows_im = [ims[w * r:w * r + w] for r in range(len(pick))]
    if kind == "sym": labs = [f"{label(x)}" + (f"   tip left-right difference {x['tip']:.2f} mm (preset {x['preset_tip']:.2f})" if x["tip"] else "") + "   (preset, test; front, turned, below)" for x in pick]
    else: labs = [f"{label(x)}   new turned {x['turned']}, crease +{x['crease']:.0f} deg, kinks {x['kinks']:+.2f}{pair_note(x)}, crease at x {x['crease_at'][0]}, y {x['crease_at'][1]}   (preset, test; front, turned, below, close-up of the crease)" for x in pick]
    pics.sheet(rows_im, labs, out)
    print("\n".join(labs))


if __name__ == "__main__":
    main()
