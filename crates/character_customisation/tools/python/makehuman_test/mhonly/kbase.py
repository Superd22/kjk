"""MakeHuman sliders alone, from scratch: the KOTOR-average base of each sex, with no part of today's heads in it.

The first version of the test (starts.py, set mhk0) averaged free-fit-v2's version 5. Those fits start from today's slider heads and
hold the eye area on them, so the average carried today's eyes, lips, lids and nostrils. Here the free fit (free-fit-v2's free_fit)
starts from MakeHuman's own sex base (set mhs0) and holds nothing round the eyes (FF_EYE_HOLD=0, FF_EYE_FREE=0.001). The male start is
the average of the 32 male heads' fits, and the female start the average of the 25 female heads'. Nothing is faded.

With SMOOTH_ROUNDS set, the start is MakeHuman's sex base plus the average change of the fits, smoothed by that many rounds of Taubin
smoothing (head_sliders' smooth_change). The fits follow KOTOR's coarse lip triangles and the slit between its lips, and their average
keeps the dents and lumps that this leaves round the mouth. The smoothing keeps the broad change and takes out that fine part, so the
fine shape of the start is MakeHuman's own.

With SMOOTH_NEAR="a,b" as well, only the mouth's change is smoothed: a vertex within a mm of the lip line (on the shared base) takes
the smoothed change, one beyond b mm keeps the fits' own change, and in between the share falls smoothly. Elsewhere the fits' fine
change is wanted: it cancels MakeHuman's fine wrinkles on the cheeks and under the eyes, because KOTOR's skin there is smooth.

Usage: python -I kbase.py <free fit set dir> <sets dir> <out set> [<MakeHuman sex base set, default mhs0>]"""
import json, os, shutil, subprocess, sys, tempfile
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from lib import heads, f32
from sexbase_prep import sexes
from skull_lib import first, group, merged_tris

SMOOTH_ROUNDS = int(os.environ.get("SMOOTH_ROUNDS", "0"))
SMOOTH_NEAR = [float(x) for x in os.environ["SMOOTH_NEAR"].split(",")] if os.environ.get("SMOOTH_NEAR") else None
INPUT = os.path.expanduser("~/.claude/tools/likeness-fit-data/sliders/input")
REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../.."))


def smoothed(d):
    """The change d (4,750 x 3) after SMOOTH_ROUNDS rounds of Taubin smoothing over the merged vertices."""
    w = tempfile.mkdtemp()
    np.ascontiguousarray(merged_tris(), "<u4").tofile(os.path.join(w, "tris.u32"))
    np.ascontiguousarray(d[first], "<f8").tofile(os.path.join(w, "d.f64"))
    json.dump({"rounds": SMOOTH_ROUNDS}, open(os.path.join(w, "meta.json"), "w"))
    if SMOOTH_NEAR:
        b = np.fromfile(os.path.join(INPUT, "base.bin"), "<f8").reshape(-1, 3) * 1000
        line = b[np.fromfile(os.path.join(INPUT, "extra/lip_line.bin"), np.uint8) != 0]
        dist = np.min(np.linalg.norm(b[first][:, None] - line[None], axis=2), 1)
        t = np.clip((dist - SMOOTH_NEAR[0]) / (SMOOTH_NEAR[1] - SMOOTH_NEAR[0]), 0, 1)
        np.ascontiguousarray(1 - t * t * (3 - 2 * t), "<f8").tofile(os.path.join(w, "w.f64"))
    subprocess.run([os.path.join(REPO, "target/release/smooth_change"), w], check=True)
    out = np.fromfile(os.path.join(w, "out.f64"), "<f8").reshape(-1, 3)[group]
    shutil.rmtree(w)
    return out


fits, sets, out = sys.argv[1:4]
mh = sys.argv[4] if len(sys.argv) > 4 else "mhs0"
sx = sexes()
names = heads()
d = os.path.join(sets, out)
os.makedirs(d, exist_ok=True)
for k in "mf":
    members = [h for h in names if sx[h] == k]
    avg = np.mean([f32(os.path.join(fits, h + ".bin")) for h in members], 0)
    if SMOOTH_ROUNDS:
        b = f32(os.path.join(sets, mh, f"start_{k}.bin"))
        avg = b + smoothed(avg - b)
    avg.astype(np.float32).tofile(os.path.join(d, f"start_{k}.bin"))
    print(f"{k}: the average of {len(members)} fits")
json.dump({"note": f"the average of each sex's free fits from MakeHuman's sex base ({fits})" + (f", its change smoothed {SMOOTH_ROUNDS} rounds" if SMOOTH_ROUNDS else "") + (f" within {SMOOTH_NEAR} mm of the lip line" if SMOOTH_NEAR else ""), "sex": {h: sx[h] for h in names}, "values": {}},
          open(os.path.join(d, "mhonly.json"), "w"))
