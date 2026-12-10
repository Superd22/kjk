"""The jaw's landmarks on one KOTOR head, each by a written rule. Run as a script: `lm.py <scratch>` writes `<scratch>/lm.json` for all
57 heads, from the meshes in `<scratch>/k0` and `<scratch>/k1`."""
import sys, json
from common import *

X = np.array([1.0, 0, 0])


def profile_chain(v, t, xm):
    """The middle slice's piece that holds the chin's corner, as points in order, and the corner's index."""
    lines = chain(slice_plane(v, t, X, xm))
    # the chin lies within 20 mm of the face's front-most point between 70 and 130 mm below the eyes, so a neck reaching forward is
    # never taken for it
    P = np.concatenate(lines)
    front = P[(P[:, 1] < -70) & (P[:, 1] > -130), 2].max()
    best = None
    for L in lines:
        ok = (L[:, 1] < -60) & (L[:, 1] > -160) & (L[:, 2] > front - 20)
        if not ok.any(): continue
        i = np.flatnonzero(ok)[np.argmax((L[ok, 2] - L[ok, 1]))]
        s = L[i, 2] - L[i, 1]
        if best is None or s > best[0]: best = (s, L, i)
    return best[1], best[2]


def walk(L, i, step):
    """The points of L from i, one way, to the line's end."""
    return L[i::step] if step > 0 else L[i::-1]


def profile_landmarks(v, t, xm):
    L, g = profile_chain(v, t, xm)
    # orient the chain so that going forward along it goes up the face from the chin's corner
    up = 1 if (g + 3 < len(L) and L[min(g + 3, len(L) - 1), 1] > L[g, 1]) or g < 3 else -1
    if up == 1 and g + 3 >= len(L): up = -1
    above, below = walk(L, g, up), walk(L, g, -up)
    out = {"chin_corner": L[g]}
    # the chin's front: going up from the corner, within 20 mm above it, the first point after which the line turns back by 0.3 mm
    zmax, cf = -1e9, 0
    for k, p in enumerate(above):
        if p[1] > L[g, 1] + 20: break
        if p[2] > zmax: zmax, cf = p[2], k
        elif p[2] < zmax - 0.3: break
    out["chin_front"] = above[cf]
    # the fold above the chin. Going up from the chin's front, within 40 mm, the line first runs back into the fold. Once it has come
    # 1 mm forward from its deepest point and is at least 8 mm above the chin's front, it is on the lower lip. The lip's front is the
    # front-most point before the line turns back by 1.5 mm into the mouth. The fold is the point between the chin's front and the lip's
    # front, seen from the side, that lies deepest behind the straight chord joining them. A first turn of 0.3 mm from the chin's front
    # was tried before, and on low-poly heads it stopped on shallow kinks just above the chin's front.
    y0 = above[cf][1]
    kl, zmin, zmax = None, 1e9, -1e9
    for k in range(cf, len(above)):
        if above[k][1] > y0 + 40: break
        if kl is None:
            zmin = min(zmin, above[k][2])
            if above[k][2] > zmin + 1 and above[k][1] > y0 + 8: kl, zmax = k, above[k][2]
        elif above[k][2] > zmax: kl, zmax = k, above[k][2]
        elif above[k][2] < zmax - 1.5: break
    out["chin_fold"] = None
    if kl is not None:
        a, b = above[cf][1:], above[kl][1:]
        d = b - a; n = np.array([d[1], -d[0]]) / np.linalg.norm(d)
        seg = above[cf:kl + 1]
        depth = (seg[:, 1:] - a) @ n
        # n points behind the chord when the lip lies above the chin's front
        lf = int(np.argmax(depth))
        # a fold counts only if it lies at least 0.5 mm behind the chord and 2 mm above the chin's front
        if depth[lf] > 0.5 and seg[lf][1] > y0 + 2: out["chin_fold"] = seg[lf]
    # the chin's bottom: the lowest point within 25 mm behind the chin's front
    near = below[below[:, 2] > out["chin_front"][2] - 25]
    cb = np.argmin(near[:, 1]); out["chin_bottom"] = near[cb]
    # the throat's corner: going back and down from the chin's bottom, the point furthest inside the straight line from the chin's
    # bottom to the neck's front 35 mm below the chin's bottom (or the line's end)
    kb = np.flatnonzero((below == near[cb]).all(1))[0]
    rest = below[kb:]
    deep = np.flatnonzero(rest[:, 1] < near[cb][1] - 35)
    n = deep[0] if len(deep) else len(rest) - 1
    a, b = rest[0][1:], rest[n][1:]
    d = b - a; nrm = np.array([-d[1], d[0]]) / np.linalg.norm(d)
    off = (rest[:n + 1, 1:] - a) @ nrm
    # the inside is the side away from the face's front (toward +z... the corner is concave)
    if off.sum() < 0: off = -off
    k = int(np.argmax(off)); tc = rest[k]
    u, w = rest[0] - tc, rest[n] - tc
    ang = np.degrees(np.arccos(np.clip(u @ w / (np.linalg.norm(u) * np.linalg.norm(w) + 1e-12), -1, 1)))
    out["throat_corner"] = tc if ang < 160 else None
    out["throat_angle"] = float(ang)
    out["neck_front"] = rest[n]
    out["profile"] = L
    return out


def turn(L, i, reach=6.0):
    """The angle of the line L at point i between its points `reach` mm along it each way, in degrees (180 is flat)."""
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]
    pa = L[int(round(np.interp(cum[i] - reach, cum, np.arange(len(L)))))]
    pb = L[int(round(np.interp(cum[i] + reach, cum, np.arange(len(L)))))]
    u, w = pa - L[i], pb - L[i]
    return np.degrees(np.arccos(np.clip(u @ w / (np.linalg.norm(u) * np.linalg.norm(w) + 1e-12), -1, 1)))


def jaw_corners(v, t, xm, z, side, top):
    """The corners of one slice across the head (z constant) on one side, as rows of (x, y, z, reach, turn). A corner is a peak of the
    reach out to that side and down at 45 degrees along the slice's line, standing at least 1 mm above the line on both sides, among the
    points below the height `top`. The skin within 5 mm of the neck's bottom rim never counts, and corners are found inside each
    run of points that count, so the end of a run is never a corner."""
    from scipy.signal import find_peaks
    rim = v[np.unique(t), 1].min()
    out = []
    for L in chain(slice_plane(v, t, np.array([0, 0, 1.0]), z)):
        s = (L[:, 0] - xm) * side
        ok = (s > 3) & (L[:, 1] < top) & (L[:, 1] > rim + 5)
        score = s - L[:, 1]
        edges = np.flatnonzero(np.diff(np.r_[0, ok.astype(int), 0]))
        for a, b in zip(edges[::2], edges[1::2]):
            for i in find_peaks(score[a:b], prominence=1.0)[0] + a:
                out.append([*L[i], score[i], turn(L, i)])
    return np.array(out).reshape(-1, 5)


def jaw_line(v, t, xm, z_front, z_back, side, top, y_start, step=2.0, jump=6.0):
    """The jaw line on one side, from the chin back to the jaw's corner. It stays below the height `top`. It starts on the first of the 5 slices from 4 mm
    behind the chin's bottom that has a corner within 20 mm of the chin bottom's height `y_start`, at the one that reaches furthest. On each slice after, 2 mm further back, it takes the corner nearest the point before, if that
    corner lies within 6 mm of it, plus 4 mm for each slice skipped. On Zherron the edge steps 5 mm outward between two slices, and 2 mm a slice stopped the trace there. Up to 3 slices in a row without such a corner are skipped. The line ends at the fourth, or, from 20 mm behind its start, where it
    drops more than 3 mm below the highest point it has reached, and its last point is the jaw's corner. Rows are (x, y, z, turn)."""
    pts, missed = [], 0
    for z in np.arange(z_front, z_back, -step):
        c = jaw_corners(v, t, xm, z, side, top)
        if not pts:
            if z < z_front - 5 * step: break
            c = c[np.abs(c[:, 1] - y_start) < 20]
            if len(c): pts.append(c[np.argmax(c[:, 3])][[0, 1, 2, 4]])
            continue
        d = np.linalg.norm(c[:, :2] - pts[-1][:2], axis=1) if len(c) else np.array([np.inf])
        k = np.argmin(d)
        if d[k] > jump + 4 * missed:
            missed += 1
            if missed > 3: break
            continue
        missed = 0
        # the jaw line rises toward the back. From 20 mm behind its start, a drop of more than 3 mm below its highest point is the neck.
        if z < z_front - 20 and c[k, 1] < max(p[1] for p in pts) - 3: break
        pts.append(c[k, [0, 1, 2, 4]])
    return np.array(pts)


def widest(v, t, xm, y, side, zlo, zhi):
    """The widest point on one side of the level slice at height y, among the skin between the depths zlo and zhi, or None."""
    best = None
    for L in chain(slice_plane(v, t, np.array([0, 1.0, 0]), y)):
        s = (L[:, 0] - xm) * side
        ok = (L[:, 2] > zlo) & (L[:, 2] < zhi) & (s > 0)
        if not ok.any(): continue
        i = np.flatnonzero(ok)[np.argmax(s[ok])]
        if best is None or s[i] > (best[0] - xm) * side: best = L[i]
    return best


def ear_bottom(v, t, xm, side):
    """The ear's lowest point on one side. Going down level slices 1 mm apart, from 30 to 65 mm below the eyes, the head's widest point
    among the skin between 55 and 100 mm behind the eyes drops most where the slices leave the ear lobe. The ear's lowest point is the
    widest point just above that step. The depth window keeps hair at the back of the head out."""
    ys = np.arange(-30.0, -66.0, -1.0)
    P = [widest(v, t, xm, y, side, -100, -55) for y in ys]
    w = np.array([np.nan if p is None else (p[0] - xm) * side for p in P])
    k = int(np.nanargmax(w[:-1] - w[1:]))
    return P[k]


def smooth_line(line, sigma=6.0):
    """The line resampled every 1 mm along its length and smoothed with a Gaussian of `sigma` mm, so hops between two nearby surfaces
    do not read as bends."""
    from scipy.ndimage import gaussian_filter1d
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    u = np.arange(0, cum[-1], 1.0)
    q = np.stack([np.interp(u, cum, line[:, k]) for k in range(3)], 1)
    return gaussian_filter1d(q, sigma, axis=0, mode="nearest")


def constructed_corner(line, back=15.0):
    """The jaw's corner, as anthropometry constructs gonion. Seen from the side, the lower edge's direction is the mean direction of the
    line's first half, and the back edge's direction is that of the line's last `back` mm. The corner is the first point after the
    first half where the line's own direction reaches halfway between the two. Returns the point and the angle between the two edges in
    degrees (180 is a straight jaw)."""
    q = line[:, 1:3]
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    ang = lambda d: np.degrees(np.arctan2(d[0], -d[1]))  # 0 going straight back, 90 going straight up
    half = np.searchsorted(cum, cum[-1] / 2)
    low = ang(q[half] - q[0])
    j = np.searchsorted(cum, cum[-1] - back)
    high = ang(q[-1] - q[j])
    mid = 0.5 * (low + high)
    tang = [ang(q[min(i + 3, len(q) - 1)] - q[max(i - 3, 0)]) for i in range(len(q))]
    for i in range(half, len(q)):
        if (tang[i] - mid) * np.sign(high - low) >= 0: return line[i], float(180 - abs(high - low))
    return line[-1], float(180 - abs(high - low))


def welded(v, t):
    """The mesh with vertices at the same place (KOTOR's texture seams) made one, as (vertices, triangles)."""
    key, rep = {}, np.empty(len(v), int)
    for i, q in enumerate(np.round(v, 3)):
        rep[i] = key.setdefault(tuple(q), len(key))
    w = np.zeros((len(key), 3)); w[rep] = v
    return w, rep[t]


def convexity(v, t, radius=5.0):
    """How far each vertex stands out from the skin within `radius` mm around it, along its normal, in mm. Positive on an edge or a
    bump, negative in a hollow."""
    from scipy.spatial import cKDTree
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3): np.add.at(n, t[:, k], fn)
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    tree = cKDTree(v)
    out = np.zeros(len(v))
    for i, nb in enumerate(tree.query_ball_point(v, radius)):
        out[i] = (v[i] - v[nb].mean(0)) @ n[i]
    return out


def ridge_path(v, t, conv, start, end, keep, sign=1):
    """The cheapest path over the mesh from the vertex nearest `start` to the vertex nearest `end`, through the vertices in `keep`. Both ends
    are taken on the largest connected piece of the kept skin. An
    edge costs its length divided by (0.05 + c) squared, where c is the convexity of its two ends in mm, floored at 0. So the path follows the
    jaw's edge where there is one, and takes the shortest way where the edge fades. With `sign` -1 it follows concave skin instead,
    such as the fold where the underside of the jaw turns into the neck."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import dijkstra
    e = np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]
    e = e[keep[e].all(1)]
    c = np.maximum(sign * conv[e].mean(1), 0)
    w = np.linalg.norm(v[e[:, 0]] - v[e[:, 1]], axis=1) / (0.05 + c) ** 2
    G = coo_matrix((np.r_[w, w], (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), shape=(len(v), len(v))).tocsr()
    # both ends lie on the largest connected piece of the kept skin
    from scipy.sparse.csgraph import connected_components
    _, lab = connected_components(G, directed=False)
    idx = np.flatnonzero(keep)
    idx = idx[lab[idx] == np.bincount(lab[idx]).argmax()]
    a = idx[np.argmin(np.linalg.norm(v[idx] - start, axis=1))]
    b = idx[np.argmin(np.linalg.norm(v[idx] - end, axis=1))]
    _, pred = dijkstra(G, indices=a, return_predecessors=True)
    path = [b]
    while path[-1] != a and pred[path[-1]] >= 0: path.append(pred[path[-1]])
    return v[path[::-1]]


def head(h, k0, k1, k2):
    v, t = load(h, k0, k1); xm = mirror_x(h, k0)
    p = profile_landmarks(v, t, xm)
    zf = p["chin_bottom"][2]
    v2, t2 = load(h, k0, k2)
    # the jaw line stays no higher than 60 mm above the chin's bottom
    yb = p["chin_bottom"][1]
    top = yb + 60
    lines = {s: jaw_line(v2, t2, xm, zf - 4, zf - 110, sd, top, yb) for s, sd in (("left", 1), ("right", -1))}
    vw, tw = welded(v2, t2)
    conv = convexity(vw, tw)
    for s, sd in (("left", 1), ("right", -1)):
        p[f"ear_bottom_{s}"] = ear_bottom(v, t, xm, sd)
        # the whole jaw line, over the skin of that side below the ear, up to 5 mm below the ear's lowest point
        ear = p[f"ear_bottom_{s}"]
        keep = ((vw[:, 0] - xm) * sd > 3) & (vw[:, 1] < ear[1] + 5) & (vw[:, 2] > ear[2] - 25)
        # the lower edge traced on the slices is kept as it is. The cheapest path only runs from its end up to the ear, so on a weak
        # edge it cannot cut across the cheek from the chin. It may not run more than 3 mm in front of the trace's end, because on the
        # old heads, Carth and others the convex lower edge led it forward again and up across the cheek.
        # Nor may it drop more than 5 mm below the trace's end, which on comm_a_m let it run down into the neck before it climbed.
        keep &= (vw[:, 2] < lines[s][-1, 2] + 3) & (vw[:, 1] > lines[s][-1, 1] - 5)
        R = ridge_path(vw, tw, conv, lines[s][-1, :3], ear - [0, 5, 0], keep)
        R = np.r_[lines[s][:, :3], R]
        p[f"jaw_ridge_{s}"] = R
        p[f"jaw_corner_{s}"], p[f"jaw_corner_angle_{s}"] = constructed_corner(smooth_line(R))
        # the seam between the face and the neck: the cheapest path along concave skin from the throat's corner to a point 8 mm below
        # and 12 mm behind the ear's lowest point, where the underside of the jaw turns down into the neck. The jaw's back edge ends in
        # front of the ear lobe and this fold rises behind it, so the two lines do not meet.
        tc = p["throat_corner"] if p["throat_corner"] is not None else p["neck_front"]
        keep2 = ((vw[:, 0] - xm) * sd > -2) & (vw[:, 1] < ear[1] + 5) & (vw[:, 2] > ear[2] - 35)
        p[f"neck_seam_{s}"] = ridge_path(vw, tw, conv, tc, ear - [0, 8, 12], keep2, sign=-1)
    return v, t, xm, p, lines




if __name__ == "__main__":
    S = sys.argv[1]; out = {}
    for h in names():
        v, t, xm, p, lines = head(h, f"{S}/k0", f"{S}/k1all", f"{S}/k2all")
        out[h] = {"mirror_x": xm, **{k: (None if a is None else np.asarray(a).tolist()) for k, a in p.items()},
                  **{f"jaw_line_{s}": a.tolist() for s, a in lines.items()}}
        print(h, f"angle {p['throat_angle']:.0f}", "fold" if p["chin_fold"] is not None else "NO FOLD")
    json.dump(out, open(f"{S}/lm.json", "w"))
