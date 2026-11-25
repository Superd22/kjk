"""Where each pupil sits in viewer 2's front shots of both eyes, ours against KOTOR's, in millimetres (David, 2026-11-25: the eyes look up).
`pupils.py <shots> <tag> <out.json> [debug.png]` reads `shootn.mjs` shots `<head>@<tag>_<kotor|ours>_eyes_light.png` taken with
`eyeCloseUp(0.18, 0, 0)` and their landmark files `<head>@<tag>.json` (the eye centres in 3D and in the picture, which give the scale).

Near each eye centre, the pupil is the darkest blob: the pixels darker than a fifth of the window's 95th percentile brightness, opened by a
disc of 0.5 mm so that the thin dark line of the lid's edge and the lashes go, and the blob nearest the eye centre is kept. The reading is
the pupil's centre minus the eye centre, in mm, x toward the head's x > 0 side and y up."""
import sys, json, os, re
import numpy as np, cv2
from PIL import Image

SHOTS, TAG, OUT = sys.argv[1:4]
DBG = sys.argv[4] if len(sys.argv) > 4 else None
res, tiles = {}, []
for f in sorted(os.listdir(SHOTS)):
    m = re.match(rf"(.+)@{TAG}\.json$", f)
    if not m: continue
    h = m.group(1); J = json.load(open(f"{SHOTS}/{f}"))
    mk, px = J["marks"], J["views"]["eyes"]
    mm = np.hypot(px["eyeL"][0] - px["eyeR"][0], px["eyeL"][1] - px["eyeR"][1]) / (np.linalg.norm(np.subtract(mk["eyeL"], mk["eyeR"])) * 1000)
    res[h] = {}
    for who in ("kotor", "ours"):
        p = f"{SHOTS}/{h}@{TAG}_{who}_eyes_light.png"
        if not os.path.exists(p): continue
        im = np.asarray(Image.open(p).convert("RGB")).astype(float); br = im.sum(-1)
        for s in ("L", "R"):
            cx, cy = px[f"eye{s}"]
            x0, x1, y0, y1 = int(cx - 9 * mm), int(cx + 9 * mm), int(cy - 6 * mm), int(cy + 6 * mm)
            win = br[max(0, y0):y1, max(0, x0):x1]
            if win.size == 0: continue
            dark = (win < 0.2 * np.percentile(win, 95)).astype(np.uint8)
            k = max(1, int(0.5 * mm)); dark = cv2.morphologyEx(dark, cv2.MORPH_OPEN, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * k + 1, 2 * k + 1)))
            n, lab, st, cen = cv2.connectedComponentsWithStats(dark)
            if n < 2: continue
            ex, ey = cx - max(0, x0), cy - max(0, y0)
            j = 1 + int(np.argmin([np.hypot(cen[i][0] - ex, cen[i][1] - ey) for i in range(1, n)]))
            px_, py_ = cen[j]
            res[h].setdefault(s, {})[who] = [float((px_ - ex) / mm) * (1 if s == "L" else 1), float(-(py_ - ey) / mm)]
            if DBG and h in ("pmhc04", "pmhc01", "p_bastilah", "comm_a_m", "pfha05", "mod_kenobi"):
                t = np.clip(win[..., None].repeat(3, -1) / 3, 0, 255).astype(np.uint8).copy(); t[lab == j] = [255, 0, 0]
                tiles.append(cv2.resize(t, (180, 120)))
json.dump(res, open(OUT, "w"), indent=0)
if DBG and tiles:
    rows = [np.hstack(tiles[i:i + 4]) for i in range(0, len(tiles) - len(tiles) % 4, 4)]
    Image.fromarray(np.vstack(rows)).save(DBG)
