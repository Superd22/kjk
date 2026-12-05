"""The eyes of the top of the face on the shared base (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The top of the face").

Link 8 of the old top of the face put each head's eyeball at KOTOR's eyeball centre, sized to pass through KOTOR's opening, by solving
Eye depth, Eye height, Eye spacing and Eyeball size on the old start shapes. Its ten curve handles are millimetres on the eyeball, so
once the eyeball sits where it did, the same handles give the same opening. This solves those four sliders again for every head built
on the shared base, by Gauss-Newton on slopes read from the kit (mhbuild.mjs jobs), and keeps every other value of the head.

The aim is KOTOR's eyeball of link 8 (top_face_v4_inputs/link8/kballs_rim: each eye's centre in world metres, and its radius as a
scale of our 12.3 mm). Our eyeball's centre is the mean of its 8 eyeball-centre vertices, and its radius is read from their ring as
viewer 2 reads it.

Usage: python -I top_eyes.py <build dir of the heads as they are (meta.json)> <work dir> <out values.json>
env PORT (the test stack), QUERY (the page's options), ROUNDS (3). Writes { head: { "eyes:<slider>": value } } with all 24 eye
sliders, and prints the eyeballs' distance to KOTOR's before and after."""
import json, os, subprocess, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

bdir, work, out_f = sys.argv[1:4]
ROUNDS = int(os.environ.get("ROUNDS", "3"))
HERE = os.path.dirname(os.path.abspath(__file__))
E = json.load(open(need(os.path.join(LF, "hq/lids/data/lid_edges.json"))))["eyes"]
POS = ["Eye depth", "Eye height", "Eye spacing", "Eyeball size"]
STEP = 0.5
bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
keys = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
names = heads()


def balls(B):
    """Each eye's centre (mm, world axes) and radius (mm), left then right."""
    out = []
    for k in "LR":
        ids = E[k]["eyeball_centre_vertices"]
        c = B[ids].mean(0)
        out.append((c * 1000, 12.3 * 1000 * np.sqrt(((B[ids] - c) ** 2).sum(1).mean()) / 6.907))
    return out


def aim(h):
    kb = json.load(open(need(os.path.join(DATA, "top_face_v4_inputs/link8/kballs_rim", f"{h}.json"))))
    ours = balls(f32(os.path.join(bdir, f"{h}.bin")))
    # kballs_rim's order: the eye nearest our left eye is the left one
    if np.linalg.norm(ours[0][0] - np.array(kb[0]["centre"]) * 1000) > np.linalg.norm(ours[0][0] - np.array(kb[1]["centre"]) * 1000):
        kb = kb[::-1]
    return np.r_[np.array(kb[0]["centre"]) * 1000, kb[0]["scale"] * 12.3, np.array(kb[1]["centre"]) * 1000, kb[1]["scale"] * 12.3]


def vec(bs):
    return np.r_[bs[0][0], bs[0][1], bs[1][0], bs[1][1]]


A = {h: aim(h) for h in names}
vals = {h: dict(zip(keys, bm["values"][h])) for h in names}
os.makedirs(work, exist_ok=True)


def build(jobs, tag):
    jf = os.path.join(work, f"jobs_{tag}.json")
    json.dump(jobs, open(jf, "w"))
    env = dict(os.environ, JOBS=jf)
    r = subprocess.run(["node", "mhbuild.mjs", os.path.join(work, tag)], cwd=HERE, env=env, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(r.stderr)
    return {j["name"]: f32(os.path.join(work, tag, j["name"] + ".bin")) for j in jobs}


def report(tag, res):
    d = np.array([np.r_[np.linalg.norm(res[h][0:3] - A[h][0:3]), np.linalg.norm(res[h][4:7] - A[h][4:7])] for h in names])
    r = np.array([np.r_[res[h][3] - A[h][3], res[h][7] - A[h][7]] for h in names])
    print(f"{tag}: eyeball centre to KOTOR's {np.median(d):.2f} mm median, {d.max():.2f} worst; radius {np.median(np.abs(r)):.2f} mm median, {np.abs(r).max():.2f} worst")


res = {h: vec(balls(f32(os.path.join(bdir, f"{h}.bin")))) for h in names}
report("as built", res)
for rnd in range(ROUNDS):
    jobs = []
    for h in names:
        jobs.append({"name": f"{h}__0", "head": h, "values": vals[h]})
        for p in POS:
            v = dict(vals[h]); v[f"eyes:{p}"] += STEP
            jobs.append({"name": f"{h}__{p}", "head": h, "values": v})
    got = build(jobs, f"r{rnd}")
    for h in names:
        y0 = vec(balls(got[f"{h}__0"]))
        J = np.stack([(vec(balls(got[f"{h}__{p}"])) - y0) / STEP for p in POS], 1)
        # the radius counts as much as a centre's axis
        dx = np.linalg.lstsq(J, A[h] - y0, rcond=None)[0]
        res[h] = y0
        for p, d in zip(POS, dx):
            vals[h][f"eyes:{p}"] += float(d)
    report(f"round {rnd} (before its step)", res)
jobs = [{"name": f"{h}__0", "head": h, "values": vals[h]} for h in names]
got = build(jobs, "final")
res = {h: vec(balls(got[f"{h}__0"])) for h in names}
report("solved", res)
json.dump({h: {k: v for k, v in vals[h].items() if k.startswith("eyes:")} for h in names}, open(out_f, "w"), indent=1)
lim = {f"eyes:{m['name']}": (m["low"], m["high"]) for m in bm["meta"] if m["feature"] == "eyes"}
for p in POS:
    x = np.array([vals[h][f"eyes:{p}"] for h in names])
    lo, hi = lim[f"eyes:{p}"]
    print(f"{p}: {x.min():.2f} to {x.max():.2f} (range {lo:.2f} to {hi:.2f}); {int(((x < lo) | (x > hi)).sum())} heads outside")
