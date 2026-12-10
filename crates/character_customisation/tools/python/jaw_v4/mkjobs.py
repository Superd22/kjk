import json, sys
heads = sys.argv[2].split()
d = 0.36
# name, yaw, pitch, offset from the mouth in metres (x, y, z)
views = [("front", 0, 0, (0, -0.045, -0.02)), ("three", 35, 0, (0, -0.045, -0.035)), ("profile", 90, 0, (0, -0.045, -0.05)),
         ("below", 0, -55, (0, -0.05, -0.035)), ("threebelow", 35, -35, (0, -0.05, -0.04))]
jobs = [{"url": f"http://127.0.0.1:8765/viewer2/index.html?head={h}&hair=none", "tag": h, "kotor": True, "parts": False,
         "kinds": [["light", False], ["clay", '"clay"'], ["normal", True], ["pos", '"pos"']],
         "views": [{"name": n, "js": f"headViewer2.offsetCloseUp({d}, {y}, {p}, {o[0]}, {o[1]}, {o[2]})"} for n, y, p, o in views],
         "skipIfExists": f"{h}.json"} for h in heads]
json.dump(jobs, open(sys.argv[1], "w"))
