"""The wobble of the readings that guard.py uses and the notes do not give.
shade: our nose's shading angle read on a grid moved 0.25 mm sideways and up, against the same grid unmoved (median over the heads of the
difference). place and gap: KOTOR's cut at -x against its own cut at +x, the nose part (zone_cutscore.py's wobble), median over heads.
python wobbles.py <dump.bin> <cache dir> <out.json>"""
import sys, json, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import lib, pics, readings as rd
import zone_cutscore as ZC
from zonecommon import kotor as zc_kotor
from concurrent.futures import ProcessPoolExecutor

T = lib.skin_triangles(4750)[0]


def shifted(a):
    V, i = a
    gx, gy = rd.NX + 0.25, rd.NY + 0.25
    return pics.oriented(pics.sample(V, T, gx, gy, 0.5)[0])


def mirror_wobble(i):
    kr = ZC.read(zc_kotor(lib.R + "/obj", lib.HEADS[i])); b = ZC.bounds(kr)
    mir = lambda r: [(np.c_[f[:, 0], f[:, 1]], p) for f, p in r[::-1]]
    m = mir(kr)
    s = np.array([ZC.score(m[c], kr[c], b)[0] for c in range(len(lib.XS))])
    return np.nanmedian(s[:, 0]), np.nanmedian(s[:, 1])


if __name__ == "__main__":
    D = lib.builds(lib.R, [f"x={sys.argv[1]}"])["x"]
    Kn = np.array([k["nose"] for k in np.load(sys.argv[2] + "/kotor_grids.npz", allow_pickle=True)["k"]])
    with ProcessPoolExecutor(8) as ex:
        S = np.array(list(ex.map(shifted, [(D[i], i) for i in range(57)])))
        W = np.array(list(ex.map(mirror_wobble, range(57))))
    own = np.array([np.nanmedian(np.degrees(np.arccos(np.clip((S[i] * Kn[i]).sum(-1), -1, 1)))) for i in range(57)])
    base = np.load(sys.argv[2] + "/read_val.npz")["shade"]
    out = {"shade": float(np.median(np.abs(own - base))), "shade_max": float(np.max(np.abs(own - base))), "place": float(np.median(W[:, 0])), "gap": float(np.median(W[:, 1])),
           "place_p90": float(np.percentile(W[:, 0], 90)), "gap_p90": float(np.percentile(W[:, 1], 90))}
    print(out); json.dump(out, open(sys.argv[3], "w"))
