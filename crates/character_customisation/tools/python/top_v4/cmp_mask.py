import json,sys,numpy as np
S=sys.argv[1]; J=json.load(open(f'{S}/lm.json')); O=json.load(open(sys.argv[2]))
rows=[]
for h,j in J.items():
  for side,sk,s in (('left','pos',1),('right','neg',-1)):
    k=f'{h}|k|{sk}|bare'
    if k not in O or f'rim_{side}' not in j: continue
    o={a:float(b) for a,b in O[k].items() if a in ('xi','yi','xo','yo','top','bot','L','H','area')}
    c=np.array(j[f'eye_centre_{side}']); R=np.array(j[f'rim_{side}'])-c; R[:,0]*=s
    m=dict(xi=R[:,0].min(),xo=R[:,0].max(),top=R[:,1].max(),bot=R[:,1].min()); m['L']=m['xo']-m['xi']; m['H']=m['top']-m['bot']
    x,y=R[:,0],R[:,1]; m['area']=0.5*abs(np.dot(x,np.roll(y,1))-np.dot(y,np.roll(x,1)))
    rows.append([m[a]-o[a] for a in ('xi','xo','top','bot','L','H','area')]+[h+'_'+side])
A=np.array([r[:7] for r in rows],float)
print('n',len(rows))
for i,a in enumerate(('xi','xo','top','bot','L','H','area')): print(a,'median diff',np.median(A[:,i]).round(2),'abs p50/p90/max',np.percentile(abs(A[:,i]),[50,90,100]).round(2))
w=np.argsort(-abs(A[:,:6]).max(1))[:8]; print([(rows[i][7], A[i,:6].round(1).tolist()) for i in w])
