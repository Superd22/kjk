"""Clay pictures of KOTOR's heads with the top of the face's landmarks on them. `draw.py <scratch> <out.png> [heads...]` reads
`<scratch>/lm.json` and the meshes of `<scratch>/k0` and `<scratch>/k1all`. The eyeballs are drawn; the lid pieces are not."""
import sys, json, os
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *
import importlib.util
_spec = importlib.util.spec_from_file_location("jaw_draw", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4", "draw.py"))
_jd = importlib.util.module_from_spec(_spec); _spec.loader.exec_module(_jd)
render, rot = _jd.render, _jd.rot
from PIL import Image, ImageDraw
from lm import KE, our_balls

VIEWS = [("front", 0, 0), ("three", 40, 0), ("profile", 90, 0), ("above", 0, 45)]
DOTS = {"inner_corner": (0, 0, 255), "outer_corner": (255, 0, 255), "upper_top": (0, 170, 0), "lower_bottom": (0, 170, 0),
        "crease_root": (255, 130, 0), "brow_front_root": (200, 0, 0), "crease_inner": (255, 130, 0), "crease_mid": (255, 130, 0), "crease_outer": (255, 130, 0),
        "brow_front_inner": (200, 0, 0), "brow_front_mid": (200, 0, 0), "brow_front_outer": (200, 0, 0), "temple_edge": (140, 0, 200)}
MIDDLE = {"glabella": (200, 0, 0), "nasion": (0, 150, 150)}
SIZE, SCALE = 400, 3.2
if os.environ.get("TOP_VIEWS"): VIEWS = [w for w in VIEWS if w[0] in os.environ["TOP_VIEWS"].split(",")]
if os.environ.get("TOP_SIZE"): SIZE = int(os.environ["TOP_SIZE"]); SCALE = 3.2 * SIZE / 400


def panel(h, S, J):
    v, t = load(h, f"{S}/k0", f"{S}/k1all")
    f = frame(h, f"{S}/k0")
    balls = [b.reshape(-1, 3) for *_, b in our_balls(h, f"{S}/k0")] if OURS else [f(np.array(e["ball"]).reshape(-1, 3)) for e in KE[h]]
    for b in balls:
        t = np.r_[t, len(v) + np.arange(len(b)).reshape(-1, 3)]; v = np.r_[v, b]
    j = J[h]
    centre = np.array([j["mirror_x"], 15.0, 0.0])
    row = Image.new("RGB", (SIZE * len(VIEWS), SIZE + 20), "white")
    for k, (name, yaw, pitch) in enumerate(VIEWS):
        img, at = render(v, t, rot(yaw, pitch), centre, size=SIZE, scale=SCALE)
        d = ImageDraw.Draw(img)
        def dot(p, col, r):
            (x, y), seen = at(p)
            if seen: d.ellipse([x - r, y - r, x + r, y + r], fill=col)
        if os.environ.get("TOP_PLAIN"):
            # link 2's pictures: KOTOR's own head with only the rim, so that the reference itself is what is looked at
            for s in ("left", "right"):
                for p in j.get(f"rim_{s}", []):
                    (x, y), seen = at(p)
                    if seen: d.ellipse([x - 1, y - 1, x + 1, y + 1], fill=(0, 200, 255))
            row.paste(img, (SIZE * k, 20))
            continue
        for s in ("left", "right"):
            # the rim in full: points hidden by the eyeball or by the smoothed skin the clay is drawn with are pale, because in profile
            # most of the rim lies behind them
            for p in j.get(f"rim_{s}", []):
                (x, y), seen = at(p)
                d.ellipse([x - 1.3, y - 1.3, x + 1.3, y + 1.3], fill=(0, 200, 255) if seen else (170, 230, 255))
            for p in j.get(f"inner_to_nose_{s}", [])[::2]: dot(p, (0, 140, 70), 1.2)
            for key in ("root", "inner", "mid", "outer"):
                for p in j.get(f"column_{key}_{s}", [])[::6]: dot(p, (120, 120, 120), 0.9)
            for key, col in DOTS.items():
                if f"{key}_{s}" in j: dot(j[f"{key}_{s}"], col, 3.2)
        for p in j.get("column_middle", [])[::6]: dot(p, (120, 120, 120), 0.9)
        for key, col in MIDDLE.items():
            if key in j: dot(j[key], col, 3.2)
        row.paste(img, (SIZE * k, 20))
    ImageDraw.Draw(row).text((4, 4), h, fill="black")
    return row


if __name__ == "__main__":
    S, out = sys.argv[1], sys.argv[2]
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[3:] or sorted(J)
    rows = [panel(h, S, J) for h in heads]
    # TOP_COLS heads side by side, for sheets of all 57
    n = int(os.environ.get("TOP_COLS", "1"))
    W, H = rows[0].width, rows[0].height
    sheet = Image.new("RGB", (W * n, H * ((len(rows) + n - 1) // n)), "white")
    for i, r in enumerate(rows): sheet.paste(r, (W * (i % n), H * (i // n)))
    sheet.save(out)
