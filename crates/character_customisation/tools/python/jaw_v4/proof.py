"""The proof table of link 4's readings: for each reading, its noise (a KOTOR head's left side against its right, or the middle cut moved
by 0.5 mm), KOTOR's spread between heads, the median gap between ours and KOTOR's, how often ours is lower, and the values on the heads
David judged. `proof.py <scratch>` reads the outputs of the run scripts in the scratch folder and writes `<scratch>/readings.json`."""
import sys, json, numpy as np
from jawline import slices
from common import LEFT_OUT

VERDICTS = {"n_jedimalek": "Fail", "pmhc03": "Fail", "pfha02": "Fail", "n_dorakh": "Fail", "comm_w_f": "Bit off", "p_kreiah": "Bit off",
            "n_hussef": "Bit off", "p_handmaidenbb": "Bit off", "pmhc04": "Bit off", "n_zherronh": "Bit off"}


def collect(S, lm, edge, chin, back):
    """Per head: {reading: (value, noise or None)}; side readings are the mean of both sides, their noise the left-right gap."""
    out = {}
    for h, J in lm.items():
        r = {}
        a, b = slices(J, "left"), slices(J, "right")
        r["jaw line height"] = (np.nanmean([a[0][:, 1], b[0][:, 1]], 0), np.nanmean(np.abs(a[0][:, 1] - b[0][:, 1])))
        r["jaw half-width"] = ((a[0][:, 0] + b[0][:, 0]) / 2, None)
        for k, name in ((0, "jaw edge turn"), (1, "jaw edge sharp")):
            L, R = np.array(edge[h]["left"])[:, k], np.array(edge[h]["right"])[:, k]
            r[name] = (np.nanmean(np.r_[L, R]), np.nanmean(np.abs(L - R)))
        c = chin[h]
        for k, v in c["profile"].items():
            r[k] = (v, abs(v - c["moved"][k]))
        for k, name in ((0, "chin corner width"), (1, "chin corner turn")):
            L, R = np.array(c["square"]["left"])[:, k], np.array(c["square"]["right"])[:, k]
            r[name] = (np.nanmean(np.r_[L, R]), np.nanmean(np.abs(L - R)))
        for k, name in ((0, "chin front drop 8 mm"), (1, "chin front drop 16 mm")):
            L, R = np.array(c["drop"]["left"])[:, k], np.array(c["drop"]["right"])[:, k]
            r[name] = ((L + R) / 2, np.nanmean(np.abs(L - R)))
        L, R = np.array(c["below"]["left"]), np.array(c["below"]["right"])
        r["chin outline from below"] = ((L + R) / 2, np.nanmean(np.abs(L - R)))
        for k, name in ((0, "back edge turn"), (1, "back edge sharp")):
            L, R = np.array(back[h]["left"]["edge"])[:, k], np.array(back[h]["right"]["edge"])[:, k]
            r[name] = (np.nanmean(np.r_[L, R]), np.nanmean(np.abs(L - R)))
        L, R = back[h]["left"]["corner"], back[h]["right"]["corner"]
        r["jaw corner angle"] = ((L + R) / 2, abs(L - R))
        L, R = back[h]["left"]["corner25"], back[h]["right"]["corner25"]
        r["jaw corner angle 25 mm"] = ((L + R) / 2, abs(L - R))
        a0, b0 = a[0][:, 0], b[0][:, 0]
        w = (a0 + b0) / 2
        r["jaw outline from below"] = (w - w[0], None)
        out[h] = r
    return out


def gap(x, y):
    d = np.abs(np.atleast_1d(x) - np.atleast_1d(y))
    return np.nanmean(d) if np.isfinite(d).any() else np.nan


if __name__ == "__main__":
    S = sys.argv[1]
    K = collect(S, json.load(open(f"{S}/lm.json")), json.load(open(f"{S}/edge_k.json")), json.load(open(f"{S}/chin_k.json")), json.load(open(f"{S}/back_k.json")))
    O = collect(S, json.load(open(f"{S}/ours_s/lm.json")), json.load(open(f"{S}/edge_o.json")), json.load(open(f"{S}/chin_o.json")), json.load(open(f"{S}/back_o.json")))
    H = sorted(K); names = list(K[H[0]])
    rows = {}
    print(f"{'reading':22s} {'noise':>6s} {'spread':>7s} {'ratio':>6s} {'own':>6s} {'gap':>6s} {'ours lower':>10s}   Fail heads | Bit off heads (gap)")
    for n in names:
        kv = [np.atleast_1d(K[h][n][0]) for h in H]
        noise = np.nanmedian([K[h][n][1] for h in H]) if K[H[0]][n][1] is not None else np.nan
        D = np.array([[gap(kv[i], kv[j]) for j in range(len(H))] for i in range(len(H))])
        spread = np.nanmedian(D[~np.eye(len(H), dtype=bool)])
        g = np.array([gap(O[h][n][0], K[h][n][0]) for h in H])
        lower = np.mean([np.nanmean(np.atleast_1d(O[h][n][0])) < np.nanmean(np.atleast_1d(K[h][n][0])) for h in H])
        fail = [g[H.index(h)] for h, v in VERDICTS.items() if v == "Fail"]; off = [g[H.index(h)] for h, v in VERDICTS.items() if v == "Bit off"]
        print(f"{n:22s} {noise:6.2f} {spread:7.2f} {spread / noise if noise == noise else float('nan'):6.1f} {'':>6s} {np.nanmedian(g):6.2f} {lower:10.0%}   {np.nanmean(fail):5.2f} | {np.nanmean(off):5.2f}")
        rows[n] = {"noise": noise, "spread": spread, "median gap": float(np.nanmedian(g)), "ours lower": float(lower),
                   "gaps": {h: float(x) for h, x in zip(H, g)}}
    json.dump(rows, open(f"{S}/readings.json", "w"), indent=1)
