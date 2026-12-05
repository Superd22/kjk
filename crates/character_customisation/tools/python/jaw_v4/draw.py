"""Shaded pictures of KOTOR's heads with the jaw's landmarks and lines on them. `draw.py <scratch> <out.png> [heads...]` reads
`<scratch>/lm.json` and the meshes of `<scratch>/k0` and `<scratch>/k1all`."""
import sys, json
from common import *
from PIL import Image, ImageDraw

# name, yaw (degrees, turning the head to show its left side), pitch (degrees, looking up from below)
VIEWS = [("front", 0, 0), ("three", 40, 0), ("profile", 90, 0), ("below", 0, -60), ("threebelow", 40, -35)]
if os.environ.get("JAW_VIEWS"): VIEWS = [w for w in VIEWS if w[0] in os.environ["JAW_VIEWS"].split(",")]
COLOURS = {"chin_front": (0, 0, 255), "chin_fold": (0, 190, 255), "chin_bottom": (255, 0, 255), "chin_corner": (0, 170, 0),
           "throat_corner": (255, 130, 0), "jaw_corner_left": (150, 0, 0), "jaw_corner_right": (0, 60, 150),
           "ear_bottom_left": (140, 0, 200), "ear_bottom_right": (140, 0, 200), "neck_front": (110, 110, 110)}


def rot(yaw, pitch):
    a, b = np.radians(yaw), np.radians(pitch)
    Ry = np.array([[np.cos(a), 0, -np.sin(a)], [0, 1, 0], [np.sin(a), 0, np.cos(a)]])
    Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    return Rx @ Ry


def render(v, t, R, centre, size=320, scale=2.2):
    """A z-buffered picture in clay, lit from the camera's upper left. Returns the picture and a function that gives a point's pixel
    and whether it is in sight."""
    q = (v - centre) @ R.T
    px = np.c_[size / 2 + q[:, 0] * scale, size / 2 - q[:, 1] * scale, q[:, 2]]
    zb = np.full((size, size), -1e9); img = np.full((size, size), 255.0)
    light = np.array([-0.4, 0.5, 0.77]); light /= np.linalg.norm(light)
    n = np.cross(q[t[:, 1]] - q[t[:, 0]], q[t[:, 2]] - q[t[:, 0]])
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    for k, tri in enumerate(t):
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
        if not m.any(): continue
        z = w0 * a[2] + w1 * b[2] + w2 * c[2]
        sub = zb[y0:y1 + 1, x0:x1 + 1]
        m &= z > sub
        sub[m] = z[m]
        img[y0:y1 + 1, x0:x1 + 1][m] = 60 + 170 * abs(n[k] @ light)
    def at(p):
        r = (np.asarray(p) - centre) @ R.T
        x, y = size / 2 + r[0] * scale, size / 2 - r[1] * scale
        i, j = int(y), int(x)
        seen = 0 <= i < size and 0 <= j < size and r[2] >= zb[max(0, min(i, size - 1)) - 0, max(0, min(j, size - 1))] - 1.5
        return (x, y), seen
    return Image.fromarray(img.astype(np.uint8)).convert("RGB"), at


def panel(h, S, J):
    v, t = load(h, f"{S}/k0", f"{S}/k1all")
    j = J[h]
    centre = np.array([j["mirror_x"], -95.0, -30.0])
    row = Image.new("RGB", (320 * len(VIEWS), 340), "white")
    for k, (name, yaw, pitch) in enumerate(VIEWS):
        img, at = render(v, t, rot(yaw, pitch), centre)
        d = ImageDraw.Draw(img)
        for s, col in (("left", (220, 0, 0)), ("right", (0, 110, 230))):
            for p in (j[f"jaw_line_{s}"] if os.environ.get("JAW_EDGE") else []):
                (x, y), seen = at(p[:3])
                if seen: d.ellipse([x - 1.6, y - 1.6, x + 1.6, y + 1.6], fill=col)
        for s, col in (("left", (255, 150, 0)), ("right", (0, 200, 200))):
            for p in j.get(f"jaw_ridge_{s}") or []:
                (x, y), seen = at(p[:3])
                if seen: d.ellipse([x - 1.6, y - 1.6, x + 1.6, y + 1.6], fill=col)
        for s, col in (("left", (0, 150, 60)), ("right", (0, 150, 60))):
            for p in j.get(f"neck_seam_{s}") or []:
                (x, y), seen = at(p[:3])
                if seen: d.rectangle([x - 1.4, y - 1.4, x + 1.4, y + 1.4], fill=col)
        for key, col in COLOURS.items():
            if j.get(key) is None: continue
            (x, y), seen = at(j[key])
            if seen: d.ellipse([x - 4, y - 4, x + 4, y + 4], outline=col, width=2)
        row.paste(img, (320 * k, 20))
    ImageDraw.Draw(row).text((4, 4), h, fill="black")
    return row


if __name__ == "__main__":
    S, out = sys.argv[1], sys.argv[2]
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[3:] or sorted(J)
    rows = [panel(h, S, J) for h in heads]
    sheet = Image.new("RGB", (rows[0].width, 340 * len(rows)), "white")
    for i, r in enumerate(rows): sheet.paste(r, (0, 340 * i))
    sheet.save(out)
