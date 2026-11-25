import json, numpy as np, sys
from scipy.spatial import cKDTree
D='/Users/david/.claude/tools/likeness-fit-data/'
def report(name, p, first=None):
    if first is not None: p = p[first]
    else: p = np.unique(np.round(p, 9), axis=0)
    # best mirror plane x = c, also allow small rotation via ICP-like: reflect, rigid align (Kabsch), repeat
    q = p.copy(); q[:,0] *= -1
    # plain x=0 plane
    for label, P in (("plane x=0", p),):
        d,_ = cKDTree(P).query(np.c_[-P[:,0],P[:,1],P[:,2]])
        print(f"{name} [{label}] n={len(P)} median mirror gap {1000*np.median(d):.3f} mm; within 0.01 mm: {(d<1e-5).sum()}; within 0.1 mm: {(d<1e-4).sum()}; within 0.5 mm: {(d<5e-4).sum()}")
    # best-fit plane via ICP of mirrored copy
    m = q.copy(); tree=cKDTree(p)
    for _ in range(30):
        d,j = tree.query(m)
        A, B = m, p[j]
        ca, cb = A.mean(0), B.mean(0)
        U,S,Vt = np.linalg.svd((A-ca).T@(B-cb)); R=(U@Vt).T
        if np.linalg.det(R)<0: Vt[-1]*=-1; R=(U@Vt).T
        m = (m-ca)@R.T+cb
    d,_ = tree.query(m)
    print(f"{name} [best plane] median mirror gap {1000*np.median(d):.3f} mm; within 0.01 mm: {(d<1e-5).sum()}; within 0.1 mm: {(d<1e-4).sum()}; within 0.5 mm: {(d<5e-4).sum()}; max {1000*d.max():.2f} mm")
    return p
h=json.load(open(D+'likeness/head.json'))
raw=np.array(h['pos']).reshape(-1,3)
first=np.frombuffer(open(D+'sliders/input/first.bin','rb').read(),dtype='<u4')
report("raw MakeHuman head (likeness/head.json)", raw)
base=np.frombuffer(open(D+'sliders/input/base.bin','rb').read(),dtype='<f8').reshape(-1,3)
report("current kit base (sliders/input/base.bin)", base, first)
t=np.load(D+'flame/targets.npz')
report("FLAME-transfer base (flame/targets.npz base)", t['base'], first)
# check whether raw MH vertex i's mirror partner (by raw index) maps to the same index pair in the base
P=raw[first]; d,j=cKDTree(P).query(np.c_[-P[:,0],P[:,1],P[:,2]])
pair = j[d<1e-5]; src=np.nonzero(d<1e-5)[0]
B=base[first]
gap=np.linalg.norm(B[src]*[ -1,1,1]-B[pair],axis=1)
print(f"Topological mirror pairs from raw MH (within 0.01 mm): {len(src)} of {len(P)}. Same pairs on the current base: median position gap after mirroring about x=0 {1000*np.median(gap):.3f} mm, 95th {1000*np.percentile(gap,95):.3f} mm")
B2=t['base'][first]
gap2=np.linalg.norm(B2[src]*[ -1,1,1]-B2[pair],axis=1)
print(f"Same pairs on FLAME-transfer base: median {1000*np.median(gap2):.3f} mm, 95th {1000*np.percentile(gap2,95):.3f}")
print("base x range", B[:,0].min(), B[:,0].max(), "raw x mean", P[:,0].mean(), "base x mean", B[:,0].mean())
