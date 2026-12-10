import json,sys,statistics as st
d=json.load(open(sys.argv[1]))
lv=['root','bridge_upper','bridge_mid','bridge_lower','tip','tip_lower','wings','base']
srcs=[k for k in next(iter(d['heads'].values())) if k not in ('mod','kotor')]
print('%-8s'%'',' '.join('%8s'%l[:8] for l in lv))
for s in srcs:
    row=[]
    for l in lv:
        v=[h[s]['slices'][l]['shape_only']['gap'] for h in d['heads'].values() if 'slices' in h.get(s,{}) and h[s]['slices'].get(l) and 'shape_only' in h[s]['slices'][l]]
        v=[x for x in v if isinstance(x,float)]; row.append(st.median(v) if v else float('nan'))
    print('%-8s'%s,' '.join('%8.2f'%x for x in row))
