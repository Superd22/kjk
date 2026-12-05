"""The page that asks David which of our brows fold on themselves. One card per head: KOTOR's head beside ours, from three quarters and
in profile, and a side cut through the brow on the slice where our skin climbs least, with KOTOR's skin and ours drawn
from the top of the eye opening and the reading's lowest point circled. Each card asks one question.
Usage: `fold_page.py <shots dir> <fold_k.json> <fold_o.json> "<heads>" <out.html> <key.json>`. The cards are shuffled, and the key maps
each letter to its head."""
import json, random, base64, io, sys, os
import numpy as np
from PIL import Image
import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt

shots, FK, FO, heads, out, key = sys.argv[1], json.load(open(sys.argv[2])), json.load(open(sys.argv[3])), sys.argv[4].split(), sys.argv[5], sys.argv[6]
heads = heads[:]
random.Random(11).shuffle(heads)
letters = [chr(65 + i) for i in range(len(heads))]
PART = {"inner": "near the nose", "mid": "over the middle of the eye", "outer": "toward the temple"}


def b64(im, w):
    im = im.convert("RGB"); im = im.resize((w, int(w * im.height / im.width)))
    b = io.BytesIO(); im.save(b, "JPEG", quality=84)
    return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()


def cut(h):
    """The side cut on the slice where our skin climbs least, both lines moved so the opening's top is at 0. The first page took the
    slice where our climb fell furthest below KOTOR's, but David's answers followed our own lowest climb better."""
    k = min((k for k in FO[h] if k in FK[h]), key=lambda k: FO[h][k]["lowest"])
    fig, ax = plt.subplots(figsize=(3.2, 3.6), dpi=110)
    for D, col, lab, lw in ((FK, "#2b2f36", "KOTOR", 2.0), (FO, "#c0392b", "Ours", 2.0)):
        L = np.array(D[h][k]["line"]); o = L[0]
        ax.plot(L[:, 2] - o[2], L[:, 1] - o[1], color=col, lw=lw, label=lab)
        if D is FO:
            a = np.array(D[h][k]["at"]) - o
            ax.add_patch(plt.Circle((a[2], a[1]), 2.2, fill=False, color=col, lw=1.6))
    ax.set_aspect("equal"); ax.set_xlabel("mm toward the front"); ax.set_ylabel("mm above the eye opening")
    ax.grid(alpha=.3); ax.legend(loc="lower right", fontsize=8, frameon=False)
    fig.tight_layout()
    b = io.BytesIO(); fig.savefig(b, format="png"); plt.close(fig)
    return "data:image/png;base64," + base64.b64encode(b.getvalue()).decode(), PART[k.split("_")[0]], k.split("_")[1]


cards = []
for l, h in zip(letters, heads):
    c, part, side = cut(h)
    cards.append({"l": l, "k": [b64(Image.open(f"{shots}/{h}_kotor_{v}_light.png"), 420) for v in ("three", "profile")],
                  "o": [b64(Image.open(f"{shots}/{h}_ours_{v}_light.png"), 420) for v in ("three", "profile")],
                  "cut": c, "where": f"Side cut through the {side} brow, {part}. The circle is where our skin climbs least."})
json.dump({l: h for l, h in zip(letters, heads)}, open(key, "w"), indent=0)
tpl = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "fold_page_tpl.html")).read()
open(out, "w").write(tpl.replace("__CARDS__", json.dumps(cards)))
print(len(cards), "cards")
