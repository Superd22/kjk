"""Height of the brow-root junction: on each vertical cut, the sharpest convex bend (the line turning from rising forward to the brow)
between the nasion and 22 mm above the eye line, on KOTOR and on ours. Prints our height minus KOTOR's per head."""
import os, sys, json, numpy as np
sys.path.insert(0, os.path.expanduser("~/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_rebuild"))
from zonecommon import meta, kotor, skin_triangles, builds
from zone_cutscore import XS, YS, read, bounds, bend
R = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad"
K = "/private/tmp/claude-501/-Users-david-perso-kjk/c59ede31-7e99-45db-9108-520e181220e2/scratchpad/zone/kotor_all"
m, *_ = meta(f"{R}/rebuild3"); heads = m["heads"]
B = builds(f"{R}/rebuild3", [f"live={R}/rebuild/live.bin", f"rebuilt={R}/rebuild3/viewer_e10.bin"])
T, _, _ = skin_triangles(B["live"].shape[1])


def junction(prof, lo):
    b = bend(prof)
    if b is None: return np.nan, np.nan
    sel = (YS > lo) & (YS <= 22)
    i = np.argmin(np.where(sel, b, np.inf))  # most negative curvature: convex, turning onto the brow
    return float(YS[i]), float(-b[i])


out = {}
for i, h in enumerate(heads):
    kr = read(kotor(K, h)); nas = bounds(kr)[1]
    r = {"nasion": nas}
    for name in ("kotor", "live", "rebuilt"):
        cuts = kr if name == "kotor" else read(B[name][i][T])
        r[name] = [junction(cuts[c][1], nas) for c in range(len(XS))]
    out[h] = r
json.dump(out, open("junction.json", "w"))
