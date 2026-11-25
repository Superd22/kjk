"""Steps 2, 6 and 7: solves one slider set's values for all 57 heads from the shared base, against each head's target for one feature.

A head is the shared base, the fixed base movements and today's values of every other feature (the build <rest dir>/<head>.bin, made by
mhbuild.mjs with this feature's sliders at rest and ?starts=base), plus this set's movements. A slider's movement is read from the kit's
own build of that slider alone at -1 and at 1 on the shared base (<resp dir>, jobs.json), so the smoothing is in it. Ours are linear.
MakeHuman's use the decrease movement below 0 and the increase movement above 0.

The head is first lined up on its own preset with the start shapes (<preset dir>) by a turn and a shift fitted on the face skin outside the
nose and the mouth. That takes out only where the whole head sits, which belongs to the neck, and leaves the feature where the face puts it.

Targets:
nose   the nose's own targets (nose_rebuild/design.py with CLEAN and ROOT_SRC=live, as the validated nose was made): the cleaned free fit,
       with live's root, weighted by the nose's mask, on the merged vertices in the nose's head frame.
mouth  with MOUTH_TARGET=preset, each head's preset with its start shape on the mouth zone. Otherwise each head's wrap (input/heads/<head>/wrap) where it lies on KOTOR, on the mouth zone of kotor_fit.zones, and KOTOR's two mouth
       corners (CORNERS). These are not cleaned targets.

Each value is held in its range: ours in their own range, MakeHuman's in -RANGE to RANGE (RANGE=1 by default). MakeHuman's are pulled toward
0 by RIDGE_MH (mm^2 of mean squared gap per unit^2, 0.01 by default); ours by RIDGE_OURS per mm^2 (0.001). A MakeHuman slider whose two sides
both come out non-zero keeps its larger side, and the head is solved again.

Usage: python -I solve.py <feature: nose|mouth> <sets: e.g. nose,mh_nose> <rest dir> <resp dir> <preset dir> <out.json>"""
import json, os, sys
import numpy as np
from scipy.optimize import lsq_linear
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

feature, sets, rest_dir, resp_dir, preset_dir, out_f = sys.argv[1:7]
sets = sets.split(",")
RANGE = float(os.environ.get("RANGE", "1"))
RIDGE_MH = float(os.environ.get("RIDGE_MH", "0.01"))
RIDGE_OURS = float(os.environ.get("RIDGE_OURS", "0.001"))
R3 = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3"
names = heads()
Z = zones()
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
pose_sel = np.isin(Z, ["forehead", "brows", "around the eyes", "cheeks", "jaw"])

# the frame the targets and the readings are in, and each head's target and weights on vertex ids `vid`
if feature == "nose":
    M = json.load(open(need(f"{R3}/targets/meta.json")))
    AX, O, SC = np.array(M["frame"]["axes"]), np.array(M["frame"]["origin"]), M["frame"]["scale"]
    n = M["merged"]
    if n != len(first):
        raise SystemExit("the nose's targets are not on the merged vertices")
    X = {h: np.fromfile(need(f"{R3}/targets/{h}.f32"), "<f4").reshape(-1, n, 3).astype(float) for h in M["heads"]}
    root_mean = np.mean([X[h][1] for h in M["heads"]], 0)
    w = np.clip((root_mean[:, 1] + 8) / 6, 0, 1); w = (w * w * (3 - 2 * w))[:, None]
    TARGET = {h: w * X[h][0] + (1 - w) * np.fromfile(need(f"{R3}/targets/{h}.clean.f32"), "<f4").reshape(n, 3).astype(float) for h in M["heads"]}
    weight = np.array(M["zone"], float) * ~np.array(M["hidden"], bool) * ~np.array(M["held"], bool)
    vid = first
else:
    # the mouth in the head frame of the lip readings (measure::Frame::head, the same frame as the nose's targets). The surface target
    # is the wrap, our mesh laid on KOTOR's skin, where it lies on KOTOR. The free fit's mouth is 8 mm narrower than KOTOR's and the
    # wrap's is 5.5 mm narrower, so each head's two mouth corners are also pulled to KOTOR's own corners, read by `sliders lips cols`
    # (CORNERS, a JSON file { head: { L: [x, y, z], R: [x, y, z] } }), each with the weight of CORNER_W vertices of the surface.
    M = json.load(open(need(f"{R3}/targets/meta.json")))
    AX, O, SC = np.array(M["frame"]["axes"]), np.array(M["frame"]["origin"]), M["frame"]["scale"]
    surf = np.nonzero(Z == "mouth")[0]
    if os.environ.get("MOUTH_TARGET") == "preset":
        # the head's preset with its start shape (<preset dir>), which reads closest to KOTOR on every lip reading, on the mouth zone
        # and with no corner pull. It asks whether the set reaches today's mouth from the shared base.
        vid, weight = surf, np.ones(len(surf))
        TARGET = {h: ((f32(os.path.join(preset_dir, f"{h}.bin"))[vid] - O) @ AX.T) * SC for h in names}
        ONSCAN = {h: np.ones(len(vid), bool) for h in names}
    else:
        corners = json.load(open(need(os.environ["CORNERS"])))
        cw = float(os.environ.get("CORNER_W", "40"))
        land = {o["name"]: o["vertex"] for o in json.load(open(need(os.path.join(LF, "correspondence.json"))))["landmarks"]}
        vid = np.r_[surf, land["mouthCornerL"], land["mouthCornerR"]]
        weight = np.r_[np.ones(len(surf)), cw, cw]
        TARGET, ONSCAN = {}, {}
        for h in names:
            w = head_array(h, "wrap").astype(float)
            on = head_array(h, "on_scan").astype(bool)
            TARGET[h] = np.r_[((w[surf] - O) @ AX.T) * SC, [corners[h]["L"]], [corners[h]["R"]]]
            ONSCAN[h] = np.r_[on[surf], True, True]
keep = weight > 0.02
vid, weight = vid[keep], weight[keep]
TARGET = {h: t[keep] for h, t in TARGET.items()}
ONSCAN = {h: o[keep] for h, o in ONSCAN.items()} if feature == "mouth" else {h: np.ones(len(vid), bool) for h in names}
to_frame = lambda p: ((p - O) @ AX.T) * SC

# the sliders: one column per side
jobs = json.load(open(need(os.path.join(resp_dir, "..", "jobs_resp.json"))))
meta = json.load(open(need(os.path.join(preset_dir, "..", "b_starts_mh", "meta.json"))))["meta"]
rng = {f"{m['feature']}:{m['name']}": (m["low"], m["high"]) for m in meta}
zero = f32(os.path.join(resp_dir, "j0000.bin"))
cols = []  # (key, sign, movement (V, 3) in m, low, high)
for j in jobs:
    if j["label"] == "zero":
        continue
    f, name, v = j["label"].split("__")
    if f not in sets:
        continue
    mv = f32(os.path.join(resp_dir, j["name"] + ".bin")) - zero
    key = f"{f}:{name}"
    # KEEP="feature:name,..." keeps only those of our sliders (MakeHuman's all stay), for adding ours to MakeHuman's one at a time
    if os.environ.get("KEEP") is not None and not f.startswith("mh") and key not in os.environ["KEEP"].split(","):
        continue
    if f.startswith("mh"):
        # WIDE="mh_nose:Width1=1.5,...": a wider range for some of MakeHuman's sliders
        wide = dict(x.rsplit("=", 1) for x in os.environ.get("WIDE", "").split(",") if x)
        cols.append((key, int(v), mv, 0.0, float(wide.get(key, RANGE))))
    elif v == "1":
        lo, hi = rng[key]
        cols.append((key, 1, mv, lo, hi))
if not cols:
    raise SystemExit(f"no sliders for {sets}")
print(f"{feature}: {len(set(c[0] for c in cols))} sliders, {len(cols)} columns, {len(vid)} target vertices")

out, stats = {}, []
for h in names:
    wh = weight * ONSCAN[h]
    sw = np.sqrt(wh / wh.sum())
    B0 = f32(os.path.join(rest_dir, f"{h}.bin"))
    P = f32(os.path.join(preset_dir, f"{h}.bin"))
    R, t = rigid(B0[pose_sel], P[pose_sel])
    b = to_frame(B0[vid] @ R.T + t)
    A = np.stack([((c[2][vid] @ R.T) @ AX.T * SC) for c in cols], -1)  # (n, 3, k)
    rows = (A * sw[:, None, None]).reshape(-1, len(cols))
    rhs = ((TARGET[h] - b) * sw[:, None]).ravel()
    ridge = np.array([RIDGE_MH if c[0].startswith("mh") else RIDGE_OURS for c in cols])
    Am = np.vstack([rows, np.diag(np.sqrt(ridge))])
    bm = np.r_[rhs, np.zeros(len(cols))]
    lo = np.array([c[3] for c in cols]); hi = np.array([c[4] for c in cols])
    fixed = np.zeros(len(cols), bool)
    for _ in range(10):
        l2, h2 = lo.copy(), hi.copy(); l2[fixed] = 0; h2[fixed] = 1e-12
        x = lsq_linear(Am, bm, bounds=(l2, h2)).x
        clash = False
        for key in set(c[0] for c in cols if c[0].startswith("mh")):
            ks = [i for i, c in enumerate(cols) if c[0] == key]
            if len(ks) == 2 and x[ks[0]] > 1e-6 and x[ks[1]] > 1e-6:
                fixed[ks[int(np.argmin(x[ks]))]] = True; clash = True
        if not clash:
            break
    vals = {}
    for i, c in enumerate(cols):
        vals[c[0]] = vals.get(c[0], 0.0) + c[1] * float(x[i])
    gap0 = np.linalg.norm(TARGET[h] - b, axis=1)
    gap = np.linalg.norm(TARGET[h] - b - A @ x, axis=1)
    at_lim = sum(1 for k, v in vals.items() if (abs(abs(v) - RANGE) < 1e-3 * RANGE if k.startswith("mh") else (abs(v - rng[k][0]) < 1e-3 or abs(v - rng[k][1]) < 1e-3)) and v != 0)
    out[h] = vals
    stats.append({"head": h, "gap_before": float(np.average(gap0, weights=wh)), "gap": float(np.average(gap, weights=wh)),
                  "gap_p95": float(np.percentile(gap, 95)), "at_limit": at_lim, "sliders": len(vals)})
json.dump({"values": out, "stats": stats, "sets": sets, "range": RANGE}, open(out_f, "w"), indent=1)
g = np.array([s["gap"] for s in stats]); g0 = np.array([s["gap_before"] for s in stats]); L = np.array([s["at_limit"] for s in stats])
print(f"gap to the target: {np.median(g0):.2f} mm at rest, {np.median(g):.2f} mm solved (median of heads), worst {g.max():.2f}; "
      f"values at a limit per head: median {np.median(L):.0f}, mean {L.mean():.1f}, max {L.max()} of {len(out[names[0]])}")
