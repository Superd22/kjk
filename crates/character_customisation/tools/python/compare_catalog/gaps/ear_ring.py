"""The skull round the ear: the pad the ear sits on, the skin in front of it, over it and behind it (registry gap 4).

What a person sees when it fails: round the ear, our skull bulges out or falls in where KOTOR's does not, so the ear seems to sit on a lump
or in a hollow, or the skin behind the ear stands too far out.

KOTOR's surface is its reference with the ear area closed (makehuman_test/skull2/ref_ears) on the heads whose skull shows, and its bald
reference on the heads with hair or a cap (skull_lib.bald). Everything is read in the world's orientation: the head frame is turned about 1.5 degrees against it, which moves
the skin at the ears about 1.8 mm, one way on each side. The ring is that reference's real skin (not the filled ear area) whose
distance from the ear's centre (kotor_prep.py's ear, mirrored for the right ear) is 15 to 45 mm, read across the head's side (y and z) on
the vertices more than 40 mm off the middle. At each ring vertex, the reading is how far our skin (ear flaps hidden, skull_solve_masks.FLAPS)
stands out from KOTOR's along KOTOR's normal (nearest point of our skin sampled every 1 mm; positive: ours stands outside). A ring
vertex whose nearest point lies more than 3 mm to the side of its normal is not read, since that point lies across the hole of a hidden ear flap.
Per side, two numbers: "out" is the 95th percentile of the stand-off (a bulge), "in" the 95th percentile of its negative (a hollow), and the
reading of the ring is the larger of the two. Its mark for a head is the same reading of that KOTOR head against its nearest other KOTOR head
by this ring (at least 1 mm). KOTOR's noise is its left ring against its own right ring mirrored.

Usage: python -I ear_ring.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's rings and marks are cached in <catalog>/_kotor/ear_ring_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
from scipy.spatial import cKDTree

CAT = os.path.join(DATA, "catalog")
RING = (15.0, 45.0)
# each ear's own centre, from skull2_ears.py on KOTOR's raw mesh; hair hides the ears of the other heads, so they are not read
EARS = json.load(open(need(os.path.join(DATA, "makehuman_test", "skull2", "readings", "ears_kotor.json"))))


def centre(h, side):
    """The middle of the ear's box on that side, in the world's orientation."""
    e = EARS[h][side]
    x = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]["ear"][0] * (1 if side == "left" else -1)
    return np.array([x, (e["top"] + e["bottom"]) / 2, (e["front"] + e["back"]) / 2]) @ FR


def vnormals(v, t):
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3):
        np.add.at(n, t[:, k], fn)
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    c = v.mean(0)
    flip = ((v - c) * n).sum(1) < 0
    n[flip] *= -1
    return n


def tris():
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    return T[~hid[T].any(1)]


def ear_shift(to, frm):
    """The move in height and depth that takes the ear's centre frm onto to."""
    d = to - frm
    d[0] = 0
    return d


def ring(h):
    """KOTOR's reference of head h, its normals, per side the indices of the ring's vertices, and per side the ear's centre."""
    ref, real = bald(h)
    ref = ref @ FR
    T = tris()
    n = vnormals(ref, T)
    used = np.zeros(len(ref), bool); used[T.ravel()] = True
    out, cen = {}, {}
    for side, s in (("left", 1), ("right", -1)):
        e = cen[side] = centre(h, side)
        d = np.hypot(ref[:, 1] - e[1], ref[:, 2] - e[2])
        out[side] = np.nonzero(used & real & (s * ref[:, 0] > 40) & (d >= RING[0]) & (d <= RING[1]))[0]
    return ref, n, out, cen


def standoff(ref, n, idx, pts, tree=None, shift=0):
    """How far the surface sampled as pts, moved by shift, stands out from ref's vertices idx along their normals."""
    tree = tree or cKDTree(pts)
    _, j = tree.query(ref[idx] - shift)
    d = pts[j] + shift - ref[idx]
    along = (d * n[idx]).sum(1)
    # a nearest point more than 3 mm to the side lies across a hole (our hidden ear flaps): no reading there
    side = np.linalg.norm(d - along[:, None] * n[idx], axis=1)
    return along[side <= 3.0]


def score(d):
    if len(d) < 10:
        return None
    return float(max(np.percentile(d, 95), np.percentile(-d, 95), 0))


def our_points(src, h):
    from skull_solve_masks import FLAPS
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    for _r, inner in FLAPS:
        hid[inner] = True
    return sample(build(src, h), T[~hid[T].any(1)], 1.0)[0] @ FR


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "ear_ring_own_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    T = tris()
    R = {h: ring(h) for h in names}
    P = {h: sample(R[h][0], T, 1.0)[0] for h in names}
    TR = {h: cKDTree(P[h]) for h in names}
    print("sampled", flush=True)
    marks, noise, noise0 = {}, {}, {}
    for h in names:
        ref, n, rg, cen = R[h]
        marks[h], noise[h] = {}, {}
        for side in ("left", "right"):
            # the other head moved so its ear's centre lands on this one's: the ring reads the skin round the ear
            g = [score(standoff(ref, n, rg[side], P[o], TR[o], ear_shift(cen[side], R[o][3][side]))) for o in names if o != h]
            g = [x for x in g if x is not None]
            marks[h][side] = max(1.0, min(g)) if g else None
        # the right side mirrored and moved so its ear's centre lands on the left ear's centre: KOTOR's ears sit a few mm apart in height
        # and depth from side to side, and the ring is read round the ear
        noise0[h] = score(standoff(ref, n, rg["left"], P[h] * [-1, 1, 1]))
        noise[h] = score(standoff(ref, n, rg["left"], P[h] * [-1, 1, 1], shift=ear_shift(cen["left"], cen["right"] * [-1, 1, 1])))
        print("ring", h, len(rg["left"]), len(rg["right"]), flush=True)
    out = {"marks": marks, "noise": noise, "noise without the ears lined up": noise0}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = [h for h in heads() if h in EARS]
    K = kotor_side(names)
    if os.environ.get("PROOF"):
        nz = [K["noise"][h] for h in names if K["noise"][h] is not None]
        mk = [K["marks"][h][s] for h in names for s in ("left", "right") if K["marks"][h][s] is not None]
        n0 = [K["noise without the ears lined up"][h] for h in names if K["noise without the ears lined up"][h] is not None]
        print(f"KOTOR's noise without the ears lined up, median {np.median(n0):.2f} mm")
        print(f"KOTOR's noise (left ring against the mirrored right side) median {np.median(nz):.2f} mm; mark (nearest other KOTOR head) median {np.median(mk):.2f} mm")
    out = {}
    from multiprocessing import Pool
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        with Pool(8) as pool:
            OP = dict(zip(names, pool.starmap(our_points, [(d, h) for h in names])))
        res, flags = {}, {}
        for h in names:
            ref, n, rg, _ = ring(h)
            r = {}
            for side in ("left", "right"):
                st = standoff(ref, n, rg[side], OP[h])
                r[side] = {"score": score(st), "out": float(np.percentile(st, 95)) if len(st) >= 10 else None, "in": float(np.percentile(-st, 95)) if len(st) >= 10 else None}
            why = [f"{s} {'bulge' if r[s]['out'] >= r[s]['in'] else 'hollow'} {r[s]['score']:.1f} mm (mark {K['marks'][h][s]:.1f})" for s in ("left", "right")
                   if r[s]["score"] is not None and K["marks"][h][s] and r[s]["score"] > K["marks"][h][s]]
            r["flags"] = why
            res[h] = r
            if why:
                flags[h] = why
        out[lab] = res
        sc = [res[h][s]["score"] for h in names for s in ("left", "right") if res[h][s]["score"] is not None]
        print(f"{lab}: ring reading median {np.median(sc):.2f} mm; {len(flags)} heads over their mark")
        print(f"  {len(flags)} heads flagged: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in flags.items()))
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()
