"""One sheet per head for the lower bridge: KOTOR and our live head rendered in viewer 2's light from one angle, with the cut drawn
on each, beside the slice's outlines. No numbers on the sheet.

python bridge_sheet.py <slices.json> <pics dir> <out dir> <view> <head> ...
"""
import json
import os
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from draw import NAMES  # noqa: E402

CUT = "#ff8c1a"


def main():
    d = json.load(open(sys.argv[1]))
    pics, out, view, key, where, angle = sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6], sys.argv[7]
    level = next(l for l in d["levels"] if l["key"] == key)
    for h in sys.argv[8:]:
        name = NAMES.get(h, h)
        fig = plt.figure(figsize=(15, 6.6))
        gs = fig.add_gridspec(1, 3, width_ratios=[1, 1, 1.25])
        for j, (src, who) in enumerate((("kotor", "KOTOR"), ("live", "ours, viewer 2's live nose"))):
            ax = fig.add_subplot(gs[0, j])
            f = f"{pics}/{h}_{src}_{view}.png"
            ax.imshow(Image.open(f))
            p = json.load(open(f + ".proj.json"))
            ax.plot([q[0] for q in p], [q[1] for q in p], color=CUT, lw=3.2)
            # an arrow from the left edge of the picture to the start of the cut
            a = min(p, key=lambda q: q[0])
            ax.annotate("", xy=(a[0] - 4, a[1]), xytext=(a[0] - 70, a[1] - 40), arrowprops=dict(arrowstyle="->", color=CUT, lw=2))
            ax.set_title(f"{name}, {who}", fontsize=12)
            ax.axis("off")
        ax = fig.add_subplot(gs[0, 2])
        for src, colour, lw, label in (("kotor", "#111111", 2.4, "KOTOR"), ("live", "#1971c2", 2.0, "ours, viewer 2's live nose")):
            o = d["heads"][h][src]["slices"][key]["outline"]
            ax.plot([q[0] for q in o], [q[1] for q in o], color=colour, lw=lw, label=label)
        ax.set_aspect("equal")
        half = 12 if key.startswith("bridge") else 20
        ax.set_xlim(-half, half)
        ax.set_ylim(-level["depths"][-1] - 3, 1.5)
        ax.set_xticks([])
        ax.set_yticks([])
        for s in ax.spines.values():
            s.set_visible(False)
        yb = -level["depths"][-1] - 2.3
        ax.plot([-half + 1, -half + 6], [yb, yb], color="#555", lw=2)
        ax.text(-half + 3.5, yb + 0.4, "5 mm", ha="center", fontsize=9, color="#555")
        ax.legend(loc="lower right", fontsize=10, frameon=False)
        ax.set_title(f"{name}, the cut seen from above,\nthe face looking up the page", fontsize=12)
        fig.suptitle(f"{name}. The orange line is the cut {where}.", fontsize=13)
        fig.text(0.5, 0.02, f"Both heads are rendered in viewer 2's light with the hair off, {angle}. "
                 "On the right, each outline is lined up on its own middle and its own front.", ha="center", fontsize=10)
        fig.tight_layout(rect=(0, 0.04, 1, 0.94))
        fig.savefig(f"{out}/{key}_{h}.png", dpi=110)
        plt.close(fig)
        print(f"{out}/{key}_{h}.png")


main()
