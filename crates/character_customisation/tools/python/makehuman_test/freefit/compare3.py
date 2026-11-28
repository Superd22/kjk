"""KOTOR, today's slider head and a free fit, for a few heads side by side, from catalog sets. Usage: compare3.py <out.png> <fit set> head ..."""
import sys, os
from PIL import Image, ImageDraw, ImageFont
CAT = os.path.expanduser("~/.claude/tools/likeness-fit-data/catalog")
out, fit, *heads = sys.argv[1:]
PICS = ["views/three_left_light", "views/front_light", "views/three_left_clay", "close/mouth_clay", "close/mouth_profile_clay", "close/eyes_three_light"]
COLS = [("KOTOR", "ff2-today", "kotor"), ("Today's sliders", "ff2-today", "ours"), (f"New free fit ({fit})", f"ff2-{fit}", "ours")]
S, GAP, TOP = 240, 24, 44
font = ImageFont.truetype("/System/Library/Fonts/Helvetica.ttc", 15)
big = ImageFont.truetype("/System/Library/Fonts/Helvetica.ttc", 20)
W = len(heads) * len(COLS) * S + (len(heads) - 1) * GAP
img = Image.new("RGB", (W, TOP + 22 + S * len(PICS)), (20, 20, 24))
d = ImageDraw.Draw(img)
for hi, h in enumerate(heads):
    x0 = hi * (len(COLS) * S + GAP)
    d.text((x0 + 6, 6), h, fill="white", font=big)
    for c, (label, s, who) in enumerate(COLS):
        d.text((x0 + c * S + 6, TOP), label, fill=(220, 220, 220), font=font)
        for r, p in enumerate(PICS):
            folder, name = p.split("/")
            im = Image.open(os.path.join(CAT, s, h, folder, f"{who}_{name}.png")).convert("RGB")
            w, hh = im.size
            m = min(w, hh) * 0.12
            img.paste(im.crop((m, m, w - m, hh - m)).resize((S, S)), (x0 + c * S, TOP + 22 + r * S))
img.save(out)
print(out, img.size)
