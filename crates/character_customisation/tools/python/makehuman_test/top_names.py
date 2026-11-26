"""Plain names for the top of the face's local sliders (round 3), each from what it moves (top_describe.py), as a player reads it in the
menu. A positive value always means what the name says: where the slider's movement at +1 goes the other way along the named direction,
the slider is turned round (its movement, its range and every head's value change sign). The hints say what the slider moves, in words.

Usage: python -I top_names.py <brow set> <new set> <values.json> <new values.json>   (env TOPDIR as top_lib; the split file follows)."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import FR, FSC, LOCAL, TOPDIR

# the part's slider: (its name, the direction a positive value takes: 0 out from the middle, 1 up, 2 forward, the hint)
NAMES = {
    "Upper lid": ("Upper lid fullness", 2, "Brings the skin of the upper lid, between the lid's edge and the brow, forward, or sets it back into the socket."),
    "Lower lid": ("Lower lid fullness", 2, "Brings the skin under the lower lid forward, or sets it back toward the eyeball."),
    "Inner corner and the cheek beside the bridge": ("Fullness beside the bridge", 2, "Brings the skin between the inner corner of the eye and the bridge of the nose forward, or sets it back. The nose itself does not move."),
    "Inner corner and the cheek beside the bridge, shape 2": ("Hollow under the inner brow", 1, "Deepens the hollow under the inner end of the brow, above the inner corner of the eye, by moving its skin up and back, or fills it."),
    "Outer corner": ("Width at the outer corners", 0, "Moves the skin beyond the outer corners of the eyes, at the side of the face, outward or inward."),
    "Brow ridge": ("Brow ridge prominence", 2, "Brings the brow ridge over the eyes forward and outward, or sets it back."),
    "Brow ridge, shape 2": ("Upper brow fullness", 2, "Brings the upper part of the brow, toward the forehead, forward, or sets it back."),
    "Glabella": ("Glabella prominence", 2, "Brings the skin between the brows forward, or sets it back."),
    "Glabella, shape 2": ("Glabella height", 1, "Moves the skin between the brows up or down."),
    "Temple": ("Temple width", 0, "Moves the temples outward or inward."),
    "Temple, shape 2": ("Temple fullness", 2, "Brings the temples forward, or sets them back into a hollow."),
    "Forehead": ("Forehead width", 0, "Moves the sides of the forehead outward or inward."),
    "Forehead, shape 2": ("Forehead prominence", 2, "Brings the middle of the forehead forward, or sets it back."),
    "Cheek under the eye": ("Cheek fullness under the eye", 2, "Brings the cheek under the eye forward, or sets it back."),
    "Brow bar": ("Brow bar sharpness", 2, "Brings the lower edge of the brow ridge forward over the eye, so the brow turns into the socket more sharply, or softens it."),
}

src, dst, vin, vout = sys.argv[1:5]
S = json.load(open(need(os.path.join(TOPDIR, f"sliders_{src}.json"))))
sp = json.load(open(need(os.path.join(TOPDIR, f"split_{src}.json"))))
B = LOCAL(base())
flip = {}
for s, x in zip(S["sliders"], sp["extra"]):
    key = s["name"]
    if key not in NAMES:
        continue
    new, axis, hint = NAMES[key]
    v = np.array(s["vertices"])
    m = np.array(s["moves"]).reshape(-1, 3) @ FR.T * FSC
    mag = np.linalg.norm(m, axis=1)
    big = mag > 0.5 * mag.max()
    d = m[big].copy()
    d[:, 0] *= np.sign(B[v][big, 0])
    f = -1.0 if d.mean(0)[axis] < 0 else 1.0
    flip[f"brow:{key}"] = (f"brow:{new}", f)
    if f < 0:
        s["moves"] = [-q for q in s["moves"]]
        s["low"], s["high"] = -s["high"], -s["low"]
        x["d"] = [-q for q in x["d"]]
    s["name"], s["hint"] = new, hint + " The value is in mm at the place it moves most."
    print(f"{key:55s} -> {new}{' (turned round)' if f < 0 else ''}")
json.dump(S, open(os.path.join(TOPDIR, f"sliders_{dst}.json"), "w"))
json.dump(sp, open(os.path.join(TOPDIR, f"split_{dst}.json"), "w"))
json.dump({"heads": []}, open(os.path.join(TOPDIR, f"page_{dst}.json"), "w"))
V = json.load(open(need(vin)))
out = {h: {(flip[k][0] if k in flip else k): (x * flip[k][1] if k in flip else x) for k, x in vals.items()} for h, vals in V.items()}
json.dump(out, open(vout, "w"))
