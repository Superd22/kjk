import json, numpy as np
from scipy.spatial import cKDTree
D='/Users/david/.claude/tools/likeness-fit-data/'
h=json.load(open(D+'likeness/head.json'))
raw=np.array(h['pos']).reshape(-1,3); tris=np.array(h['idx']).reshape(-1,3)
first=np.frombuffer(open(D+'sliders/input/first.bin','rb').read(),dtype='<u4')
base=np.frombuffer(open(D+'sliders/input/base.bin','rb').read(),dtype='<f8').reshape(-1,3)
t=np.load(D+'flame/targets.npz'); w=np.load(D+'flame/wrapped.npz')
print("wrapped.npz keys", list(w.keys()), "targets keys", list(t.keys()))
print("kit base == flame base?", np.abs(base-t['base']).max())
def finer(v,f,r):
    for _ in range(r):
        e=np.sort(np.concatenate([f[:,[0,1]],f[:,[1,2]],f[:,[2,0]]]),1); u,inv=np.unique(e,axis=0,return_inverse=True); m=len(v)+inv.reshape(3,-1)
        v=np.vstack([v,(v[u[:,0]]+v[u[:,1]])/2]); f=np.vstack([np.c_[f[:,0],m[0],m[2]],np.c_[f[:,1],m[1],m[0]],np.c_[f[:,2],m[2],m[1]],np.c_[m[0],m[1],m[2]]])
    return v,f
P=raw[first]; d,j=cKDTree(P).query(np.c_[-P[:,0],P[:,1],P[:,2]]); pair=j
face = (raw[first][:,1] > 0.62)  # rough: above the neck
for name, V in (("wrap (wrapped.npz 'wrapped')", w['wrapped']), ("start (wrapped.npz 'start')", w['start'] if 'start' in w else None), ("current base", base)):
    if V is None: continue
    B=V[first]
    g=np.linalg.norm(B*[-1,1,1]-B[pair],axis=1)
    fv,ff=finer(V,tris,3)
    sd,_=cKDTree(fv).query(V*[-1,1,1])
    sd=sd[first]
    print(f"{name}: mirror-pair gap median {1000*np.median(g):.3f} mm (face region {1000*np.median(g[face]):.3f}); mirrored vertex to own surface median {1000*np.median(sd):.3f} mm (face {1000*np.median(sd[face]):.3f})")
print("--- best-fit mirror plane (ICP of the mirrored copy onto the surface) ---")
for name, V in (("wrap", w['wrapped']), ("current base", base)):
    fv,ff=finer(V,tris,3); tree=cKDTree(fv)
    m=(V*[-1,1,1])[first]
    for _ in range(40):
        d,jj=tree.query(m); A,Bq=m,fv[jj]; ca,cb=A.mean(0),Bq.mean(0)
        U,S,Vt=np.linalg.svd((A-ca).T@(Bq-cb)); R=(U@Vt).T
        if np.linalg.det(R)<0: Vt[-1]*=-1; R=(U@Vt).T
        m=(m-ca)@R.T+cb
    sd,_=tree.query(m)
    vd,_=cKDTree(V[first]).query(m)
    print(f"{name}: mirrored vertex to own surface median {1000*np.median(sd):.3f} mm, 95th {1000*np.percentile(sd,95):.3f}; to nearest real vertex median {1000*np.median(vd):.3f} mm; within 0.01 mm {(vd<1e-5).sum()} of {len(vd)}")
