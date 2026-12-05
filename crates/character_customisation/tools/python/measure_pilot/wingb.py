"""Bend matcher on the wing slices (breaks.py's reading). A break is real on its own head when the outline, smoothed by COARSE mm more,
still turns the same way by at least half as much within 0.05 of the way along. Readings per side: KOTOR's real breaks missing in ours,
misplaced (more than 0.08 of the way out, or under half or over twice the turn), and our extra real breaks.
python -I wingb.py <slices.json> <level> <out.json>"""
import sys, os, json, numpy as np
sys.path.insert(0, os.path.expanduser("~/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_slices"))
from scipy.ndimage import gaussian_filter1d
import breaks as B
COARSE = float(os.environ.get("COARSE", 1.0))
NEAR = 0.12


def smooth(h, s):
    p, _ = B.resample(h)
    if len(p) < 10: return h
    return np.c_[gaussian_filter1d(p[:, 0], s / B.STEP, mode="nearest"), gaussian_filter1d(p[:, 1], s / B.STEP, mode="nearest")].tolist()


def real(h):
    fine = B.breaks(h)
    old = B.TURN; B.TURN = 0.5 * old
    coarse = B.breaks(smooth(h, COARSE)); B.TURN = old
    return [b for b in fine if any(np.sign(c[1]) == np.sign(b[1]) and abs(c[1]) >= 0.5 * abs(b[1]) and abs(c[0] - b[0]) <= 0.05 for c in coarse)]


def match(kb, ob):
    miss = mis = extra = 0; used = set(); notes = []
    for f, t, _ in kb:
        c = [(abs(g - f), i, g, u) for i, (g, u, _) in enumerate(ob) if np.sign(u) == np.sign(t) and abs(g - f) <= NEAR and i not in used]
        if not c: miss += 1; notes.append(("missing", round(f, 2), round(t))); continue
        _, i, g, u = min(c); used.add(i)
        if abs(g - f) > 0.08 or not 0.5 <= abs(u) / abs(t) <= 2: mis += 1; notes.append(("misplaced", round(f, 2), round(t), round(g, 2), round(u)))
    for i, (g, u, _) in enumerate(ob):
        if i not in used and not any(np.sign(t) == np.sign(u) and abs(f - g) <= NEAR for f, t, _ in kb): extra += 1; notes.append(("extra", round(g, 2), round(u)))
    return miss, mis, extra, notes


d = json.load(open(sys.argv[1])); key = sys.argv[2]
out = {}
for h, H in d["heads"].items():
    try:
        ko = H["kotor"]["slices"][key]["outline"]
    except KeyError:
        continue
    r = {"mod": H["mod"]}
    K = [real(B.half(ko, s)) for s in (0, 1)]
    r["kotor_real"] = [len(k) for k in K]
    r["kotor_corners"] = K
    r["mirror"] = match(K[0], K[1])[:3]
    for b in ("live", "rebuilt"):
        try:
            o = H[b]["slices"][key]["outline"]
        except KeyError:
            continue
        O = [real(B.half(o, s)) for s in (0, 1)]
        ms = [match(K[s], O[s]) for s in (0, 1)]
        r[b] = {"real": [len(x) for x in O], "missing": sum(m[0] for m in ms), "misplaced": sum(m[1] for m in ms), "extra": sum(m[2] for m in ms), "notes": [m[3] for m in ms]}
    out[h] = r
json.dump(out, open(sys.argv[3], "w"))
game = [h for h in out if not out[h]["mod"]]
import statistics as st
print(key, "KOTOR real breaks per side (game heads):", dict(sorted((c, sum(1 for h in game for x in out[h]["kotor_real"] if x == c)) for c in range(6))))
print("  KOTOR left against its own right: missing+misplaced+extra median", st.median(sum(out[h]["mirror"]) for h in game))
for b in ("live", "rebuilt"):
    print(f"  {b}: our real breaks per side", dict(sorted((c, sum(1 for h in game for x in out[h][b]["real"] if x == c)) for c in range(6))),
          " per head median missing", st.median(out[h][b]["missing"] for h in game), "misplaced", st.median(out[h][b]["misplaced"] for h in game), "extra", st.median(out[h][b]["extra"] for h in game))
