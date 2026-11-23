"""David's overlay sheets of the nose slices.

python sheets.py <slices.json> <out dir>
Writes heads/<head>.png (the side profile with the slice heights, then every slice for live, the symmetry pass, and the pass with Tip
fullness) and level_<key>.png (every head at one height, KOTOR against live and against both pieces).
"""
import json
import os
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import KOTOR, NAMES, SOURCES, draw_slice  # noqa: E402

FOOT = ("Each slice is a level cut seen from above, the face looking up the page, in mm across and behind the front. Each head's slice is "
        "lined up on its own mirror line and its own front-most point. Bold lines are the outline the measure reads, down to the dotted depth.")


def panel(ax, h, r, l, srcs, title):
    k = l["key"]
    depth = l["depths"][-1]
    draw_slice(ax, r["kotor"]["slices"][k], depth, KOTOR[1], 1.8, KOTOR[0], 5)
    gaps = []
    for n, src in enumerate(srcs):
        s = r[src]["slices"][k]
        draw_slice(ax, s, depth, SOURCES[src][1], 1.4, SOURCES[src][0], 6 + 2 * n)
        gaps.append("unreadable" if s.get('gap') is None else f"{s['gap']:.2f}")
    half = 14 if k.startswith(("root", "bridge")) else 20
    ax.set_xlim(-half, half)
    ax.set_ylim(-depth - 5, 1.5)
    ax.set_aspect("equal")
    ax.tick_params(labelsize=6)
    ax.axhline(-depth, color="#999", lw=0.5, ls=":")
    ax.set_title(f"{title}\ngap to KOTOR {' / '.join(gaps)} mm", fontsize=7)


def head_sheet(d, h, path):
    r = d["heads"][h]
    levels = d["levels"]
    srcs = ["live", "pass", "both"]
    fig = plt.figure(figsize=(2.5 * (len(levels) + 1), 2.6 * len(srcs) + 0.6))
    gs = fig.add_gridspec(len(srcs), len(levels) + 1)
    ax = fig.add_subplot(gs[:, 0])
    for src, c in (("kotor", KOTOR[1]), ("live", SOURCES["live"][1])):
        p = r[src]["profile"]
        ax.plot([q[1] for q in p], [q[0] for q in p], color=c, lw=1.4, label="KOTOR" if src == "kotor" else "ours, live")
    for l in levels:
        y = r["kotor"]["slices"][l["key"]]["y"]
        ax.axhline(y, color="#e8590c", lw=0.6)
        ax.text(ax.get_xlim()[0] if False else min(q[1] for q in r["kotor"]["profile"]) - 1, y + 0.4, l["label"].split(",")[0], fontsize=6, color="#e8590c")
    ax.set_aspect("equal")
    ax.set_title(f"{NAMES.get(h, h)}\nside profile, eye line at 0.\nOrange lines are KOTOR's slices.", fontsize=7)
    ax.legend(fontsize=6, loc="lower left", frameon=False)
    ax.tick_params(labelsize=6)
    for i, src in enumerate(srcs):
        for j, l in enumerate(levels):
            panel(fig.add_subplot(gs[i, j + 1]), h, r, l, [src], f"{NAMES.get(h, h)}, {SOURCES[src][0]}\n{l['label']}")
    handles = [plt.Line2D([], [], color=KOTOR[1], lw=1.8)] + [plt.Line2D([], [], color=SOURCES[s][1], lw=1.4) for s in srcs]
    fig.legend(handles, [KOTOR[0]] + [SOURCES[s][0] for s in srcs], loc="upper center", ncol=4, fontsize=9, frameon=False)
    fig.text(0.5, 0.004, FOOT, ha="center", fontsize=7)
    fig.tight_layout(rect=(0, 0.015, 1, 0.97))
    fig.savefig(path, dpi=100)
    plt.close(fig)


def level_sheet(d, key, path):
    l = next(x for x in d["levels"] if x["key"] == key)
    heads = list(d["heads"])
    cols = 8
    rows = (len(heads) + cols - 1) // cols
    fig, axes = plt.subplots(rows, cols, figsize=(2.5 * cols, 2.5 * rows), squeeze=False)
    for i, h in enumerate(heads):
        panel(axes[i // cols][i % cols], h, d["heads"][h], l, ["live", "both"], f"{NAMES.get(h, h)}\n{l['label']}")
    for i in range(len(heads), rows * cols):
        axes[i // cols][i % cols].axis("off")
    handles = [plt.Line2D([], [], color=KOTOR[1], lw=1.8)] + [plt.Line2D([], [], color=SOURCES[s][1], lw=1.4) for s in ("live", "both")]
    fig.legend(handles, [KOTOR[0], SOURCES["live"][0], SOURCES["both"][0]], loc="upper center", ncol=3, fontsize=11, frameon=False)
    fig.text(0.5, 0.003, FOOT + " The gaps are live, then the pass with Tip fullness.", ha="center", fontsize=8)
    fig.tight_layout(rect=(0, 0.008, 1, 0.985))
    fig.savefig(path, dpi=90)
    plt.close(fig)


def main():
    d = json.load(open(sys.argv[1]))
    out = sys.argv[2]
    os.makedirs(os.path.join(out, "heads"), exist_ok=True)
    for key in ("tip", "tip_lower", "bridge_lower", "wings"):
        level_sheet(d, key, os.path.join(out, f"level_{key}.png"))
    for h in d["heads"]:
        head_sheet(d, h, os.path.join(out, "heads", f"{h}.png"))


main()
