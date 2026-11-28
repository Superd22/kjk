"""The sex-base test, step 2: solves one group of heads again on its own base. The group is the 32 male heads on the male base, the 25 female
heads on the female base, or all 57 on today's shared base (the control, which shows what this solve changes on its own).

What is solved is what the brief allows. Every slider keeps its shape. Each head's slider values are solved again, and the fixed base
movements are solved again for the group. The fixed bases were made as the mean leftover over the 57 heads (nose_add.py, jaw_add.py,
top_add.py, skull_add.py), so here they are corrected by the mean leftover over the group's heads. The correction lies only on the skin the
10 fixed bases move today, faded to nothing over FADE_MM (10) inside its edge, and smoothed. It is the same on every head of the group, so
it becomes part of the group's base. No head gets a shape of its own.

The target is KOTOR's real surface (skull_measure.kotor_surface: the raw mesh, or a haired head's bald reference, whose filled skull counts
FILL_W), read point to plane as skull_solve.py does, on all the skin except the ears' flaps, the hidden insides and the skin within EYE_MM
(16) of the eyeballs' centres, which the eye curve builds. The solve starts from today's values: a head is today's build, plus the group's
base move, plus the fixed base correction, plus each slider's movement times its change. A slider's movement is read from the kit's build of
that slider alone at 1 and at -1 on pmhc04 (sexbase_prep.py's jobs). Changes are pulled toward 0 by RIDGE_MH per unit^2 for MakeHuman's
sliders and RIDGE_OURS per mm^2 for ours, as in solve.py, every vertex's change counts HOLD_W (0.3) per mm^2, and every value stays in its
slider's range. A slider whose two sides differ (MakeHuman's) is solved as two values, of which only one may be non-zero.

The eye curve, the lid lifts, the old "Lip shape" tab, the skin's smoothing and the sliders viewer 2 hides keep today's values.

This script only gathers the inputs into <out dir>/bundle and reads the results. The solve itself is head_sliders' sex_base_solve (Rust),
built with cargo build --release -p head_sliders --bin sex_base_solve (SOLVER overrides the binary's path).

Usage: python -I sexbase_run.py <run dir> <group: m|f|all> <today's build dir> <response build dir> <out dir>
Writes <out dir>/values.json (the group's heads, every solved slider), dF.bin (the fixed base correction, 4,750 float32 in base.bin's frame)
and log.json (per round and head the mean gap to KOTOR on the solved skin and the skin's mean change)."""
import json, os, sys
import numpy as np
import subprocess
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_lib import *
from skull_measure import kotor_surface
from sexbase_prep import solvable

RIDGE_MH = float(os.environ.get("RIDGE_MH", "0.01"))
RIDGE_OURS = float(os.environ.get("RIDGE_OURS", "0.001"))
FILL_W = float(os.environ.get("FILL_W", "0.2"))
MATCH_MM = float(os.environ.get("MATCH_MM", "12"))
EYE_MM = float(os.environ.get("EYE_MM", "16"))
FADE_MM = float(os.environ.get("FADE_MM", "10"))
SMOOTH = int(os.environ.get("SMOOTH", "10"))
ITER = int(os.environ.get("ITER", "3"))
ROUNDS = int(os.environ.get("ROUNDS", "4"))
# every merged vertex's change from today counts HOLD_W per mm^2 against the mean squared gap, so skin the solve does not read stays put
HOLD_W = float(os.environ.get("HOLD_W", "0.3"))

run, grp, today, resp, out = sys.argv[1:6]
os.makedirs(out, exist_ok=True)
sex = json.load(open(need(os.path.join(run, "run.json"))))["sex"]
names = [h for h in heads() if grp == "all" or sex[h] == grp]
if os.environ.get("HEADS"):
    names = [h for h in names if h in os.environ["HEADS"].split(",")]
W = os.path.join(WEB)
T = merged_tris()

# the slider columns: (key, low, high, column of +1, column of -1 or None)
tm = json.load(open(need(os.path.join(today, "meta.json"))))
meta, used = tm["meta"], tm["values"]
key_at = {f"{m['feature']}:{m['name']}": k for k, m in enumerate(meta)}
jobs = json.load(open(need(os.path.join(run, "jobs_resp.json"))))
L0 = lambda p: (p[first] @ FR.T) * FSC  # a movement in base.bin's frame -> the head frame (mm), on merged vertices
z = f32(os.path.join(resp, "z.bin"))
R = {}
for j in jobs[1:]:
    R[(j["slider"], j["at"])] = L0(f32(os.path.join(resp, j["name"] + ".bin")) - z)
sliders = []
for m in meta:
    k = f"{m['feature']}:{m['name']}"
    if not solvable(m):
        continue
    up = R[(k, 1.0)]
    dn = R.get((k, -1.0))
    mh = m["feature"].startswith("mh_")
    # ours are linear: one value; a slider whose -1 is not the opposite of its +1 is solved as two
    two = dn is not None and np.abs(up + dn).max() > 0.02 * max(np.abs(up).max(), 1e-9)
    sliders.append(dict(key=k, low=m["low"], high=m["high"], up=up, dn=dn if two else None, mh=mh))
cols, lo, hi, ridge, owner, side = [], [], [], [], [], []
for i, s in enumerate(sliders):
    r = RIDGE_MH if s["mh"] else RIDGE_OURS
    if s["dn"] is None:
        cols.append(s["up"]); lo.append(s["low"]); hi.append(s["high"]); owner.append(i); side.append(0)
    else:
        cols.append(s["up"]); lo.append(0.0); hi.append(max(s["high"], 0.0)); owner.append(i); side.append(1)
        cols.append(s["dn"]); lo.append(0.0); hi.append(max(-s["low"], 0.0)); owner.append(i); side.append(-1)
    ridge += [r] * (2 if s["dn"] is not None else 1)
A = np.stack(cols, -1)  # (N0, 3, c)
lo, hi, ridge, owner, side = map(np.array, (lo, hi, ridge, owner, side))
print(f"{len(sliders)} sliders in {A.shape[-1]} columns, {sum(s['dn'] is not None for s in sliders)} with two sides, {len(names)} heads", flush=True)


def start_x(h):
    """Today's values of head h in column space."""
    v = used[h]
    x = np.zeros(len(owner))
    for c, (i, sd) in enumerate(zip(owner, side)):
        val = v[key_at[sliders[i]["key"]]]
        x[c] = val if sd == 0 else max(sd * val, 0.0)
    return x


# the skin read, the fixed bases' support and its fade, and the neck pin's weights
hid = u8("hidden").astype(bool)
skin = u8("skin").astype(bool)[first] & ~hid
from skull_solve_masks import FLAPS
for ring, inner in FLAPS:
    skin[inner] = False
support = np.zeros(VC, bool)
fixed_files = ["nose/sliders_nb2.json", "jaw/sliders_jnp4.json", "brow/sliders_tl5.json", "skull/sliders_wr8.json", "mouth/sliders_ma35.json"]
for f in fixed_files:
    for s in json.load(open(need(os.path.join(W, f))))["sliders"]:
        if s.get("fixed"):
            support[np.array(s["vertices"], int)] = True
supp = np.zeros(N0, bool)
np.logical_or.at(supp, group, support)
b0 = LOCAL(base()[first])
e = np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]
ln = np.linalg.norm(b0[e[:, 0]] - b0[e[:, 1]], axis=1)
G = coo_matrix((np.r_[ln, ln], (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), shape=(N0, N0)).tocsr()
outside = np.nonzero(~supp)[0]
depth = dijkstra(G, indices=outside, min_only=True) if len(outside) else np.full(N0, np.inf)
t = np.clip(depth / FADE_MM, 0, 1)
fade = t * t * (3 - 2 * t)
pin = json.load(open(need(os.path.join(W, "jaw/neck_pin_jnp4.json"))))
pinw = np.ones(VC)
pinw[np.array(pin["vertices"], int)] = pin["weights"]
pinm = np.ones(N0)
np.minimum.at(pinm, group, pinw)
nb = [[] for _ in range(N0)]
for a, b in e:
    nb[a].append(b)
nb = [np.unique(x) for x in nb]
print(f"fixed bases' support: {supp.sum()} of {N0} merged vertices, {(fade > 0.99).sum()} at full weight; solved skin {skin.sum()}", flush=True)


sexmove = {}
for k in ("m", "f"):
    sexmove[k] = L0(f32(os.path.join(run, f"sex_{k}.bin")))
D_of = lambda h: sexmove[sex[h]] if grp != "all" else np.zeros((N0, 3))

REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../.."))
SOLVER = os.environ.get("SOLVER") or os.path.join(REPO, "target/release/sex_base_solve")

if __name__ == "__main__":
    B = os.path.join(out, "bundle")
    os.makedirs(B, exist_ok=True)
    put = lambda name, a, t: np.ascontiguousarray(a, dtype=t).tofile(os.path.join(B, name))
    c = A.shape[-1]
    put("A.f64", A.reshape(-1, c), "<f8")
    put("lo.f64", lo, "<f8"); put("hi.f64", hi, "<f8"); put("ridge.f64", ridge, "<f8")
    put("owner.u32", owner, "<u4"); put("side.i32", side, "<i4")
    put("skin.u8", skin, "u1"); put("tris.u32", T, "<u4"); put("fadepin.f64", fade * pinm, "<f8")
    put("nb_ptr.u32", np.r_[0, np.cumsum([len(x) for x in nb])], "<u4"); put("nb.u32", np.concatenate(nb), "<u4")
    hm, x0s, xs, ds, eyes, kvs, kts, kfs = [], [], [], [], [], [], [], []
    for h in names:
        v, t_, fl = kotor_surface(h)
        hm.append({"name": h, "kv": len(v), "kt": len(t_)})
        x0s.append(start_x(h)); xs.append(build(today, h)); ds.append(D_of(h))
        eyes.append(LOCAL(head_array(h, "eyes").astype(float)))
        kvs.append(v); kts.append(t_); kfs.append(fl if fl is not None else np.zeros(len(v), bool))
    put("x0.f64", np.concatenate(x0s), "<f8"); put("today.f64", np.concatenate(xs), "<f8"); put("sexmove.f64", np.concatenate(ds), "<f8")
    put("eyes.f64", np.concatenate(eyes), "<f8"); put("kv.f64", np.concatenate(kvs), "<f8"); put("kt.u32", np.concatenate(kts), "<u4")
    put("kfill.u8", np.concatenate(kfs), "u1")
    json.dump({"n0": N0, "cols": c, "rounds": ROUNDS, "iter": ITER, "fill_w": FILL_W, "match_mm": MATCH_MM, "eye_mm": EYE_MM,
               "smooth": SMOOTH, "hold_w": HOLD_W, "step": 0.7, "heads": hm}, open(os.path.join(B, "meta.json"), "w"))
    subprocess.run([need(SOLVER), B], check=True)
    dx = np.fromfile(os.path.join(B, "dx.f64"), "<f8").reshape(len(names), c)
    dF = np.fromfile(os.path.join(B, "dF.f64"), "<f8").reshape(N0, 3)
    vals = {}
    for h, d in zip(names, dx):
        x = start_x(h) + d
        v = {}
        for k, (i, sd) in enumerate(zip(owner, side)):
            key = sliders[i]["key"]
            v[key] = v.get(key, 0.0) + (x[k] if sd == 0 else sd * x[k])
        vals[h] = v
    json.dump(vals, open(os.path.join(out, "values.json"), "w"))
    # back to base.bin's frame on all 4,750 vertices: every copy of a merged vertex takes its move
    d_base = (dF / FSC) @ FR
    d_base[~supp] = 0
    d_base[group].astype(np.float32).tofile(os.path.join(out, "dF.bin"))
    os.replace(os.path.join(B, "log.json"), os.path.join(out, "log.json"))
    print("wrote", out)
