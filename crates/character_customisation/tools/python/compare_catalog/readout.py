"""The numbers and the silhouette overlays of one set of the comparison catalog, after shoot.mjs. (Not named numbers.py, which would hide the standard library module of that name.)

Per head, in head-frame mm (y up, the frame both heads share on the page; nothing is lined up), it reads the heights of the eyes (the
eyeball centres), the brow (the front-most point of the middle profile 5 to 35 mm over the eyes), the nose tip, the nose's base, the line
between the lips, the chin's bottom and the top of the skull, on KOTOR (kotor_prep.py) and on the page's own build of our head. It then
runs the standing readings that exist on the builds: the eye check (eyes_check.py, against the reference set), the proportions of the lower
face (face_prop.py) and the skin between the nose and the upper lip (mouth_skin.py, against the reference set).

The overlays put the flat silhouettes in one picture, in the shared world frame: KOTOR red, the reference set (viewer 2) blue, this set
green. Each landmark gets a line across at its height (at its depth in the top view): solid for KOTOR, dashed for ours, in the head's colour.

Usage: python -I readout.py <set dir> [reference set dir]   (no reference: the set is its own reference, as viewer 2 is)
Writes <set dir>/<head>/numbers.json and <set dir>/<head>/overlay_<view>.png, and <set dir>/readings.json."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "readings"), HERE]
from face_place import *
from kotor_prep import brow
from PIL import Image, ImageDraw, ImageFont

FT = T[SKIN[T].all(1)]
MARKS = ["skull top", "brow", "eyes", "nose tip", "nose base", "lip line", "chin bottom"]
RED, BLUE, GREEN = (235, 70, 60), (70, 140, 255), (60, 210, 90)
PY = sys.executable


def ours(set_dir, h):
    P = read_dir(os.path.join(set_dir, "builds"), h)
    L = {k: (None if v is None else [0.0, float(v[0]), float(v[1])]) for k, v in landmarks(*profile(P, FT), our_line(P)).items()}
    ef = os.path.join(set_dir, "eyes", f"{h}.json")
    if os.path.exists(ef):
        b = LOCAL(np.array([x["c"] for x in json.load(open(ef))["balls"]]))
    else:
        b = P[[np.argmax(P[:, 0])]] * 0
    L["eyes"] = [0.0, float(b[:, 1].mean()), float(b[:, 2].mean())]
    L["brow"] = brow(P, FT, L["eyes"][1])
    k = np.argmax(np.where(SKIN, P[:, 1], -1e9))
    L["skull top"] = [0.0, float(P[k, 1]), float(P[k, 2])]
    return L


def project(cam, p, size):
    M = np.array(cam["proj"]).reshape(4, 4).T @ np.array(cam["view"]).reshape(4, 4).T
    q = M @ np.r_[p, 1.0]
    q = q[:3] / q[3]
    return (q[0] + 1) / 2 * size, (1 - q[1]) / 2 * size


def mask(f):
    return np.asarray(Image.open(f).convert("L")) > 128


def outline(m):
    e = m.copy()
    e[1:, :] &= m[:-1, :]; e[:-1, :] &= m[1:, :]; e[:, 1:] &= m[:, :-1]; e[:, :-1] &= m[:, 1:]
    o = m & ~e
    return o | np.roll(o, 1, 0) | np.roll(o, 1, 1)


def overlay(out, size, layers, lines, font):
    img = np.zeros((size, size, 3), float) + 18
    for m, col in layers:
        img[m] = img[m] * 0.75 + np.array(col) * 0.25
    for m, col in layers:
        img[outline(m)] = col
    im = Image.fromarray(img.clip(0, 255).astype(np.uint8))
    d = ImageDraw.Draw(im)
    for row, col, dashed, label, side in lines:
        if dashed:
            for x in range(0, size, 14):
                d.line([(x, row), (x + 7, row)], fill=col, width=1)
        else:
            d.line([(0, row), (size, row)], fill=col, width=1)
        if label:
            d.text((6 if side == 0 else size - 6 - d.textlength(label, font=font), row - 17), label, fill=col, font=font)
    im.save(out)


def run(args, env):
    r = subprocess.run([PY, "-I", *args], capture_output=True, text=True, env={**os.environ, **env}, cwd=os.path.join(HERE, "readings"))
    return r.stdout + r.stderr


def main():
    set_dir = os.path.abspath(sys.argv[1])
    ref_dir = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else set_dir
    kdir = os.path.join(os.path.dirname(set_dir), "_kotor")
    hs = [h for h in sorted(os.listdir(set_dir)) if os.path.exists(os.path.join(set_dir, h, "shot.json"))]
    hs_ref = [h for h in hs if os.path.exists(os.path.join(ref_dir, "builds", f"{h}.bin"))]
    font = ImageFont.load_default(size=15)
    # the standing readings, on the heads both sets have
    env = {"CATALOG_HEADS": ",".join(hs_ref)}
    R = {"log": {}}
    tmp = os.path.join(set_dir, "_readings"); os.makedirs(tmp, exist_ok=True)
    pairs = [f"reference={ref_dir}/eyes:{ref_dir}/builds"] + ([f"set={set_dir}/eyes:{set_dir}/builds"] if ref_dir != set_dir else [])
    R["log"]["eye check"] = run(["eyes_check.py", *pairs], {**env, "OUT": f"{tmp}/eyes.json"})
    R["log"]["proportions"] = run(["face_prop.py", f"{tmp}/prop.json", f"set={set_dir}/builds"], env)
    R["log"]["skin above the lip"] = run(["mouth_skin.py", f"{ref_dir}/builds", f"set={set_dir}/builds"], {**env, "OUT": f"{tmp}/skin.json"})
    eyes = json.load(open(f"{tmp}/eyes.json")) if os.path.exists(f"{tmp}/eyes.json") else {}
    prop = json.load(open(f"{tmp}/prop.json")) if os.path.exists(f"{tmp}/prop.json") else {}
    skin = json.load(open(f"{tmp}/skin.json")) if os.path.exists(f"{tmp}/skin.json") else {}
    json.dump(R, open(os.path.join(set_dir, "readings.json"), "w"), indent=1)
    for h in hs:
        K = json.load(open(os.path.join(kdir, f"{h}.json")))["mm"]
        O = ours(set_dir, h)
        Rf = ours(ref_dir, h) if ref_dir != set_dir and h in hs_ref else None
        rows = []
        for n in MARKS:
            k, o = K.get(n), O.get(n)
            r = Rf.get(n) if Rf else None
            rows.append({"name": n, "kotor": None if k is None else round(k[1], 1), "ours": None if o is None else round(o[1], 1),
                         "ours minus kotor": None if k is None or o is None else round(o[1] - k[1], 1),
                         "reference": None if r is None else round(r[1], 1)})
        lab = "set" if ref_dir != set_dir else "reference"
        st = {}
        e = eyes.get(lab, {}).get(h)
        if e:
            st["eye check"] = {s: {k: round(e[s][k], 2) for k in ("off_in", "off_up", "aim_in", "aim_up")} for s in ("left", "right")}
        if prop.get("set", {}).get(h):
            st["proportions"] = {"kotor": prop["kotor"][h], "ours": prop["set"][h]}
        if skin.get("set", {}).get(h) is not None:
            st["skin above the lip"] = {"ours": round(skin["set"][h], 2), "reference": round(skin["reference"][h], 2), "flagged": h in skin["flagged"].get("set", [])}
        shot = json.load(open(os.path.join(set_dir, h, "shot.json")))
        json.dump({"head": h, "heights": rows, "standing": st, "bald": shot.get("bald"), "gpu": shot.get("gpu")}, open(os.path.join(set_dir, h, "numbers.json"), "w"), indent=1)
        size = shot["size"]
        for view in ("front", "left", "top"):
            cam = shot["cams"]["sil_" + view]
            layers = [(mask(os.path.join(set_dir, h, "sil", f"kotor_{view}.png")), RED)]
            heads_l = [(K, RED, False)]
            if ref_dir != set_dir and h in hs_ref:
                layers.append((mask(os.path.join(ref_dir, h, "sil", f"ours_{view}.png")), BLUE)); heads_l.append((Rf, BLUE, True))
                layers.append((mask(os.path.join(set_dir, h, "sil", f"ours_{view}.png")), GREEN)); heads_l.append((O, GREEN, True))
            else:
                layers.append((mask(os.path.join(set_dir, h, "sil", f"ours_{view}.png")), BLUE)); heads_l.append((O, BLUE, True))
            lines = []
            for i, (L, col, dashed) in enumerate(heads_l):
                for n in MARKS[1:]:
                    p = L.get(n)
                    if p is None:
                        continue
                    _, row = project(cam, WORLD(np.array(p)), size)
                    lines.append((row, col, dashed, n if i == 0 else None, 0))
            overlay(os.path.join(set_dir, h, f"overlay_{view}.png"), size, layers, lines, font)
        print(h, " ".join(f"{r['name']} {r['ours minus kotor']:+.1f}" for r in rows if r["ours minus kotor"] is not None))


if __name__ == "__main__":
    main()
