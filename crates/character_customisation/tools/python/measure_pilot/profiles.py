import os, sys, json, numpy as np
sys.path.insert(0, os.path.expanduser("~/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_rebuild"))
import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
from zonecommon import meta, kotor, skin_triangles, builds
from zone_cutscore import XS, YS, read, bounds
R = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad"
K = "/private/tmp/claude-501/-Users-david-perso-kjk/c59ede31-7e99-45db-9108-520e181220e2/scratchpad/zone/kotor_all"
m, *_ = meta(f"{R}/rebuild3"); heads = m["heads"]
B = builds(f"{R}/rebuild3", [f"rebuilt={R}/rebuild3/viewer_e10.bin"])
T, _, _ = skin_triangles(B["rebuilt"].shape[1])
J = json.load(open("junction.json"))
show = sys.argv[1].split(","); cols = [0, 4, 6]
fig, ax = plt.subplots(len(show), len(cols), figsize=(4 * len(cols), 4.2 * len(show)))
for r, h in enumerate(show):
    i = heads.index(h); kr = read(kotor(K, h)); orr = read(B["rebuilt"][i][T]); nas = bounds(kr)[1]
    for c, x in enumerate(cols):
        a = ax[r, c]; ci = XS.index(x)
        a.plot(kr[ci][1], YS, "k", lw=2.5, label="KOTOR"); a.plot(orr[ci][1], YS, color="tab:red", lw=1.6, label="ours")
        a.axhline(0, color="0.7", lw=.6); a.axhline(nas, color="0.5", ls="--", lw=.8)
        a.axhline(J[h]["kotor"][ci][0], color="k", ls=":", lw=1); a.axhline(J[h]["rebuilt"][ci][0], color="tab:red", ls=":", lw=1)
        a.set_title(f"{h}, {x} mm from the middle", fontsize=9); a.set_aspect("equal"); a.set_ylim(-10, 22)
        if r == 0 and c == 0: a.legend(fontsize=8)
        a.set_xlabel("depth (mm, face looks right)", fontsize=8); a.set_ylabel("height above eye line (mm)", fontsize=8)
plt.tight_layout(); plt.savefig(sys.argv[2], dpi=80)
