"""KOTOR's painted brows, read from the heads' own textures. `brow_paint.py <scratch> [heads...]` writes `<scratch>/paint.json` and a
front picture per head in `<scratch>/paint/`. It reads `lm.json` for the columns.

KOTOR paints its brows and models them only weakly, so the mesh alone often has two places that could be the brow. The painted brow says
which one the player sees. It is used only to place the brow landmark on KOTOR's meshes. Painting our own brows belongs to the paint pass.

Each head is drawn from the front, unlit, with its texture, in the head frame: KOTOR's own triangles from viewer 2's data, without the
eyeballs and the lid pieces (`kotor_eye_tris.json`). On each column of `lm.json`, the painted brow is the highest dark band of the picture from
3 to 30 mm above the rim's top, against the forehead's skin above it."""
import sys, json, os, base64
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *
from PIL import Image
from lm import column_x

VIEWER = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "viewer-data")
EYE_TRIS = json.load(open(os.path.expanduser("~/.claude/tools/likeness-fit/hq/viewer2/kotor_eye_tris.json")))
MM = 0.2                                   # mm per pixel
WIN = (-65.0, 65.0, -15.0, 55.0)           # x0, x1, y0, y1 of the front picture, in the head frame relative to the head's middle


def kotor_textured(name, k0):
    """KOTOR's head triangles in the head frame, with their texture coordinates and texture, without eyeballs and lid pieces."""
    d = json.load(open(f"{VIEWER}/heads/{name}.json"))
    f = frame(name, k0)
    out = []
    for i, m in enumerate(d["kotor"]["materials"]):
        if not m.get("texture"): continue
        p = np.frombuffer(base64.b64decode(m["pos"]), "<f4").reshape(-1, 3, 3).astype(float)
        uv = np.frombuffer(base64.b64decode(m["uv"]), "<f4").reshape(-1, 3, 2).astype(float)
        e = EYE_TRIS.get(name, [{}] * (i + 1))[i] if i < len(EYE_TRIS.get(name, [])) else {}
        drop = set(e.get("ball", [])) | set(e.get("lid", []))
        keep = np.array([k not in drop for k in range(len(p))])
        tex = np.asarray(Image.open(f"{VIEWER}/tex/{m['texture']}").convert("RGB"), float) / 255
        out.append((f(p[keep].reshape(-1, 3)).reshape(-1, 3, 3), uv[keep], tex))
    return out


def picture(parts, xm):
    """The unlit front picture (H, W, 3) and its depth, nearest surface first."""
    x0, x1, y0, y1 = WIN
    W, H = int((x1 - x0) / MM), int((y1 - y0) / MM)
    img = np.ones((H, W, 3)); zb = np.full((H, W), -np.inf)
    for tris, uv, tex in parts:
        th, tw = tex.shape[:2]
        q = np.stack([(tris[..., 0] - xm - x0) / MM, (y1 - tris[..., 1]) / MM, tris[..., 2]], -1)
        for (a, b, c), (ua, ub, uc) in zip(q, uv):
            lx, hx = int(max(0, min(a[0], b[0], c[0]))), int(min(W - 1, max(a[0], b[0], c[0])))
            ly, hy = int(max(0, min(a[1], b[1], c[1]))), int(min(H - 1, max(a[1], b[1], c[1])))
            if hx < lx or hy < ly: continue
            X, Y = np.meshgrid(np.arange(lx, hx + 1) + 0.5, np.arange(ly, hy + 1) + 0.5)
            den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
            if abs(den) < 1e-12: continue
            w0 = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / den
            w1 = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / den
            w2 = 1 - w0 - w1
            m = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
            z = w0 * a[2] + w1 * b[2] + w2 * c[2]
            sub = zb[ly:hy + 1, lx:hx + 1]
            m &= z > sub
            if not m.any(): continue
            sub[m] = z[m]
            u = w0 * ua[0] + w1 * ub[0] + w2 * uc[0]
            v = w0 * ua[1] + w1 * ub[1] + w2 * uc[1]
            px = np.clip(((u % 1) * tw).astype(int), 0, tw - 1)
            py = np.clip(((1 - v % 1) * th).astype(int), 0, th - 1)
            img[ly:hy + 1, lx:hx + 1][m] = tex[py[m], px[m]]
    return img, zb


def skin_depth(name, S, xm):
    """The depth of KOTOR's skin alone (`k0`, hair and cloth removed) at each pixel of the front picture."""
    v, t = obj(f"{S}/k0/{name}_kotor.obj")
    x0, x1, y0, y1 = WIN
    W, H = int((x1 - x0) / MM), int((y1 - y0) / MM)
    zb = np.full((H, W), -np.inf)
    q = np.stack([(v[t][..., 0] - xm - x0) / MM, (y1 - v[t][..., 1]) / MM, v[t][..., 2]], -1)
    for a, b, c in q:
        lx, hx = int(max(0, min(a[0], b[0], c[0]))), int(min(W - 1, max(a[0], b[0], c[0])))
        ly, hy = int(max(0, min(a[1], b[1], c[1]))), int(min(H - 1, max(a[1], b[1], c[1])))
        if hx < lx or hy < ly: continue
        X, Y = np.meshgrid(np.arange(lx, hx + 1) + 0.5, np.arange(ly, hy + 1) + 0.5)
        den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(den) < 1e-12: continue
        w0 = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / den
        w1 = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / den
        m = (w0 >= 0) & (w1 >= 0) & (1 - w0 - w1 >= 0)
        z = w0 * a[2] + w1 * b[2] + (1 - w0 - w1) * c[2]
        sub = zb[ly:hy + 1, lx:hx + 1]
        m &= z > sub
        sub[m] = z[m]
    return zb


DARK = 0.25   # a band is dark when it is at least 25% darker than the forehead's skin


def band(img, cover, xm, x, lo, hi):
    """The painted brow on the column at x: the highest band whose colour differs from the forehead's skin between heights lo and hi, as its centre (its strongest point), its top
    and bottom edges (mm) and its contrast against the forehead's skin above it. The brow is the highest dark band because the eye's
    makeup, the lash line and painted lid shadows all lie below it, and on Bastila the makeup is darker than the brow. Pixels covered by
    hair or cloth (`cover`) are not read. None when the column is mostly covered or has no dark band."""
    x0, x1, y0, y1 = WIN
    j = int((x - xm - x0) / MM)
    if not 2 <= j < img.shape[1] - 2: return None
    col = img[:, j - 2:j + 3].mean(1)
    cov = cover[:, j - 2:j + 3].any(1)
    ys = y1 - (np.arange(len(col)) + 0.5) * MM
    from scipy.ndimage import gaussian_filter1d
    col = gaussian_filter1d(col, 0.5 / MM, axis=0)
    w = np.flatnonzero((ys > lo) & (ys < hi))
    if not len(w) or cov[w].mean() > 0.3: return None
    above = (ys > hi - 5) & (ys < hi + 15) & ~cov
    if not above.any(): return None
    skin = np.median(col[above], 0)
    # how far each row's colour is from the forehead's skin, as a share of the skin's brightness. Brows are mostly darker than the skin,
    # but the Handmaiden's and Jolee's are painted white or grey, so lighter counts as well.
    s = -np.linalg.norm(col - skin, axis=1) / max(np.linalg.norm(skin), 1e-6)
    dark = (s < -DARK) & ~cov
    # rows from the top of the window down. The brow is the first valley: going down into it until the colour comes back toward the skin
    # by 0.03. A run that starts at the window's top edge is a painted hairline, as on n_dodonnah, and is skipped.
    order = w[np.argsort(-ys[w])]
    c, k0 = None, 0
    if dark[order[0]]:
        while k0 < len(order) and dark[order[k0]]: k0 += 1
    for i in range(k0, len(order)):
        k = order[i]
        if not dark[k]: continue
        if c is None or s[k] <= s[c]: c = k
        elif s[k] > s[c] + 0.03: break
    if c is None: return None
    half = 0.5 * s[c]
    a = c
    while a > 0 and s[a - 1] < half: a -= 1
    b = c
    while b < len(s) - 1 and s[b + 1] < half: b += 1
    return {"centre": float(ys[c]), "top": float(ys[a]), "bottom": float(ys[b]), "contrast": float(-s[c])}


def sheet(S, heads, out, cols=3):
    """The front pictures with the rim (light blue), the painted brow's readings (yellow) and the landmarks' brow (red) and crease
    (orange) on them."""
    from PIL import ImageDraw
    J = json.load(open(f"{S}/lm.json")); P = json.load(open(f"{S}/paint.json"))
    x0, x1, y0, y1 = WIN
    tiles = []
    for h in heads:
        im = Image.open(f"{S}/paint/{h}.png").convert("RGB"); d = ImageDraw.Draw(im); j = J[h]; xm = j["mirror_x"]
        px = lambda p: ((p[0] - xm - x0) / MM, (y1 - p[1]) / MM)
        for s in ("left", "right"):
            for p in j.get(f"rim_{s}", []):
                x, y = px(p); d.point((x, y), fill=(0, 220, 255))
            for key in ("root", "inner", "mid", "outer"):
                o = P.get(h, {}).get(f"{key}_{s}")
                if o:
                    x, _ = px([o["x"], 0]); d.line([(x - 6, (y1 - o["centre"]) / MM), (x + 6, (y1 - o["centre"]) / MM)], fill=(255, 230, 0), width=2)
                for name, col in (("brow_front", (230, 0, 0)), ("crease", (255, 140, 0))):
                    if f"{name}_{key}_{s}" in j:
                        x, y = px(j[f"{name}_{key}_{s}"]); d.ellipse([x - 4, y - 4, x + 4, y + 4], outline=col, width=2)
        d.text((4, 4), h, fill=(255, 255, 255))
        tiles.append(im)
    W, H = tiles[0].size
    out_im = Image.new("RGB", (W * cols, H * ((len(tiles) + cols - 1) // cols)), "white")
    for i, t in enumerate(tiles): out_im.paste(t, (W * (i % cols), H * (i // cols)))
    out_im.save(out)


if __name__ == "__main__" and os.environ.get("PAINT_SHEET"):
    S, out = sys.argv[1], sys.argv[2]
    sheet(S, sys.argv[3:] or sorted(json.load(open(f"{S}/lm.json"))), out)
    sys.exit(0)

if __name__ == "__main__":
    S = sys.argv[1]
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[2:] or sorted(J)
    path = f"{S}/paint.json"
    out = json.load(open(path)) if os.path.exists(path) else {}
    os.makedirs(f"{S}/paint", exist_ok=True)
    for h in heads:
        j = J[h]; xm = j["mirror_x"]
        img, zb = picture(kotor_textured(h, f"{S}/k0"), xm)
        # hair or cloth: a textured surface more than 1 mm in front of the bare skin
        cover = zb > skin_depth(h, S, xm) + 1.0
        Image.fromarray((img * 255).astype(np.uint8)).save(f"{S}/paint/{h}.png")
        o = {}
        for s in ("left", "right"):
            if f"inner_corner_{s}" not in j: continue
            rim = np.array(j[f"rim_{s}"]); xi, xo = j[f"inner_corner_{s}"][0], j[f"outer_corner_{s}"][0]
            for key in ("root", "inner", "mid", "outer"):
                x = column_x(key, xi, xo, xm)
                up = rim[rim[:, 1] > j[f"eye_centre_{s}"][1]]
                ry = up[np.argmin(np.abs(up[:, 0] - x))][1] if len(up) else j[f"eye_centre_{s}"][1] + 5
                b = band(img, cover, xm, x, ry + 3, ry + 30)
                if b: o[f"{key}_{s}"] = dict(b, x=x, rim_top=float(ry))
        out[h] = o
        print(h, " ".join(f"{k}:{v['centre']:.1f}({v['contrast']:.2f})" for k, v in o.items()), flush=True)
    json.dump(out, open(path, "w"))
