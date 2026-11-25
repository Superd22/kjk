import numpy as np, csv, collections, sys
from scipy.spatial import cKDTree
def mask(px,py):
    m=px.copy(); m[px>926]=1852-px[px>926]
    face=(px>200)&(px<1650)&(py>480)&(py<1640)
    temple=(m<400)&(py<960)
    eye=((m-545)/250)**2+((py-830)/100)**2<1
    brow=(m>340)&(m<880)&(py>570)&(py<725)
    mouth=(np.abs(px-926)<290)&(py>1340)&(py<1600)
    nost=(np.abs(px-926)<140)&(py>1160)&(py<1255)
    return face&~temple&~eye&~brow&~mouth&~nost
rows=collections.defaultdict(list)
for r in csv.DictReader(open(sys.argv[2] if len(sys.argv)>2 else 'form_colour.csv')):
    rows[r['head']].append([float(r[k]) for k in ['vertex','px','py','x','y','z','L','a','b']])
NV=4750
off=np.full((len(rows),NV,3),np.nan); pos=np.zeros((NV,3)); cnt=np.zeros(NV)
for i,(h,v) in enumerate(rows.items()):
    A=np.array(v); k=mask(A[:,1],A[:,2]); A=A[k]
    vid=A[:,0].astype(int); lab=A[:,6:9]
    off[i,vid]=lab-np.median(lab,0)
    pos[vid]+=A[:,3:6]; cnt[vid]+=1
have=np.sum(~np.isnan(off[:,:,0]),0)
T=np.nanmedian(off,0); T[np.isnan(T)]=0
w=np.clip((have-5)/6,0,1)
# positions of every vertex, from one head where missing
allpos=np.array(list(rows.values())[0])
P=np.zeros((NV,3)); 
for v in rows.values():
    A=np.array(v); P[A[:,0].astype(int)]=A[:,3:6]
good=cnt>0; P[good]=pos[good]/cnt[good][:,None]
# smooth the weight and the template a little over the surface (2.5 mm), the weight more (4 mm) for a soft edge
t=cKDTree(P)
def sm(V,s,wt=None):
    out=np.zeros_like(V)
    for i,nb in enumerate(t.query_ball_point(P,3*s)):
        d=np.linalg.norm(P[nb]-P[i],axis=1); g=np.exp(-d*d/(2*s*s))
        if wt is not None: g=g*wt[nb]
        out[i]=(g[:,None]*V[nb]).sum(0)/max(g.sum(),1e-9) if V.ndim>1 else (g*V[nb]).sum()/max(g.sum(),1e-9)
    return out
Ts=sm(T,2.5,w); ws=sm(w,4.0)
ws[~good]=0
final=(Ts*ws[:,None]).astype('<f4')
print('vertices with data',int((ws>0.5).sum()),'L range',np.percentile(final[:,0],[1,50,99]).round(1),'a',np.percentile(final[:,1],[1,99]).round(1),'b',np.percentile(final[:,2],[1,99]).round(1))
final.tofile(sys.argv[1])
