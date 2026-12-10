"""Overlay sheets of the nose's level slices: KOTOR's outline and ours on the same axes, one panel per head and height.

python3 draw.py <slices.json> <out.png> <heads, comma list> <levels, comma list or all> <sources, comma list of live/pass/both>
"""
import json
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

NAMES = {
    "p_kreiah": "Kreia", "p_bastilah": "Bastila", "p_carthh": "Carth", "p_joleeh": "Jolee", "p_baodurh": "Bao-Dur",
    "p_handmaidenbb": "the Handmaiden", "n_zezkaiellh": "Zez-Kai Ell", "n_terenaadareh": "Terena Adare", "n_mastkavarh": "Kavar",
    "n_dorakh": "Dorak", "n_traskh": "Trask", "n_hussef": "Hussef", "n_jedimalek": "Malak as a Jedi", "n_admoffh": "Admiral (n_admoffh)",
    "n_daraalah": "Darth Arla (n_daraalah)", "n_dodonnah": "Dodonna", "n_zherronh": "Zherron", "mod_exile_canon": "the Exile (mod)",
    "mod_improved_bastila": "improved Bastila (mod)", "mod_jaesa": "Jaesa (mod)", "mod_keanu": "Keanu (mod)", "mod_kenobi": "Kenobi (mod)",
    "mod_kyle_katarn": "Kyle Katarn (mod)", "mod_layne": "Layne (mod)", "mod_meetra": "Meetra (mod)", "mod_narve_canderous": "Canderous (mod)",
    "mod_tcs_bastila": "TCS Bastila (mod)", "mod_hp_pfha01": "HP pfha01 (mod)", "mod_hp_pfhb02": "HP pfhb02 (mod)",
    "comm_a_f": "Commoner A female", "comm_a_f2": "Commoner A female 2", "comm_a_m": "Commoner A male", "comm_b_f": "Commoner B female",
    "comm_b_m": "Commoner B male", "comm_w_f": "Commoner W female", "comm_w_m": "Commoner W male", "old_a_f": "Elder A female",
    "old_a_m": "Elder A male", "old_b_f": "Elder B female", "old_b_m": "Elder B male", "old_w_f": "Elder W female", "old_w_m": "Elder W male",
    "sith_app": "Sith apprentice",
}
SOURCES = {"live": ("ours, live", "#1971c2"), "pass": ("ours, symmetry pass", "#2f9e44"), "both": ("ours, pass and Tip fullness", "#c2255c")}
KOTOR = ("KOTOR", "#111111")


def name(h):
    return NAMES.get(h, h)


def draw_slice(ax, s, depth, colour, width, label, z_order):
    env = s["envelope"]
    ax.plot([p[0] for p in env], [p[1] for p in env], color=colour, lw=0.6, alpha=0.35, zorder=z_order)
    o = s["outline"]
    ax.plot([p[0] for p in o], [p[1] for p in o], color=colour, lw=width, label=label, zorder=z_order + 1)
    for a, b in s["segments"]:
        if max(abs(a[0]), abs(b[0])) < 25 and min(a[1], b[1]) > -depth - 6:
            ax.plot([a[0], b[0]], [a[1], b[1]], color=colour, lw=0.5, alpha=0.25, zorder=z_order)


def main():
    d = json.load(open(sys.argv[1]))
    heads = sys.argv[3].split(",")
    levels = [l for l in d["levels"] if sys.argv[4] == "all" or l["key"] in sys.argv[4].split(",")]
    sources = sys.argv[5].split(",") if len(sys.argv) > 5 and sys.argv[5] else []
    rows, cols = len(heads), len(levels)
    fig, axes = plt.subplots(rows, cols, figsize=(2.6 * cols, 2.5 * rows), squeeze=False)
    for i, h in enumerate(heads):
        r = d["heads"][h]
        for j, l in enumerate(levels):
            ax = axes[i][j]
            depth = l["depths"][-1]
            k = r["kotor"]["slices"][l["key"]]
            draw_slice(ax, k, depth, KOTOR[1], 1.8, KOTOR[0], 5)
            gaps = []
            for n, src in enumerate(sources):
                s = r[src]["slices"][l["key"]]
                draw_slice(ax, s, depth, SOURCES[src][1], 1.4, SOURCES[src][0], 6 + 2 * n)
                gaps.append("unreadable" if s.get('gap') is None else f"{s['gap']:.2f}")
            ax.axhline(-depth, color="#999", lw=0.5, ls=":")
            half = 14 if l["key"].startswith(("root", "bridge")) else 20
            ax.set_xlim(-half, half)
            ax.set_ylim(-depth - 5, 1.5)
            ax.set_aspect("equal")
            ax.tick_params(labelsize=6)
            ax.set_title(f"{name(h)}\n{l['label']}" + (f"\ngap {' / '.join(gaps)} mm" if gaps else ""), fontsize=7)
    handles, labels = axes[0][0].get_legend_handles_labels()
    fig.legend(handles, labels, loc="upper center", ncol=4, fontsize=9, frameon=False)
    fig.text(0.5, 0.005, "Each panel is a level cut seen from above, the face looking up the page. Millimetres across and behind the front. "
             "Bold lines are the front-most skin the measure reads, down to the dotted depth. Thin lines are the whole cut.", ha="center", fontsize=8)
    fig.tight_layout(rect=(0, 0.02, 1, 0.97))
    fig.savefig(sys.argv[2], dpi=110)


if __name__ == "__main__":
    main()
