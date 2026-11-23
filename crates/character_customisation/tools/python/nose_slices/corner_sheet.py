"""One sheet per head for the tip corner controls: KOTOR, our live nose, and our nose with Upper wing width, Tip corner and Tip corner
place solved held to live and solved freely, rendered in viewer 2's light from straight ahead and 25 degrees below, with the cut at the
tip's height drawn on each, beside the four outlines. No numbers on the sheet.

python corner_sheet.py <slices.json> <pics dir> <out dir> <head> ...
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
SOURCES = (
    ("kotor", "KOTOR", "#111111", 2.4),
    ("live", "ours, viewer 2's live nose", "#1971c2", 1.8),
    ("held", "ours, corners held to live", "#2f9e44", 1.8),
    ("free", "ours, corners solved freely", "#c2255c", 1.8),
)


def main():
    d = json.load(open(sys.argv[1]))
    pics, out = sys.argv[2], sys.argv[3]
    level = next(l for l in d["levels"] if l["key"] == "wings")
    for h in sys.argv[4:]:
        name = NAMES.get(h, h)
        fig = plt.figure(figsize=(24, 6.6))
        gs = fig.add_gridspec(1, 5, width_ratios=[1, 1, 1, 1, 1.3])
        for j, (src, who, _, _) in enumerate(SOURCES):
            ax = fig.add_subplot(gs[0, j])
            f = f"{pics}/tc_{h}_{src}.png"
            ax.imshow(Image.open(f))
            p = json.load(open(f + ".proj.json"))
            ax.plot([q[0] for q in p], [q[1] for q in p], color=CUT, lw=3.2)
            a = min(p, key=lambda q: q[0])
            ax.annotate("", xy=(a[0] - 4, a[1]), xytext=(a[0] - 70, a[1] - 40), arrowprops=dict(arrowstyle="->", color=CUT, lw=2))
            ax.set_title(f"{name}, {who}", fontsize=12)
            ax.axis("off")
        ax = fig.add_subplot(gs[0, 4])
        for src, who, colour, lw in SOURCES:
            o = d["heads"][h][src]["slices"]["wings"]["outline"]
            ax.plot([q[0] for q in o], [q[1] for q in o], color=colour, lw=lw, label=who)
        half = 20
        ax.set_aspect("equal")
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
        fig.suptitle(f"{name}. The orange line is the cut through the tip and the wings, at the tip's height.", fontsize=13)
        fig.text(0.5, 0.02, "All four heads are rendered in viewer 2's light with the hair off, from straight ahead and 25 degrees below. "
                 "On the right, each outline is lined up on its own middle and its own front.", ha="center", fontsize=10)
        fig.tight_layout(rect=(0, 0.04, 1, 0.94))
        fig.savefig(f"{out}/tip_corner_{h}.png", dpi=95)
        plt.close(fig)
        print(f"{out}/tip_corner_{h}.png")


main()
