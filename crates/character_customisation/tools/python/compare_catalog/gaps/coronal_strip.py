"""The catalog's coronal section strip: for each head of a set, the 7 cuts of coronal.py seen from the front, KOTOR red over ours, with the
landmark heights. With a reference set, viewer 2 is blue and the set green; without one, the set is viewer 2 in blue.

Usage: python -I coronal_strip.py <set dir> [<reference set dir>]   (writes <set dir>/<head>/coronal.png for every head with a build)"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from coronal import *
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt


def strip(h, K, layers, out):
    zs, bands, ear = cuts(h)
    L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
    fig, ax = plt.subplots(1, 7, figsize=(21, 4.6))
    for k, z in enumerate(zs):
        a = ax[k]
        for S, col in [(K, "#e0463c")] + layers:
            a.plot(section(S["left"], z), YS, color=col, lw=1.4)
            a.plot(-section(S["right"], z), YS, color=col, lw=1.4)
        for n in ("brow", "eyes", "nose base", "lip line", "chin bottom"):
            if L.get(n):
                a.axhline(L[n][1], color="#999999", lw=0.4)
                if k == 0:
                    a.text(-77, L[n][1] + 1, n, fontsize=7, color="#666666")
        if k >= 4:
            a.axhspan(ear, 45, color="#999999", alpha=0.15)
        a.set_xlim(-78, 78); a.set_ylim(-130, 40); a.set_aspect("equal"); a.set_xticks([]); a.set_yticks([])
        a.set_title(f"cut {k + 1}, {z:.0f} mm" + (" (by the mouth)" if k < 3 else " (back of the jaw)" if k > 3 else ""), fontsize=8)
    plt.tight_layout()
    plt.savefig(out, dpi=55)
    plt.close(fig)


def main():
    set_dir = sys.argv[1]
    ref_dir = sys.argv[2] if len(sys.argv) > 2 else None
    K = kotor_side(heads())["sections"]
    hs = [f[:-4] for f in os.listdir(os.path.join(set_dir, "builds")) if f.endswith(".bin") and not f.endswith(".full.bin")]
    for h in sorted(hs):
        if not os.path.isdir(os.path.join(set_dir, h)):
            continue
        layers = []
        if ref_dir and os.path.exists(os.path.join(ref_dir, "builds", h + ".bin")):
            layers.append((build_one(os.path.join(ref_dir, "builds"), h), "#4a8cff"))
            layers.append((build_one(os.path.join(set_dir, "builds"), h), "#3cd25a"))
        else:
            layers.append((build_one(os.path.join(set_dir, "builds"), h), "#4a8cff"))
        strip(h, K[h], layers, os.path.join(set_dir, h, "coronal.png"))
        print("coronal strip", h)


if __name__ == "__main__":
    main()
