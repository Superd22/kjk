"""Check 5, variety (proposal v4, section 11.3). Samples heads inside the slider ranges, reads them with the fault readings, and draws 20 of
them on one sheet next to a sheet of the 57 KOTOR noses.
Three groups of 57 samples each, one sample per head's own starting shape:
  mix      each slider takes its value from a randomly chosen KOTOR head's own preset, so every value is inside KOTOR's spread and the
           combination is new
  range    each slider is drawn uniformly from the middle 80% of its range
  corners  each slider is set 75% of the way from the middle to a randomly chosen end of its range
The sheet shows 7 samples of mix, 7 of range and 6 of corners, taken in the order the random generator gives them, not picked by their faults.
python variety.py <out dir>"""
import sys, os, json, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib, pics, readings as rd
from concurrent.futures import ProcessPoolExecutor

BOX = (-32, 32, -62, 6)
T = lib.skin_triangles(4750)[0]


def cell(a):
    V, F = a
    return [pics.picture(V, F, v, box=BOX, st=0.25, width=170) for v in ("front", "turned")]


def draw_cells(items, cols, out, title):
    """items: (label, V, F). Each cell is the front and the turned view side by side."""
    with ProcessPoolExecutor(8) as ex: ims = list(ex.map(cell, [(V, F) for _, V, F in items]))
    from PIL import Image, ImageDraw
    w, h = ims[0][0].size; rows = (len(items) + cols - 1) // cols
    im = Image.new("RGB", (cols * (2 * w + 8), rows * (h + 18) + 20), "white"); d = ImageDraw.Draw(im); d.text((3, 3), title, fill="black")
    for k, ((lab, _, _), pr) in enumerate(zip(items, ims)):
        x, y = (k % cols) * (2 * w + 8), 20 + (k // cols) * (h + 18)
        d.text((x + 2, y + 2), lab, fill="black"); im.paste(pr[0], (x, y + 16)); im.paste(pr[1], (x + w, y + 16))
    im.save(out)


def main():
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    S, P = lib.load(); names = lib.names_of(P); rng = np.random.default_rng(2026_11_24)
    lo = np.array([S[n]["low"] for n in names]); hi = np.array([S[n]["high"] for n in names])
    presets = np.array([lib.head_values(P, h) for h in lib.HEADS])
    groups = {}
    groups["mix"] = np.array([[presets[rng.integers(57), j] for j in range(len(names))] for _ in range(57)])
    groups["range"] = lo + (0.1 + 0.8 * rng.random((57, len(names)))) * (hi - lo)
    mid = (lo + hi) / 2
    groups["corners"] = mid + 0.75 * rng.choice([-1, 1], (57, len(names))) * np.where(rng.random((57, len(names))) < 0.5, 1, 1) * (hi - lo) / 2
    cache = out; stats = {}; builds = {}
    for g, V in groups.items():
        page = json.loads(json.dumps(P)); c = str(P["counts"][-1])
        for i, e in enumerate(page["heads"]): e["solved"]["full"]["counts"][c]["values"] = list(map(float, V[lib.HEADS.index(e["name"])]))
        D = lib.dump(page, f"variety_{g}", out); builds[g] = D
        np.save(f"{out}/variety_{g}_values.npy", V)
        r = rd.read_all(D, out)
        stats[g] = {k: r[k].tolist() for k in ("kinks", "trough", "turned", "brow", "asym")}
        print(g, {k: (float(np.median(r[k])), float(np.max(r[k]))) for k in ("kinks", "trough", "turned", "brow", "asym")}, flush=True)
    json.dump(stats, open(f"{out}/variety.json", "w"))
    picks = {"mix": 7, "range": 7, "corners": 6}; items = []; chosen = {}
    for g, n in picks.items():
        idx = sorted(rng.choice(57, n, replace=False)); chosen[g] = [int(i) for i in idx]
        for i in idx:
            s = stats[g]; items.append((f"{g}, head {lib.HEADS[i]}: kinks {s['kinks'][i]:.2f} trough {s['trough'][i]:.2f} turned {s['turned'][i]}", builds[g][i], T))
    json.dump(chosen, open(f"{out}/variety_chosen.json", "w"))
    draw_cells(items, 4, f"{out}/variety_samples.png", "20 samples inside the ranges (front and three-quarter), viewer 2's In game light, no hair, no paint")
    K = []
    for i, h in enumerate(lib.HEADS):
        v, f = rd.lib.kotor_obj(f"{lib.KOTOR_RAW}/{h}_kotor.obj"); K.append((h, v, f))
    draw_cells(K, 4, f"{out}/variety_kotor.png", "the 57 KOTOR noses (front and three-quarter), viewer 2's In game light, no hair, no paint")


if __name__ == "__main__":
    main()
