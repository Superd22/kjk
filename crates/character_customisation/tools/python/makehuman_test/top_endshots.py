"""Pictures of each local slider of a set of the top of the face at the low and the high end of its range, on two heads, in the test
stack's viewer (top_shoot.mjs, clay, three quarters, the lid pieces hidden), next to the head at rest. One sheet per head is written to
<out dir>/ends_<head>.jpg, four sliders to a row: rest, low end, high end.

Usage: python -I top_endshots.py <set name> <run dir of top_run.sh> <out dir> [heads, default pmha02,pfha05]"""
import json, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

name, R, out = sys.argv[1:4]
hs = (sys.argv[4] if len(sys.argv) > 4 else "pmha02,pfha05").split(",")
HERE = os.path.dirname(os.path.abspath(__file__))
W = os.path.join(LF, "hq/parallel/toptest/data/web/toptest")
sl = [s for s in json.load(open(need(os.path.join(W, f"sliders_{name}.json"))))["sliders"] if s.get("group") == "local"]
rest = json.load(open(need(os.path.join(R, "v_rest.json"))))
os.makedirs(os.path.join(W, "ends"), exist_ok=True)
os.makedirs(out, exist_ok=True)
U = f"http://127.0.0.1:8786/viewer2/index.html?hair=none&eyes=shape&mh=forehead,eyes&topset={name}"
VIEW = [{"name": "three", "js": "headViewer2.eyeCloseUp(0.24, 30, 0)"}]
jobs = []
for h in hs:
    f = f"ends/{name}_{h}_rest.json"
    json.dump({h: rest[h]}, open(os.path.join(W, f), "w"))
    jobs.append({"url": f"{U}&head={h}&values={f}", "tag": f"{h}__rest", "kotor": False, "parts": True, "kinds": [["clay", '"clay"']], "views": VIEW})
    for k, s in enumerate(sl):
        for end in ("low", "high"):
            f = f"ends/{name}_{h}_{k}_{end}.json"
            json.dump({h: {**rest[h], f"brow:{s['name']}": s[end]}}, open(os.path.join(W, f), "w"))
            jobs.append({"url": f"{U}&head={h}&values={f}", "tag": f"{h}__{k}_{end}", "kotor": False, "parts": True,
                         "kinds": [["clay", '"clay"']], "views": VIEW})
jf = os.path.join(out, "jobs.json")
json.dump(jobs, open(jf, "w"))
r = subprocess.run(["node", "top_shoot.mjs", jf, out], cwd=HERE, env=dict(os.environ, WORKERS="4"), capture_output=True, text=True)
if r.returncode:
    raise SystemExit(r.stderr)
for h in hs:
    rows = []
    for a in range(0, len(sl), 2):
        cells = []
        for k in range(a, min(a + 2, len(sl))):
            s = sl[k]
            cells += [f"{s['name']} at rest={out}/{h}__rest_ours_three_clay.png",
                      f"{s['name']} at {s['low']:.1f}={out}/{h}__{k}_low_ours_three_clay.png",
                      f"{s['name']} at {s['high']:.1f}={out}/{h}__{k}_high_ours_three_clay.png"]
        rows.append("|".join(cells))
    subprocess.run([sys.executable, "-I", os.path.join(HERE, "top_sheet.py"), os.path.join(out, f"ends_{h}.jpg"), *rows],
                   env=dict(os.environ, CROP="0.62", SIZE="300"), check=True)
