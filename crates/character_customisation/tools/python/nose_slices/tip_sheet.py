"""One head's tip on one sheet: KOTOR, our live nose and our nose with everything on the branch, from the front, three-quarter and below,
rendered in viewer 2's light with the hair off, with the cut at the tip's height drawn on each face, beside the cut's three outlines. No
numbers on the sheet.

python tip_sheet.py <slices.json> <pics dir> <out.png> <head>   (pictures named b_<source>_<view>.png, sources kotor, live and all)
"""
import json
import os
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import NAMES  # noqa: E402

CUT = "#ff8c1a"
SOURCES = (("kotor", "KOTOR", "#111111", 2.4), ("live", "ours, viewer 2's live nose", "#1971c2", 1.8),
           ("all", "ours, everything on the branch", "#c2255c", 1.8))
VIEWS = (("front", "from the front"), ("tq", "three-quarter"), ("below", "from below"))


def main():
    d = json.load(open(sys.argv[1]))
    pics, out, h = sys.argv[2], sys.argv[3], sys.argv[4]
    name = NAMES.get(h, h)
    level = next(l for l in d["levels"] if l["key"] == "tip")
    fig = plt.figure(figsize=(20, 17))
    gs = fig.add_gridspec(3, 4, width_ratios=[1, 1, 1, 1.25])
    for i, (v, vname) in enumerate(VIEWS):
        for j, (src, who, _, _) in enumerate(SOURCES):
            ax = fig.add_subplot(gs[i, j])
            f = f"{pics}/b_{src}_{v}.png"
            ax.imshow(Image.open(f))
            p = json.load(open(f + ".proj.json"))
            ax.plot([q[0] for q in p], [q[1] for q in p], color=CUT, lw=2.4)
            ax.set_title(f"{who}, {vname}", fontsize=12)
            ax.axis("off")
    ax = fig.add_subplot(gs[:, 3])
    for src, who, colour, lw in SOURCES:
        o = d["heads"][h][src]["slices"]["tip"]["outline"]
        ax.plot([q[0] for q in o], [q[1] for q in o], color=colour, lw=lw, label=who)
    half = 14
    ax.set_aspect("equal")
    ax.set_xlim(-half, half)
    ax.set_ylim(-level["depths"][-1] - 3, 1.5)
    ax.set_xticks([])
    ax.set_yticks([])
    for s in ax.spines.values():
        s.set_visible(False)
    yb = -level["depths"][-1] - 2.3
    ax.plot([-half + 1, -half + 6], [yb, yb], color="#555", lw=2)
    ax.text(-half + 3.5, yb + 0.4, "5 mm", ha="center", fontsize=10, color="#555")
    ax.legend(loc="lower right", fontsize=11, frameon=False)
    ax.set_title(f"{name}, the cut at the tip's height\nseen from above, the face looking up the page", fontsize=12)
    fig.suptitle(f"{name}'s tip. The orange line is the cut at the tip's own height.", fontsize=15)
    fig.text(0.5, 0.01, "All faces are rendered in viewer 2's light with the hair off. Everything on the branch is the symmetry pass, Tip fullness, "
             "Upper wing width, Tip corner and Tip corner place. On the right, each outline is lined up on its own middle and its own front.",
             ha="center", fontsize=11)
    fig.tight_layout(rect=(0, 0.02, 1, 0.96))
    fig.savefig(out, dpi=90)
    print(out)


main()
