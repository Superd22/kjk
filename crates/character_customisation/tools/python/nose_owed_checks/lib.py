"""Shared pieces of the nose's owed checks (proposal v4, section 14.4, items 1 to 6).

A test is a page: every head keeps its own preset except for the slider values the test sets. One dump builds all 57 heads, so one dump
holds 57 tests. The head frame has the eye line at y = 0, x towards the head's left and z forward (zonecommon.py).
"""
import os, sys, json, subprocess, numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
PY = os.path.dirname(HERE)
sys.path.insert(0, PY + "/nose_rebuild")
from zonecommon import meta, skin_triangles, builds  # noqa: E402
from zone_cutscore import profile, XS, YS  # noqa: E402
from scipy.ndimage import gaussian_filter1d, maximum_filter1d  # noqa: E402

WEB = os.path.expanduser("~/.claude/tools/likeness-fit-data/sliders/web/nose")
STACK = os.path.expanduser("~/.claude/tools/likeness-fit/hq/parallel/noserebuild")
R = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3"
KOTOR_RAW = "/private/tmp/claude-501/-Users-david-perso-kjk/a8cfb3f8-cfbc-4f83-bca8-f38969d59391/scratchpad/kotor_raw"
VALIDATED = ("sliders_r5_slide.json", "page_r5_slide.json")
REBUILD = ("sliders_rebuild.json", "page_rebuild.json")
PYTHON = os.path.expanduser("~/.claude/tools/likeness-fit/.venv/bin/python")

M, _, _, _ = meta(R)
HEADS = M["heads"]


def load(version=VALIDATED):
    S = json.load(open(f"{WEB}/{version[0]}"))
    P = json.load(open(f"{WEB}/{version[1]}"))
    return {s["name"]: s for s in S["sliders"]}, P


def names_of(P):
    return [s["name"] for s in P["sliders"]]


def head_values(P, h):
    c = str(P["counts"][-1])
    for e in P["heads"]:
        if e["name"] == h:
            return e["solved"]["full"]["counts"][c]["values"]


def make_page(P, tests):
    """tests: {head: {slider name: value}}. Returns a copy of the page where those heads have those values set."""
    page = json.loads(json.dumps(P)); c = str(P["counts"][-1]); names = names_of(P)
    for e in page["heads"]:
        for n, v in tests.get(e["name"], {}).items():
            e["solved"]["full"]["counts"][c]["values"][names.index(n)] = v
    return page


def dump(page, tag, outdir, version=VALIDATED):
    """Builds all 57 heads with viewer 2's own builder from a page. Returns (57, 4750, 3) positions in the head frame."""
    os.makedirs(outdir, exist_ok=True)
    pf, bf = f"{outdir}/{tag}.page.json", f"{outdir}/{tag}.bin"
    json.dump(page, open(pf, "w"))
    env = dict(os.environ, STACK="noserebuild", MODULE="curve_nopass", NOSE_SLIDERS=f"{WEB}/{version[0]}", NOSE_PAGE=pf)
    subprocess.run(["node", "dump.mjs", bf], cwd=PY + "/nose_slices", env=env, check=True, stdout=subprocess.DEVNULL)
    return builds(R, [f"x={bf}"])["x"]


def preset_build(outdir, version=VALIDATED):
    sl, pg = load(version)[0], load(version)[1]
    return dump(pg, "preset_" + version[1].replace(".json", ""), outdir, version)


class Reader:
    """Fault readings of one build against the preset build of the same version and the base head."""

    def __init__(self, preset, cache):
        self.base = builds(R, [f"b={R}/root.bin"])["b"]
        self.T, _, _ = skin_triangles(self.base.shape[1])
        T = self.T
        edges = {}
        for t, tri in enumerate(T):
            for a, b in ((0, 1), (1, 2), (2, 0)):
                edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
        self.pairs = np.array([v for v in edges.values() if len(v) == 2])
        self.zone, self.pz = [], []
        for i in range(len(HEADS)):
            c = self.base[i][T].mean(1)
            z = (np.abs(c[:, 0]) < 25) & (c[:, 1] > -52) & (c[:, 1] < 12) & (c[:, 2] > 0)
            self.zone.append(z); self.pz.append(z[self.pairs[:, 0]] & z[self.pairs[:, 1]])
        self.preset = preset
        self.kotor = kotor_profiles(cache)
        self.pre_kinks = np.array([self.kinks(preset[i], i) for i in range(len(HEADS))])
        self.pre_dih = [self.dihedral(preset[i]) for i in range(len(HEADS))]
        self.nb = [self.normals(self.base[i]) for i in range(len(HEADS))]
        self.pre_turned = [int((((self.normals(preset[i]) * self.nb[i]).sum(1) < 0) & self.zone[i]).sum()) for i in range(len(HEADS))]

    def normals(self, V):
        T = self.T
        n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
        return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)

    def dihedral(self, V):
        n = self.normals(V)
        return np.degrees(np.arccos(np.clip((n[self.pairs[:, 0]] * n[self.pairs[:, 1]]).sum(1), -1, 1)))

    def kinks(self, V, i):
        O = np.array([profile(V[self.T], x)[1] for x in XS])
        return root_kinks(O, self.kotor[i])

    def read(self, E, i):
        """Readings of build E of head i. turned: new triangles of the nose turned inside out against the base head, over the preset's.
        crease: the largest rise of the angle between two neighbouring triangles over the preset's, in degrees. kinks: the root-top
        kinks reading minus the preset's. moved: the largest distance any vertex moved from the preset (mm)."""
        P = self.preset[i]
        turned = int((((self.normals(E) * self.nb[i]).sum(1) < 0) & self.zone[i]).sum()) - self.pre_turned[i]
        d = self.dihedral(E); rise = (d - self.pre_dih[i])[self.pz[i]]
        j = int(np.argmax(rise))
        at = self.T[self.pairs[self.pz[i]][j][0]]
        return {"head": HEADS[i], "turned": turned, "crease": float(rise.max()), "crease_abs": float(d[self.pz[i]].max()),
                "crease_at": [round(float(a), 1) for a in E[at].mean(0)], "kinks": float(self.kinks(E, i) - self.pre_kinks[i]),
                "moved": float(np.linalg.norm(E - P, axis=1).max())}


SIGMA, NEAR, MARGIN = 0.75, 2.0, 0.1


def fill(p):
    ok = np.isfinite(p)
    if ok.sum() < 10: return None
    i = np.arange(len(p)); return np.interp(i, i[ok], p[ok])


def bend(p):
    p = fill(p)
    if p is None: return None
    a = gaussian_filter1d(p, SIGMA / 0.25); d1 = np.gradient(a, 0.25); d2 = np.gradient(d1, 0.25)
    return d2 / (1 + d1 ** 2) ** 1.5


def kink_curve(pa, pk):
    ba, bk = bend(pa), bend(pk)
    if ba is None or bk is None: return np.zeros(len(YS))
    n = int(2 * NEAR / 0.25) + 1
    return np.maximum(np.maximum(ba, 0) - maximum_filter1d(np.maximum(bk, 0), n) - MARGIN, 0) + \
        np.maximum(np.maximum(-ba, 0) - maximum_filter1d(np.maximum(-bk, 0), n) - MARGIN, 0)


def root_kinks(O, K):
    """The head's root-top kinks (proof in kjk-measure-root-faults-2026-11-23.md): per slice |x| <= 12, summed along the height between
    KOTOR's nasion and glabella. The head's score is the largest slice."""
    mid = XS.index(0); p = fill(K[mid]); ok = (YS >= -6) & (YS <= 12)
    n = YS[ok][np.argmin(p[ok])]; ok2 = YS > n
    g = max(YS[ok2][np.argmax(p[ok2])], n + 1)
    return max(kink_curve(O[j], K[j])[(YS >= n) & (YS < g)].sum() * 0.25 for j in range(len(XS)))


def kotor_obj(f):
    v, t = [], []
    for l in open(f):
        if l.startswith("v "): v.append([float(a) for a in l.split()[1:4]])
        elif l.startswith("f "): t.append([int(a.split("/")[0]) - 1 for a in l.split()[1:4]])
    return np.array(v), np.array(t)


def kotor_profiles(cache):
    if os.path.exists(cache): return list(np.load(cache)["k"])
    K = []
    for h in HEADS:
        v, f = kotor_obj(f"{KOTOR_RAW}/{h}_kotor.obj")
        K.append(np.array([profile(v[f], x)[1] for x in XS]))
    np.savez(cache, k=np.array(K)); return K
