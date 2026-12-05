"""Where a set's fits fold or turn over against today's slider heads, by zone. Usage: faults.py <set> [heads]"""
import sys, os
sys.path.insert(0, "/Users/david/perso/kjk/.claude/worktrees/free-fit-v2/crates/character_customisation/tools/python/makehuman_test")
from lib import *
import numpy as np
from collections import Counter
FF = os.path.join(DATA, "freefit2")
first = np.fromfile(os.path.join(INPUT, "first.bin"), np.uint32).astype(int)
group = np.fromfile(os.path.join(INPUT, "group.bin"), np.uint32).astype(int)
hid = np.fromfile(os.path.join(INPUT, "hidden.bin"), np.uint8).astype(bool)
z = zones()[first]
t = group[tris()]; t = t[(t[:,0]!=t[:,1])&(t[:,1]!=t[:,2])&(t[:,0]!=t[:,2])]
t = np.unique(np.sort(t,1),axis=0)  # orientation lost; recompute below from original
T = group[tris()]; ok=(T[:,0]!=T[:,1])&(T[:,1]!=T[:,2])&(T[:,0]!=T[:,2]); T=T[ok]
_, ui = np.unique(np.sort(T,1),axis=0,return_index=True); T=T[np.sort(ui)]
def nrm(p): n=np.cross(p[T[:,1]]-p[T[:,0]],p[T[:,2]]-p[T[:,0]]); return n/(np.linalg.norm(n,axis=1,keepdims=True)+1e-30)
from collections import defaultdict
E2=defaultdict(list)
for k,tr in enumerate(T):
    for a,b in ((tr[0],tr[1]),(tr[1],tr[2]),(tr[2],tr[0])): E2[(min(a,b),max(a,b))].append(k)
P=np.array([v for v in E2.values() if len(v)==2])
s=sys.argv[1]; hs=sys.argv[2:] or [f[:-4] for f in sorted(os.listdir(os.path.join(FF,s))) if f.endswith('.bin')]
ears=np.fromfile(os.path.join(INPUT,"extra/ears.bin"),np.uint8).astype(bool)
from scipy.spatial import cKDTree
tot=Counter()
for h in hs:
    a=f32(os.path.join(FF,"today/builds",h+".bin"))[first]; b=f32(os.path.join(FF,s,h+".bin"))[first]
    n0,n1=nrm(a),nrm(b); vis=~hid[T].all(1)
    fl=np.where(((n0*n1).sum(1)<0)&vis)[0]
    fo=P[((n1[P[:,0]]*n1[P[:,1]]).sum(1)<0)&((n0[P[:,0]]*n0[P[:,1]]).sum(1)>0.707)]
    ed=cKDTree(a[ears[first]])
    far=lambda k: ed.query(a[T[k]].mean(0))[0]*1000>12
    c=Counter([z[T[k,0]] for k in fl if far(k)])+Counter([z[T[k,0]] for k in fo[:,0] if far(k)])
    tot+=c
    print(h, len(fl), len(fo), dict(c))
print("all", dict(tot))
