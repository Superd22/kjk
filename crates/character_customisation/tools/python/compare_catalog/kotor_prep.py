"""KOTOR's side of the comparison catalog, read once per head from KOTOR's own mesh, since it does not change from one set to the next.

For each head it writes <catalog>/_kotor/<head>.json with, in world metres (the frame viewer 2 draws in) and in head-frame mm:
- the landmarks of the middle profile (face_place.py's picks: nose tip, nose base, lip line, chin bottom and the rest), the eyes (link 8's
  eyeballs fitted to KOTOR's openings), the brow (the front-most point of the middle profile 5 to 35 mm over the eyes), the top of the skull,
  and the left ear (the outermost skin between 35 mm under the eyes and 5 mm over them);
- for a head whose hair or cap KOTOR models in its face mesh or under its hair, the bald reference on our merged vertices (world metres) and
  which of its vertices lie on KOTOR's real skin. The page uses it to cut the cap off KOTOR's mesh and fill the skull in.
The heads with their own bald reference are the five with a modelled cap plus comm_w_m and comm_a_f (makehuman_test/skull2/bald_caps), the
21 heads of decision 71 whose skull sits under hair (top_face_v4_inputs/bald/ref), and since 2026-11-27 the four with hair modelled on their
face mesh: Canderous's quiff, Kyle Katarn's raised crown, pfhb04's side locks and Zez-Kai Ell's tail (makehuman_test/skull3/bald_hair4).

Usage: python -I kotor_prep.py <catalog dir> [head ...]   (no heads: all 57)"""
import json, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "readings"))
from face_place import *

CAPS = os.path.join(DATA, "makehuman_test", "skull2", "bald_caps")
HAIR4 = os.path.join(DATA, "makehuman_test", "skull3", "bald_hair4")
BALD = os.path.join(DATA, "top_face_v4_inputs", "bald", "ref")
KB = os.path.join(DATA, "top_face_v4_inputs", "link8", "kballs_rim")
FIRST = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
GROUP = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)


def bald_ref(h):
    for d in (HAIR4, CAPS, BALD):
        if os.path.exists(os.path.join(d, f"{h}_ref.bin")):
            r = np.fromfile(os.path.join(d, f"{h}_ref.bin"), np.float64).reshape(-1, 3)
            real = np.fromfile(need(os.path.join(d, f"{h}_real.bin")), np.uint8).astype(bool)
            return r, real, os.path.basename(d)
    return None, None, None


def brow(v, f, ey, ex=31.0):
    """The brow: the crest over each eye, the front-most point of the profile through the eye's column (ex mm out from the middle) between
    the eye's height and 30 mm over it, averaged over both sides. The middle profile cannot be used, since the nose's bridge rises into it.
    A side whose crest lands on either end of the window is not read."""
    pts = []
    for s in (1, -1):
        ys, z = profile(v - np.array([s * ex, 0, 0]), f, top=80)
        m = (ys > ey) & (ys < ey + 30) & ~np.isnan(z)
        if m.sum() < 3:
            continue
        k = np.argmax(z[m])
        if k in (0, m.sum() - 1):
            continue
        i = np.nonzero(m)[0][k]
        pts.append([float(ys[i]), float(z[i])])
    if not pts:
        return None
    y, z = np.mean(pts, 0)
    return [0.0, float(y), float(z)]


def merged_tris():
    t = GROUP[T]
    return t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


def main():
    out = sys.argv[1]
    os.makedirs(os.path.join(out, "_kotor"), exist_ok=True)
    tf = os.path.join(out, "_kotor", "merged_tris.json")
    if not os.path.exists(tf):
        json.dump(merged_tris().ravel().tolist(), open(tf, "w"))
    for h in sys.argv[2:] or heads():
        kv, kf = kotor_mesh(h)
        ys, z = profile(kv, kf)
        L = {k: (None if v is None else [0.0, float(v[0]), float(v[1])]) for k, v in landmarks(ys, z, kotor_line(h)).items()}
        balls = LOCAL(np.array([b["centre"] for b in json.load(open(need(os.path.join(KB, f"{h}.json"))))]))
        ey = float(balls[:, 1].mean())
        L["eyes"] = [0.0, ey, float(balls[:, 2].mean())]
        L["brow"] = brow(kv, kf, ey)
        ref, real, src = bald_ref(h)
        top = ref if ref is not None else kv
        k = np.argmax(top[:, 1])
        L["skull top"] = [0.0, float(top[k, 1]), float(top[k, 2])]
        band = kv[(kv[:, 1] > ey - 35) & (kv[:, 1] < ey + 5) & (kv[:, 0] > 0)]
        ear = band[band[:, 0] > band[:, 0].max() - 8].mean(0)
        L["ear"] = [float(x) for x in ear]
        res = {"head": h, "mm": L, "world": {n: (None if p is None else WORLD(np.array(p)).tolist()) for n, p in L.items()},
               "balls_world": WORLD(balls).tolist(), "bald": None}
        if ref is not None:
            res["bald"] = {"source": src, "pos": np.round(WORLD(ref), 6).ravel().tolist(), "real": real.astype(int).tolist()}
        f = os.path.join(out, "_kotor", f"{h}.json")
        json.dump(res, open(f + ".tmp", "w"))
        os.replace(f + ".tmp", f)
        print(h, "bald from " + src if src else "own skull", " ".join(f"{n} {p[1]:.1f}" for n, p in L.items() if p is not None and n in ("eyes", "nose tip", "lip line", "chin bottom", "skull top")))


if __name__ == "__main__":
    main()
