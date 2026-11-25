"""How far each slider of a top-of-the-face design reaches, and where the design misses its targets (roadmap decision 81).
`JAW_SPLIT=<fits> slider_reach.py <fits> <out dir> name=<design.npz> ...`, run from `top_face_v4_inputs`. Designs come from
`top_design.py` or `top_local.py`.

For each slider, the skin it moves is every visible vertex whose movement at 1 unit is more than a fifth of its largest. The table gives
how far that skin lies from the handle at most (straight line, from the handle or its mirror), its area on both sides of the face, and
the handle's own movement as a share of the slider's largest. The zones are `top_design.py`'s, scored with each design's own values, as
the whole distance and as its part across the skin (along each vertex's normal), which is the part that changes the shape one sees. The
map `<out>/miss_<name>.png` shows the median over the heads of how far the sliders leave each vertex from its target, seen from the front."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from jaw_design_frame import HIDDEN, TRIS, N, EXT1

FITS, OUT = sys.argv[1:3]
os.makedirs(OUT, exist_ok=True)
flags = json.load(open(f"{FITS}/flags.json"))
label = EXT1(flags["label"])
HAIR = {"mod_hp_pfha01", "mod_kenobi", "pfha06", "pmha06", "mod_kyle_katarn"}
vis = ~HIDDEN[TRIS].any(1)
for spec in sys.argv[3:]:
    name, path = spec.split("=", 1)
    d = np.load(path)
    M, values, heads = d["M"], d["values"], list(d["heads"])
    ref = d["target"][[h not in HAIR for h in heads]].mean(0)
    x, y = ref[:, 0], ref[:, 1]
    D = d["target"] - d["start"] - d["base"]
    area = np.zeros(N)
    t = TRIS[vis]
    a = np.linalg.norm(np.cross(ref[t[:, 1]] - ref[t[:, 0]], ref[t[:, 2]] - ref[t[:, 0]]), axis=1) / 2
    for j in range(3): np.add.at(area, t[:, j], a / 3)
    print(f"\n{name}\n\n| Slider | Largest movement (mm) | Reach (mm) | Area (cm²) | Own handle's share |")
    print("|---|---|---|---|---|")
    reach = []
    for k, n in enumerate(d["names"]):
        i, ax = d["handles"][k]
        mag = np.linalg.norm(M[k], axis=1) * ~HIDDEN
        peak = mag.max()
        on = mag > peak / 5
        p, q = ref[i], ref[i] * [-1, 1, 1]
        r = np.minimum(np.linalg.norm(ref[on] - p, axis=1), np.linalg.norm(ref[on] - q, axis=1)).max()
        reach.append(r)
        print(f"| {n} | {peak:.2f} | {r:.0f} | {area[on].sum() / 100:.0f} | {abs(M[k, i, ax]) / peak:.2f} |")
    print(f"\nreach {min(reach):.0f} to {max(reach):.0f} mm, median {np.median(reach):.0f}")
    evalv = d["evalv"]
    hz = np.isin(label, [1, 2])
    top = np.isin(label, [1, 2, 3])
    zones = {"glabella": evalv & top & (np.abs(x) < 12) & (y < 30), "temples": evalv & top & (np.abs(x) > 48)}
    rest = ~(zones["glabella"] | zones["temples"])
    zones["brows"] = evalv & (label == 2) & rest
    zones["forehead"] = evalv & (label == 1) & rest
    zones["around the eyes"] = evalv & (label == 3) & rest
    zones["top of the nose"] = evalv & (label == 4)
    zones["whole feature"] = evalv & np.isin(label, [1, 2, 3, 4])
    nrm = np.zeros((N, 3))
    fn = np.cross(ref[t[:, 1]] - ref[t[:, 0]], ref[t[:, 2]] - ref[t[:, 0]])
    for j in range(3): np.add.at(nrm, t[:, j], fn)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-12)
    Rv = D - np.einsum("hk,knc->hnc", values, M)
    R, Rn = np.linalg.norm(Rv, axis=2), np.abs((Rv * nrm).sum(2))
    for h, hn in enumerate(heads):
        if hn in HAIR: R[h, hz] = Rn[h, hz] = np.nan
    print("\n| Zone | Miss (mm, median over the heads of each head's mean) | Across the skin |\n|---|---|---|")
    for q, zm in zones.items():
        print(f"| {q} | {np.nanmedian(np.nanmean(R[:, zm], 1)):.2f} | {np.nanmedian(np.nanmean(Rn[:, zm], 1)):.2f} |")
    med = np.nanmedian(R, 0)
    sel = evalv & (d["target"].mean(0)[:, 2] > -20)
    plt.figure(figsize=(7, 7))
    plt.scatter(x[sel], y[sel], c=med[sel], s=6, cmap="magma", vmin=0, vmax=1.5)
    plt.colorbar(label="mm")
    plt.gca().set_aspect("equal")
    plt.title(f"{name}: median miss over the heads, from the front")
    plt.savefig(f"{OUT}/miss_{name}.png", dpi=110, bbox_inches="tight")
    plt.close()
