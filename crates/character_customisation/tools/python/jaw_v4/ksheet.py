import sys
from PIL import Image, ImageDraw
shots, out, heads, who, kind = sys.argv[1], sys.argv[2], sys.argv[3].split(), sys.argv[4], sys.argv[5]
vs = ["front", "three", "profile", "below", "threebelow"]
s = 0.36
W, H = Image.open(f"{shots}/{heads[0]}_{who}_front_{kind}.png").size
w, hh = int(W * s), int(H * s)
img = Image.new("RGB", (w * 5, hh * len(heads)), "black")
d = ImageDraw.Draw(img)
for r, h in enumerate(heads):
    for c, v in enumerate(vs):
        img.paste(Image.open(f"{shots}/{h}_{who}_{v}_{kind}.png").convert("RGB").resize((w, hh)), (c * w, r * hh))
    d.rectangle((0, r * hh, 150, r * hh + 16), fill="black"); d.text((4, r * hh + 3), h, fill=(255, 255, 0))
img.save(out)
