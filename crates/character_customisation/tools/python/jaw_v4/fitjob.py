"""Shooter jobs (`shootn.mjs`) for one head in viewer 2 with a fitted mesh in place of the slider build: `fitjob.py <jobs.json> <head>
<tag> <file under the viewer's /img/>`. The file holds the 4,750 positions of our base mesh in the fit's frame (metres, float32). Viewer 2's
build is replaced in the slider kit, so the rig, the eyes and the drawing run as for any build. Jobs with tag "<head>_live" shoot the
head as viewer 2 builds it, with KOTOR's beside it."""
import json, sys

# the camera of `mkjobs.py`: name, yaw, pitch, offset from the mouth in metres (x, y, z)
d = 0.36
views = [("front", 0, 0, (0, -0.045, -0.02)), ("three", 35, 0, (0, -0.045, -0.035)), ("profile", 90, 0, (0, -0.045, -0.05)),
         ("below", 0, -55, (0, -0.05, -0.035)), ("threebelow", 35, -35, (0, -0.05, -0.04))]

out, h, tag, f = sys.argv[1:5]
pre = ("(async()=>{const w=new Float32Array(await (await fetch('/img/" + f + "')).arrayBuffer());const v=headViewer2,k=v.slider.kit;"
       "const orig=k.build;k.build=(n,x)=>{const o=orig(n,x);const r=new o.constructor(o.length);r.set(w);return r};"
       "const m=k.meta[0];v.setSlider(m.name,v.slider.values[0]);return true})()")
job = lambda t, p, kotor: {"url": f"http://127.0.0.1:8765/viewer2/index.html?head={h}&hair=none", "tag": t, "kotor": kotor, "parts": False,
                           "kinds": [["light", False], ["clay", '"clay"']], "pre": p,
                           "views": [{"name": n, "js": f"headViewer2.offsetCloseUp({d}, {y}, {pp}, {o[0]}, {o[1]}, {o[2]})"} for n, y, pp, o in views]}
json.dump([job(f"{h}_live", None, True), job(f"{h}_{tag}", pre, False)], open(out, "w"))
