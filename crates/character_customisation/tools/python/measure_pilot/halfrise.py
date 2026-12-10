"""Half-rise height of the brow-root junction: on each vertical cut, the height above the cut's deepest point (between 6 mm below and 12 mm
above the eye line) where the skin has come halfway forward from that depth to the brow's front (the most forward point up to 22 mm).
Our height minus KOTOR's, per head, in the middle (|x| <= 4) and at the sides (6 to 10 mm out), with KOTOR's mirror as the wobble."""
import os, sys, json, numpy as np
sys.path.insert(0, os.path.expanduser("~/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_rebuild"))
from zonecommon import meta, kotor, skin_triangles, builds
from zone_cutscore import XS, YS, read
R = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad"
K = "/private/tmp/claude-501/-Users-david-perso-kjk/c59ede31-7e99-45db-9108-520e181220e2/scratchpad/zone/kotor_all"
m, *_ = meta(f"{R}/rebuild3"); heads = m["heads"]
B = builds(f"{R}/rebuild3", [f"live={R}/rebuild/live.bin", f"rebuilt={R}/rebuild3/viewer_e10.bin"])
T, _, _ = skin_triangles(B["live"].shape[1])


def half(prof):
    ok = np.isfinite(prof)
    if ok.sum() < 40: return np.nan
    z = np.interp(np.arange(len(prof)), np.where(ok)[0], prof[ok])
    w = (YS >= -6) & (YS <= 12)
    i0 = np.where(w)[0][np.argmin(z[w])]
    top = z[i0:].max()
    mid = (z[i0] + top) / 2
    j = i0 + np.argmax(z[i0:] >= mid)
    return float(YS[j])


out = {}
for i, h in enumerate(heads):
    P = kotor(K, h); kr = read(P); Q = P.copy(); Q[:, :, 0] *= -1; km = read(Q)
    out[h] = {"kotor": [half(c[1]) for c in kr], "mirror": [half(c[1]) for c in km]}
    for name in ("live", "rebuilt"):
        out[h][name] = [half(c[1]) for c in read(B[name][i][T])]
json.dump(out, open("halfrise.json", "w"))
