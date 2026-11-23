import json, statistics as st, sys
d=json.load(open('slices.json'))
G=json.load(open('/private/tmp/claude-501/-Users-david-perso-kjk/16f86bbf-732d-4aa5-a809-609b47889d99/scratchpad/nf/g_live.json'))['heads']
H=d['heads']; L=[l['key'] for l in d['levels']]
med=lambda v: st.median([x for x in v if x is not None])
print('level        wobble  KOTOR-spread | median gap live / pass / both | heads better,worse by >wobble (pass; both) | lopsided kotor/live/pass/both')
for k in L:
  c=d['checks'][k]; w=max(c['wobble'],c['height_wobble'])
  g={s:[H[n][s]['slices'][k]['gap'] for n in H] for s in ('live','pass','both')}
  def bw(s): 
    b=sum(1 for a,x in zip(g["live"],g[s]) if x is not None and x<a-w); ww=sum(1 for a,x in zip(g["live"],g[s]) if x is not None and x>a+w); return f'{b},{ww}'
  lop={s:med([H[n][s]['slices'][k]['lopsided'] for n in H]) for s in ('kotor','live','pass','both')}
  print(f"{k:13} {w:.2f}  {c['spread']:.2f} | {med(g['live']):.2f} / {med(g['pass']):.2f} / {med(g['both']):.2f} | {bw('pass')}; {bw('both')} | "+' / '.join(f'{lop[s]:.2f}' for s in lop))
# check 2: ranks of David's heads on live
for k in ('tip','tip_lower','wings'):
  order=sorted(H,key=lambda n:-H[n]['live']['slices'][k]['gap'])
  print(k,'worst live:',[(n,round(H[n]['live']['slices'][k]['gap'],2)) for n in order[:8]])
  print('  ranks of Kreia, Bastila:',order.index('p_kreiah')+1,order.index('p_bastilah')+1)
# correlation of tip_lower gap with hollow
import math
hs=[(H[n]['live']['slices']['tip_lower']['gap'],G[n]['hollow']) for n in H if G.get(n) and G[n]['hollow'] is not None]
hollow=[n for n in H if G.get(n) and G[n]['hollow'] is not None and G[n]['hollow']>=0.15]
print('hollow heads', hollow)
for k in ('tip','tip_lower'):
  a=[H[n]['live']['slices'][k]['gap'] for n in hollow]; b=[H[n]['live']['slices'][k]['gap'] for n in H if n not in hollow]
  print(k,'median gap, hollow heads',round(med(a),2),'others',round(med(b),2))
x=[a for a,b in hs]; y=[b for a,b in hs]; mx,my=st.mean(x),st.mean(y)
print('pearson tip_lower gap vs hollow', sum((a-mx)*(b-my) for a,b in hs)/math.sqrt(sum((a-mx)**2 for a in x)*sum((b-my)**2 for b in y)))
