import json, statistics as st, sys
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import NAMES
d=json.load(open(sys.argv[1])); H=d['heads']; K=sys.argv[2]
l=[x for x in d['levels'] if x['key']==K][0]; ds=l['depths']
def side(h,src,dep):
  i=ds.index(dep); a=H[h][src]['slices'][K]['reach']; b=H[h]['kotor']['slices'][K]['reach']
  return [a[s][i]-b[s][i] if a[s][i] is not None and b[s][i] is not None else None for s in (0,1)]
rows=[]
for h in H:
  g={s:H[h][s]['slices'][K].get('gap') for s in ('live','pass','both')}
  w=side(h,'live',12.0); w14=side(h,'live',14.0); wb=side(h,'both',12.0)
  rows.append((g['live'],h,g['pass'],g['both'],w,w14,wb,H[h]['live']['slices'][K]['place']['height']))
rows.sort(key=lambda r:-(r[0] or 0))
print('rank head gap live/pass/both | ours minus KOTOR per side (-x, +x) at 12 mm behind live | at 14 mm | at 12 both | tip height ours-KOTOR')
for i,r in enumerate(rows):
  f=lambda v:'('+', '.join('—' if x is None else f'{x:+.1f}' for x in v)+')'
  print(f"{i+1:2} {NAMES.get(r[1],r[1]):28} {r[0]:.2f}/{r[2]:.2f}/{r[3]:.2f} | {f(r[4])} | {f(r[5])} | {f(r[6])} | {r[7]:+.1f}")
ab=[abs(x) for r in rows for x in r[4] if x is not None]
print('median |per side| at 12 mm live',round(st.median(ab),2),'; heads with a side off by >=2 mm:',sum(1 for r in rows if any(x is not None and abs(x)>=2 for x in r[4])), '>=3 mm:',sum(1 for r in rows if any(x is not None and abs(x)>=3 for x in r[4])))
for s in ('live','pass','both'): print(s,'median gap',round(st.median([H[h][s]['slices'][K]['gap'] for h in H]),2))
c=d['checks'][K]; w=max(c['wobble'],c['height_wobble'])
for s in ('pass','both'):
  b=sum(1 for h in H if H[h][s]['slices'][K]['gap']<H[h]['live']['slices'][K]['gap']-w); ww=sum(1 for h in H if H[h][s]['slices'][K]['gap']>H[h]['live']['slices'][K]['gap']+w)
  print(s,'better',b,'worse',ww,'wobble',round(w,2))
for h in ('p_kreiah','p_bastilah','pmhc04'):
  print(h,[round(H[h][s]['slices'][K]['gap'],2) for s in ('live','pass','both')])
