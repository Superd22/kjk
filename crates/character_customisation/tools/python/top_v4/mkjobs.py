"""Jobs for `jaw_v4/shootn.mjs`: our live head and KOTOR's in viewer 2 over the top of the face, with the lid pieces, the caruncle and
the eye paint off (`?eyes=shape`) and the hair off. Usage: `mkjobs.py <jobs.json> "<heads>" [d]`."""
import json, sys
heads = sys.argv[2].split()
d = float(sys.argv[3]) if len(sys.argv) > 3 else 0.27
# name, yaw, pitch, offset from the mouth in metres (x, y, z). Pitch is positive looking down from above.
views = [("front", 0, 0, (0, 0.08, 0.0)), ("three", 35, 0, (0, 0.08, -0.01)), ("profile", 90, 0, (0, 0.08, -0.03)),
         ("above", 0, 40, (0, 0.08, -0.01))]
jobs = [{"url": f"http://127.0.0.1:8765/viewer2/index.html?head={h}&hair=none&eyes=shape", "tag": h, "kotor": True, "parts": False,
         "kinds": [["light", False], ["clay", '"clay"'], ["normal", True], ["pos", '"pos"']],
         "views": [{"name": n, "js": f"headViewer2.offsetCloseUp({d}, {y}, {p}, {o[0]}, {o[1]}, {o[2]})"} for n, y, p, o in views],
         "skipIfExists": f"{h}.json"} for h in heads]
json.dump(jobs, open(sys.argv[1], "w"))
