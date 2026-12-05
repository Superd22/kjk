import json,sys,numpy as np
J=json.load(open(sys.argv[1]+'/lm.json'))
bad=[];gap=[]
for h,j in J.items():
  for k in ('brow_front_inner','brow_front_mid','brow_front_outer','crease_inner','crease_mid','crease_outer','inner_corner','outer_corner','temple_edge'):
    if f'{k}_left' in j and f'{k}_right' in j:
      d=j[f'{k}_left'][1]-j[f'{k}_right'][1]
      if abs(d)>3: bad.append((h,k,round(d,1)))
  for s in ('left','right'):
    for k in ('inner','mid','outer'):
      if f'brow_front_{k}_{s}' in j: gap.append(j[f'brow_front_{k}_{s}'][1]-j[f'crease_{k}_{s}'][1])
print('asymmetric picks over 3 mm:',len(bad)); print(bad)
print('brow above crease, mm: p5/50/95', np.percentile(gap,[5,50,95]).round(1))
