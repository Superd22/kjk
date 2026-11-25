"""Shooter jobs (`jaw_v4/shootn.mjs`) for one head in viewer 2 with a new eye opening from `eye_ceiling`: `eyejob.py <jobs.json> <head>
<tag> <today> <new>`, where <today> and <new> are file stems under the viewer's /img/ (`<stem>.bin` and `<stem>.extra.bin`, as
`eye_ceiling` writes them): today's head built natively, and the head with the new opening. Viewer 2's build gets the difference between
the two added, so its own last steps under the jaw stay as they are, and the finer vertices below the lower lids get the same. The eyeballs
follow, because viewer 2 places them from the eyeball-centre vertices. Jobs with tag "<head>_live" shoot the head as viewer 2 builds it,
with KOTOR's beside it. The eyes are looked at bare: viewer 2's `eyes=shape` hides the lid pieces, the caruncle and the eye's paint."""
import json, sys

d = 0.2
# name, yaw, pitch, offset from the mouth in metres (x, y, z): close views of the left eye
views = [("front", 0, 0, (0.032, 0.07, -0.02)), ("three", 35, 0, (0.032, 0.07, -0.03)), ("profile", 90, 0, (0.032, 0.07, -0.04))]

out, h, tag, today, new = sys.argv[1:6]
pre = ("(async()=>{const get=async(f)=>new Float32Array(await (await fetch('/img/'+f)).arrayBuffer());"
       f"const [a,b,ae,be]=await Promise.all([get('{today}.bin'),get('{new}.bin'),get('{today}.extra.bin'),get('{new}.extra.bin')]);"
       "const v=headViewer2,k=v.slider.kit,orig=k.build,origX=k.extra;"
       "k.build=(n,x)=>{const o=orig(n,x);const r=new o.constructor(o.length);for(let i=0;i<o.length;i++)r[i]=o[i]+(b[i]-a[i]);return r};"
       "k.extra=()=>{const e=origX();if(!e)return e;const r=new Float32Array(e);for(let i=0;i<Math.min(ae.length,r.length);i++)r[i]+=be[i]-ae[i];return r};"
       "const m=k.meta[0];v.setSlider(m.name,v.slider.values[0]);return true})()")
job = lambda t, p, kotor: {"url": f"http://127.0.0.1:8765/viewer2/index.html?head={h}&hair=none&eyes=shape", "tag": t, "kotor": kotor, "parts": True,
                           "kinds": [["light", False]], "pre": p,
                           "views": [{"name": n, "js": f"headViewer2.offsetCloseUp({d}, {y}, {pp}, {o[0]}, {o[1]}, {o[2]})"} for n, y, pp, o in views]}
json.dump([job(f"{h}_live", None, True), job(f"{h}_{tag}", pre, False)], open(out, "w"))
