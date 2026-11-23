"""Check 4 of the nose slices: per height, KOTOR's most alike and most different game heads, and our best and worst live fits.

python check4.py <slices.json> <out.png> <out.json>
"""
import json
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import NAMES, draw_slice  # noqa: E402


def dense(line):
    a = np.asarray(line, float)
    out = []
    for p, q in zip(a[:-1], a[1:]):
        n = max(1, int(np.ceil(np.linalg.norm(q - p) / 0.1)))
        t = np.arange(n)[:, None] / n
        out.append(p + t * (q - p))
    return np.concatenate(out), a


def mean_dist(pts, line):
    p, q = line[:-1], line[1:]
    d = q - p
    l2 = np.maximum((d ** 2).sum(1), 1e-12)
    s = np.clip(((pts[:, None, :] - p[None]) * d[None]).sum(2) / l2[None], 0, 1)
    c = p[None] + s[..., None] * d[None]
    return np.sqrt(((pts[:, None, :] - c) ** 2).sum(2)).min(1).mean()


def curve_gap(a, b):
    (pa, la), (pb, lb) = dense(a), dense(b)
    return 0.5 * (mean_dist(pa, lb) + mean_dist(pb, la))


def main():
    d = json.load(open(sys.argv[1]))
    H = d["heads"]
    game = [n for n in H if not H[n]["mod"]]
    levels = d["levels"]
    rows = ["most alike", "most different", "best fit", "worst fit"]
    fig, axes = plt.subplots(len(rows), len(levels), figsize=(2.7 * len(levels), 2.7 * len(rows)), squeeze=False)
    found = {}
    for j, l in enumerate(levels):
        k = l["key"]
        depth = l["depths"][-1]
        pairs = []
        for a in range(len(game)):
            for b in range(a + 1, len(game)):
                pairs.append((curve_gap(H[game[a]]["kotor"]["slices"][k]["outline"], H[game[b]]["kotor"]["slices"][k]["outline"]), game[a], game[b]))
        pairs.sort()
        # copies of one mesh under two names read 0; the most alike pair is the closest pair of different meshes
        alike = next(p for p in pairs if p[0] > 0.02)
        diff = pairs[-1]
        fits = sorted((n for n in H if H[n]["live"]["slices"][k].get("gap") is not None), key=lambda n: H[n]["live"]["slices"][k]["gap"])
        best, worst = fits[0], fits[-1]
        found[k] = {"alike": alike, "different": diff, "best": [best, H[best]["live"]["slices"][k]["gap"]], "worst": [worst, H[worst]["live"]["slices"][k]["gap"]],
                    "copies": [p[1:] for p in pairs if p[0] <= 0.02]}
        half = 14 if k.startswith(("root", "bridge")) else 20
        for i, (title, a, b, ca, cb) in enumerate([
            ("KOTOR, most alike", ("kotor", alike[1]), ("kotor", alike[2]), "#111111", "#e8590c"),
            ("KOTOR, most different", ("kotor", diff[1]), ("kotor", diff[2]), "#111111", "#e8590c"),
            ("best live fit", ("kotor", best), ("live", best), "#111111", "#1971c2"),
            ("worst live fit", ("kotor", worst), ("live", worst), "#111111", "#1971c2"),
        ]):
            ax = axes[i][j]
            for (src, h), c, z, lw in ((a, ca, 5, 1.8), (b, cb, 7, 1.4)):
                lab = ("KOTOR " if src == "kotor" else "ours ") + NAMES.get(h, h)
                draw_slice(ax, H[h][src]["slices"][k], depth, c, lw, lab, z)
            g = [alike[0], diff[0], H[best]["live"]["slices"][k]["gap"], H[worst]["live"]["slices"][k]["gap"]][i]
            ax.set_xlim(-half, half)
            ax.set_ylim(-depth - 5, 1.5)
            ax.set_aspect("equal")
            ax.tick_params(labelsize=6)
            ax.axhline(-depth, color="#999", lw=0.5, ls=":")
            ax.legend(fontsize=6, loc="lower center", frameon=False)
            ax.set_title(f"{l['label']}\n{title}, gap {g:.2f} mm", fontsize=7)
    fig.text(0.5, 0.004, "Level cuts seen from above, the face looking up the page, in mm. Black is the first head's KOTOR mesh. Orange is a second KOTOR head. Blue is our live head.",
             ha="center", fontsize=8)
    fig.tight_layout(rect=(0, 0.015, 1, 1))
    fig.savefig(sys.argv[2], dpi=105)
    json.dump(found, open(sys.argv[3], "w"), indent=1)


if __name__ == "__main__":
    main()
