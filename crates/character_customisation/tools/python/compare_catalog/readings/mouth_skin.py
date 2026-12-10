"""Creases and lumps in the skin between the nose and the upper lip, which the mouth's roughness reading (an RMS over all the mouth's skin)
dilutes: Kreia's skin above the upper lip on ma11 showed creases and lumps on both sides in the pictures and read as smooth there.

The region is the skin above the lip paint's upper border and below the nose zone, 28 mm each side of the middle (88 triangles picked on
the shared base, so every build reads the same ones). The reading is the RMS of the angle between every two neighbouring triangles of the
region, in degrees. A head is flagged when it reads over LIMIT (default 1.3) times the reference build's (viewer 2) and at least 2 degrees
more. Kreia reads 8.7 on ma11 against 5.9 on viewer 2, and pmha06 11.4 against 7.3; the target T11 reads 6.1 and 7.4.

Usage: python -I mouth_skin.py <reference dir> <label=build dir> ...   env OUT (json { label: { head: reading } }, and "flagged"), LIMIT"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mouth_lib import *

LIMIT = float(os.environ.get("LIMIT", "1.3"))
up = CURVES["UPPER"] @ REF
order = np.argsort(up[:, 0])
border = np.interp(REF[:, 0], up[order, 0], up[order, 1], left=np.nan, right=np.nan)
REGION = SKIN & (Z != "nose") & (np.abs(REF[:, 0]) < 28) & (REF[:, 1] > border + 0.3) & (REF[:, 2] > 5) & (REF[:, 1] < -40)
FTR = T[REGION[T].all(1)]
_e = {}
for t, tri in enumerate(FTR):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        _e.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
PAIRS = np.array([v for v in _e.values() if len(v) == 2])


def read(P):
    n = np.cross(P[FTR[:, 1]] - P[FTR[:, 0]], P[FTR[:, 2]] - P[FTR[:, 0]]); n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-15
    a = np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1)))
    return float(np.sqrt((a ** 2).mean()))


def main():
    ref = {h: read(read_dir(sys.argv[1], h)) for h in heads()}
    out = {"reference": ref, "flagged": {}}
    print(f"reference: {len(FTR)} triangles; median {np.median(list(ref.values())):.1f} degrees")
    for a in sys.argv[2:]:
        lab, d = a.split("=", 1)
        r = {h: read(read_dir(d, h)) for h in heads()}; out[lab] = r
        bad = sorted((h for h in r if r[h] > LIMIT * ref[h] and r[h] > ref[h] + 2), key=lambda h: -r[h] / ref[h])
        out["flagged"][lab] = bad
        print(f"{lab}: median {np.median(list(r.values())):.1f}; {len(bad)} heads flagged: " + ", ".join(f"{h} {r[h]:.1f} ({ref[h]:.1f})" for h in bad[:14]))
    if os.environ.get("OUT"): json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()
