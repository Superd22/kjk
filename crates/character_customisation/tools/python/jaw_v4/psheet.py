import sys
from PIL import Image, ImageDraw
shots, out, heads, kind = sys.argv[1], sys.argv[2], sys.argv[3].split(), sys.argv[4]
vs = ["front", "profile", "threebelow", "below"]
s = 0.27
W, H = Image.open(f"{shots}/{heads[0]}_kotor_front_{kind}.png").size
w, hh = int(W * s), int(H * s)
img = Image.new("RGB", (w * 8, hh * len(heads)), "black"); d = ImageDraw.Draw(img)
for r, h in enumerate(heads):
    for c, v in enumerate(vs):
        for k, who in enumerate(["kotor", "ours"]):
            img.paste(Image.open(f"{shots}/{h}_{who}_{v}_{kind}.png").convert("RGB").resize((w, hh)), ((2 * c + k) * w, r * hh))
    d.rectangle((0, r * hh, 140, r * hh + 14), fill="black"); d.text((3, r * hh + 2), h, fill=(255, 255, 0))
img.save(out)
