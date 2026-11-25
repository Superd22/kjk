"""How far our skin lies from KOTOR's raw skin by height above the eyes' line, on the front of the head within 45 mm of the middle.
`reach.py name=<source> ...`: a source is a folder of `<head>_target.obj` or `<head>_start.obj`, or a design `.npz` (its slider builds).
HAIRLINE=<dir> keeps the heads with a hairline file and counts all of KOTOR's mesh below that hairline. SKULL=1 keeps only the 36 heads whose skull shows (bald.rs, SKULL_SHOWS) and counts all of their KOTOR mesh. SKIN=1 counts only the triangles KOTOR's texture marks as skin above 35 mm. NOHAIR=1 leaves out the haired heads that have a bald reference. Each cell is the median over the heads of each head's median, in mm."""
import sys, os, re, json
sys.path[:0] = [os.getcwd(), os.path.join(os.getcwd(), "..", "jaw_v4")]
from common import *
from jaw_design_frame import *
from gap import sample
from lm import LEFT_OUT
from scipy.spatial import cKDTree
I = os.path.expanduser("~/.claude/tools/likeness-fit-data/top_face_v4_inputs")
K0 = os.path.expanduser("~/.claude/tools/likeness-fit-data/jaw_v4_scratch/k0")
SKULL_SHOWS = set(re.findall(r'"([a-z0-9_]+)"', open(os.path.join(os.getcwd(), "../../../head/head_sliders/src/bald.rs")).read().split("pub const SKULL_SHOWS")[1].split("];")[0]))
HAIRED = {f[:-8] for f in os.listdir(f"{I}/bald/ref") if f.endswith("_ref.bin")}
srcs = [a.split("=", 1) for a in sys.argv[1:]]
def loader(src):
    if src.endswith(".npz"):
        d = np.load(src)
        hs = list(d["heads"])
        return lambda h: d["start"][hs.index(h)] + d["base"] + np.tensordot(d["values"][hs.index(h)], d["M"], 1)
    kind = "_target.obj" if any(f.endswith("_target.obj") for f in os.listdir(src)) else "_start.obj"
    return lambda h: EXT(LOCAL(obj(f"{src}/{h}{kind}")[0]))
L = {n: loader(s) for n, s in srcs}
heads = sorted(f[:-11] for f in os.listdir(f"{I}/link9/targets_sr") if f.endswith("_target.obj"))
bands = [(0, 20), (20, 40), (40, 50), (50, 60), (60, 70), (70, 78), (78, 85), (85, 95)]
res = {n: {b: [] for b in bands} for n in L}
for name in heads:
    if name in HAIRED and os.environ.get("NOHAIR"): continue
    kv, kt = obj(f"{K0}/{name}_kotor.obj")
    c = kv[kt].mean(1)
    keep = (c[:, 2] > 0) & (np.abs(c[:, 0]) < 45) & (c[:, 1] > -5)
    if os.environ.get("SKULL") and name not in SKULL_SHOWS: continue
    if os.environ.get("SKIN") and not (os.environ.get("SKULL") and name in SKULL_SHOWS):
        sk = np.fromfile(f"{D}/extra/heads/{name}/kotor_skin.bin", "u1").astype(bool)
        keep &= sk[kt].all(1) | (c[:, 1] < 35)
    Kp = sample(kv, kt[keep], 0.7)
    if os.environ.get("HAIRLINE"):
        hf = f"{os.environ['HAIRLINE']}/{name}.json"
        if not os.path.exists(hf): continue
        j = json.load(open(hf))
        if j["x"]: Kp = Kp[Kp[:, 1] <= np.interp(Kp[:, 0], j["x"], j["y"])]
    for n, f in L.items():
        v = f(name)
        tree = cKDTree(sample(v, TRIS[v[TRIS].mean(1)[:, 2] > -20], 0.5))
        for lo, hi in bands:
            if lo >= 25 and "forehead" in LEFT_OUT.get(name, set()): continue
            P = Kp[(Kp[:, 1] >= lo) & (Kp[:, 1] < hi)]
            if len(P) < 20: continue
            res[n][(lo, hi)].append(np.median(cKDTree.query(tree, P)[0]))
print("| Height (mm) | " + " | ".join(L) + " | Heads |")
print("|---" * (len(L) + 2) + "|")
for b in bands:
    print(f"| {b[0]} to {b[1]} | " + " | ".join(f"{np.median(res[n][b]):.2f}" for n in L) + f" | {len(res[next(iter(L))][b])} |")
