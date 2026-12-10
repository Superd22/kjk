import sys,json,numpy as np,subprocess,os
P,S=sys.argv[1:3]
sys.path.insert(0,P)
from lib import *
Z=zones(); T=tris(); skin=u8('skin').astype(bool)
NT=T[skin[T].all(1)&(Z[T]=='nose').any(1)]
z0=f32(f'{S}/resp/j0000.bin')
def nrm(V): n=np.cross(V[NT[:,1]]-V[NT[:,0]],V[NT[:,2]]-V[NT[:,0]]); return n/(np.linalg.norm(n,axis=1,keepdims=True)+1e-15)
n0=nrm(z0)
tu={h:int(((nrm(f32(f'{S}/b_sn_mh_nose+add/{h}.bin'))*n0).sum(1)<0).sum()) for h in heads()}
worst=[h for h in sorted(tu,key=lambda h:-tu[h]) if tu[h]>0][:5]; print({h:tu[h] for h in worst})
V=json.load(open(f'{S}/v_sol_nose_mh_nose+add.json'))
jobs=[]
for h in worst:
  for k,v in V[h].items():
    if abs(v)>0.05:
      vals=dict(V[h]); vals[k]=0; jobs.append({'name':f'w{len(jobs):04d}','head':h,'values':vals,'label':f'{h}|{k}'})
json.dump(jobs,open(f'{S}/jobs_blame.json','w'))
subprocess.run(['node','mhbuild.mjs',f'{S}/blame'],cwd=P,env={**os.environ,'PORT':'8782','QUERY':'&starts=base&nadd=1','JOBS':f'{S}/jobs_blame.json'},check=True,stdout=subprocess.DEVNULL)
for j in jobs:
  h,k=j['label'].split('|'); f=int(((nrm(f32(f"{S}/blame/{j['name']}.bin"))*n0).sum(1)<0).sum())
  if f < tu[h]*0.5: print(h, tu[h], 'drops to', f, 'without', k.split(':')[1], round(V[h][k],2))
