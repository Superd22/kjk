import json, sys, statistics as st, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import NAMES
d=json.load(open(sys.argv[1])); L=d['levels']; wi=L.index('wings'); j=d['sliders'].index('Upper wing width') if 'Upper wing width' in d['sliders'] else 0
rows=[]
for h,r in d['heads'].items():
  if 'error' in r: print('ERROR',h,r['error']); continue
  rows.append((r['live_slices'][wi],r['slices'][wi],h,r['values'][j],r['share'],r['live_folds'],r['tried'][[t['share'] for t in r['tried']].index(r['share'])]['folds'],[x for x in r['worse'] if (x['share_of_mark'] or 9)>=0.25]))
rows.sort(key=lambda r:-r[0])
print('free sliders',d['free'],'mode',d['mode'])
for a,b,h,v,sh,lf,nf,w in rows:
  print(f"{NAMES.get(h,h):26} {a:.2f} -> {b:.2f}  value {v:+.2f} share {sh:.2f} folds {lf}->{nf}  worse>=1/4 mark: {[(x['measure'],round(x['share_of_mark'] if x['share_of_mark'] is not None else 9,2)) for x in w]}")
print('median wings gap',round(st.median([r[0] for r in rows]),2),'->',round(st.median([r[1] for r in rows]),2))
print('better by >0.19:',sum(1 for r in rows if r[1]<r[0]-0.19),'worse by >0.19:',sum(1 for r in rows if r[1]>r[0]+0.19))
c=collections.Counter(x['measure'] for r in rows for x in r[7]); print('measures worse by >=1/4 mark, head counts:',c.most_common())
lv=[r[0] for r in rows]; 
oth={k:(st.median([d['heads'][h]['live_slices'][i] for h in d['heads'] if 'error' not in d['heads'][h]]), st.median([d['heads'][h]['slices'][i] for h in d['heads'] if 'error' not in d['heads'][h]])) for i,k in enumerate(L)}
print('slice medians live->now',{k:(round(a,2),round(b,2)) for k,(a,b) in oth.items()})
