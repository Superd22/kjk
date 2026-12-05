"""The jaw's parts on one KOTOR head, from the landmarks and lines of `lm.json`. The mesh is cut along the jaw line, the seam between the
face and the neck, a path over the chin that joins the two jaw lines, and a short path under each ear that joins the jaw line's end to the
seam's end. The regions between the cuts are filled from seeds, and the face side is split into named parts.

`parts.py <scratch> <out.png> [heads...]` draws the parts on shaded pictures of KOTOR's heads."""
import sys, json
from common import *
from lm import welded, convexity, smooth_line
from draw import VIEWS, rot

PARTS = ["rest of the face", "chin", "jaw to cheek", "back of the jaw", "under the chin", "under the jaw", "neck"]
COLOURS = [(225, 225, 225), (90, 140, 255), (255, 170, 60), (220, 80, 200), (120, 220, 120), (40, 170, 90), (170, 170, 170)]


def graph(v, t, weight):
    from scipy.sparse import coo_matrix
    e = np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]
    w = weight(e)
    return coo_matrix((np.r_[w, w], (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), shape=(len(v), len(v))).tocsr()


def path(G, a, b):
    from scipy.sparse.csgraph import dijkstra
    _, pred = dijkstra(G, indices=a, return_predecessors=True)
    out = [b]
    while out[-1] != a and pred[out[-1]] >= 0: out.append(pred[out[-1]])
    return out[::-1]


def vertex_line(G, v, pts):
    """The points of a line made into a run of joined vertices: each point's nearest vertex, joined to the next by the shortest path."""
    from scipy.spatial import cKDTree
    idx = cKDTree(v).query(np.asarray(pts)[:, :3])[1]
    out = [idx[0]]
    for b in idx[1:]:
        if b != out[-1]: out += path(G, out[-1], b)[1:]
    return out


def back_start(R, ear):
    """The index of the smoothed jaw line R where the back of the jaw starts. Seen from the side, it is the first point from which the
    line rises steeper than 45 degrees for 5 mm, its direction taken over 15 mm. On KOTOR's heads that point lies a median 23 mm in front
    of the ear's lowest point. Where the lower edge fades before the corner, the line climbs diagonally across the cheek and the point
    lies 40 to 65 mm in front, and on some heads it lies at the ear itself. So it is held between 18 and 35 mm in front of the ear's
    lowest point. The constructed jaw corner and the line's knee were tried before, and both landed on the cheek on those heads."""
    i = np.arange(len(R))
    tan = R[np.minimum(i + 8, len(R) - 1)] - R[np.maximum(i - 8, 0)]
    steep = np.abs(tan[:, 1]) > np.abs(tan[:, 2])
    run = np.array([steep[j:j + 6].all() for j in i])
    ahead = R[:, 2] - ear[2]
    # a line that never rises steeper than 45 degrees, as on pmhc04's left side, climbs gently to an ear far behind, so it is treated
    # like a faded edge
    k = int(np.argmax(run)) if run.any() else int(np.argmax(ahead <= 35))
    if ahead[k] > 35: k = int(np.argmax(ahead <= 35))
    if ahead[k] < 18: k = int(np.flatnonzero(ahead[:k + 1] >= 18)[-1]) if (ahead[:k + 1] >= 18).any() else k
    return k


def split(h, S):
    J = json.load(open(f"{S}/lm.json"))[h]
    v, t = load(h, f"{S}/k0", f"{S}/k2all")
    v, t = welded(v, t)
    xm = J["mirror_x"]
    from scipy.spatial import cKDTree
    near = lambda p: int(cKDTree(v).query(np.asarray(p)[:3])[1])
    G = graph(v, t, lambda e: np.linalg.norm(v[e[:, 0]] - v[e[:, 1]], axis=1))
    conv = convexity(v, t)
    Gc = graph(v, t, lambda e: np.linalg.norm(v[e[:, 0]] - v[e[:, 1]], axis=1) / (0.05 + np.maximum(conv[e].mean(1), 0)) ** 2)
    cut, ear_links = set(), set()
    jaw = {s: vertex_line(G, v, J[f"jaw_ridge_{s}"]) for s in ("left", "right")}
    seam = {s: vertex_line(G, v, J[f"neck_seam_{s}"]) for s in ("left", "right")}
    for s in ("left", "right"):
        cut |= set(jaw[s]) | set(seam[s])
        # under the ear, the jaw line's end joins the seam's end
        link = set(path(G, jaw[s][-1], seam[s][-1]))
        cut |= link; ear_links |= link
    # over the chin, the two jaw lines' starts join through the chin's corner, along its edge
    cc = near(J["chin_corner"])
    cut |= set(path(Gc, jaw["left"][0], cc)) | set(path(Gc, cc, jaw["right"][0]))
    # fill the regions between the cuts from three seeds
    from scipy.sparse.csgraph import connected_components
    keep = np.ones(len(v), bool); keep[list(cut)] = False
    e = np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]
    e = e[keep[e].all(1)]
    from scipy.sparse import coo_matrix
    _, lab = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(len(v), len(v))), directed=False)
    cb, tc = np.array(J["chin_bottom"]), np.array(J["throat_corner"] or J["neck_front"])
    under_seed = near(0.5 * (cb + tc) + [0, 1, 0])
    neck_seed = near(np.array(J["neck_front"]) - [0, 5, 0]) if J["neck_front"] else near(tc - [0, 15, 0])
    part = np.zeros(len(v), int)
    # under the jaw is skin between the jaw line and the seam that faces down. Where it turns vertical it is neck, as David defined it.
    nrm = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3): np.add.at(nrm, t[:, k], fn)
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True) + 1e-12
    between = lab == lab[under_seed]
    under = between & (nrm[:, 1] < -0.35)
    side = np.abs(v[:, 0] - xm)
    # seen from the side, under the jaw lies below the jaw's lower edge. Skin whose nearest stretch of the jaw line rises steeper than
    # 45 degrees lies behind the jaw's back edge, on the side of the neck, so it is neck.
    for s, sd in (("left", 1), ("right", -1)):
        R = smooth_line(np.array(J[f"jaw_ridge_{s}"])[:, :3])
        sel = under & ((v[:, 0] - xm) * sd > 0)
        ni = cKDTree(R[:, 1:]).query(v[sel][:, 1:])[1]
        tan = R[np.minimum(ni + 8, len(R) - 1)] - R[np.maximum(ni - 8, 0)]
        under[np.flatnonzero(sel)[np.abs(tan[:, 1]) > np.abs(tan[:, 2])]] = False
        # on a soft jaw corner the line turns slowly, so the test above lets under the jaw run on behind the corner. It also stops 5 mm
        # behind the place where the back of the jaw starts.
        under[sel & (v[:, 2] < R[back_start(R, J[f"ear_bottom_{s}"]), 2] - 5)] = False
    part[under & (side < 15)] = 4
    part[under & (side >= 15)] = 5
    # outside the region under the jaw, a vertex is on the face if it lies nearer the jaw line than the seam, walking over the skin,
    # and on the neck if it lies nearer the seam. The face's border over the top of the head is not chosen yet, so no cut closes there.
    from scipy.sparse.csgraph import dijkstra
    jl = sorted(set(jaw["left"]) | set(jaw["right"]))
    sl = sorted(set(seam["left"]) | set(seam["right"]))
    def blocked(rows):
        M = G.copy().tolil(); M[rows, :] = 0; M[:, rows] = 0
        return M.tocsr()
    d_jaw = dijkstra(blocked(np.flatnonzero(under)), indices=jl, min_only=True)
    # the distance from the seam may not cross the jaw line or the short path under the ear, so it reaches the face only round the
    # back of the ear
    walls = np.flatnonzero(under | np.isin(np.arange(len(v)), jl + sorted(ear_links - set(sl))))
    d_seam = dijkstra(blocked(walls), indices=sl, min_only=True)
    face = ~between & (d_jaw < d_seam)
    part[~under & (d_seam <= d_jaw) & (d_seam < 40)] = 6
    part[between & ~under] = 6
    # the chin ends at the sides where the two jaw lines start
    top = J["chin_fold"][1] if J["chin_fold"] else J["chin_front"][1] + 10
    width = min(abs(J["jaw_ridge_left"][0][0] - xm), abs(J["jaw_ridge_right"][0][0] - xm))
    part[face & (side < width) & (v[:, 1] < top) & (v[:, 2] > cb[2] - 25)] = 1
    for s in ("left", "right"):
        # the bands are read from the jaw line smoothed over 6 mm. A band takes face-side skin within 25 mm of the line: seen from the
        # side, in front of and above the nearest point of the line, so skin below the ear behind the jaw's back edge stays neck. Skin that faces back (its normal more than 30 degrees
        # past straight sideways, toward the back) is neck too. It
        # leaves out the ear (the skin above the ear lobe's lowest point and less than 8 mm in front of it) and stops 5 mm above the
        # ear's lowest point, where the jaw line ends.
        R = smooth_line(np.array(J[f"jaw_ridge_{s}"])[:, :3])
        ear = J[f"ear_bottom_{s}"]
        sd = 1 if s == "left" else -1
        d_line, ni = cKDTree(R).query(v)
        # the line's direction is taken over 16 mm, so a local wiggle of the line does not turn the test toward the neck
        tan = R[np.minimum(ni + 8, len(R) - 1)] - R[np.maximum(ni - 8, 0)]
        inward = np.c_[np.zeros(len(v)), -tan[:, 2], tan[:, 1]]
        front_side = np.einsum("ij,ij->i", v - R[ni], inward) > 0
        ear_skin = (v[:, 1] > ear[1] - 3) & (v[:, 2] < ear[2] + 8)
        on = ~between & ((v[:, 0] - xm) * sd > 0) & ((part == 0) | (part == 6)) & (d_line < 25) & ~ear_skin & (v[:, 1] < ear[1] + 5) & front_side & (nrm[:, 2] > -0.5)
        k = back_start(R, ear)
        part[on & (ni < k)] = 2
        part[on & (ni >= k)] = 3
    # each vertex takes the part most of its neighbours have, twice, so single vertices do not make teeth along the borders
    e_all = np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]
    nb = [set() for _ in v]
    for a, b in np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]: nb[a].add(b); nb[b].add(a)
    for _ in range(2):
        new = part.copy()
        for i in range(len(v)):
            if nb[i]: new[i] = np.bincount([part[j] for j in nb[i]] + [part[i]], minlength=len(PARTS)).argmax()
        part = new
    # on each side, a band and under the jaw keep only their largest connected piece. A band's stray pieces go back to the rest of the
    # face, and stray pieces of under the jaw go to the neck.
    from scipy.sparse.csgraph import connected_components
    from scipy.sparse import coo_matrix
    for k in (2, 3, 5):
        for sd in (1, -1):
            sel = (part == k) & ((v[:, 0] - xm) * sd > 0)
            ee = e_all[sel[e_all].all(1)]
            _, lab2 = connected_components(coo_matrix((np.ones(len(ee)), (ee[:, 0], ee[:, 1])), shape=(len(v), len(v))), directed=False)
            if sel.any():
                big = np.bincount(lab2[sel]).argmax()
                part[sel & (lab2 != big)] = 6 if k == 5 else 0
    return v, t, part


def picture(h, S):
    from PIL import Image, ImageDraw
    J = json.load(open(f"{S}/lm.json"))[h]
    v, t, part = split(h, S)
    vc = np.array(COLOURS, float)[part]
    centre = np.array([J["mirror_x"], -95.0, -30.0])
    row = Image.new("RGB", (320 * len(VIEWS), 340), "white")
    for k, (name, yaw, pitch) in enumerate(VIEWS):
        R = rot(yaw, pitch)
        q = (v - centre) @ R.T
        size, scale = 320, 2.2
        px = np.c_[size / 2 + q[:, 0] * scale, size / 2 - q[:, 1] * scale, q[:, 2]]
        zb = np.full((size, size), -1e9); img = np.full((size, size, 3), 255.0)
        light = np.array([-0.4, 0.5, 0.77]); light /= np.linalg.norm(light)
        n = np.cross(q[t[:, 1]] - q[t[:, 0]], q[t[:, 2]] - q[t[:, 0]])
        n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
        for i, tri in enumerate(t):
            a, b, c = px[tri]
            x0, x1 = int(max(0, min(a[0], b[0], c[0]))), int(min(size - 1, max(a[0], b[0], c[0])))
            y0, y1 = int(max(0, min(a[1], b[1], c[1]))), int(min(size - 1, max(a[1], b[1], c[1])))
            if x1 < x0 or y1 < y0: continue
            X, Y = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
            den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
            if abs(den) < 1e-9: continue
            w0 = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / den
            w1 = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / den
            w2 = 1 - w0 - w1
            m = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
            z = w0 * a[2] + w1 * b[2] + w2 * c[2]
            sub = zb[y0:y1 + 1, x0:x1 + 1]
            m &= z > sub
            sub[m] = z[m]
            col = w0[m, None] * vc[tri[0]] + w1[m, None] * vc[tri[1]] + w2[m, None] * vc[tri[2]]
            img[y0:y1 + 1, x0:x1 + 1][m] = col * (0.35 + 0.65 * abs(n[i] @ light))
        row.paste(Image.fromarray(img.astype(np.uint8)), (320 * k, 20))
    ImageDraw.Draw(row).text((4, 4), h, fill="black")
    return row


if __name__ == "__main__":
    from PIL import Image, ImageDraw
    S, out = sys.argv[1], sys.argv[2]
    rows = [picture(h, S) for h in sys.argv[3:]]
    key = Image.new("RGB", (rows[0].width, 30), "white"); d = ImageDraw.Draw(key)
    for i, (name, col) in enumerate(zip(PARTS, COLOURS)):
        d.rectangle([10 + 220 * i, 8, 26 + 220 * i, 24], fill=col); d.text((32 + 220 * i, 10), name, fill="black")
    sheet = Image.new("RGB", (rows[0].width, 30 + 340 * len(rows)), "white"); sheet.paste(key, (0, 0))
    for i, r in enumerate(rows): sheet.paste(r, (0, 30 + 340 * i))
    sheet.save(out)
