import json
S='/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh'
sl=json.load(open('/Users/david/.claude/tools/likeness-fit/hq/parallel/mhtest/data/web/mhtest/sliders_nose_add.json'))['sliders']
names=[s['name'] for s in sl if not s.get('fixed')]
jobs=[j for j in json.load(open(f'{S}/jobs_resp.json')) if not j['label'].startswith('nose_add')]
for nm in names:
  for v in (-1,1): jobs.append({'name':f'a{len(jobs):04d}','head':'pmhc04','values':{f'nose_add:{nm}':v},'label':f'nose_add__{nm}__{v}','zone':'nose'})
json.dump(jobs,open(f'{S}/jobs_resp.json','w'))
z={k:v for k,v in json.load(open(f'{S}/v_nose0.json'))['*'].items() if not k.startswith('nose_add')}
z.update({f'nose_add:{nm}':0 for nm in names}); json.dump({'*':z},open(f'{S}/v_nose0.json','w'))
# the range check in solve.py reads the kit's meta: give it the new sliders' ranges
m=json.load(open(f'{S}/b_starts_mh/meta.json')); m['meta']=[x for x in m['meta'] if x['feature']!='nose_add']+[{'feature':'nose_add','name':s['name'],'zero':0,'low':s['low'],'high':s['high'],'fixed':bool(s.get('fixed')),'kind':s['kind']} for s in sl]
json.dump(m,open(f'{S}/b_starts_mh/meta.json','w')); print(names)
