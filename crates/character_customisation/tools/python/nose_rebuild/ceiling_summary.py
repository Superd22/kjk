import json,sys,statistics as st
d=json.load(open(sys.argv[1]))
lv=['root','bridge_upper','bridge_mid','bridge_lower','tip','tip_lower','wings','base']
def med(k,l):
    v=[r[k][l]['shape'] for r in d.values() if k in r and r[k].get(l) and isinstance(r[k][l]['shape'],float)]
    return st.median(v) if v else float('nan'), len(v)
print('%-14s'%'', ' '.join('%8s'%l[:8] for l in lv), ' nose folds (heads with any / total)')
ks=[]
for l in lv:
    v=[r['kotor'][l]['own_sides'] for r in d.values() if l in r.get('kotor',{}) and isinstance(r['kotor'][l]['own_sides'],float)]
    ks.append(st.median(v))
print('%-14s'%'KOTOR sides',' '.join('%8.2f'%x for x in ks))
keys=['live']+[k for k in next(iter(d.values())) if k.startswith('split')]
for k in keys:
    folds=[r[k]['turned'][0] for r in d.values() if 'turned' in r.get(k,{})]
    f='' if not folds else '%d / %d'%(sum(1 for x in folds if x>0), sum(folds))
    print('%-14s'%k,' '.join('%8.2f'%med(k,l)[0] for l in lv), f)
# heads still above 0.3 mm at wings/tip/tip_lower at l1
for k in ['split0_l1','split0_l0.3']:
    for l in ['tip','tip_lower','wings']:
        bad=sorted(((r[k][l]['shape'],h) for h,r in d.items() if r.get(k,{}).get(l)),reverse=True)[:6]
        print(k,l,'worst:',', '.join('%s %.2f'%(h,g) for g,h in bad))
