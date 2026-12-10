import json, numpy as np, sys, os, statistics as st
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check4 import curve_gap
d=json.load(open(sys.argv[1])); H=d['heads']
keys=['v0.85','v0.9','v0.95','wings','v1.05','v1.1','v1.15','v1.2','v1.25','v1.3']; ts=[0.85,0.9,0.95,1.0,1.05,1.1,1.15,1.2,1.25,1.3]
worst=['p_baodurh','mod_kenobi','pfha05','n_zezkaiellh','p_joleeh','sith_app','pmha06','p_bastilah','pfhb04','p_handmaidenbb','n_daraalah']
rows=[]
for h in H:
  o=H[h]['live']['slices']['wings']['outline']
  g=[curve_gap(o,H[h]['kotor']['slices'][k]['outline']) if H[h]['kotor']['slices'][k]['outline'] else 9 for k in keys]
  i=int(np.argmin(g)); tip=H[h]['kotor']['tip'][0]; base=H[h]['kotor']['base_y']
  rows.append((h,g[3],ts[i],g[i],(ts[i]-1)*(base-tip)))
for r in rows:
  if r[0] in worst: print(f"{r[0]:16} gap at KOTOR's tip {r[1]:.2f}; best KOTOR match t={r[2]} ({r[4]:+.1f} mm) gap {r[3]:.2f}")
bt=[r[2] for r in rows]
print('best match below KOTOR tip:',sum(t>1 for t in bt),'above:',sum(t<1 for t in bt),'at:',sum(t==1 for t in bt))
print('median gap at own tip',round(st.median([r[1] for r in rows]),2),'median best',round(st.median([r[3] for r in rows]),2))
