"""MakeHuman sliders alone, step 3: solves every head's MakeHuman slider values on one base.

Each head is the kit's build of the head at its current values (<builds>/<head>.bin, from mhbuild.mjs on ?mhonly=<set>) plus each
MakeHuman slider's movement times its change. A slider's movement is read from prep.py's jobs: the kit's build of that slider alone at 1
and at -1, minus the build at rest. A slider whose two sides differ is solved as two values, of which only one may be non-zero. Every value
stays in its slider's range.

The target is KOTOR's real surface (skull_measure.kotor_surface: the raw mesh, or a haired head's bald reference, whose filled skull counts
FILL_W), read point to plane by head_sliders' sex_base_solve (Rust), on all the skin except the ears' flaps, the hidden insides and the skin
within EYE_MM (16) of the eyeballs' centres, which the eye curve builds. Changes are pulled toward 0 by RIDGE per unit^2, and every vertex's
change counts HOLD_W per mm^2 against the mean squared gap. The solver's shared correction is switched off (its fade is 0 everywhere), so
no head and no group gets a shape of its own.

A second pass starts from the kit's build at the first pass's values, so the eye curve's answer to the new skin is read again.

Usage: python -I solve.py <prep dir> <response dir> <set dir> <builds dir> <out set dir>
Reads <set dir>/mhonly.json (each head's sex and current values) and writes <out set dir>/mhonly.json with the solved values, the same
start shapes, and log.json (per head the gap to KOTOR on the solved skin before and after)."""
import json, os, shutil, subprocess, sys
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from skull_lib import *
from skull_measure import kotor_surface
from skull_solve_masks import FLAPS

RIDGE = float(os.environ.get("RIDGE", "0.01"))
HOLD_W = float(os.environ.get("HOLD_W", "0.02"))
FILL_W = float(os.environ.get("FILL_W", "0.2"))
MATCH_MM = float(os.environ.get("MATCH_MM", "12"))
EYE_MM = float(os.environ.get("EYE_MM", "16"))
ITER = int(os.environ.get("ITER", "6"))

prep, resp, setdir, builds, out = sys.argv[1:6]
os.makedirs(out, exist_ok=True)
S = json.load(open(need(os.path.join(setdir, "mhonly.json"))))
names = [h for h in heads() if not os.environ.get("HEADS") or h in os.environ["HEADS"].split(",")]
L0 = lambda p: (p[first] @ FR.T) * FSC  # a movement in base.bin's frame -> the head frame (mm), on merged vertices
z = f32(os.path.join(resp, "z.bin"))
R = {}
for j in json.load(open(need(os.path.join(prep, "jobs.json"))))[1:]:
    R[(j["slider"], j["at"])] = L0(f32(os.path.join(resp, j["name"] + ".bin")) - z)
sliders = json.load(open(need(os.path.join(prep, "sliders.json"))))
cols, lo, hi, owner, side = [], [], [], [], []
for i, s in enumerate(sliders):
    up, dn = R[(s["key"], 1.0)], R.get((s["key"], -1.0))
    if dn is not None and np.abs(up + dn).max() <= 0.02 * max(np.abs(up).max(), 1e-9):
        dn = None
    if dn is None:
        cols.append(up); lo.append(s["low"]); hi.append(s["high"]); owner.append(i); side.append(0)
    else:
        cols.append(up); lo.append(0.0); hi.append(max(s["high"], 0.0)); owner.append(i); side.append(1)
        cols.append(dn); lo.append(0.0); hi.append(max(-s["low"], 0.0)); owner.append(i); side.append(-1)
A = np.stack(cols, -1)
c = A.shape[-1]
print(f"{len(sliders)} sliders in {c} columns, {len(names)} heads", flush=True)


def start_x(h):
    v = S["values"].get(h, {})
    x = np.zeros(c)
    for k, (i, sd) in enumerate(zip(owner, side)):
        val = v.get(sliders[i]["key"], 0.0)
        x[k] = val if sd == 0 else max(sd * val, 0.0)
    return x


hid = u8("hidden").astype(bool)
skin = u8("skin").astype(bool)[first] & ~hid
for ring, inner in FLAPS:
    skin[inner] = False
T = merged_tris()
B = os.path.join(out, "bundle")
os.makedirs(B, exist_ok=True)
put = lambda name, a, t: np.ascontiguousarray(a, dtype=t).tofile(os.path.join(B, name))
put("A.f64", A.reshape(-1, c), "<f8")
put("lo.f64", lo, "<f8"); put("hi.f64", hi, "<f8"); put("ridge.f64", np.full(c, RIDGE), "<f8")
put("owner.u32", owner, "<u4"); put("side.i32", side, "<i4")
put("skin.u8", skin, "u1"); put("tris.u32", T, "<u4"); put("fadepin.f64", np.zeros(N0), "<f8")
put("nb_ptr.u32", np.zeros(N0 + 1), "<u4"); put("nb.u32", np.zeros(0), "<u4")
hm, x0s, xs, eyes, kvs, kts, kfs = [], [], [], [], [], [], []
for h in names:
    v, t_, fl = kotor_surface(h)
    hm.append({"name": h, "kv": len(v), "kt": len(t_)})
    x0s.append(start_x(h)); xs.append(build(builds, h))
    eyes.append(LOCAL(head_array(h, "eyes").astype(float)))
    kvs.append(v); kts.append(t_); kfs.append(fl if fl is not None else np.zeros(len(v), bool))
put("x0.f64", np.concatenate(x0s), "<f8"); put("today.f64", np.concatenate(xs), "<f8"); put("sexmove.f64", np.zeros((len(names) * N0, 3)), "<f8")
put("eyes.f64", np.concatenate(eyes), "<f8"); put("kv.f64", np.concatenate(kvs), "<f8"); put("kt.u32", np.concatenate(kts), "<u4")
put("kfill.u8", np.concatenate(kfs), "u1")
json.dump({"n0": N0, "cols": c, "rounds": 1, "iter": ITER, "fill_w": FILL_W, "match_mm": MATCH_MM, "eye_mm": EYE_MM,
           "smooth": 0, "hold_w": HOLD_W, "step": 0.7, "heads": hm}, open(os.path.join(B, "meta.json"), "w"))
REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../.."))
subprocess.run([need(os.environ.get("SOLVER") or os.path.join(REPO, "target/release/sex_base_solve")), B], check=True)
dx = np.fromfile(os.path.join(B, "dx.f64"), "<f8").reshape(len(names), c)
vals = dict(S["values"])
bound = 0
for h, d in zip(names, dx):
    x = start_x(h) + d
    v = {}
    for k, (i, sd) in enumerate(zip(owner, side)):
        key = sliders[i]["key"]
        v[key] = v.get(key, 0.0) + (x[k] if sd == 0 else sd * x[k])
        bound += abs(x[k] - (hi[k] if x[k] > 0 else lo[k])) < 1e-6 and abs(x[k]) > 1e-6
    vals[h] = v
for k in ("start_m.bin", "start_f.bin"):
    shutil.copy(os.path.join(setdir, k), os.path.join(out, k))
json.dump({**S, "values": vals, "solve": {"ridge": RIDGE, "hold_w": HOLD_W, "match_mm": MATCH_MM, "iter": ITER, "from": setdir}},
          open(os.path.join(out, "mhonly.json"), "w"))
os.replace(os.path.join(B, "log.json"), os.path.join(out, "log.json"))
shutil.rmtree(B)
print(f"wrote {out}; {bound} values at an end of their range over {len(names)} heads")
