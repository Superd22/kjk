"""Where a solved slider set still misses the nose's targets, and what kind of miss it is (version 4, section 9.4, step 5).

For each head, the leftover is the target minus the head built with the set's solved values, lined up on the face as solve.py does, on the
nose's mask. It is split in two:
shared   the mean leftover over the 57 heads. It is the same on every head, so it is a fixed base movement, not a slider.
varying  each head's leftover minus the mean. Its main patterns over the heads (principal modes) show where a slider is missing.
Pictures colour the base's nose by the size of the shared and the varying part, and each mode by its movement along the skin's normal
(red outward, blue inward), at its +1 standard deviation over the heads. A mode only shows where something is missing. What a slider moves
is named by David (decision 83).

Usage: python -I leftover.py <scratch dir> <set tag, as b_sn_<tag>> <out prefix> [modes]"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

S, tag, outp = sys.argv[1:4]
NM = int(sys.argv[4]) if len(sys.argv) > 4 else 4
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
on = weight > 0.02
L = []
for h in M["heads"]:
    T = w * X[h][0] + (1 - w) * np.fromfile(need(f"{R3}/targets/{h}.clean.f32"), "<f4").reshape(n, 3)
    p, q = f32(f"{S}/b_{tag}/{h}.bin"), f32(f"{S}/b_starts/{h}.bin")
    R, t = rigid(p[pose], q[pose])
    b = (((p @ R.T + t) - O) @ AX.T) * SC
    L.append((T - b[first]) * weight[:, None])
L = np.array(L)  # heads, merged vertices, 3 (head-frame mm)
mean = L.mean(0)
var = L - mean
shared = np.linalg.norm(mean, axis=1)
spread = np.sqrt((np.linalg.norm(var, axis=2) ** 2).mean(0))
tot = np.sqrt((np.linalg.norm(L, axis=2) ** 2).mean(0))
A = var[:, on].reshape(len(L), -1)
U, sv, Vt = np.linalg.svd(A, full_matrices=False)
share = sv ** 2 / (sv ** 2).sum()
print(f"leftover over the nose mask, RMS over heads and vertices: {np.sqrt((tot[on] ** 2).mean()):.2f} mm; shared part {np.sqrt((shared[on] ** 2).mean()):.2f} mm, "
      f"varying part {np.sqrt((spread[on] ** 2).mean()):.2f} mm")
print("share of the varying part per mode:", [f"{x:.0%}" for x in share[:8]])

# the base's nose in the head frame, its normals, and vertices per merged vertex
B = ((base() - O) @ AX.T) * SC
T = tris()
skin = u8("skin").astype(bool)
TV = T[skin[T].all(1)]
nv = np.zeros_like(B)
fn = np.cross(B[TV[:, 1]] - B[TV[:, 0]], B[TV[:, 2]] - B[TV[:, 0]])
for c in range(3):
    np.add.at(nv, TV[:, c], fn)
nv /= np.linalg.norm(nv, axis=1, keepdims=True) + 1e-12
centre = np.array([0.0, -28.0, 20.0])
VIEWS = [("three quarters", rot(30, 0)), ("front", rot(0, 0)), ("below", rot(0, -50))]


def tile(colour, text):
    ims = []
    for k, (name, R) in enumerate(VIEWS):
        im = Image.fromarray(render(B, TV, R, centre, size=260, scale=4.6, colour=colour))
        ImageDraw.Draw(im).text((4, 4), text if k == 0 else name, fill=(0, 0, 0))
        ims.append(np.asarray(im))
    return np.concatenate(ims, 1)


def signed(v, top):
    x = np.clip(v / top, -1, 1)[:, None]
    white = np.array([0.92, 0.92, 0.92])
    return np.where(x > 0, white + x * (np.array([0.85, 0.1, 0.1]) - white), white - x * (np.array([0.1, 0.3, 0.9]) - white))


rows = []
top = max(np.percentile(tot[on], 99), 0.5)
rows.append(tile(heat(tot[group], top), f"all of the leftover, 0 to {top:.1f} mm"))
rows.append(tile(heat(shared[group], top), "shared by every head (a fixed base movement)"))
rows.append(tile(heat(spread[group], top), "varies from head to head (missing sliders)"))
modes = []
for k in range(NM):
    m = np.zeros((n, 3))
    m[on] = (Vt[k] * sv[k] / np.sqrt(len(L))).reshape(-1, 3)
    mv = m[group]
    out = (mv * nv).sum(1)
    peak = np.abs(out).max()
    # which heads use this mode most, either way
    sc = U[:, k] * sv[k] / np.sqrt(len(L)) / (sv[k] / np.sqrt(len(L)))
    order = np.argsort(sc)
    modes.append({"mode": k + 1, "share": float(share[k]), "peak_mm": float(np.linalg.norm(mv, axis=1).max()),
                  "most_plus": [M["heads"][i] for i in order[::-1][:4]], "most_minus": [M["heads"][i] for i in order[:4]]})
    rows.append(tile(signed(out, peak), f"pattern {k + 1}: {share[k]:.0%} of the varying part, up to {np.linalg.norm(mv, axis=1).max():.1f} mm"))
Image.fromarray(np.concatenate(rows, 0)).save(outp + ".png")
json.dump({"modes": modes, "share": share[:12].tolist()}, open(outp + ".json", "w"), indent=1)
for m in modes:
    print(m)
print(outp + ".png")
