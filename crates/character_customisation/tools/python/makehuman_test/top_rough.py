"""The roughness of the top of the face, zone by zone, against KOTOR's own heads (round 2 of the top of the face, head-notes/
kjk-makehuman-slider-test-2026-11-25.md). It reads the small creases and lumps that the eye sees as wrinkles and bags, and not the broad
planes and the few sharp edges of KOTOR's low-poly skin.

It reads the skin as the viewer shades it. The viewer draws every mesh with smooth normals: each vertex gets the mean normal of its
triangles, and the normal changes evenly across each triangle. KOTOR's large triangles are therefore shaded as broad, smooth planes, and
its facet edges do not show as creases. Our dense mesh shows every small fold. A first reading of the shape alone (how far the skin lies
from a fitted quadric within 3 mm) read KOTOR's facet edges as rougher than our creases, so it failed its proof and was replaced.

Each surface is sampled every STEP (0.7) mm, each sample with its drawn normal. At each probe, the normals within R (3) mm are fitted by
a field that changes evenly across the patch, and the probe's roughness is the root mean square angle between the drawn normals and that
field, in degrees. A broad plane or an even bend reads near 0. Ripples, small creases and lumps shorter than about 2R do not.

The probes are KOTOR's own skin, sampled every PROBE (1.5) mm, so every build of a head is read at the same places. On our builds each
probe is moved to the nearest point of our skin. Probes within OPEN_KEEP (4) mm of the eye's opening are left out, because the opening's
edge is the eye's construction and reads as a crease on every build. The opening is the edge of the build's visible skin near each
eyeball, read from the reference build (REF, the first build given). Probes above the head's hairline less 3 mm are left out, as in
top_lib.below_hairline.

The zones are named by place in the head frame (mm, the eyes' line at y = 0, the eyes' centres about 31.5 mm from the middle):
upper lid skin: 15 to 50 mm from the middle, from the eyes' line to 11 mm over it;
lower lid skin: 15 to 50 mm from the middle, from 20 mm under the eyes' line to the line;
brow: 13 to 55 mm from the middle, from 11 to 28 mm over the eyes' line;
glabella: within 13 mm of the middle, from 4 to 30 mm over the eyes' line;
forehead: within 55 mm of the middle, from 28 mm over the eyes' line up to the hairline.

Usage: python -I top_rough.py <out.json> <label=full build dir> ...   (made with FULL=1; KOTOR is added as "kotor"), or
       python -I top_rough.py --table <out.json> [ref label] [labels...] to print the tables again from a saved reading.
Prints, per zone, the median over the heads of each build's roughness, and how many heads read rougher than KOTOR by RATIO (1.5) times
and rougher than the first build given."""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, THEADS, hairline_y
from top_mesh import load

STEP = float(os.environ.get("STEP", "0.7"))
PROBE = float(os.environ.get("PROBE", "1.5"))
R = float(os.environ.get("R", "3"))
OPEN_KEEP = float(os.environ.get("OPEN_KEEP", "4"))
RATIO = float(os.environ.get("RATIO", "1.5"))
K0 = os.path.join(DATA, "jaw_v4_scratch", "k0")
ZONES = ["upper lid skin", "lower lid skin", "brow", "glabella", "forehead"]


def zone_of(P):
    x, y = np.abs(P[:, 0]), P[:, 1]
    z = np.full(len(P), -1)
    rules = [(3, (x < 13) & (y > 4) & (y < 30)), (0, (x >= 15) & (x < 50) & (y >= 0) & (y < 11)),
             (1, (x >= 15) & (x < 50) & (y >= -20) & (y < 0)), (2, (x >= 13) & (x < 55) & (y >= 11) & (y < 28)),
             (4, (x < 55) & (y >= 28))]
    for k, r in rules:
        z[(z < 0) & r] = k
    return z


def objf(p):
    v, t = [], []
    for l in open(need(p)):
        if l.startswith("v "):
            v.append([float(x) for x in l.split()[1:4]])
        elif l.startswith("f "):
            t.append([int(x.split("/")[0]) - 1 for x in l.split()[1:4]])
    return np.array(v), np.array(t)


def vnormals(v, t):
    """Each vertex's normal as the viewer draws it (three.js computeVertexNormals: the sum of its triangles' area-weighted normals)."""
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, t[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


def sample(v, t, step):
    """Points every step mm over the triangles t, each with the normal the viewer draws there (its vertices' normals, interpolated)."""
    vn = vnormals(v, t)
    A, B, C = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
    e = np.max([np.linalg.norm(B - A, axis=1), np.linalg.norm(C - B, axis=1), np.linalg.norm(A - C, axis=1)], 0)
    ks = np.maximum(1, np.ceil(e / step).astype(int))
    out, nout = [], []
    for k in np.unique(ks):
        sel = ks == k
        u, w = np.meshgrid(np.arange(k + 1), np.arange(k + 1))
        m = u + w <= k
        u, w = u[m] / k, w[m] / k
        a, b, c = A[sel], B[sel], C[sel]
        out.append((a[:, None] + u[None, :, None] * (b - a)[:, None] + w[None, :, None] * (c - a)[:, None]).reshape(-1, 3))
        na, nb, nc = vn[t[sel, 0]], vn[t[sel, 1]], vn[t[sel, 2]]
        nout.append((na[:, None] + u[None, :, None] * (nb - na)[:, None] + w[None, :, None] * (nc - na)[:, None]).reshape(-1, 3))
    P, Nn = np.concatenate(out), np.concatenate(nout)
    i = thin(P, step)
    return P[i], Nn[i] / (np.linalg.norm(Nn[i], axis=1, keepdims=True) + 1e-15)


def thin(P, step):
    """The index of one point per cube of side step (the first met), so the density is even."""
    _, i = np.unique(np.floor(P / step).astype(np.int64), axis=0, return_index=True)
    return np.sort(i)


def front(P, Nn):
    m = (np.abs(P[:, 0]) < 62) & (P[:, 1] > -26) & (P[:, 2] > -15)
    return P[m], Nn[m]


def rough(S, SN, probes):
    """Each probe's shading roughness (degrees): how far the drawn normals within R of it lie from the best normal field that changes
    evenly across the patch (each component a plane in the patch's own two axes), as a root mean square angle."""
    tree = cKDTree(S)
    d, idx = tree.query(probes, k=200, distance_upper_bound=R)
    ok = np.isfinite(d)
    idx = np.where(ok, idx, 0)
    Q = S[idx] - probes[:, None, :]
    Nq = SN[idx]
    w = ok.astype(float)
    nw = np.maximum(w.sum(1), 1)
    n0 = (Nq * w[..., None]).sum(1)
    n0 /= np.linalg.norm(n0, axis=1, keepdims=True) + 1e-15
    t1 = np.cross(n0, [0.0, 1.0, 0.0]); t1 /= np.linalg.norm(t1, axis=1, keepdims=True) + 1e-15
    t2 = np.cross(n0, t1)
    a, b = (Q * t1[:, None]).sum(-1), (Q * t2[:, None]).sum(-1)
    X = np.stack([np.ones_like(a), a, b], -1) * w[..., None]
    A = np.einsum("nki,nkj->nij", X, X) + 1e-6 * np.eye(3)
    coef = np.linalg.solve(A, np.einsum("nki,nkc->nic", X, Nq * w[..., None]))
    res = ((Nq * w[..., None] - np.einsum("nki,nic->nkc", X, coef)) ** 2).sum(-1)
    r = np.degrees(np.sqrt(res.sum(1) / nw))
    r[ok.sum(1) < 12] = np.nan
    return r


def opening(bdir, h, T, skin):
    V = LOCAL(f32(os.path.join(bdir, f"{h}.full.bin")))
    mixed = T[(~skin[T]).any(1) & skin[T].any(1)]
    e = np.unique(mixed[skin[mixed]])
    P = V[e]
    near = np.min([np.linalg.norm(P - c, axis=1) for c in ([31.5, 0, 0], [-31.5, 0, 0])], 0) < 24
    return P[near]


def tables(rows, labs, ref):
    """The medians, and per zone the heads rougher than KOTOR, than ref, and than both, by RATIO times. Since round 4 a head fails on
    roughness only where it is rougher than both KOTOR and viewer 2 (ref): KOTOR's own brow has a real bar, so a bar can read rough
    against viewer 2 and still be right."""
    print(f"\nShading roughness (degrees, within {R} mm), median over the heads")
    print("| Zone | " + " | ".join(labs) + " |")
    print("|---" * (len(labs) + 1) + "|")
    for k, zn in enumerate(ZONES):
        cells = []
        for lab in labs:
            v = np.array([rows[h][lab][k] for h in rows if rows[h][lab][k] is not None and rows[h]["kotor"][k] is not None])
            cells.append(f"{np.median(v):.3f}")
        print(f"| {zn} | " + " | ".join(cells) + " |")
    print(f"\nHeads rougher than KOTOR by {RATIO} times / rougher than {ref} by {RATIO} times / rougher than both (the fail count)")
    print("| Zone | " + " | ".join(l for l in labs[1:]) + " |")
    print("|---" * len(labs) + "|")
    for k, zn in enumerate(ZONES):
        cells = []
        for lab in labs[1:]:
            hs = [h for h in rows if rows[h][lab][k] is not None and rows[h]["kotor"][k] is not None]
            a = [rows[h][lab][k] > RATIO * rows[h]["kotor"][k] for h in hs]
            b = [rows[h][lab][k] > RATIO * rows[h][ref][k] for h in hs]
            cells.append(f"{sum(a)} / {sum(b)} / {sum(x and y for x, y in zip(a, b))}")
        print(f"| {zn} | " + " | ".join(cells) + f" |   ({len(hs)} heads)")


if __name__ == "__main__" and sys.argv[1] == "--table":
    # --table <rough.json> [ref label] [labels...]: the tables again from a saved reading
    d = json.load(open(sys.argv[2]))
    rows = d["rows"]
    ref = sys.argv[3] if len(sys.argv) > 3 else "viewer2"
    labs = ["kotor"] + (sys.argv[4:] or [l for l in next(iter(rows.values())) if l != "kotor"])
    tables(rows, labs, ref)
elif __name__ == "__main__":
    out_f = sys.argv[1]
    srcs = [a.split("=", 1) for a in sys.argv[2:]]
    mesh = {}
    rows = {}
    for h in THEADS:
        kv, kt = objf(os.path.join(K0, f"{h}_kotor.obj"))
        KS, KN = front(*sample(kv, kt, STEP))
        pr = KS[thin(KS, PROBE)]
        lab, bdir = srcs[0]
        if bdir not in mesh:
            mesh[bdir] = load(bdir)
        op = opening(bdir, h, *mesh[bdir])
        pr = pr[cKDTree(op).query(pr)[0] > OPEN_KEEP]
        pr = pr[pr[:, 1] < hairline_y(h, pr[:, 0]) - 3]
        z = zone_of(pr)
        pr, z = pr[z >= 0], z[z >= 0]
        # BAR_STRIP (mm, 0: off): the brow zone's probes within that height of the brow bar's line (top_browbar.crest_line, KOTOR's and
        # each build's own, joined between the cuts) are left out of the brow zone, so the brow reads wrinkles off the bar and not the
        # one deliberate turn of the bar itself
        strip = float(os.environ.get("BAR_STRIP", "0"))
        from top_browbar import crest_line
        lines = [crest_line(KS, h)] if strip else []
        row = {"kotor": rough(KS, KN, pr)}
        for lab, bdir in srcs:
            if bdir not in mesh:
                mesh[bdir] = load(bdir)
            T, skin = mesh[bdir]
            V = LOCAL(f32(os.path.join(bdir, f"{h}.full.bin")))
            F = T[skin[T].all(1)]
            S, SN = front(*sample(V, F, STEP))
            # each probe moves to the nearest point of our skin
            row[lab] = rough(S, SN, S[cKDTree(S).query(pr)[1]])
            if strip:
                lines.append(crest_line(S, h))
        if strip:
            off = np.zeros(len(pr), bool)
            for ln in lines:
                for sd in (1, -1):
                    q = ln[np.sign(ln[:, 0]) == sd]
                    if len(q) < 2:
                        continue
                    q = q[np.argsort(q[:, 0])]
                    ys = np.interp(pr[:, 0], q[:, 0], q[:, 1], left=np.nan, right=np.nan)
                    off |= (np.sign(pr[:, 0]) == sd) & (np.abs(pr[:, 1] - ys) < strip)
            z = np.where((z == 2) & off, -1, z)
        rows[h] = {lab: [float(np.nanmean(r[z == k])) if (z == k).sum() > 3 else None for k in range(len(ZONES))] for lab, r in row.items()}
        print(h, " ".join(f"{lab}:" + ",".join("-" if x is None else f"{x:.3f}" for x in v) for lab, v in rows[h].items()), flush=True)
    json.dump({"zones": ZONES, "R": R, "rows": rows}, open(out_f, "w"), indent=0)
    labs = ["kotor"] + [s[0] for s in srcs]
    tables(rows, labs, srcs[0][0])
