"""New nose sliders on top of MakeHuman's 21, made from what MakeHuman's solved nose leaves over (version 4, section 9.4, steps 4 and 5).
David asked for this on 2026-11-25: "please try and figure out sliders by yourself".

The leftover of each head is the nose's target minus the head built with MakeHuman's solved values (as in leftover.py), in the nose's
head frame. Then:
- its mean over the heads becomes a fixed base movement, applied to every head at full strength ("Nose base", not a slider);
- the main patterns of what is left (principal modes over the heads) become sliders, NEW of them.
Each movement is made mirror-symmetric through MakeHuman's own mirror pairs, smoothed over the mesh (SMOOTH rounds of Taubin's method),
and kept at zero inside the nostrils and the lid pieces. It also fades out near the nostrils' openings (HOLE_NEAR, HOLE_FADE). A slider's unit moves its largest point by 1 mm, and each head's starting value is
its pattern's score in those units. The range is KOTOR's values plus a quarter on each side. All are added after the build's smoothing
(kind "after"), as the validated nose's sliders are.

Usage: python -I nose_add.py <scratch dir> <out sliders.json> [NEW]   (env SMOOTH, default 3)"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

S, out_f = sys.argv[1:3]
NEW = int(sys.argv[3]) if len(sys.argv) > 3 else 4
SMOOTH = int(os.environ.get("SMOOTH", "3"))
R3 = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3"
M = json.load(open(need(f"{R3}/targets/meta.json")))
AX, O, SC = np.array(M["frame"]["axes"]), np.array(M["frame"]["origin"]), M["frame"]["scale"]
n = M["merged"]
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
group = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)
Z = zones()
pose = np.isin(Z, ["forehead", "brows", "around the eyes", "cheeks", "jaw"])
X = {h: np.fromfile(need(f"{R3}/targets/{h}.f32"), "<f4").reshape(-1, n, 3).astype(float) for h in M["heads"]}
rm = np.mean([X[h][1] for h in M["heads"]], 0)
w = np.clip((rm[:, 1] + 8) / 6, 0, 1); w = (w * w * (3 - 2 * w))[:, None]
weight = np.array(M["zone"], float) * ~np.array(M["hidden"], bool) * ~np.array(M["held"], bool)
L = []
for h in M["heads"]:
    T = w * X[h][0] + (1 - w) * np.fromfile(need(f"{R3}/targets/{h}.clean.f32"), "<f4").reshape(n, 3)
    p, q = f32(f"{S}/b_sn_mh_nose/{h}.bin"), f32(f"{S}/b_starts/{h}.bin")
    R, t = rigid(p[pose], q[pose])
    b = (((p @ R.T + t) - O) @ AX.T) * SC
    L.append((T - b[first]) * weight[:, None])
L = np.array(L)

# the merged mesh's neighbours, and MakeHuman's mirror partner of each merged vertex
T4 = tris()
Tm = group[T4]
nb = [set() for _ in range(n)]
for a, b, c in Tm:
    nb[a] |= {b, c}; nb[b] |= {a, c}; nb[c] |= {a, b}
nb = [np.array(sorted(x - {i})) for i, x in enumerate(nb)]
raw = np.array(json.load(open(need(os.path.join(DATA, "likeness/head.json"))))["pos"]).reshape(-1, 3)
d, mir4 = cKDTree(raw).query(raw * [-1, 1, 1])
mir = group[mir4[first]]
still = ~(weight > 0)  # the nostrils' insides, the lid pieces and the held skin stay still; so does everything outside the mask
free = weight > 0
# the nostrils' openings stay out of the new movements (version 4, section 9.3): each movement fades from 0 at HOLE_NEAR mm from the
# nostrils' insides to full at HOLE_NEAR + HOLE_FADE mm, as the validated nose's wing sliders do
HOLE_NEAR, HOLE_FADE = float(os.environ.get("HOLE_NEAR", "1")), float(os.environ.get("HOLE_FADE", "6"))
hidden = np.array(M["hidden"], bool)
nostril = hidden & (np.abs(rm[:, 0]) < 25) & (rm[:, 1] < -25) & (rm[:, 1] > -60) & (rm[:, 2] > 0)
if not nostril.any():
    raise SystemExit("no nostril vertices found")
dist = cKDTree(rm[nostril]).query(rm)[0]
hole = np.clip((dist - HOLE_NEAR) / HOLE_FADE, 0, 1)
hole = (hole * hole * (3 - 2 * hole))[:, None]
# the eyes stay out too: the mask reaches the eyes' inner corners, where the leftover belongs to the eye construction. Each movement is 0
# within EYE_NEAR mm of an eyeball's centre and above TOP mm over the eye line, and fades in over EYE_FADE mm
EYE_NEAR, EYE_FADE, TOP = (float(os.environ.get(k, v)) for k, v in (("EYE_NEAR", "18"), ("EYE_FADE", "6"), ("TOP", "4")))
eyes = ((base_eyes() - O) @ AX.T) * SC
de = np.min([np.linalg.norm(rm - e, axis=1) for e in eyes], 0)
ef = np.clip((de - EYE_NEAR) / EYE_FADE, 0, 1) * np.clip((TOP - rm[:, 1]) / EYE_FADE, 0, 1)
hole = hole * (ef * ef * (3 - 2 * ef))[:, None]


def clean(m):
    """Mirror-symmetric (x flips sign), smoothed over the mesh, zero where the mask is zero."""
    m = 0.5 * (m + m[mir] * [-1, 1, 1])
    for _ in range(SMOOTH):
        for f in (0.5, -0.53):
            avg = np.array([m[k].mean(0) if len(k) else np.zeros(3) for k in nb])
            m = m + f * (avg - m) * free[:, None]
    m[still] = 0
    return m * hole


def world(m):
    """Head-frame mm per merged vertex to metres per vertex of the 4,750."""
    return (m @ AX / SC)[group]


mean = clean(L.mean(0))
var = L - L.mean(0)
U, sv, Vt = np.linalg.svd(var.reshape(len(L), -1), full_matrices=False)
sliders = [{"name": "Nose base", "kind": "after", "zone": "nose_add", "unit": "", "low": 0.0, "high": 1.0, "fixed": True,
            "hint": "The part of KOTOR's noses that MakeHuman's nose misses on every head. It is always applied.", "group": "base",
            **{k: v for k, v in zip(("vertices", "moves"), (lambda W: (np.nonzero(np.abs(W).max(1) > 1e-8)[0].tolist(), None))(world(mean)))}}]
sliders[0]["moves"] = [round(float(x), 8) for x in world(mean)[sliders[0]["vertices"]].ravel()]
values = {h: {} for h in M["heads"]}
for k in range(NEW):
    m = clean(Vt[k].reshape(n, 3))
    peak = np.linalg.norm(m, axis=1).max()
    m = m / peak
    sc = U[:, k] * sv[k] * peak  # each head's value: its score in units of 1 mm at the peak
    Wm = world(m)
    v = np.nonzero(np.abs(Wm).max(1) > 1e-8)[0]
    lo, hi = float(sc.min()), float(sc.max())
    pad = 0.25 * (hi - lo)
    sliders.append({"name": f"Nose pattern {k + 1}", "kind": "after", "zone": "nose_add", "unit": "mm", "low": round(lo - pad, 3), "high": round(hi + pad, 3),
                    "hint": f"Pattern {k + 1} of what MakeHuman's nose leaves over, at 1 mm per unit at its largest point.", "group": "new",
                    "vertices": v.tolist(), "moves": [round(float(x), 8) for x in Wm[v].ravel()]})
    for i, h in enumerate(M["heads"]):
        values[h][f"nose_add:Nose pattern {k + 1}"] = float(sc[i])
json.dump({"vertex_count": VC, "sliders": sliders, "fields": []}, open(out_f, "w"))
json.dump(values, open(out_f.replace(".json", "_values.json"), "w"))
print(f"wrote {out_f}: the base and {NEW} sliders; shared part's peak {np.linalg.norm(mean, axis=1).max():.2f} mm")
