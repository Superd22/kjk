"""Joins shots of top_shoot.mjs into one sheet: one row per row argument, each a list of "label=png" cells separated by "|", cropped to
the middle CROP (0.7) of each picture and scaled to SIZE (360) pixels wide. Usage: python -I top_sheet.py <out.jpg> <row> [<row> ...]"""
import os, sys
from PIL import Image, ImageDraw

CROP = float(os.environ.get("CROP", "0.7"))
SIZE = int(os.environ.get("SIZE", "360"))
out, rows = sys.argv[1], sys.argv[2:]
tiles = []
for r in rows:
    row = []
    for cell in r.split("|"):
        lab, p = cell.split("=", 1)
        im = Image.open(p).convert("RGB")
        w, h = im.size
        s = min(w, h) * CROP
        im = im.crop((int(w / 2 - s / 2), int(h / 2 - s / 2), int(w / 2 + s / 2), int(h / 2 + s / 2))).resize((SIZE, SIZE))
        d = ImageDraw.Draw(im)
        d.rectangle([0, 0, 8 + 6 * len(lab), 16], fill=(255, 255, 255))
        d.text((4, 3), lab, fill=(0, 0, 0))
        row.append(im)
    tiles.append(row)
W = max(len(r) for r in tiles) * SIZE
sheet = Image.new("RGB", (W, len(tiles) * SIZE), (255, 255, 255))
for i, r in enumerate(tiles):
    for j, im in enumerate(r):
        sheet.paste(im, (j * SIZE, i * SIZE))
sheet.save(out, quality=90)
print(out)
