"""Shooter jobs (`jaw_v4/shootn.mjs`) for heads in viewer 2 with the new top of the face: the new eye opening of link 8 and the new brow
sliders of link 9. `topjob.py <jobs.json> <img dir> <start6 dir> <builds dir> heads...`.

For each head it writes `<img dir>/top_<head>.bin`: link 8's native build with the new opening (`<start6>/<head>_handles.bin`) plus the
movement of the new sliders (`<builds>/<head>_sliders.obj` minus `<builds>/../<fits>/<head>_start.obj`, taken through the fit's merged
vertices). Viewer 2's own build gets the difference from today's native build (`_own.bin`) added, as in `eyejob.py`, so the steps viewer 2
runs after the build stay its own. The finer vertices below the lower lids take the new opening only, not the sliders' movement.
The pictures are of the top of the face: from the front, three quarters and in profile, the eyes bare (`eyes=shape`)."""
import json, os, sys, shutil
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from common import obj
from jaw_design_frame import GROUP

out, img, start6, builds, fits = sys.argv[1:6]
heads = sys.argv[6:]
views = [("front", 0, 0, (0.0, 0.085, -0.02)), ("three", 35, 0, (0.01, 0.085, -0.03)), ("profile", 75, 0, (0.02, 0.085, -0.03))]
jobs = []
for h in heads:
    a = np.fromfile(f"{start6}/{h}_own.bin", "<f4")
    b = np.fromfile(f"{start6}/{h}_handles.bin", "<f4").reshape(-1, 3).astype(float)
    move = obj(f"{builds}/{h}_sliders.obj")[0] - obj(f"{fits}/{h}_start.obj")[0]
    # ONLY_OPENING=1 leaves the sliders out, to tell the new opening's faults from theirs
    if os.environ.get("ONLY_OPENING"): move[:] = 0
    (b + move[GROUP]).astype("<f4").tofile(f"{img}/top_{h}.bin")
    shutil.copy(f"{start6}/{h}_own.bin", f"{img}/top_own_{h}.bin")
    shutil.copy(f"{start6}/{h}_own.extra.bin", f"{img}/top_own_{h}.extra.bin")
    # the finer vertices below the lower lids follow the sliders too, each by the movement of its 3 nearest merged vertices weighted by
    # inverse distance: left behind, they crumpled the lower lid where the skin round them moved
    ex = np.fromfile(f"{start6}/{h}_handles.extra.bin", "<f4").reshape(-1, 3).astype(float)
    if len(ex):
        from scipy.spatial import cKDTree
        st = obj(f"{fits}/{h}_start.obj")[0]
        dd, jj = cKDTree(st).query(ex, k=3)
        w = 1 / np.maximum(dd, 1e-6); w /= w.sum(1, keepdims=True)
        ex = ex + (move[jj] * w[..., None]).sum(1)
    ex.astype("<f4").tofile(f"{img}/top_{h}.extra.bin")
    pre = ("(async()=>{const get=async(f)=>new Float32Array(await (await fetch('/img/'+f)).arrayBuffer());"
           f"const [a,b,ae,be]=await Promise.all([get('top_own_{h}.bin'),get('top_{h}.bin'),get('top_own_{h}.extra.bin'),get('top_{h}.extra.bin')]);"
           "const v=headViewer2,k=v.slider.kit,orig=k.build,origX=k.extra;"
           "k.build=(n,x)=>{const o=orig(n,x);const r=new o.constructor(o.length);for(let i=0;i<o.length;i++)r[i]=o[i]+(b[i]-a[i]);return r};"
           "k.extra=()=>{const e=origX();if(!e)return e;const r=new Float32Array(e);for(let i=0;i<Math.min(ae.length,r.length);i++)r[i]+=be[i]-ae[i];return r};"
           "const m=k.meta[0];v.setSlider(m.name,v.slider.values[0]);return true})()")
    job = lambda t, p, kotor: {"url": f"http://127.0.0.1:8765/viewer2/index.html?head={h}&hair=none&eyes=shape", "tag": t, "kotor": kotor, "parts": True,
                               "kinds": [["light", False]], "pre": p,
                               "views": [{"name": n, "js": f"headViewer2.offsetCloseUp(0.3, {y}, {pp}, {o[0]}, {o[1]}, {o[2]})"} for n, y, pp, o in views]}
    jobs += [job(f"{h}_live", None, True), job(f"{h}_top", pre, False)]
json.dump(jobs, open(out, "w"))
print(len(jobs), "jobs")
