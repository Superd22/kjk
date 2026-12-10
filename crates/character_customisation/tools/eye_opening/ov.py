# Overlay sheet: KOTOR's texture (unlit) with KOTOR's island outline (green) and our eyeball mask outline (red), lined up on the centres.
import sys, json
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
d = sys.argv[1]; heads = sys.argv[2].split(","); out = sys.argv[3]; side = "pos"
def edge(m):
    a = np.array(m.convert("L")) > 127
    er = np.array(Image.fromarray(a.astype(np.uint8)*255).filter(ImageFilter.MinFilter(3))) > 127
    return a & ~er
tiles = []
for h in heads:
    t = Image.open(f"{d}/{h}_kt_{side}_bare.png").convert("RGB")
    k = edge(Image.open(f"{d}/{h}_k_{side}_bare.png"))
    o = edge(Image.open(f"{d}/{h}_o_{side}_bare.png"))
    a = np.array(t); a[k] = [0, 255, 0]; a[o] = [255, 0, 0]
    im = Image.fromarray(a).crop((140, 240, 740, 640))
    ImageDraw.Draw(im).text((6, 4), h, fill=(255, 255, 0))
    tiles.append(im)
W, H = tiles[0].size; cols = 2; rows = (len(tiles)+1)//cols
sheet = Image.new("RGB", (W*cols, H*rows))
for i, t in enumerate(tiles): sheet.paste(t, ((i % cols)*W, (i//cols)*H))
sheet.save(out)
