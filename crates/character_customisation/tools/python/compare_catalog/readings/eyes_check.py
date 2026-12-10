"""The standing check of the eyes and the face's place, on every head, for any set: is a head cross-eyed, or has its face moved?

For each build (the page's eyeballs read by eyes_read.mjs, and the kit's build of the same page, mhbuild.mjs), per eye, in head-frame mm:
- off: the eye opening's centre against the eyeball's centre, across (positive toward the nose) and up. The opening is the skin's ring round
  the eyeball: the edges of only one skin triangle within 22 mm of its centre.
- aim: the eyeball's forward axis (its centre to the eye mesh's front pole, where the pupil is) against the head's
  forward axis, across (positive toward the nose) and up, in degrees.
And per head, against the reference build (the first one given, such as viewer 2 on port 8765): the height change of the eye openings,
the nose tip, the line between the lips and the chin's bottom (face_place.py's picks), in mm.

A head is flagged when an eye's opening moved toward the nose or up or down by more than LIMIT_MM (1.0) against the reference, an eye's aim
moved by more than LIMIT_DEG (2) degrees, or the eye openings moved up or down by more than LIMIT_MM.

Usage: python -I eyes_check.py <label=eyes dir:build dir> ...   (the first is the reference)   env OUT (json of every reading)"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from face_place import *

LIMIT_MM = float(os.environ.get("LIMIT_MM", "1.0"))
LIMIT_DEG = float(os.environ.get("LIMIT_DEG", "2"))
FT = T[SKIN[T].all(1)]
_e = {}
for t in FT:
    for a, b in ((0, 1), (1, 2), (2, 0)):
        k = (min(t[a], t[b]), max(t[a], t[b])); _e[k] = _e.get(k, 0) + 1
BOUND = np.array([k for k, n in _e.items() if n == 1])


def read(eyes_dir, build_dir, h):
    r = json.load(open(os.path.join(eyes_dir, h + ".json")))
    P = read_dir(build_dir, h)
    out = {}
    eye = LOCAL(np.array(r["eye"]).reshape(-1, 3))
    cs = [LOCAL(np.array(b["c"])[None])[0] for b in r["balls"]]
    for c in cs:
        side = "left" if c[0] > 0 else "right"
        inward = -1 if c[0] > 0 else 1  # toward the nose is -x for the left eye (+x), +x for the right
        # the eye mesh is a plain sphere: its pupil is the front pole, where its vertex rings meet (the position repeated most often)
        W = np.array(r["eye"]).reshape(-1, 3); k = [i for i, x in enumerate(cs) if x is c][0]; cw = np.array(r["balls"][k]["c"])
        on = W[np.abs(np.linalg.norm(W - cw, axis=1) - r["balls"][k]["r"]) < 2e-4]
        u, n = np.unique(np.round(on * 1e6).astype(np.int64), axis=0, return_counts=True)
        poles = LOCAL(u[np.argsort(-n)[:2]] / 1e6)
        apex = poles[np.argmax(poles[:, 2])]
        ax = (apex - c) / np.linalg.norm(apex - c)
        ring = np.unique(BOUND[(np.linalg.norm(P[BOUND[:, 0]] - c, axis=1) < 22) & (np.linalg.norm(P[BOUND[:, 1]] - c, axis=1) < 22)])
        rc = P[ring].mean(0)
        out[side] = {"ball": c.tolist(), "ring": rc.tolist(), "off_in": float(inward * (rc[0] - c[0])), "off_up": float(rc[1] - c[1]),
                     "aim_in": float(np.degrees(np.arctan2(inward * ax[0], ax[2]))), "aim_up": float(np.degrees(np.arctan2(ax[1], ax[2]))), "ring_n": int(len(ring))}
    L = landmarks(*profile(P, FT), our_line(P))
    out["face"] = {n: (None if L.get(n) is None else float(L[n][0])) for n in ("nose tip", "lip line", "chin bottom")}
    out["face"]["eye openings"] = float(np.mean([out[s]["ring"][1] for s in ("left", "right")]))
    return out


def main():
    rows = [a.split("=", 1) for a in sys.argv[1:]]
    R = {lab: {h: read(*d.split(":", 1), h) for h in heads()} for lab, d in rows}
    ref = rows[0][0]
    for lab, _ in rows:
        off = np.array([[R[lab][h][s]["off_in"], R[lab][h][s]["off_up"], R[lab][h][s]["aim_in"], R[lab][h][s]["aim_up"]] for h in heads() for s in ("left", "right")])
        print(f"{lab}: opening against eyeball, toward the nose {np.median(off[:, 0]):+.2f} mm, up {np.median(off[:, 1]):+.2f} mm; aim toward the nose {np.median(off[:, 2]):+.1f} deg, up {np.median(off[:, 3]):+.1f} deg (medians)")
        if lab == ref:
            continue
        flags = []
        for h in heads():
            a, b = R[lab][h], R[ref][h]
            d = {s: [a[s][k] - b[s][k] for k in ("off_in", "off_up", "aim_in", "aim_up")] for s in ("left", "right")}
            fs = {n: (None if a["face"][n] is None or b["face"][n] is None else a["face"][n] - b["face"][n]) for n in a["face"]}
            bad = any(abs(x) > LIMIT_MM for s in d for x in d[s][:2]) or any(abs(x) > LIMIT_DEG for s in d for x in d[s][2:]) or abs(fs["eye openings"]) > LIMIT_MM
            if bad:
                flags.append(h)
            if h in ("p_bastilah", "pmhc04", "pmha06") or bad:
                print(f"  {h:22s}{' FLAG' if bad else '     '} vs {ref}: opening toward the nose L {d['left'][0]:+.2f} R {d['right'][0]:+.2f} mm, up L {d['left'][1]:+.2f} R {d['right'][1]:+.2f} mm; "
                      f"aim toward the nose L {d['left'][2]:+.1f} R {d['right'][2]:+.1f} deg; face height: " + ", ".join(f"{n} {'unread' if v is None else f'{v:+.1f}'}" for n, v in fs.items()))
        sh = np.array([[R[lab][h]["face"][n] - R[ref][h]["face"][n] if R[lab][h]["face"][n] is not None and R[ref][h]["face"][n] is not None else np.nan for n in ("eye openings", "nose tip", "lip line", "chin bottom")] for h in heads()])
        print(f"  {len(flags)} heads flagged; face height against {ref}, median (largest): " + ", ".join(f"{n} {np.nanmedian(sh[:, i]):+.1f} ({np.nanmax(np.abs(sh[:, i])):.1f})" for i, n in enumerate(("eye openings", "nose tip", "lip line", "chin bottom"))))
    if os.environ.get("OUT"):
        json.dump(R, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()
