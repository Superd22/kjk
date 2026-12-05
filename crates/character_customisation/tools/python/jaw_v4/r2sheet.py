"""One sheet per head for the chin loop: rows are KOTOR, then each jaw set; columns are the five views. `r2sheet.py <shots> <out prefix> <tag prefix> <sets, e.g. v4g,v4m,v4p> <head> ...`"""
import sys
from PIL import Image, ImageDraw
shots, outp, tp, sets, heads = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4].split(","), sys.argv[5:]
vs = ["front", "three", "profile", "below", "threebelow"]; s = 0.4
for h in heads:
    rows = [("KOTOR", f"{shots}/{tp}_{h}_{sets[0]}_kotor_%s_clay.png")] + [(j, f"{shots}/{tp}_{h}_{j}_ours_%s_clay.png") for j in sets]
    W, H = Image.open(rows[0][1] % "front").size; w, hh = int(W * s), int(H * s)
    img = Image.new("RGB", (w * len(vs), hh * len(rows)), "black"); d = ImageDraw.Draw(img)
    for r, (n, p) in enumerate(rows):
        for c, v in enumerate(vs):
            img.paste(Image.open(p % v).convert("RGB").resize((w, hh)), (c * w, r * hh))
        d.text((6, r * hh + 6), f"{h} {n}", fill="yellow")
    img.save(f"{outp}_{h}.png")
