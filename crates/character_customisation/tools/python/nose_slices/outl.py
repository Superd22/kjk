import json, sys, os
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import NAMES
d=json.load(open(sys.argv[1])); hs=list(d['heads'])
fig,axes=plt.subplots(2,4,figsize=(16,7))
for ax,h in zip(axes.flat,hs):
  o=d['heads'][h]['outlines']
  for k,c,lw in (('kotor','#111',2.2),('live','#1971c2',1.5),('solved','#e8590c',1.5)):
    if o[k]: ax.plot([p[0] for p in o[k]],[p[1] for p in o[k]],color=c,lw=lw,label=k)
  ax.set_aspect('equal'); ax.set_xlim(-20,20); ax.set_ylim(-16,1); ax.set_title(NAMES.get(h,h)); ax.legend(fontsize=7)
fig.tight_layout(); fig.savefig(sys.argv[2],dpi=80)
