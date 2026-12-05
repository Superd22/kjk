"""Reads the KOTOR fit results and prints, per slider set, the mean gap per zone, the 95th percentile and the sliders at a limit.

Usage: .venv/bin/python -I scan/trials-2026-11-25-makehuman/fit_table.py [kotor_fit_v5.json]
"""
import glob, json, os, sys
import numpy as np

KH = os.path.expanduser("~/.claude/tools/likeness-fit-data/kotor-heads")
ZONES = ["face", "forehead", "brows", "around the eyes", "nose", "cheeks", "mouth", "chin", "jaw"]

files = sys.argv[1:] or sorted(glob.glob(os.path.join(KH, "**", "kotor_fit*.json"), recursive=True))
for f in files:
    f = f if os.path.isabs(f) else os.path.join(KH, f)
    rows = json.load(open(f))
    labels = [k for k in rows[0] if isinstance(rows[0][k], dict) and "face" in rows[0][k]]
    print(f"{os.path.relpath(f, KH)}: {len(rows)} heads")
    for label in labels:
        rs = [r[label] for r in rows if label in r]
        parts = []
        for z in ZONES:
            if z in rs[0]:
                p95 = f" ({np.mean([r[z + ' p95'] for r in rs]):.2f})" if z + " p95" in rs[0] else ""
                parts.append(f"{z} {np.mean([r[z] for r in rs]):.2f}{p95}")
        print(f"  {label}: " + ", ".join(parts))
        if "at limit" in rs[0]:
            lim = [r["at limit"] for r in rs]
            print(f"    at a limit: mean {np.mean(lim):.1f}, median {np.median(lim):.0f}, max {np.max(lim)}")
        if "held skin moved" in rs[0]:
            print(f"    skin with no target under it moved {np.mean([r['held skin moved'] for r in rs]):.2f} mm on average")
    if "average head" in rows[0]:
        print(f"  average head with no sliders: {np.mean([r['average head'] for r in rows]):.2f} mm")
