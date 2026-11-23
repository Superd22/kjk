import sys, json, numpy as np
sys.argv = sys.argv[:1]
exec(open(__file__.replace("glabella.py", "profile.py")).read().split("meshes =")[0].replace("X = float(sys.argv[1]); files = sys.argv[2:]", "X = 0.3"))
S = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild"
heads = json.load(open(f"{S}/targets/meta.json"))["heads"]
rows = []
for h in heads:
    k, o = load(f"{S}/obj/{h}_kotor.obj"), load(f"{S}/liveobj/{h}_live.obj")
    g = [cut(*o, y) - cut(*k, y) for y in (3, 10)]
    rows.append((h, g[0], g[1]))
gl = np.array([r[2] for r in rows]); rt = np.array([r[1] for r in rows])
ok = np.isfinite(gl) & (np.abs(gl) < 50)
print(f"between the brows, 10 mm above the eye line, ours minus KOTOR's depth: median {np.median(gl[ok]):.1f} mm; {np.sum(gl[ok] < -1.5)} of {ok.sum()} heads more than 1.5 mm too far back")
print(f"at the root, 3 mm above: median {np.median(rt[ok]):.1f} mm")
print("worst:", ", ".join(f"{h} {g:.1f}" for h, _, g in sorted(rows, key=lambda r: r[2] if np.isfinite(r[2]) else 99)[:10]))
